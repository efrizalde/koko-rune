//! Lane C missing features (v1 8e4c057/12f9ba8): pair dialog,
//! usage page, `/btw` asides, thread goal, prompt links,
//! migrate thread, notifications quiet-hours. Pure cores +
//! state here; paint lives in main/settings, wire in daemon.
//! Recorded from v1 `apps/gpuix/src/{aside, dialogs/Goal,
//! nav/{Migrate,migrate}, settings/{Notifications,
//! PairedDevices}, environments/Dialogs, usage/UsagePage,
//! pulls/{follow,followModel}, transcript/promptLinkOpen}`
//! and `packages/koko-client/src/promptLinks.ts` at 12f9ba8.
//! Every mutation is a live daemon call or a named local
//! preference write; nothing here fakes a success.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rune::TextEdit;
use serde_json::{Value, json};

/// Longest goal the daemon accepts, in characters (v1
/// `MAX_THREAD_GOAL_CHARS`).
pub const MAX_GOAL_CHARS: usize = 2000;
/// Prompt-link text cap (v1 `PROMPT_LINK_MAX`).
pub const PROMPT_LINK_MAX: usize = 8000;
/// Aside cards a thread keeps; oldest goes first (v1).
pub const MAX_ASIDES: usize = 3;

// ---------------------------------------------------------------- /btw

/// `/btw <question>` as typed: the question (empty for a bare
/// `/btw`), or `None` for any other text. A `/btw` repeated
/// right after the first on the same line counts as one
/// command; later or next-line mentions stay (v1 parseAside).
pub fn parse_aside(text: &str) -> Option<String> {
    let mut rest = text.trim().strip_prefix("/btw")?;
    // The command word must end here: whitespace or end.
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        // A repeated /btw only collapses when separated by
        // same-line whitespace (never across a newline).
        if rest.len() > trimmed.len()
            && !rest[..rest.len() - trimmed.len()].contains('\n')
            && let Some(after) = trimmed.strip_prefix("/btw")
            && (after.is_empty() || after.starts_with(char::is_whitespace))
        {
            rest = after;
            continue;
        }
        break;
    }
    Some(rest.trim().to_owned())
}

/// One `/btw` card above the composer (window memory only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aside {
    /// Card id (`aside-N`).
    pub id: u64,
    /// Thread the question was asked from.
    pub thread_id: String,
    /// Question as typed.
    pub question: String,
    /// Asking / answered / failed, with its payload.
    pub state: AsideState,
}

/// Aside card settle state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsideState {
    /// `threads.aside` in flight.
    Asking,
    /// Helper-model answer (markdown), and whether a turn
    /// was still running when the transcript was read.
    Answered { answer: String, running: bool },
    /// The daemon's error line.
    Failed(String),
}

// ---------------------------------------------------------------- goal

/// A thread's persistent goal (`threads.goal.*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    /// Goal text.
    pub text: String,
    /// Stored but withheld from the agent until resumed.
    pub paused: bool,
    /// Optimistic-concurrency revision.
    pub revision: i64,
}

/// Parses a `ThreadGoal` (or null) result.
pub fn parse_goal(value: &Value) -> Option<Goal> {
    let text = value.get("text")?.as_str()?.to_owned();
    Some(Goal {
        text,
        paused: value
            .get("paused")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        revision: value.get("revision").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// `/goal …` composer command: bare opens the editor (v1
/// slash-goal edit shows the current goal, #1568), text sets
/// it directly. `None` = not a goal command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoalCommand {
    /// Open the editor seeded with the current goal.
    Edit,
    /// Set this goal text (trimmed, non-empty).
    Set(String),
}

/// Parses `/goal` / `/goal <text>` as typed.
pub fn parse_goal_command(text: &str) -> Option<GoalCommand> {
    let rest = text.trim().strip_prefix("/goal")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim();
    if rest.is_empty() {
        Some(GoalCommand::Edit)
    } else {
        Some(GoalCommand::Set(rest.to_owned()))
    }
}

// ---------------------------------------------------------------- prompt links

/// A parsed `koko://prompt?…` link (v1 `PromptLink`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptLink {
    /// Prefill text (invisible characters stripped, capped).
    pub text: String,
    /// Project hint (`repo` param).
    pub repo: Option<String>,
    /// Provider kind hint.
    pub provider: Option<String>,
    /// Model hint.
    pub model: Option<String>,
    /// Pull-request reference appended to the draft.
    pub pull_request: Option<String>,
    /// Invisible characters removed from the prompt.
    pub removed_invisible: usize,
}

/// Zero-width, bidi-control, BOM, soft-hyphen and tag
/// characters (v1 INVISIBLE): tag characters can spell a
/// whole hidden instruction, so they never reach a draft.
fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00ad}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
        | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{e0001}'
        | '\u{e0020}'..='\u{e007f}')
}

/// Caps by UTF-16 code units without splitting a
/// character (v1 `cap`): an astral character straddling
/// the cap is dropped whole, never kept as a lone half.
fn cap_code_units(text: &str, max: usize) -> &str {
    let mut units = 0;
    for (index, c) in text.char_indices() {
        units += c.len_utf16();
        if units > max {
            return &text[..index];
        }
    }
    text
}

/// Strips invisible characters, caps length, counts removals.
pub fn clean_link_prompt(raw: &str) -> (String, usize) {
    let removed = raw.chars().filter(|c| is_invisible(*c)).count();
    let stripped: String = raw.chars().filter(|c| !is_invisible(*c)).collect();
    (
        cap_code_units(&stripped, PROMPT_LINK_MAX).to_owned(),
        removed,
    )
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| (b as char).to_digit(16);
                match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    (Some(hi), Some(lo)) => {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "two hex digits fit a byte"
                        )]
                        out.push((hi * 16 + lo) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::new();
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Parses a prompt link, or `None` when it is not one or
/// names an unknown host (v1 `parsePromptLink`). A link only
/// prefills; permission/branch/worktree params are ignored.
pub fn parse_prompt_link(href: &str) -> Option<PromptLink> {
    let mut value = href.trim();
    if value.starts_with('<') && value.ends_with('>') && value.len() > 1 {
        value = &value[1..value.len() - 1];
    }
    let rest = value.strip_prefix("koko://")?;
    let (host_path, query) = match rest.split_once('?') {
        Some((head, query)) => (head, query),
        None => (rest, ""),
    };
    if host_path != "prompt" && host_path != "prompt/" {
        return None;
    }
    let param = |name: &str| -> Option<String> {
        query.split('&').find_map(|pair| {
            let (key, val) = pair.split_once('=')?;
            (percent_decode(key) == name).then(|| percent_decode(val))
        })
    };
    let clean = |name: &str, max: usize| -> Option<String> {
        let raw = param(name)?;
        let stripped: String = raw.chars().filter(|c| !is_invisible(*c)).collect();
        let text = cap_code_units(stripped.trim(), max).to_owned();
        (!text.is_empty()).then_some(text)
    };
    let (text, removed_invisible) = clean_link_prompt(&param("text").unwrap_or_default());
    if text.trim().is_empty() {
        return None;
    }
    Some(PromptLink {
        text,
        repo: clean("repo", 256),
        provider: clean("provider", 64),
        model: clean("model", 128),
        pull_request: clean("pr", 256),
        removed_invisible,
    })
}

/// Builds a shareable prompt link; invisible characters are
/// stripped before sharing (v1 `promptLinkHref`).
pub fn prompt_link_href(text: &str, repo: Option<&str>) -> String {
    let (text, _) = clean_link_prompt(text);
    let mut href = format!("koko://prompt?text={}", percent_encode(&text));
    if let Some(repo) = repo.filter(|r| !r.trim().is_empty()) {
        href.push_str(&format!("&repo={}", percent_encode(repo.trim())));
    }
    href
}

/// Strict `decodeURIComponent`: a bad escape or invalid
/// UTF-8 refuses the segment; `+` stays a plus.
fn percent_decode_strict(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = (*bytes.get(i + 1)? as char).to_digit(16)?;
            let lo = (*bytes.get(i + 2)? as char).to_digit(16)?;
            #[expect(clippy::cast_possible_truncation, reason = "two hex digits fit a byte")]
            out.push((hi * 16 + lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// v1's anchored scheme shape: `[a-z][a-z0-9+.-]*`.
fn is_url_scheme(scheme: &str) -> bool {
    scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// The origin a prompt link names, as `host/owner/repo`
/// (v1 `promptLinkRepoRemote`), or `None` for a plain
/// project name or path. Vendor web URLs, clone forms and
/// bare `host/owner/repo` all normalize to the origin a
/// project carries; GitLab keeps subgroups up to `/-/`,
/// other hosts keep their whole path. Userinfo, ports,
/// queries and fragments never survive, so a credential
/// riding in the link is neither matched nor shown.
pub fn prompt_link_repo_remote(value: &str) -> Option<String> {
    let mut text = value.trim();
    if text.starts_with('<') && text.ends_with('>') && text.len() > 1 {
        text = text[1..text.len() - 1].trim();
    }
    let drive = text.as_bytes().get(1) == Some(&b':')
        && text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic);
    if text.is_empty() || text.contains(char::is_whitespace) || text.contains('\\') || drive {
        return None;
    }
    let (host, path) = if let Some((scheme, rest)) = text
        .split_once("://")
        .filter(|(scheme, _)| is_url_scheme(scheme))
    {
        if !matches!(
            scheme.to_ascii_lowercase().as_str(),
            "https" | "http" | "ssh" | "git"
        ) {
            return None;
        }
        let (authority, path) = match rest.find('/') {
            Some(at) => (&rest[..at], &rest[at..]),
            None => (rest, ""),
        };
        let host = authority.rsplit('@').next().unwrap_or_default();
        (host.to_owned(), path.to_owned())
    } else if let Some((user, rest)) = text.split_once('@').filter(|(user, rest)| {
        !user.is_empty() && !user.contains('/') && rest.contains(':') && !rest.starts_with('/')
    }) {
        let _ = user;
        let (host, path) = rest.split_once(':')?;
        if host.contains('/') {
            return None;
        }
        (host.to_owned(), path.to_owned())
    } else {
        let (host, path) = text.split_once('/')?;
        // A plain `owner/repo` or folder path has no
        // dotted host segment.
        if !host.contains('.') {
            return None;
        }
        (host.to_owned(), path.to_owned())
    };
    // A query or fragment on a bare or scp-like value is
    // not part of the origin.
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let mut host = host
        .to_lowercase()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned();
    if let Some(stripped) = host.strip_prefix("www.") {
        host = stripped.to_owned();
    }
    host = match host.as_str() {
        "ssh.github.com" => "github.com".to_owned(),
        "altssh.gitlab.com" => "gitlab.com".to_owned(),
        _ => host,
    };
    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || !host
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-'))
    {
        return None;
    }
    let mut segments: Vec<String> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(|segment| percent_decode_strict(segment).map(|s| s.to_lowercase()))
        .collect::<Option<Vec<_>>>()?;
    if matches!(
        host.as_str(),
        "github.com" | "bitbucket.org" | "codeberg.org"
    ) {
        segments.truncate(2);
    } else if host == "gitlab.com"
        && let Some(marker) = segments.iter().position(|segment| segment == "-")
    {
        segments.truncate(marker);
    }
    if segments.len() < 2 {
        return None;
    }
    if let Some(last) = segments.last_mut()
        && let Some(stripped) = last.strip_suffix(".git")
    {
        *last = stripped.to_owned();
    }
    // A separator that only appears after decoding (%2F,
    // %3F) was one segment in the link, so joining it
    // would name a different origin. Refuse it instead.
    if segments.iter().any(|segment| {
        segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.chars().any(|c| {
                (c as u32) <= 0x1f || c == '\u{7f}' || matches!(c, '@' | '/' | '\\' | '?' | '#')
            })
    }) {
        return None;
    }
    Some(format!("{host}/{}", segments.join("/")))
}

/// How a named repo reads in a refusal (v1
/// `promptLinkRepoLabel`): its origin, never a credential.
pub fn prompt_link_repo_label(value: &str) -> String {
    if let Some(remote) = prompt_link_repo_remote(value) {
        return remote;
    }
    let text = value.split(['?', '#']).next().unwrap_or_default();
    if let Some((scheme, rest)) = text
        .split_once("://")
        .filter(|(scheme, _)| is_url_scheme(scheme))
        && let Some((_, after)) = rest.split_once('@')
        && !rest[..rest.len() - after.len() - 1].contains('/')
    {
        return format!("{scheme}://{after}");
    }
    match text.split_once('@') {
        Some((user, after)) if !user.is_empty() && !user.contains('/') => after.to_owned(),
        _ => text.to_owned(),
    }
}

/// The project a prompt link names (v1
/// `findPromptLinkProject`), by index into `projects`
/// of `(id, name, path, remotes)`. A vendor URL matches
/// only the project whose origin it is, group members
/// included, and never falls back to a same-named
/// project from another owner or host. A plain name or
/// path matches by id, name, or path.
pub fn prompt_link_project_index<'a>(
    projects: impl IntoIterator<Item = (&'a str, &'a str, &'a str, &'a [String])>,
    repo: &str,
) -> Option<usize> {
    let projects: Vec<_> = projects.into_iter().collect();
    if let Some(remote) = prompt_link_repo_remote(repo) {
        return projects.iter().position(|(_, _, _, remotes)| {
            remotes.iter().any(|known| known.to_lowercase() == remote)
        });
    }
    let wanted = repo.to_lowercase();
    projects.iter().position(|(id, name, path, _)| {
        id.to_lowercase() == wanted
            || name.to_lowercase() == wanted
            || path.to_lowercase() == wanted
            || path.to_lowercase().ends_with(&format!("/{wanted}"))
    })
}

// ---------------------------------------------------------------- migrate

/// Middle-truncates a project path to `max` chars (v1
/// `migrationPathLabel`, 48) so shared prefixes still differ.
pub fn migration_path_label(path: &str) -> String {
    const MAX: usize = 48;
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= MAX {
        return path.to_owned();
    }
    let keep = MAX - 1;
    let head = keep / 2;
    let tail = keep - head;
    let head: String = chars[..head].iter().collect();
    let tail: String = chars[chars.len() - tail..].iter().collect();
    format!("{head}…{tail}")
}

/// The first message of a migrated thread (v1
/// `migrationSeed`, verbatim framing).
pub fn migration_seed(
    from_name: Option<&str>,
    from_path: &str,
    to_name: &str,
    to_path: &str,
    transcript: &str,
) -> String {
    let was = match from_name {
        Some(name) => format!("{name} (`{from_path}`)"),
        None => format!("`{from_path}`"),
    };
    [
        format!(
            "This conversation was started in the wrong project: {was}. It now continues in {to_name} (`{to_path}`); your working directory belongs to that project."
        ),
        "Files, paths and commands in the transcript below refer to the old folder. Work only in this project from now on, and check anything the earlier turns assumed about the code against this one before relying on it.".to_owned(),
        "Do not redo work that still applies here. If the last request is already done, ask what to do next.".to_owned(),
        String::new(),
        "Transcript so far:".to_owned(),
        String::new(),
        if transcript.is_empty() {
            "(no messages yet)".to_owned()
        } else {
            transcript.to_owned()
        },
    ]
    .join("\n")
}

/// The first message of a handed-off thread (v1
/// `handOff` seed, verbatim framing).
pub fn handoff_seed(transcript: &str) -> String {
    [
        "You are taking over a coding session that another agent started in this repository. Continue from where it left off.",
        "Do not redo completed work. Read the transcript, then ask what to do next if the last request is already done.",
        "",
        "Transcript so far:",
        "",
        transcript,
    ]
    .join("\n")
}

// ---------------------------------------------------------------- move

/// One machine the move sheet offers (v1
/// `ForkInstance` as `forkTargets` leaves it): another
/// machine that has the thread's project. The sheet
/// asks only for this machine — no agent, model or
/// hand-off note (v1 `3f970aa`); the daemon writes the
/// hand-off and keeps the thread's agent and model
/// where the target can run them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveTarget {
    /// Target machine id.
    pub machine_id: String,
    /// Target machine display name.
    pub machine_name: String,
    /// The project id on that machine.
    pub project_id: String,
    /// Reachable now; an offline target still lists
    /// (the move waits in the outbox, v1).
    pub online: bool,
}

/// The machines a thread can move to (v1
/// `forkTargetsOf` + `forkTargets`): every other
/// machine with a copy of the thread's project, a
/// paused one left out, online first then by name.
/// Empty with one machine, so the menu row stays out
/// of a single-machine app. `instances` is the listed
/// project's copies, `machines` is
/// `(id, name, online, paused)` per network member,
/// `owner` the thread's machine (`None` = local,
/// named by `local`).
pub fn move_targets(
    instances: &[crate::merged::ProjectInstance],
    machines: &[(String, String, bool, bool)],
    owner: Option<&str>,
    local: Option<&str>,
) -> Vec<MoveTarget> {
    if machines.len() <= 1 {
        return Vec::new();
    }
    let owner = owner.or(local);
    let Some(owner) = owner else {
        return Vec::new();
    };
    let mut targets: Vec<MoveTarget> = instances
        .iter()
        .filter(|instance| instance.machine_id != owner)
        .filter_map(|instance| {
            let machine = machines.iter().find(|(id, ..)| id == &instance.machine_id);
            if machine.is_some_and(|(.., paused)| *paused) {
                return None;
            }
            Some(MoveTarget {
                machine_id: instance.machine_id.clone(),
                machine_name: machine
                    .map_or_else(|| instance.machine_id.clone(), |(_, name, ..)| name.clone()),
                project_id: instance.project_id.clone(),
                online: machine.is_some_and(|(_, _, online, _)| *online),
            })
        })
        .collect();
    targets.sort_by(|a, b| {
        b.online
            .cmp(&a.online)
            .then_with(|| a.machine_name.cmp(&b.machine_name))
    });
    targets
}

/// What the sheet says once the move is queued (v1
/// `moveQueuedText`, verbatim): it goes when the turn
/// ends and the machine is up.
pub fn move_queued_text(target_name: &str, online: bool) -> String {
    if online {
        format!("Moving to {target_name} when this turn ends…")
    } else {
        format!("Moving to {target_name} when it is back online.")
    }
}

/// The queued move's second line. v1's read-only /
/// outbox words, plus the cancel rule the daemon now
/// enforces (`fcbf048`): a new message cancels a move
/// still waiting, so the copy must not promise the
/// move survives sending.
pub fn move_queued_description(online: bool) -> &'static str {
    if online {
        "This thread becomes read-only with a link once it arrives. Sending a new message before it moves cancels the move."
    } else {
        "It waits in the outbox; nothing is locked meanwhile. Sending a new message before it moves cancels the move."
    }
}

/// Plain-text transcript for a migrate/handoff seed (v1
/// `transcriptText` over the folded turns).
pub fn transcript_text(turns: &[crate::transcript::Turn]) -> String {
    let mut lines = Vec::new();
    for turn in turns {
        if !turn.user.trim().is_empty() {
            lines.push(format!("User:\n{}", turn.user.trim()));
        }
        for tool in &turn.tools {
            lines.push(format!("Tool {}", tool.label));
        }
        if !turn.assistant.trim().is_empty() {
            lines.push(format!("Assistant:\n{}", turn.assistant.trim()));
        }
    }
    lines.join("\n\n")
}

// ---------------------------------------------------------------- notifications

/// Followed-PR event kinds (v1 `FOLLOW_EVENT_KINDS` order
/// in the settings pane is checks/verdict/…; storage order
/// is the model order below).
pub const FOLLOW_KINDS: [(&str, &str); 7] = [
    ("checks", "Check failures"),
    ("verdict", "Reviews"),
    ("comments", "Comments"),
    ("conflict", "Conflicts"),
    ("ready", "Ready to merge"),
    ("merged", "Merged"),
    ("closed", "Closed"),
];

/// Quiet hours for followed notices, local whole hours.
/// Off by default, 22:00–07:00 (v1 `readQuietHours`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuietHours {
    /// Window enabled.
    pub enabled: bool,
    /// Start hour 0–23.
    pub start: u8,
    /// End hour 0–23.
    pub end: u8,
}

impl Default for QuietHours {
    fn default() -> Self {
        Self {
            enabled: false,
            start: 22,
            end: 7,
        }
    }
}

impl QuietHours {
    /// Whether `hour` (local) falls in the window. A window
    /// may run past midnight; equal start/end is no window,
    /// never a full day (v1 `inQuietHours`).
    pub fn contains(&self, hour: u8) -> bool {
        if !self.enabled || self.start == self.end {
            return false;
        }
        if self.start < self.end {
            hour >= self.start && hour < self.end
        } else {
            hour >= self.start || hour < self.end
        }
    }
}

/// Local notification preferences (v1 pulls/follow.ts keys
/// `pulls.autoFollow`, `pulls.followEvents`,
/// `pulls.quietHours`): device-local, never daemon state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifyPrefs {
    /// Follow new pull requests opened from a thread.
    pub auto_follow: bool,
    /// Per-event notice switches, `FOLLOW_KINDS` order.
    pub events: [bool; 7],
    /// Quiet-hours window.
    pub quiet: QuietHours,
    /// Master `notifications` setting (daemon document,
    /// not persisted here): gates follow announcements.
    /// Callers fold the live value in before `apply`.
    pub master: bool,
}

impl Default for NotifyPrefs {
    fn default() -> Self {
        Self {
            auto_follow: true,
            events: [true; 7],
            quiet: QuietHours::default(),
            master: false,
        }
    }
}

impl NotifyPrefs {
    /// Parses the stored JSON document tolerantly (v1
    /// readers: anything unrecognised takes the default,
    /// event kinds are on unless explicitly off).
    pub fn parse(value: &Value) -> Self {
        let hour = |key: &str, fallback: u8| {
            value
                .pointer(&format!("/quiet/{key}"))
                .and_then(Value::as_u64)
                .filter(|h| *h <= 23)
                .map_or(fallback, |h| u8::try_from(h).unwrap_or(fallback))
        };
        let mut events = [true; 7];
        for (i, (kind, _)) in FOLLOW_KINDS.iter().enumerate() {
            if value.pointer(&format!("/events/{kind}")) == Some(&Value::Bool(false)) {
                events[i] = false;
            }
        }
        Self {
            auto_follow: value.get("auto_follow") != Some(&Value::Bool(false)),
            events,
            master: false,
            quiet: QuietHours {
                enabled: value.pointer("/quiet/enabled") == Some(&Value::Bool(true)),
                start: hour("start", 22),
                end: hour("end", 7),
            },
        }
    }

    /// The stored JSON document.
    pub fn to_json(&self) -> Value {
        let events: serde_json::Map<String, Value> = FOLLOW_KINDS
            .iter()
            .zip(self.events)
            .map(|((kind, _), on)| ((*kind).to_owned(), Value::Bool(on)))
            .collect();
        json!({
            "auto_follow": self.auto_follow,
            "events": events,
            "quiet": {
                "enabled": self.quiet.enabled,
                "start": self.quiet.start,
                "end": self.quiet.end,
            },
        })
    }

    /// Loads from `<app root>/notify-prefs.json`; a missing
    /// or unreadable file is the defaults, never an error
    /// surface (v1 persist load).
    pub fn load() -> Self {
        let path = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("notify-prefs.json"));
        let Some(path) = path else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    /// Persists; failure is returned so the pane can name it
    /// instead of pretending the preference stuck.
    pub fn save(&self) -> Result<(), String> {
        let root = crate::bundle::data_dir()
            .parent()
            .map(std::path::Path::to_path_buf)
            .ok_or_else(|| "no app data directory".to_owned())?;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        std::fs::write(root.join("notify-prefs.json"), self.to_json().to_string())
            .map_err(|e| e.to_string())
    }
}

// ---------------------------------------------------------------- usage

/// One `usage.summary` row (v1 `UsageRow` subset painted).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageRow {
    /// Group key (provider/model/day/…).
    pub key: String,
    /// Turns counted.
    pub turns: u64,
    /// Input tokens.
    pub input: u64,
    /// Output tokens.
    pub output: u64,
    /// Cached tokens (cache reads; writes count as input,
    /// v1 d80a6a2 `inputTokens`).
    pub cached: u64,
    /// Cost in USD.
    pub cost_usd: f64,
    /// Cache savings in USD, when reported (#1430).
    pub cache_saved_usd: Option<f64>,
    /// Some cost was estimated, not reported.
    pub estimated: bool,
    /// No price known for this row (v1 `unpriced`): the
    /// model-group row offers Set price.
    pub unpriced: bool,
    /// Provider kind when split by provider (v1
    /// `split_by_provider`); `None` on old daemons.
    pub provider: Option<String>,
    /// Turns with no usage measurement (v1
    /// `unmeasured_turns`): cost/tokens may be unknown.
    pub unmeasured_turns: u64,
    /// Partially measured turns (v1 `partial_turns`).
    pub partial_turns: u64,
}

impl UsageRow {
    /// Token total (v1 `amount(row, 'tokens')` at
    /// fcd3d08): input (incl. cache writes) + output +
    /// cache reads.
    pub fn total_tokens(&self) -> u64 {
        self.input
            .saturating_add(self.output)
            .saturating_add(self.cached)
    }
}

/// Parsed `usage.summary` result.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageSummary {
    /// Group rows, daemon order.
    pub rows: Vec<UsageRow>,
    /// Total row.
    pub total: UsageRow,
    /// Turns this build cannot read (totals may be low).
    pub unreadable_turns: u64,
}

fn usage_row(value: &Value) -> UsageRow {
    let usage = value.get("usage").cloned().unwrap_or(Value::Null);
    let count = |v: &Value, key: &str| v.get(key).and_then(Value::as_u64).unwrap_or(0);
    UsageRow {
        key: value
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        turns: count(value, "turns"),
        input: count(&usage, "input_tokens") + count(&usage, "cache_write_tokens"),
        output: count(&usage, "output_tokens"),
        cached: count(&usage, "cache_read_tokens"),
        cost_usd: value.get("cost_usd").and_then(Value::as_f64).unwrap_or(0.0),
        cache_saved_usd: value.get("cache_saved_usd").and_then(Value::as_f64),
        estimated: value
            .get("cost_estimated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        unpriced: value
            .get("unpriced")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        provider: value
            .get("provider")
            .and_then(Value::as_str)
            .map(str::to_owned),
        unmeasured_turns: count(value, "unmeasured_turns"),
        partial_turns: count(value, "partial_turns"),
    }
}

/// Parses a `usage.summary` result; `None` when the shape
/// is not one (the page names that instead of painting 0s).
pub fn parse_usage(value: &Value) -> Option<UsageSummary> {
    let rows = value.get("rows")?.as_array()?;
    let total = value.get("total")?;
    Some(UsageSummary {
        rows: rows.iter().map(usage_row).collect(),
        total: usage_row(total),
        unreadable_turns: value
            .get("unreadable_turns")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

/// Compact token count (v1 `tokens`): 950, 12.4K, 3.1M,
/// 1.00B from 999.95M up (never rounds to 1000M).
pub fn format_tokens(n: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "display rounding only")]
    let f = n as f64;
    if n < 1000 {
        n.to_string()
    } else if n < 1_000_000 {
        format!("{:.1}K", f / 1000.0).replace(".0K", "K")
    } else if n >= 999_950_000 {
        format!("{:.2}B", f / 1_000_000_000.0)
    } else {
        format!("{:.1}M", f / 1_000_000.0).replace(".0M", "M")
    }
}

/// USD amount (v1 `usd`): cents under $100, whole above.
pub fn format_usd(v: f64) -> String {
    if v.abs() < 100.0 {
        format!("${v:.2}")
    } else {
        format!("${v:.0}")
    }
}

// ---------------------------------------------------------------- plan value
//
// Port of v1 `usage/planValue.ts` at a29d4c6. The known
// plan-price table is empty in v1 on purpose (no list
// price is evidenced), so a price is only ever the one
// set by hand; the plan name still paints beside it.

/// Keep only usable stored prices (v1 `cleanPrices`):
/// finite and positive, first-seen order.
pub fn clean_plan_prices(value: Option<&Value>) -> Vec<(String, f64)> {
    let Some(rows) = value.and_then(Value::as_object) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|(kind, price)| {
            // v1 Number(value): numeric strings coerce.
            let price = price
                .as_f64()
                .or_else(|| price.as_str().and_then(|v| v.trim().parse().ok()))?;
            (price.is_finite() && price > 0.0).then(|| (kind.clone(), price))
        })
        .collect()
}

/// The old single plan cost moves to the one agent with
/// turns; with zero or several it stays unassigned so it
/// is never counted twice (v1 `migrateLegacy`).
pub fn migrate_legacy_plan(
    legacy: Option<f64>,
    agent_kinds: &[String],
) -> (Vec<(String, f64)>, Option<f64>) {
    let Some(legacy) = legacy.filter(|v| v.is_finite() && *v > 0.0) else {
        return (Vec::new(), None);
    };
    if agent_kinds.len() == 1 {
        (vec![(agent_kinds[0].clone(), legacy)], None)
    } else {
        (Vec::new(), Some(legacy))
    }
}

/// Subscription cost for the period index into
/// `USAGE_PERIODS`, or `None` on all time (v1
/// `periodCost`: 24h counts one day of the month).
pub fn plan_period_cost(monthly: f64, period: usize) -> Option<f64> {
    let days = match period {
        0 => 1.0,
        1 => 7.0,
        2 => 30.0,
        _ => return None,
    };
    (monthly > 0.0).then_some(monthly * days / 30.0)
}

/// Pay-as-you-go cost over period subscription cost
/// (v1 `valueMultiple`).
pub fn plan_value_multiple(cost: f64, monthly: f64, period: usize) -> Option<f64> {
    plan_period_cost(monthly, period).map(|spent| cost / spent)
}

/// Combined multiple over priced agents only; unpriced
/// agents stay out (v1 `combinedMultiple`).
pub fn plan_combined_multiple(agents: &[(f64, Option<f64>)], period: usize) -> Option<f64> {
    let (mut cost, mut spent) = (0.0, 0.0);
    for (agent_cost, monthly) in agents {
        let Some(monthly) = monthly else { continue };
        spent += plan_period_cost(*monthly, period)?;
        cost += agent_cost;
    }
    (spent > 0.0).then_some(cost / spent)
}

/// Multiple label (v1 `multipleLabel`): one decimal
/// under 10x, whole above.
pub fn plan_multiple_label(multiple: f64) -> String {
    if multiple >= 10.0 {
        // v1 Math.round(...).toLocaleString(): grouped.
        let whole = format!("{:.0}", multiple.round());
        let (sign, digits) = whole.split_at(usize::from(whole.starts_with('-')));
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        format!("{sign}{grouped}\u{d7}")
    } else {
        format!("{multiple:.1}\u{d7}")
    }
}

/// Usage periods (v1 PERIODS): label + days back (`None` =
/// all time, no `since`).
pub const USAGE_PERIODS: [(&str, Option<i64>); 4] = [
    ("Last 24 hours", Some(1)),
    ("Last 7 days", Some(7)),
    ("Last 30 days", Some(30)),
    ("All time", None),
];

/// Usage groupings (v1 GROUPS).
pub const USAGE_GROUPS: [(&str, &str); 4] = [
    ("provider", "Agent"),
    ("model", "Model"),
    ("project", "Project"),
    ("day", "Day"),
];

/// RFC3339 UTC instant `days` before `now_unix` (the
/// `since` bound; date math without a calendar crate).
pub fn since_rfc3339(now_unix: i64, days: i64) -> String {
    let secs = now_unix - days * 86_400;
    let (days_since_epoch, day_secs) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days_since_epoch + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        day_secs / 3600,
        (day_secs % 3600) / 60,
        day_secs % 60
    )
}

/// Usage metrics (v1 METRICS): wire value + label.
pub const USAGE_METRICS: [(&str, &str); 3] =
    [("cost", "Cost"), ("tokens", "Tokens"), ("turns", "Turns")];

/// Row amount for a metric (v1 `amount`); tokens =
/// input (incl. cache writes) + output + cache reads.
#[expect(clippy::cast_precision_loss, reason = "chart display scale")]
pub fn usage_amount(row: &UsageRow, metric: usize) -> f64 {
    match metric {
        1 => row.total_tokens() as f64,
        2 => row.turns as f64,
        _ => row.cost_usd,
    }
}

/// Metric unknown for this row (v1 `missing`): paints
/// "—", never a faked zero.
pub fn usage_missing(row: &UsageRow, metric: usize) -> bool {
    match metric {
        2 => false,
        0 => {
            row.cost_usd == 0.0
                && !row.estimated
                && (row.unpriced || (row.turns > 0 && row.unmeasured_turns == row.turns))
        }
        _ => row.turns > 0 && row.unmeasured_turns == row.turns,
    }
}

/// `since` bound (v1 `rangeStart`): 24h is rolling;
/// 7/30 start at the UTC day boundary `days - 1` back so
/// both partial edges are included; all time omits it.
pub fn usage_since(now_unix: i64, period: usize) -> Option<String> {
    let days = USAGE_PERIODS.get(period).and_then(|(_, d)| *d)?;
    let start = if period == 0 {
        now_unix - 86_400
    } else {
        (now_unix.div_euclid(86_400) - days + 1) * 86_400
    };
    Some(since_rfc3339(start, 0))
}

/// Recombine split rows (v1 `combine`): filter to one
/// provider when set, group by provider or by row key.
pub fn combine_usage(rows: &[UsageRow], provider: &str, by_provider: usize) -> Vec<UsageRow> {
    let mut groups: Vec<UsageRow> = Vec::new();
    for row in rows {
        if !provider.is_empty() && row.provider.as_deref() != Some(provider) {
            continue;
        }
        let key = if by_provider > 0 {
            row.provider.clone().unwrap_or_default()
        } else {
            row.key.clone()
        };
        if let Some(sum) = groups.iter_mut().find(|g| g.key == key) {
            if sum.provider != row.provider {
                sum.provider = None;
            }
            sum.turns += row.turns;
            sum.input += row.input;
            sum.output += row.output;
            sum.cached += row.cached;
            sum.cost_usd += row.cost_usd;
            sum.cache_saved_usd = match (sum.cache_saved_usd, row.cache_saved_usd) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            };
            sum.estimated |= row.estimated;
            sum.unpriced |= row.unpriced;
            sum.unmeasured_turns += row.unmeasured_turns;
            sum.partial_turns += row.partial_turns;
        } else {
            let mut sum = row.clone();
            sum.key = key;
            groups.push(sum);
        }
    }
    groups
}

/// One activity-chart bucket (v1 `Bucket`).
#[derive(Debug, Clone, PartialEq)]
pub struct ActivityBucket {
    /// UTC key: `YYYY-MM-DDTHH`, `YYYY-MM-DD`, `YYYY-MM`.
    pub key: String,
    /// Axis label (hour / `Jan 2` / `Jan 26`).
    pub label: String,
    /// Per-provider amounts, first-seen order.
    pub parts: Vec<(String, f64)>,
    /// Providers whose amount is unknown in this bucket.
    pub missing: Vec<String>,
    /// Some data partial (unpriced / unmeasured).
    pub incomplete: bool,
}

/// Bucketed timeline (v1 `activity` result).
#[derive(Debug, Clone, PartialEq)]
pub struct Activity {
    /// Buckets oldest first.
    pub buckets: Vec<ActivityBucket>,
    /// Turns with no hour, excluded from the chart.
    pub unknown: u64,
    /// Months per bucket on all time (1 = monthly).
    pub stride: i64,
}

const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Bucket timeline rows (v1 `activity`): hourly for 24h
/// (25 partial-edge hours), daily for 7/30, calendar
/// months coarsened to at most 30 buckets for all time.
/// All UTC, as v1 (axis is spelled UTC in the UI).
pub fn activity_buckets(
    rows: &[UsageRow],
    period: usize,
    now_unix: i64,
    metric: usize,
    provider: &str,
) -> Activity {
    let hourly = period == 0;
    let monthly = period >= 3;
    let stamp = since_rfc3339(now_unix, 0);
    let year: i64 = stamp[..4].parse().unwrap_or(1970);
    let month: i64 = stamp[5..7].parse().unwrap_or(1);
    let last_month = year * 12 + month - 1;
    let mut first_month = last_month;
    if monthly {
        for row in rows
            .iter()
            .filter(|r| r.key != "unknown" && r.key.len() >= 7)
        {
            let y: i64 = row.key[..4].parse().unwrap_or(year);
            let m: i64 = row.key[5..7].parse().unwrap_or(1);
            first_month = first_month.min(y * 12 + m - 1);
        }
    }
    let stride = ((last_month - first_month + 1) + 29) / 30;
    let size = if monthly {
        ((last_month - first_month) / stride + 1).max(1)
    } else if hourly {
        25
    } else {
        USAGE_PERIODS[period.min(2)].1.unwrap_or(7)
    };
    let unit = if hourly { 3_600 } else { 86_400 };
    let start = now_unix.div_euclid(unit) - size + 1;
    let mut buckets: Vec<ActivityBucket> = (0..size)
        .map(|i| {
            let (key, label) = if monthly {
                let m = first_month + i * stride;
                let (y, mo) = (m.div_euclid(12), m.rem_euclid(12));
                (
                    format!("{y:04}-{:02}", mo + 1),
                    format!(
                        "{} {:02}",
                        MONTH_SHORT[usize::try_from(mo).unwrap_or(0).min(11)],
                        y.rem_euclid(100)
                    ),
                )
            } else {
                let at = since_rfc3339((start + i) * unit, 0);
                if hourly {
                    (at[..13].to_owned(), format!("{}:00", &at[11..13]))
                } else {
                    let mo: usize = at[5..7].parse().unwrap_or(1);
                    let day = at[8..10].trim_start_matches('0');
                    (
                        at[..10].to_owned(),
                        format!("{} {day}", MONTH_SHORT[(mo - 1).min(11)]),
                    )
                }
            };
            ActivityBucket {
                key,
                label,
                parts: Vec::new(),
                missing: Vec::new(),
                incomplete: false,
            }
        })
        .collect();
    let mut unknown = 0;
    for row in rows {
        if !provider.is_empty() && row.provider.as_deref() != Some(provider) {
            continue;
        }
        if row.key == "unknown" {
            unknown += row.turns;
            continue;
        }
        let index = if monthly {
            if row.key.len() < 7 {
                continue;
            }
            let y: i64 = row.key[..4].parse().unwrap_or(year);
            let m: i64 = row.key[5..7].parse().unwrap_or(1);
            usize::try_from((y * 12 + m - 1 - first_month) / stride).unwrap_or(usize::MAX)
        } else {
            match buckets.iter().position(|b| b.key == row.key) {
                Some(i) => i,
                None => continue,
            }
        };
        let Some(bucket) = buckets.get_mut(index) else {
            continue;
        };
        let id = row.provider.clone().unwrap_or_default();
        if usage_missing(row, metric) && !bucket.missing.contains(&id) {
            bucket.missing.push(id.clone());
        }
        bucket.incomplete |=
            (metric == 0 && row.unpriced) || (metric != 2 && row.unmeasured_turns > 0);
        let amount = usage_amount(row, metric);
        if let Some(part) = bucket.parts.iter_mut().find(|(k, _)| *k == id) {
            part.1 += amount;
        } else {
            bucket.parts.push((id, amount));
        }
    }
    Activity {
        buckets,
        unknown,
        stride,
    }
}

/// Chart axis ceiling (v1 `ceiling`): four ticks, nice
/// step from the v1 ladder; 0 when there is no data.
pub fn usage_ceiling(max: f64, metric: usize) -> f64 {
    if max <= 0.0 {
        return 0.0;
    }
    let step = 10f64.powf((max / 4.0).log10().floor());
    let unit = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0]
        .into_iter()
        .find(|n| n * step * 4.0 >= max)
        .unwrap_or(10.0);
    let tick = unit * step;
    (if metric == 0 {
        tick.max(0.01)
    } else {
        tick.ceil()
    }) * 4.0
}

/// Provider chart colour (v1 ActivityChart COLORS,
/// dark/light pair); unknown providers share slate.
pub fn provider_color(key: &str, light: usize) -> u32 {
    let pair = match key {
        "claude-code" => (0xF0_8555, 0xC8_5728),
        "codex" => (0xE4_E6EF, 0x3B_4558),
        "omp" => (0x45_C6AE, 0x14_8477),
        "antigravity" => (0xA0_8BEF, 0x78_53CA),
        "opencode" => (0x62_9FF9, 0x23_68CC),
        "pi" => (0xDF_71AC, 0xBE_4081),
        "cursor" => (0x4A_BBD9, 0x16_89A6),
        "grok-build" => (0x99_C750, 0x65_8E24),
        "muse" => (0x4C_93FF, 0x0B_5FD9),
        "acp" => (0xE9_BC5C, 0xAD_7817),
        _ => return 0x81_92AC,
    };
    if light > 0 { pair.1 } else { pair.0 }
}

// ---------------------------------------------------------------- active hours
//
// v1 usage/ActiveHours + activeHours.ts at 7d6028d: a
// Mon-Sun x 24h local-time heatmap over a second
// `usage.summary {group_by: day_hour, utc_offset_minutes}`
// read. The cached window expands in four-week chunks
// going back; forward/period changes need no extra read.

/// One hour cell (v1 `HourCell`).
#[derive(Debug, Clone, PartialEq)]
pub struct HourCell {
    /// `YYYY-MM-DDTHH` local key.
    pub key: String,
    /// Combined row for the cell, when any.
    pub row: Option<UsageRow>,
    /// Hour 0-23.
    pub hour: usize,
    /// Turns in the cell.
    pub turns: u64,
    /// Total tokens incl. cache reads/writes (v1
    /// `HourCell.tokens` at fcd3d08).
    pub tokens: u64,
    /// Turns with no usage measurement.
    pub unmeasured: u64,
}

/// One local day row (v1 `HourDay`).
#[derive(Debug, Clone, PartialEq)]
pub struct HourDay {
    /// `YYYY-MM-DD` local day.
    pub day: String,
    /// 24 cells, hour order.
    pub cells: Vec<HourCell>,
}

/// Week grid (v1 `HourGrid`).
#[derive(Debug, Clone, PartialEq)]
pub struct HourGrid {
    /// Mon..Sun.
    pub days: Vec<HourDay>,
    /// Largest cell token count (fill scale).
    pub max_tokens: u64,
    /// Hour with most turns, when any.
    pub busiest_hour: Option<usize>,
    /// Turns keyed `unknown` (no recorded hour).
    pub unknown_turns: u64,
}

/// Local Monday (days since epoch) of the week
/// `weeks_back` before `now_unix`, on the reader's clock
/// (v1 `localWeek`); offset supplied for pinned tests.
pub fn local_week_start(now_unix: i64, weeks_back: usize, offset_at: impl Fn(i64) -> i32) -> i64 {
    let local = rune::LocalTime::at_offset(now_unix.saturating_mul(1000), offset_at(now_unix));
    let days = days_from_civil(
        i64::from(local.year),
        i64::from(local.month),
        i64::from(local.day),
    );
    // 1970-01-01 was Thursday: Mon=0 offset is +3.
    #[expect(clippy::cast_possible_wrap, reason = "week count is small")]
    let back = weeks_back as i64;
    days - (days + 3).rem_euclid(7) - 7 * back
}

/// `since` instant for the cached hours window: local
/// Monday midnight `oldest` weeks back (v1
/// `localWeek(date, oldest).start.toISOString()`).
pub fn usage_hours_since(now_unix: i64, oldest: usize, offset_at: impl Fn(i64) -> i32) -> String {
    let monday = local_week_start(now_unix, oldest, &offset_at);
    let mut at = monday * 86_400 - i64::from(offset_at(monday * 86_400));
    // Re-read the offset at the resolved instant (DST).
    at = monday * 86_400 - i64::from(offset_at(at));
    since_rfc3339(at, 0)
}

/// Build the Mon..Sun grid from combined `day_hour`
/// rows (v1 `hourGrid` with the week's Sunday as end).
pub fn hour_grid(rows: &[UsageRow], week_start_days: i64) -> HourGrid {
    let mut totals = [0u64; 24];
    let mut max_tokens = 0u64;
    let mut days = Vec::new();
    for back in 0..7i64 {
        let day = since_rfc3339((week_start_days + back) * 86_400, 0)[..10].to_owned();
        let mut cells = Vec::new();
        for hour in 0..24usize {
            let key = format!("{day}T{hour:02}");
            let row = rows.iter().find(|r| r.key == key).cloned();
            let turns = row.as_ref().map_or(0, |r| r.turns);
            let unmeasured = row.as_ref().map_or(0, |r| r.unmeasured_turns.min(r.turns));
            let tokens = row.as_ref().map_or(0, UsageRow::total_tokens);
            max_tokens = max_tokens.max(tokens);
            if let Some(total) = totals.get_mut(hour) {
                *total += turns;
            }
            cells.push(HourCell {
                key,
                row,
                hour,
                turns,
                tokens,
                unmeasured,
            });
        }
        days.push(HourDay { day, cells });
    }
    let busiest_hour = totals
        .iter()
        .enumerate()
        .filter(|(_, turns)| **turns > 0)
        .max_by_key(|(_, turns)| **turns)
        .map(|(hour, _)| hour);
    // v1 keeps the earliest hour on a tie (strict >).
    let busiest_hour = busiest_hour.map(|_| {
        let best = totals.iter().max().copied().unwrap_or(0);
        totals.iter().position(|t| *t == best).unwrap_or(0)
    });
    HourGrid {
        days,
        max_tokens,
        busiest_hour,
        unknown_turns: rows
            .iter()
            .find(|r| r.key == "unknown")
            .map_or(0, |r| r.turns),
    }
}

/// Cell fill strength 0-1 (v1 `cellLevel`): active
/// cells always show; unknown usage gets no fill.
#[expect(clippy::cast_precision_loss, reason = "fill scale only")]
pub fn hour_cell_level(cell: &HourCell, max_tokens: u64) -> f64 {
    if cell.turns == 0 || cell.tokens == 0 || max_tokens == 0 {
        return 0.0;
    }
    0.18 + 0.82 * (cell.tokens as f64 / max_tokens as f64).sqrt()
}

/// Hover/a11y words for a cell (v1 `cellSummary`).
pub fn hour_cell_summary(cell: &HourCell, day_label: &str) -> String {
    let hour = format!("{:02}:00", cell.hour);
    if cell.turns == 0 {
        return format!("{day_label}, {hour}: no turns");
    }
    let turns = format!(
        "{} {}",
        cell.turns,
        if cell.turns == 1 { "turn" } else { "turns" }
    );
    if cell.unmeasured >= cell.turns {
        return format!("{day_label}, {hour}: {turns}, usage unknown");
    }
    let unknown = if cell.unmeasured > 0 {
        format!(", {} without usage", cell.unmeasured)
    } else {
        String::new()
    };
    format!(
        "{day_label}, {hour}: {turns}, {} tokens{unknown}",
        format_tokens(cell.tokens)
    )
}

// ---------------------------------------------------------------- usage profile
//
// v1 usage/profile.ts + UsageProfile.tsx at a29d4c6
// (37015bfb, post-7d6028d): most-worked project / top
// agent / top model tiles for the chosen period, and a
// 26-week calendar of tokens by local day, all from
// `usage.summary`. Unknown stays unknown: an unnamed
// project or a day whose turns reported no usage is
// never shown as zero.

/// One highlight tile (v1 `Highlight`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageHighlight {
    /// Tile key (`project`/`provider`/`model`).
    pub key: &'static str,
    /// Tile title.
    pub title: &'static str,
    /// Winner's display name.
    pub value: String,
    /// `42% of 318 turns`.
    pub detail: String,
    /// Winner share of turns, percent (v1 `share`).
    pub share: u64,
    /// Turns in the breakdown (v1 `totalTurns`).
    pub total_turns: u64,
    /// Winner row key before display naming
    /// (v1 `winnerKey`).
    pub winner_key: String,
}

fn turns_text(n: u64) -> String {
    if n == 1 {
        "1 turn".to_owned()
    } else {
        format!("{n} turns")
    }
}

/// Row with the most turns + the breakdown total (v1
/// `mostWorked`): turns are always counted, so the
/// winner never depends on token telemetry; ties go to
/// the smaller key.
pub fn most_worked(rows: &[UsageRow]) -> Option<(&UsageRow, u64)> {
    let total: u64 = rows.iter().map(|r| r.turns).sum();
    let mut best: Option<&UsageRow> = None;
    for row in rows {
        if row.turns > 0
            && best.is_none_or(|b| row.turns > b.turns || (row.turns == b.turns && row.key < b.key))
        {
            best = Some(row);
        }
    }
    best.map(|row| (row, total))
}

/// One highlight per breakdown (v1 `highlights`);
/// empty breakdowns are left out. Provider rows are
/// already combined by provider by the caller.
pub fn usage_highlights(
    projects: &[UsageRow],
    providers: &[UsageRow],
    models: &[UsageRow],
) -> Vec<UsageHighlight> {
    let mut out = Vec::new();
    let mut add = |key, title, rows: &[UsageRow], name: &dyn Fn(&str) -> String| {
        if let Some((row, total)) = most_worked(rows) {
            #[expect(clippy::cast_precision_loss, reason = "share display")]
            let share = (row.turns as f64 / total as f64 * 100.0).round();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "share is 0..=100"
            )]
            let share = share as u64;
            out.push(UsageHighlight {
                key,
                title,
                value: name(&row.key),
                detail: format!("{share}% of {}", turns_text(total)),
                share,
                total_turns: total,
                winner_key: row.key.clone(),
            });
        }
    };
    add("project", "Most-worked project", projects, &|key| {
        if key == "unknown" {
            "Unknown project".to_owned()
        } else {
            key.to_owned()
        }
    });
    add("provider", "Top agent", providers, &|key| {
        provider_name(key).to_owned()
    });
    add("model", "Top model", models, &|key| match key {
        "(default)" => "Default model".to_owned(),
        "unknown" => "Unknown model".to_owned(),
        other => other.to_owned(),
    });
    out
}

/// One calendar day (v1 `DayCell`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayCell {
    /// `YYYY-MM-DD`, local.
    pub day: String,
    /// Turns that day.
    pub turns: u64,
    /// Total tokens incl. cache reads/writes of
    /// turns that reported usage.
    pub tokens: u64,
    /// Turns with no usage reported.
    pub unmeasured: u64,
    /// After today: drawn empty, never counted.
    pub future: bool,
}

/// Token calendar (v1 `Calendar`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenCalendar {
    /// Columns of seven days, Monday first.
    pub weeks: Vec<Vec<DayCell>>,
    /// Largest day token count (fill scale).
    pub max_tokens: u64,
    /// Tokens over the calendar, reported turns only.
    pub tokens: u64,
    /// Turns in the calendar's days.
    pub turns: u64,
    /// Unmeasured turns in range + undated turns.
    pub unknown_turns: u64,
    /// Days with turns.
    pub active_days: u64,
}

/// Local today (days since epoch) on the reader's clock.
pub fn local_today_days(now_unix: i64, offset_at: impl Fn(i64) -> i32) -> i64 {
    let local = rune::LocalTime::at_offset(now_unix.saturating_mul(1000), offset_at(now_unix));
    days_from_civil(
        i64::from(local.year),
        i64::from(local.month),
        i64::from(local.day),
    )
}

/// `day_hour` rows folded into local days over `weeks`
/// Monday-first columns starting at `first_monday`
/// (days since epoch); days after `today` are future
/// (v1 `tokenCalendar`).
pub fn token_calendar(
    rows: &[UsageRow],
    weeks: usize,
    first_monday: i64,
    today: i64,
) -> TokenCalendar {
    let mut by_day: Vec<(String, u64, u64, u64)> = Vec::new();
    let mut undated = 0u64;
    for row in rows {
        if row.key == "unknown" {
            undated += row.turns;
            continue;
        }
        let day = row.key.get(..10).unwrap_or_default().to_owned();
        let tokens = row.total_tokens();
        let unmeasured = row.unmeasured_turns.min(row.turns);
        if let Some(entry) = by_day.iter_mut().find(|(d, ..)| *d == day) {
            entry.1 += row.turns;
            entry.2 += tokens;
            entry.3 += unmeasured;
        } else {
            by_day.push((day, row.turns, tokens, unmeasured));
        }
    }
    let mut columns = Vec::new();
    let (mut max_tokens, mut tokens, mut turns, mut active_days) = (0, 0, 0, 0);
    let mut unknown_turns = undated;
    for w in 0..weeks {
        let mut column = Vec::new();
        for d in 0..7i64 {
            #[expect(clippy::cast_possible_wrap, reason = "week count is small")]
            let days = first_monday + (w as i64) * 7 + d;
            let day = since_rfc3339(days * 86_400, 0)[..10].to_owned();
            let future = days > today;
            let entry = if future {
                None
            } else {
                by_day.iter().find(|(key, ..)| *key == day)
            };
            let cell = DayCell {
                day,
                turns: entry.map_or(0, |e| e.1),
                tokens: entry.map_or(0, |e| e.2),
                unmeasured: entry.map_or(0, |e| e.3),
                future,
            };
            if cell.turns > 0 {
                active_days += 1;
            }
            max_tokens = max_tokens.max(cell.tokens);
            tokens += cell.tokens;
            turns += cell.turns;
            unknown_turns += cell.unmeasured;
            column.push(cell);
        }
        columns.push(column);
    }
    TokenCalendar {
        weeks: columns,
        max_tokens,
        tokens,
        turns,
        unknown_turns,
        active_days,
    }
}

/// Fill strength 0-4, GitHub-style (v1 `dayLevel`); 0
/// for no turns and for all-unknown days (outlined).
#[expect(clippy::cast_precision_loss, reason = "fill scale only")]
pub fn day_level(cell: &DayCell, max_tokens: u64) -> usize {
    if cell.turns == 0 || cell.tokens == 0 || max_tokens == 0 {
        return 0;
    }
    let ratio = (cell.tokens as f64 / max_tokens as f64).sqrt();
    if ratio > 0.75 {
        4
    } else if ratio > 0.5 {
        3
    } else if ratio > 0.25 {
        2
    } else {
        1
    }
}

/// A day all of whose turns reported no usage (v1
/// `dayUnknown`): active, amount unknown.
pub fn day_unknown(cell: &DayCell) -> bool {
    cell.turns > 0 && cell.unmeasured >= cell.turns
}

/// Hover/a11y words for one day (v1 `daySummary`).
pub fn day_summary(cell: &DayCell, label: &str) -> String {
    if cell.future {
        return format!("{label}: not yet");
    }
    if cell.turns == 0 {
        return format!("{label}: no turns");
    }
    let turns = turns_text(cell.turns);
    if day_unknown(cell) {
        return format!("{label}: {turns}, tokens unknown");
    }
    let unknown = if cell.unmeasured > 0 {
        format!(", {} without usage", cell.unmeasured)
    } else {
        String::new()
    };
    format!(
        "{label}: {turns}, {} tokens{unknown}",
        format_tokens(cell.tokens)
    )
}

/// Calendar caption (v1 `calendarCaption`): totals,
/// with unknown turns named, never folded into tokens.
/// Paint owed (usage lane); kept tested until wired.
#[cfg(test)]
pub fn calendar_caption(calendar: &TokenCalendar) -> String {
    if calendar.turns == 0 && calendar.unknown_turns == 0 {
        return "No turns in the last 26 weeks".to_owned();
    }
    let days = if calendar.active_days == 1 {
        "1 active day".to_owned()
    } else {
        format!("{} active days", calendar.active_days)
    };
    let unknown = if calendar.unknown_turns > 0 {
        format!(
            " · {} with unknown usage",
            turns_text(calendar.unknown_turns)
        )
    } else {
        String::new()
    };
    format!(
        "{} tokens · {days}{unknown}",
        format_tokens(calendar.tokens)
    )
}

// ---------------------------------------------------------------- limits
//
// v1 usage Limits tab at 62b5248: `usage.limits {cached,
// all_accounts, pooled}` (+ `refresh` on Refresh, v1
// askLimits) with `providers.accounts.list` for card
// titles, re-asked cached on `usage.limits.changed`.
// Labels/pace/fill/stale port `packages/koko-client/src/
// {limitLabel,limitPace,limitFill}.ts` + `shared/lib/
// providerUsage.ts`. Pooled + redeem dialogs landed
// round8 (docs/usage-dialogs-r8.md); pricing/quota
// dialogs, tracked providers and the cross-account
// forecast landed round9 (docs/usage-r9.md); fill/tab
// persistence + sign-in action landed round10
// (docs/owed-term-signin-r10.md); provider marks +
// account sheet landed round11
// (docs/owed-account-marks-r11.md).

/// One plan window (v1 `ProviderUsage.limits[]`).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitWindow {
    /// Provider's window name.
    pub name: String,
    /// Percent used as reported (may be non-finite).
    pub used_percent: f64,
    /// Window length in minutes, when known.
    pub window_minutes: Option<i64>,
    /// Reset instant, unix seconds, when read as a time.
    pub resets_at: Option<i64>,
    /// Harness's own reset words when unreadable as a time.
    pub resets_text: Option<String>,
}

/// One provider/account entry (v1 `ProviderLimits`).
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderLimits {
    /// Provider kind.
    pub provider: String,
    /// Plan windows, daemon order.
    pub limits: Vec<LimitWindow>,
    /// When observed (ISO), when reported.
    pub updated_at: Option<String>,
    /// Plan name, when reported.
    pub plan: Option<String>,
    /// Why the last live read left values as they were.
    pub stale: Option<String>,
    /// Reading source (`stored` = last daemon run, stale).
    pub source: Option<String>,
    /// Throttled: next read may run at (ISO).
    pub retry_at: Option<String>,
    /// Per-account instance; unset on the global default.
    pub instance: Option<String>,
    /// `<kind>:<email>` across machines, when known.
    pub account_key: Option<String>,
    /// Owning machine name (unpooled entries).
    pub machine_name: Option<String>,
    /// Machines pooled into this entry, freshest first.
    pub pooled_from: Vec<String>,
    /// Banked reset credits (available, redeemable).
    pub reset_credits: Option<(u64, bool)>,
}

/// Account summary subset painting a card header
/// (v1 `AccountSummary` via `providers.accounts.list`).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitAccount {
    /// `<kind>:<email>` key, when known.
    pub key: Option<String>,
    /// Provider kind.
    pub kind: String,
    /// Account instance.
    pub instance: Option<String>,
    /// Display name.
    pub name: String,
    /// Identity plan, when reported.
    pub plan: Option<String>,
    /// Account colour key, when assigned.
    pub color: Option<String>,
    /// Identity email, when reported.
    pub email: Option<String>,
    /// The default account of its kind.
    pub is_default: bool,
    /// signed_in / signed_out / unknown (v1 `status`).
    pub status: String,
    /// Koko-made account (v1 `managed`; borrow leftover).
    pub managed: bool,
    /// Borrowed sign-in's lender account, when borrowing.
    pub broker_account: Option<String>,
    /// Broker state (`lending` / borrowing), when set.
    pub broker_state: Option<String>,
    /// Projects using it (borrow leftover check).
    pub projects: usize,
}

/// Parses one `AccountSummary` row; `None` without a kind.
pub fn parse_limit_account(row: &Value) -> Option<LimitAccount> {
    Some(LimitAccount {
        key: opt_str(row, "key"),
        kind: row
            .pointer("/provider/kind")
            .and_then(Value::as_str)
            .map(str::to_owned)?,
        instance: row
            .pointer("/provider/instance")
            .and_then(Value::as_str)
            .map(str::to_owned),
        name: opt_str(row, "name").unwrap_or_default(),
        plan: row
            .pointer("/identity/plan")
            .and_then(Value::as_str)
            .map(str::to_owned),
        color: opt_str(row, "color"),
        email: row
            .pointer("/identity/email")
            .and_then(Value::as_str)
            .map(str::to_owned),
        is_default: row
            .get("is_default")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        status: opt_str(row, "status").unwrap_or_default(),
        managed: row.get("managed").and_then(Value::as_bool).unwrap_or(false),
        broker_account: row
            .pointer("/broker/broker_account")
            .and_then(Value::as_str)
            .map(str::to_owned),
        broker_state: row
            .pointer("/broker/state")
            .and_then(Value::as_str)
            .map(str::to_owned),
        projects: row
            .get("projects")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
    })
}

/// Project saved `default_account` values onto cached
/// accounts (v1 `withDefaultAccounts`, #2442): the chosen
/// instance per kind is `providers[kind].default_account`,
/// absent/null/empty reading as the `default` instance, so
/// a keyless account (Antigravity) switches with no CLI
/// re-probe. Returns whether any row changed (v1 keeps the
/// original reference then; here the flag is that signal).
pub fn with_default_accounts(accounts: &mut [LimitAccount], providers: &Value) -> bool {
    let mut changed = false;
    for account in accounts {
        let chosen = providers
            .get(&account.kind)
            .and_then(|p| p.get("default_account"))
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .unwrap_or("default");
        let is_default = account.instance.as_deref().unwrap_or("default") == chosen;
        if account.is_default != is_default {
            account.is_default = is_default;
            changed = true;
        }
    }
    changed
}

/// One machine's part in a pooled answer.
#[derive(Debug, Clone, PartialEq)]
pub struct MachineUsage {
    /// Machine name.
    pub name: String,
    /// Last reading (ISO), when known.
    pub updated_at: Option<String>,
    /// Reading is stale.
    pub stale: bool,
}

/// Health of one configured quota source.
#[derive(Debug, Clone, PartialEq)]
pub struct QuotaSource {
    /// Source id.
    pub id: String,
    /// Source name.
    pub name: String,
    /// Provider kind it feeds.
    pub provider: String,
    /// Last read succeeded.
    pub ok: bool,
    /// Failure line, when not ok.
    pub error: Option<String>,
    /// Last read (ISO), when known.
    pub updated_at: Option<String>,
}

/// One account's share of a forecast pool (v1
/// `QuotaPoolMember`).
#[derive(Debug, Clone, PartialEq)]
pub struct PoolMember {
    /// Account instance, when named.
    pub instance: Option<String>,
    /// `<kind>:<email>` across machines, when known.
    pub account_key: Option<String>,
    /// Owning machine, when known.
    pub machine_name: Option<String>,
    /// Percent used as reported.
    pub used_percent: f64,
    /// Reset instant, unix seconds.
    pub resets_at: Option<i64>,
    /// Share of the pool's capacity, 0..=1.
    pub share: f64,
    /// How the weight is known: measured/plan/assumed.
    pub capacity: String,
    /// Spent until its reset.
    pub exhausted: bool,
}

/// Capacity returning at one instant (v1 `RecoveryWave`).
#[derive(Debug, Clone, PartialEq)]
pub struct RecoveryWave {
    /// Unix seconds.
    pub at: i64,
    /// Accounts resetting then.
    pub accounts: Vec<String>,
    /// Pool percent left before / after, nothing else used.
    pub remaining_before: f64,
    /// See `remaining_before`.
    pub remaining_after: f64,
}

/// Short window reopening while the cycle has room
/// (v1 `QuotaUnlock`).
#[derive(Debug, Clone, PartialEq)]
pub struct QuotaUnlock {
    /// Unix seconds it opens.
    pub at: i64,
    /// Pool percent left once open.
    pub remaining_after: f64,
    /// Longer window still holding room.
    pub cycle_window: String,
    /// Percent left on that cycle window.
    pub cycle_remaining: f64,
}

/// Accounts pooled by comparable window (v1 `QuotaPool`).
#[derive(Debug, Clone, PartialEq)]
pub struct QuotaPool {
    /// Provider kind.
    pub provider: String,
    /// Window name as reported.
    pub window: String,
    /// Window length in minutes.
    pub window_minutes: i64,
    /// Model scope; `None` = all models.
    pub scope: Option<String>,
    /// Six hours or shorter.
    pub short: bool,
    /// Capacity-weighted percent left, 0..=100.
    pub remaining_percent: f64,
    /// Some weight is an estimate: never exact.
    pub estimated: bool,
    /// Member accounts.
    pub members: Vec<PoolMember>,
    /// Recovery waves, daemon order.
    pub waves: Vec<RecoveryWave>,
    /// Unlock countdown, when exhausted short windows wait.
    pub unlock: Option<QuotaUnlock>,
}

/// A provider's cycle pool with the most left
/// (v1 `QuotaHeadline`).
#[derive(Debug, Clone, PartialEq)]
pub struct QuotaHeadline {
    /// Provider kind.
    pub provider: String,
    /// Window name as reported.
    pub window: String,
    /// Window length in minutes.
    pub window_minutes: i64,
    /// Model scope, when scoped.
    pub scope: Option<String>,
    /// Percent left on the winning pool.
    pub remaining_percent: f64,
    /// Estimate, never exact.
    pub estimated: bool,
    /// Accounts in the pool.
    pub accounts: u64,
    /// Pools that competed.
    pub pools_compared: u64,
    /// Recovery waves of the winning pool.
    pub waves: Vec<RecoveryWave>,
}

/// A long window resetting soon with room unused
/// (v1 `UseBeforeReset`).
#[derive(Debug, Clone, PartialEq)]
pub struct UseBeforeReset {
    /// Provider kind.
    pub provider: String,
    /// Account instance, when named.
    pub instance: Option<String>,
    /// `<kind>:<email>`, when known.
    pub account_key: Option<String>,
    /// Window name as reported.
    pub window: String,
    /// Reset instant, unix seconds.
    pub resets_at: i64,
    /// Projected unused percent.
    pub unused_percent: f64,
}

/// Cross-account forecast (v1 `QuotaForecast`): the
/// daemon does the pool math, words port
/// `packages/koko-client/src/quotaForecast.ts`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuotaForecast {
    /// Pooled windows.
    pub pools: Vec<QuotaPool>,
    /// Use-before-reset hints, soonest first.
    pub use_before_reset: Vec<UseBeforeReset>,
    /// Per-provider headlines.
    pub headlines: Vec<QuotaHeadline>,
    /// Providers with split all-models/by-model views.
    pub split_views: Vec<String>,
}

/// Parsed `usage.limits` (+ injected account summaries).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsageLimits {
    /// Global per-provider entries.
    pub providers: Vec<ProviderLimits>,
    /// Per-account (pooled) entries.
    pub accounts: Vec<ProviderLimits>,
    /// Account summaries for card titles.
    pub summaries: Vec<LimitAccount>,
    /// Machines in the pooled answer.
    pub machines: Vec<MachineUsage>,
    /// Configured quota sources.
    pub quota_sources: Vec<QuotaSource>,
    /// Providers with a live read in flight.
    pub refreshing: Vec<String>,
    /// Cross-account forecast; absent on older daemons.
    pub forecast: Option<QuotaForecast>,
}

/// One painted card: entry + its account, when matched.
#[derive(Debug, Clone, Copy)]
pub struct LimitCard<'a> {
    /// The limits entry.
    pub entry: &'a ProviderLimits,
    /// Matched account summary.
    pub account: Option<&'a LimitAccount>,
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_provider_limits(value: &Value) -> Option<ProviderLimits> {
    let provider = opt_str(value, "provider")?;
    let limits = value
        .get("limits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| LimitWindow {
                    name: opt_str(row, "name").unwrap_or_default(),
                    used_percent: row
                        .get("used_percent")
                        .and_then(Value::as_f64)
                        .unwrap_or(f64::NAN),
                    window_minutes: row.get("window_minutes").and_then(Value::as_i64),
                    resets_at: row.get("resets_at").and_then(Value::as_i64),
                    resets_text: opt_str(row, "resets_text"),
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ProviderLimits {
        provider,
        limits,
        updated_at: opt_str(value, "updated_at"),
        plan: opt_str(value, "plan"),
        stale: opt_str(value, "stale"),
        source: opt_str(value, "source"),
        retry_at: opt_str(value, "retry_at"),
        instance: opt_str(value, "instance"),
        account_key: opt_str(value, "account_key"),
        machine_name: opt_str(value, "machine_name"),
        pooled_from: value
            .get("pooled_from")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        reset_credits: value.get("reset_credits").and_then(|c| {
            Some((
                c.get("available")?.as_u64()?,
                c.get("redeemable")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ))
        }),
    })
}

fn parse_waves(value: &Value) -> Vec<RecoveryWave> {
    value
        .get("waves")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(RecoveryWave {
                        at: row.get("at")?.as_i64()?,
                        accounts: row
                            .get("accounts")
                            .and_then(Value::as_array)
                            .map(|names| {
                                names
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        remaining_before: row
                            .get("remaining_before")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0),
                        remaining_after: row
                            .get("remaining_after")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_forecast(value: &Value) -> Option<QuotaForecast> {
    let pools = value.get("pools")?.as_array()?;
    Some(QuotaForecast {
        pools: pools
            .iter()
            .filter_map(|row| {
                Some(QuotaPool {
                    provider: opt_str(row, "provider")?,
                    window: opt_str(row, "window").unwrap_or_default(),
                    window_minutes: row
                        .get("window_minutes")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                    scope: opt_str(row, "scope"),
                    short: row.get("short").and_then(Value::as_bool).unwrap_or(false),
                    remaining_percent: row
                        .get("remaining_percent")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    estimated: row
                        .get("estimated")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    members: row
                        .get("members")
                        .and_then(Value::as_array)
                        .map(|members| {
                            members
                                .iter()
                                .map(|member| PoolMember {
                                    instance: opt_str(member, "instance"),
                                    account_key: opt_str(member, "account_key"),
                                    machine_name: opt_str(member, "machine_name"),
                                    used_percent: member
                                        .get("used_percent")
                                        .and_then(Value::as_f64)
                                        .unwrap_or(f64::NAN),
                                    resets_at: member.get("resets_at").and_then(Value::as_i64),
                                    share: member
                                        .get("share")
                                        .and_then(Value::as_f64)
                                        .unwrap_or(0.0),
                                    capacity: opt_str(member, "capacity").unwrap_or_default(),
                                    exhausted: member
                                        .get("exhausted")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    waves: parse_waves(row),
                    unlock: row.get("unlock").and_then(|unlock| {
                        Some(QuotaUnlock {
                            at: unlock.get("at")?.as_i64()?,
                            remaining_after: unlock
                                .get("remaining_after")
                                .and_then(Value::as_f64)
                                .unwrap_or(0.0),
                            cycle_window: opt_str(unlock, "cycle_window").unwrap_or_default(),
                            cycle_remaining: unlock
                                .get("cycle_remaining")
                                .and_then(Value::as_f64)
                                .unwrap_or(0.0),
                        })
                    }),
                })
            })
            .collect(),
        use_before_reset: value
            .get("use_before_reset")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| {
                        Some(UseBeforeReset {
                            provider: opt_str(row, "provider")?,
                            instance: opt_str(row, "instance"),
                            account_key: opt_str(row, "account_key"),
                            window: opt_str(row, "window").unwrap_or_default(),
                            resets_at: row.get("resets_at")?.as_i64()?,
                            unused_percent: row
                                .get("unused_percent")
                                .and_then(Value::as_f64)
                                .unwrap_or(0.0),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        headlines: value
            .get("headlines")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| {
                        Some(QuotaHeadline {
                            provider: opt_str(row, "provider")?,
                            window: opt_str(row, "window").unwrap_or_default(),
                            window_minutes: row
                                .get("window_minutes")
                                .and_then(Value::as_i64)
                                .unwrap_or(0),
                            scope: opt_str(row, "scope"),
                            remaining_percent: row
                                .get("remaining_percent")
                                .and_then(Value::as_f64)
                                .unwrap_or(0.0),
                            estimated: row
                                .get("estimated")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                            accounts: row.get("accounts").and_then(Value::as_u64).unwrap_or(0),
                            pools_compared: row
                                .get("pools_compared")
                                .and_then(Value::as_u64)
                                .unwrap_or(0),
                            waves: parse_waves(row),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        split_views: value
            .get("split_views")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    })
}

/// Parses a `usage.limits` result; `None` when `providers`
/// is not an array (named, never painted as no limits).
pub fn parse_limits(value: &Value) -> Option<UsageLimits> {
    let providers = value.get("providers")?.as_array()?;
    let entries = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_provider_limits).collect())
            .unwrap_or_default()
    };
    Some(UsageLimits {
        providers: providers.iter().filter_map(parse_provider_limits).collect(),
        accounts: entries("accounts"),
        summaries: value
            .get("account_summaries")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_limit_account).collect())
            .unwrap_or_default(),
        machines: value
            .get("machines")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| MachineUsage {
                        name: opt_str(row, "name").unwrap_or_default(),
                        updated_at: opt_str(row, "updated_at"),
                        stale: row.get("stale").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        quota_sources: value
            .get("quota_sources")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| QuotaSource {
                        id: opt_str(row, "id").unwrap_or_default(),
                        name: opt_str(row, "name").unwrap_or_default(),
                        provider: opt_str(row, "provider").unwrap_or_default(),
                        ok: row.get("ok").and_then(Value::as_bool).unwrap_or(false),
                        error: opt_str(row, "error"),
                        updated_at: opt_str(row, "updated_at"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        refreshing: value
            .get("refreshing")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        forecast: value.get("forecast").and_then(parse_forecast),
    })
}

impl UsageLimits {
    fn account_for(&self, entry: &ProviderLimits) -> Option<&LimitAccount> {
        self.summaries
            .iter()
            .find(|a| a.key.is_some() && a.key == entry.account_key)
            .or_else(|| {
                self.summaries
                    .iter()
                    .find(|a| a.kind == entry.provider && a.instance == entry.instance)
            })
    }

    /// v1 groups with untracked providers folded out
    /// (the tracked-providers menu): their cards, quota
    /// sources and forecast pools never paint.
    pub fn groups_excluding(&self, excluded: &[String]) -> Vec<(String, Vec<LimitCard<'_>>)> {
        let mut kinds: Vec<String> = Vec::new();
        for entry in self.providers.iter().chain(&self.accounts) {
            if excluded.contains(&entry.provider) {
                continue;
            }
            if !kinds.contains(&entry.provider) {
                kinds.push(entry.provider.clone());
            }
        }
        kinds
            .into_iter()
            .filter_map(|kind| {
                let pooled: Vec<LimitCard<'_>> = self
                    .accounts
                    .iter()
                    .filter(|e| e.provider == kind && !e.limits.is_empty())
                    .map(|entry| LimitCard {
                        entry,
                        account: self.account_for(entry),
                    })
                    .collect();
                let cards = if pooled.is_empty() {
                    self.providers
                        .iter()
                        .find(|e| e.provider == kind && !e.limits.is_empty())
                        .map(|entry| {
                            vec![LimitCard {
                                entry,
                                account: self.summaries.iter().find(|a| a.kind == kind),
                            }]
                        })
                        .unwrap_or_default()
                } else {
                    pooled
                };
                (!cards.is_empty()).then_some((kind, cards))
            })
            .collect()
    }
}

// ---------------------------------------------------------------- forecast words
//
// Port of `packages/koko-client/src/quotaForecast.ts` at
// 49fe014: the daemon computes pools, these words keep an
// estimate reading as one. Untracked providers fold out
// first (v1 UsagePage filters pools/headlines/hints).

/// One provider's pooled view (v1 `ProviderForecast`).
#[derive(Debug, Clone)]
pub struct ProviderForecast<'a> {
    /// Provider kind.
    pub provider: &'a str,
    /// Headline when pools competed or accounts pooled.
    pub headline: Option<&'a QuotaHeadline>,
    /// Offer All models / By model.
    pub split: bool,
    /// All-models pools.
    pub all_models: Vec<&'a QuotaPool>,
    /// Model-scoped pools.
    pub by_model: Vec<&'a QuotaPool>,
}

fn forecast_duration(seconds: i64) -> String {
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "duration rounding only"
    )]
    let minutes = ((seconds as f64) / 60.0).round().max(1.0) as i64;
    if minutes < 60 {
        format!("{minutes}m")
    } else if minutes < 24 * 60 {
        format!("{}h {}m", minutes / 60, minutes % 60)
    } else {
        format!("{}d {}h", minutes / 1440, (minutes % 1440) / 60)
    }
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn forecast_percent(value: f64, estimated: bool) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "percent 0..=100")]
    let rounded = value.clamp(0.0, 100.0).round() as i64;
    if estimated {
        format!("about {rounded}%")
    } else {
        format!("{rounded}%")
    }
}

fn pool_window_label(window: &str, window_minutes: Option<i64>) -> String {
    limit_label(&LimitWindow {
        name: window.to_owned(),
        used_percent: f64::NAN,
        window_minutes,
        resets_at: None,
        resets_text: None,
    })
}

/// Pooled view per provider (v1 `forecastProviders`):
/// pools worth a line (multi-account or an unlock),
/// model pools folded away unless they differ (split)
/// or are all the provider has.
pub fn forecast_providers<'a>(
    forecast: Option<&'a QuotaForecast>,
    excluded: &[String],
) -> Vec<ProviderForecast<'a>> {
    let Some(forecast) = forecast else {
        return Vec::new();
    };
    let kept = |provider: &str| !excluded.iter().any(|kind| kind == provider);
    let mut providers: Vec<ProviderForecast<'a>> = Vec::new();
    let entry = |providers: &mut Vec<ProviderForecast<'a>>, provider: &'a str| {
        if let Some(at) = providers.iter().position(|t| t.provider == provider) {
            at
        } else {
            providers.push(ProviderForecast {
                provider,
                headline: None,
                split: forecast.split_views.iter().any(|kind| kind == provider),
                all_models: Vec::new(),
                by_model: Vec::new(),
            });
            providers.len() - 1
        }
    };
    for headline in forecast.headlines.iter().filter(|h| kept(&h.provider)) {
        if headline.pools_compared > 1 || headline.accounts > 1 {
            let at = entry(&mut providers, &headline.provider);
            providers[at].headline = Some(headline);
        }
    }
    let mut scoped_only: Vec<&str> = Vec::new();
    for pool in forecast.pools.iter().filter(|pool| kept(&pool.provider)) {
        if !scoped_only.contains(&pool.provider.as_str()) {
            scoped_only.push(&pool.provider);
        }
    }
    for pool in forecast
        .pools
        .iter()
        .filter(|pool| kept(&pool.provider) && pool.scope.is_none())
    {
        scoped_only.retain(|kind| *kind != pool.provider);
    }
    for pool in forecast
        .pools
        .iter()
        .filter(|pool| kept(&pool.provider))
        .filter(|pool| pool.members.len() > 1 || pool.unlock.is_some())
    {
        let at = entry(&mut providers, &pool.provider);
        if pool.scope.is_none() {
            providers[at].all_models.push(pool);
        } else if providers[at].split || scoped_only.contains(&pool.provider.as_str()) {
            providers[at].by_model.push(pool);
        }
    }
    for target in &mut providers {
        target.by_model.sort_by(|a, b| {
            a.scope
                .cmp(&b.scope)
                .then(a.window_minutes.cmp(&b.window_minutes))
                .then(a.window.cmp(&b.window))
        });
    }
    providers
        .retain(|t| t.headline.is_some() || !t.all_models.is_empty() || !t.by_model.is_empty());
    providers
}

/// Pools for the chosen view (v1 `providerPools`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn provider_pools<'a>(target: &ProviderForecast<'a>, by_model: bool) -> Vec<&'a QuotaPool> {
    if !target.split {
        target
            .all_models
            .iter()
            .chain(&target.by_model)
            .copied()
            .collect()
    } else if by_model {
        target.by_model.clone()
    } else {
        target.all_models.clone()
    }
}

/// "Most left: Weekly, about 52% across 2 accounts".
pub fn headline_label(headline: &QuotaHeadline) -> String {
    let across = if headline.accounts == 1 {
        "on 1 account".to_owned()
    } else {
        format!("across {} accounts", headline.accounts)
    };
    format!(
        "Most left: {}, {} {across}",
        pool_window_label(&headline.window, Some(headline.window_minutes)),
        forecast_percent(headline.remaining_percent, headline.estimated)
    )
}

/// Next recovery wave for the headline pool, if coming.
pub fn headline_next_label(headline: &QuotaHeadline, now_unix: i64) -> Option<String> {
    headline
        .waves
        .iter()
        .find(|wave| wave.at > now_unix)
        .map(|wave| wave_label(wave, headline.estimated, now_unix))
}

/// A pool's plain label through the shared limit words.
pub fn pool_label(pool: &QuotaPool) -> String {
    pool_window_label(&pool.window, Some(pool.window_minutes))
}

/// "About 52% left across 3 accounts", estimate named.
pub fn pool_level_label(pool: &QuotaPool) -> String {
    let count = pool.members.len();
    let across = if count == 1 {
        "on 1 account".to_owned()
    } else {
        format!("across {count} accounts")
    };
    let percent = forecast_percent(pool.remaining_percent, pool.estimated);
    let mut chars = percent.chars();
    let capitalized = chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default();
    format!("{capitalized} left {across}")
}

/// Why the level is or isn't exact.
pub fn pool_basis_label(pool: &QuotaPool) -> &'static str {
    if !pool.estimated {
        "Weighted by measured capacity"
    } else if pool.members.iter().any(|member| member.capacity == "plan") {
        "Estimate: weighted by plan size"
    } else {
        "Estimate: each account weighted the same"
    }
}

/// "In 2h 10m, 2 accounts reset: about 55% \u{2192} 95%".
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn wave_label(wave: &RecoveryWave, estimated: bool, now_unix: i64) -> String {
    let when = if wave.at <= now_unix {
        "Now".to_owned()
    } else {
        format!("In {}", forecast_duration(wave.at - now_unix))
    };
    let who = if wave.accounts.len() == 1 {
        "1 account resets".to_owned()
    } else {
        format!("{} accounts reset", wave.accounts.len())
    };
    format!(
        "{when}, {who}: {} \u{2192} {}",
        forecast_percent(wave.remaining_before, estimated),
        forecast_percent(wave.remaining_after, estimated)
    )
}

/// Unlock countdown for exhausted short windows.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn unlock_label(unlock: &QuotaUnlock, estimated: bool, now_unix: i64) -> String {
    let when = if unlock.at <= now_unix {
        "Opening now".to_owned()
    } else {
        format!("Opens in {}", forecast_duration(unlock.at - now_unix))
    };
    format!(
        "{when} at {} \u{b7} {} still has {} left",
        forecast_percent(unlock.remaining_after, estimated),
        pool_window_label(&unlock.cycle_window, None),
        forecast_percent(unlock.cycle_remaining, estimated)
    )
}

/// Spent-window note under a pool, when a member is out.
pub fn exhausted_note(pool: &QuotaPool) -> Option<String> {
    let spent = pool
        .members
        .iter()
        .filter(|member| member.exhausted)
        .count();
    match spent {
        0 => None,
        1 => Some(
            "1 account is used up until its reset; retrying won't bring it back sooner.".to_owned(),
        ),
        n => Some(format!(
            "{n} accounts are used up until their resets; retrying won't bring them back sooner."
        )),
    }
}

/// Account name for a hint (v1 `hintAccountName`): saved
/// name, else key suffix, else instance, agent first.
pub fn hint_account_name(hint: &UseBeforeReset, accounts: &[LimitAccount]) -> String {
    let account = accounts
        .iter()
        .find(|a| a.key.is_some() && a.key == hint.account_key)
        .or_else(|| {
            accounts
                .iter()
                .find(|a| a.kind == hint.provider && a.instance == hint.instance)
        });
    let agent = provider_name(&hint.provider);
    let name = account
        .map(|a| a.name.clone())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            hint.account_key
                .as_deref()
                .and_then(|key| key.split_once(':').map(|(_, rest)| rest.to_owned()))
        })
        .or_else(|| hint.instance.clone());
    match name {
        Some(name) => format!("{agent} \u{b7} {name}"),
        None => agent.to_owned(),
    }
}

/// "Use it before it resets: \u{2026}" for the three
/// soonest hints (v1 `useBeforeResetLabel`).
pub fn use_before_reset_label(
    forecast: Option<&QuotaForecast>,
    excluded: &[String],
    accounts: &[LimitAccount],
    now_unix: i64,
) -> Option<String> {
    let hints: Vec<&UseBeforeReset> = forecast?
        .use_before_reset
        .iter()
        .filter(|hint| !excluded.contains(&hint.provider))
        .take(3)
        .collect();
    if hints.is_empty() {
        return None;
    }
    let parts: Vec<String> = hints
        .iter()
        .map(|hint| {
            #[expect(clippy::cast_possible_truncation, reason = "percent points")]
            let unused = hint.unused_percent.round() as i64;
            format!(
                "{} {} resets in {} with about {unused}% unused",
                hint_account_name(hint, accounts),
                pool_window_label(&hint.window, None),
                forecast_duration(hint.resets_at - now_unix),
            )
        })
        .collect();
    Some(format!("Use it before it resets: {}.", parts.join("; ")))
}

/// Card title (v1 LimitCard): account name, else the
/// account-key suffix, else "CLI account".
pub fn limit_card_title(card: LimitCard<'_>) -> String {
    if let Some(account) = card.account.filter(|a| !a.name.is_empty()) {
        return account.name.clone();
    }
    card.entry
        .account_key
        .as_deref()
        .and_then(|key| key.split_once(':').map(|(_, rest)| rest.to_owned()))
        .unwrap_or_else(|| "CLI account".to_owned())
}

/// Tracked-providers menu rows (v1 `TRACKABLE` =
/// `PROVIDER_DISPLAY_NAME` keys, display order).
pub const TRACKABLE: [&str; 10] = [
    "claude-code",
    "codex",
    "opencode",
    "pi",
    "omp",
    "cursor",
    "antigravity",
    "grok-build",
    "muse",
    "acp",
];

/// Quota-source provider picker (v1 `PROVIDER_OPTIONS`
/// = `PROVIDER_NAMES` entries; no ACP).
pub const QUOTA_PROVIDERS: [&str; 9] = [
    "claude-code",
    "codex",
    "cursor",
    "opencode",
    "pi",
    "omp",
    "antigravity",
    "grok-build",
    "muse",
];

/// Provider display name (v1 `PROVIDER_NAMES`).
pub fn provider_name(kind: &str) -> &str {
    match kind {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "cursor" => "Cursor",
        "opencode" => "OpenCode",
        "pi" => "pi",
        "omp" => "Oh My Pi",
        "antigravity" => "Antigravity",
        "grok-build" => "Grok Build",
        "muse" => "Muse Code",
        "acp" => "ACP agent",
        other => other,
    }
}

/// A model id the catalog has not listed yet, made
/// readable (v1 `composer/modelName.ts`
/// `uncataloguedName`, 7d6028d): `claude-fable-5-1`
/// reads "Claude Fable 5.1", `grok-4.7[fast=true]`
/// "Grok 4.7", `muse-spark-1.3` "Muse Spark 1.3";
/// other ids show as they are.
pub fn uncatalogued_name(model: &str) -> String {
    // v1 grok/composer: ^(grok|composer)-(\d+(\.\d+)?)
    // (\[[^\]]*=[^\]]*\])?$
    for head in ["grok", "composer"] {
        if let Some(rest) = model
            .strip_prefix(head)
            .and_then(|rest| rest.strip_prefix('-'))
        {
            let (version, tail) = match rest.split_once('[') {
                Some((version, tail)) => (version, Some(tail)),
                None => (rest, None),
            };
            let tail_ok = tail.is_none_or(|tail| {
                tail.strip_suffix(']')
                    .is_some_and(|inner| inner.contains('=') && !inner.contains(']'))
            });
            if tail_ok && is_version(version) {
                let mut chars = head.chars();
                let title = chars
                    .next()
                    .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or_default();
                return format!("{title} {version}");
            }
        }
    }
    // v1 muse: ^muse(-[a-z]+)+-\d+(\.\d+)?$
    if let Some(rest) = model.strip_prefix("muse-") {
        let parts: Vec<&str> = rest.split('-').collect();
        if parts.len() >= 2
            && parts[..parts.len() - 1]
                .iter()
                .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()))
            && is_version(parts[parts.len() - 1])
        {
            return model
                .split('-')
                .map(|word| {
                    let mut chars = word.chars();
                    chars.next().map_or_else(String::new, |first| {
                        first.to_uppercase().collect::<String>() + chars.as_str()
                    })
                })
                .collect::<Vec<_>>()
                .join(" ");
        }
    }
    // v1 claude: ^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?
    // (?:-\d{6,})?$
    if let Some(rest) = model.strip_prefix("claude-") {
        let parts: Vec<&str> = rest.split('-').collect();
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        if parts.len() >= 2
            && !parts[0].is_empty()
            && parts[0].bytes().all(|b| b.is_ascii_lowercase())
            && digits(parts[1])
        {
            let mut minor = None;
            let mut ok = true;
            match parts.len() {
                2 => {}
                3 if digits(parts[2]) && parts[2].len() >= 6 => {}
                3 if digits(parts[2]) && parts[2].len() <= 2 => minor = Some(parts[2]),
                4 if digits(parts[2])
                    && parts[2].len() <= 2
                    && digits(parts[3])
                    && parts[3].len() >= 6 =>
                {
                    minor = Some(parts[2]);
                }
                _ => ok = false,
            }
            if ok {
                let mut chars = parts[0].chars();
                let title = chars
                    .next()
                    .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or_default();
                return match minor {
                    Some(minor) => format!("Claude {title} {}.{minor}", parts[1]),
                    None => format!("Claude {title} {}", parts[1]),
                };
            }
        }
    }
    model.to_owned()
}

/// `\d+(\.\d+)?` (v1 model-id version tail).
fn is_version(part: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match part.split_once('.') {
        Some((major, minor)) => digits(major) && digits(minor),
        None => digits(part),
    }
}

const PRIMARY_SESSION: [&str; 8] = [
    "five_hour",
    "five hour",
    "5-hour",
    "5 hour",
    "5h",
    "current session",
    "session",
    "primary",
];
const PRIMARY_WEEKLY: [&str; 10] = [
    "seven_day",
    "seven day",
    "7-day",
    "7 day",
    "weekly",
    "week",
    "this week",
    "current week",
    "current week (all models)",
    "secondary",
];
const KNOWN_MODELS: [&str; 4] = ["opus", "sonnet", "haiku", "fable"];

fn title_words(words: &str) -> String {
    words
        .split_whitespace()
        .map(|word| {
            if word.eq_ignore_ascii_case("oauth") {
                "OAuth".to_owned()
            } else {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().collect::<String>() + chars.as_str()
                })
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// "Opus" from "Opus this week" / "Current week (Opus)" /
/// "weekly Opus" (v1 modelWeeklyName).
fn model_weekly_name(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    if let Some(inner) = lower
        .strip_prefix("current week (")
        .and_then(|rest| rest.strip_suffix(')'))
        && inner.trim() != "all models"
    {
        return Some(title_words(inner.trim()));
    }
    if let Some(head) = lower.strip_suffix(" this week") {
        let head = head.strip_suffix(" only").unwrap_or(head);
        if !head.trim().is_empty() {
            return Some(title_words(head.trim()));
        }
    }
    let words: Vec<&str> = lower.split_whitespace().collect();
    if words.len() == 2 && KNOWN_MODELS.contains(&words[0]) && words[1] == "weekly" {
        return Some(title_words(words[0]));
    }
    if words.len() == 2 && words[0] == "weekly" && KNOWN_MODELS.contains(&words[1]) {
        return Some(title_words(words[1]));
    }
    None
}

fn window_duration(minutes: Option<i64>) -> Option<String> {
    let minutes = minutes.filter(|m| *m > 0)?;
    if minutes == 10_080 {
        return Some("Weekly".to_owned());
    }
    if minutes > 1440 && minutes % 1440 == 0 {
        return Some(format!("{}d", minutes / 1440));
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    Some(if hours == 0 {
        format!("{rest}m")
    } else if rest == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {rest}m")
    })
}

/// Plain window label (v1 limitLabel, display form):
/// primary allowances read 5h/Weekly, a model weekly is
/// the model alone, machine ids name their scope first,
/// custom labels stay untouched.
pub fn limit_label(window: &LimitWindow) -> String {
    let name = window.name.trim();
    let lower = name.to_lowercase();
    if let Some(cut) = name.rfind(" · ") {
        let (family, suffix) = (name[..cut].trim(), name[cut + 5..].trim());
        let suffix_lower = suffix.to_lowercase();
        if !PRIMARY_WEEKLY.contains(&suffix_lower.as_str())
            && !PRIMARY_SESSION.contains(&suffix_lower.as_str())
        {
            return name.to_owned();
        }
        let label = window_duration(window.window_minutes).unwrap_or_else(|| {
            if PRIMARY_WEEKLY.contains(&suffix_lower.as_str()) {
                "Weekly".into()
            } else {
                "5h".into()
            }
        });
        return if label == "Weekly" {
            family.to_owned()
        } else {
            format!("{family} · {label}")
        };
    }
    if let Some(model) = model_weekly_name(name) {
        return model;
    }
    if lower == "daily" {
        return window_duration(window.window_minutes).unwrap_or_else(|| name.to_owned());
    }
    if name.is_empty() || PRIMARY_SESSION.contains(&lower.as_str()) {
        if lower == "primary" && window.window_minutes == Some(10_080) {
            return "Weekly".to_owned();
        }
        return window_duration(window.window_minutes).unwrap_or_else(|| "5h".to_owned());
    }
    if PRIMARY_WEEKLY.contains(&lower.as_str()) {
        if lower == "secondary" && window.window_minutes != Some(10_080) {
            // Bare "Secondary" only means Weekly with its window.
            return window_duration(window.window_minutes).unwrap_or_else(|| "Weekly".into());
        }
        return "Weekly".to_owned();
    }
    // Machine ids: snake/kebab/camel naming a window.
    let machine = (name.contains('_') || name.contains('-'))
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        || (name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && name.chars().any(|c| c.is_ascii_uppercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric()));
    if machine {
        let mut spaced = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() && !spaced.is_empty() {
                spaced.push(' ');
            }
            spaced.push(if c == '_' || c == '-' { ' ' } else { c });
        }
        let words: Vec<String> = spaced.split_whitespace().map(str::to_lowercase).collect();
        let joined = words.join(" ");
        for (forms, word) in [
            (vec!["five hour", "5 hour", "session"], "session"),
            (vec!["seven day", "7 day", "weekly", "week"], "weekly"),
            (vec!["monthly", "month"], "monthly"),
        ] {
            if let Some(form) = forms.iter().find(|f| joined.contains(**f)) {
                let replaced = joined.replacen(form, " ", 1);
                let rest: Vec<&str> = replaced
                    .split_whitespace()
                    .filter(|w| *w != "included" && *w != "only")
                    .collect();
                if rest.is_empty() {
                    return match word {
                        "session" if !words.iter().any(|w| w == "session") => "5h".into(),
                        "session" => "Session".into(),
                        "weekly" => "Weekly".into(),
                        _ => "Monthly".into(),
                    };
                }
                if word == "weekly" && rest.len() == 1 && KNOWN_MODELS.contains(&rest[0]) {
                    return title_words(rest[0]);
                }
                if word == "monthly" && words.first().map(String::as_str) == Some("monthly") {
                    return title_words(&joined);
                }
                let label = window_duration(window.window_minutes).unwrap_or_else(|| match word {
                    "session" => "5h".into(),
                    "weekly" => "Weekly".into(),
                    _ => "Monthly".into(),
                });
                return format!("{} {}", title_words(&rest.join(" ")), label.to_lowercase());
            }
        }
        return title_words(&joined);
    }
    name.to_owned()
}

/// Percent used, or `None` when unknown: not reported, or
/// the window reset since it was read (v1 limitUsed).
pub fn limit_used(window: &LimitWindow, now_unix: i64) -> Option<f64> {
    if window.resets_at.is_some_and(|at| at <= now_unix) {
        return None;
    }
    window
        .used_percent
        .is_finite()
        .then(|| window.used_percent.clamp(0.0, 100.0))
}

/// "38% used · 62% left", or why there is no number.
pub fn limit_usage_label(window: &LimitWindow, now_unix: i64) -> String {
    match limit_used(window, now_unix) {
        #[expect(clippy::cast_possible_truncation, reason = "percent 0..=100")]
        Some(used) => {
            let rounded = used.round() as i64;
            format!("{rounded}% used · {}% left", 100 - rounded)
        }
        None if window.resets_at.is_some_and(|at| at <= now_unix) => {
            "Not read since reset".to_owned()
        }
        None => "Unavailable".to_owned(),
    }
}

/// Which half of a rail ring a window paints (v1 593bf23):
/// 5h above the logo, Weekly below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailHalf {
    /// Top arc (5h, 40% of the drawable circumference).
    Top,
    /// Bottom arc (Weekly, 60%).
    Bottom,
}

/// One rail-ring window: half, spoken label, tightest used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RailWindow {
    /// Arc half; `None` = one full ring (other quotas).
    pub half: Option<RailHalf>,
    /// "5h" / "Weekly" / "" for the full ring.
    pub label: &'static str,
    /// Tightest valid used percent in the group.
    pub used: Option<f64>,
}

/// Window-only label (v1 `windowLabel`): reported duration
/// first (300m reads 5h, a week reads Weekly), then the
/// name forms; bare primary/secondary/session keep their
/// name, so they never join a rail half without a length.
pub fn window_label(window: &LimitWindow) -> String {
    if let Some(label) = window_duration(window.window_minutes) {
        return label;
    }
    let name = window.name.trim();
    let lower = name.to_lowercase();
    if ["primary", "secondary", "session", "current session"].contains(&lower.as_str()) {
        return name.to_owned();
    }
    if PRIMARY_SESSION.contains(&lower.as_str()) {
        return "5h".to_owned();
    }
    if PRIMARY_WEEKLY.contains(&lower.as_str()) || model_weekly_name(name).is_some() {
        return "Weekly".to_owned();
    }
    if let Some(cut) = name.rfind(" \u{b7} ") {
        return window_label(&LimitWindow {
            name: name[cut + 4..].to_owned(),
            used_percent: f64::NAN,
            window_minutes: None,
            resets_at: None,
            resets_text: None,
        });
    }
    // Machine ids naming a window (v1 splitWindow).
    let machine = (name.contains('_') || name.contains('-'))
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        || (name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && name.chars().any(|c| c.is_ascii_uppercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric()));
    if machine {
        let mut spaced = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() && !spaced.is_empty() {
                spaced.push(' ');
            }
            spaced.push(if c == '_' || c == '-' { ' ' } else { c });
        }
        let words: Vec<String> = spaced.split_whitespace().map(str::to_lowercase).collect();
        let joined = words.join(" ");
        for (forms, word) in [
            (vec!["five hour", "5 hour", "session"], "session"),
            (vec!["seven day", "7 day", "weekly", "week"], "weekly"),
            (vec!["monthly", "month"], "monthly"),
        ] {
            if forms.iter().any(|f| {
                joined
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .windows(f.split_whitespace().count())
                    .any(|w| w.join(" ") == *f)
            }) {
                return match word {
                    "session" if !words.iter().any(|w| w == "session") => "5h".into(),
                    "session" => "Session".into(),
                    "weekly" => "Weekly".into(),
                    _ => "Monthly".into(),
                };
            }
        }
        return title_words(&joined);
    }
    if name.is_empty() {
        "Usage limit".to_owned()
    } else {
        name.to_owned()
    }
}

/// Tightest (closest to running out) valid used percent
/// (v1 `bindingLimit`).
pub fn binding_used(limits: &[LimitWindow], now_unix: i64) -> Option<f64> {
    limits
        .iter()
        .filter_map(|w| limit_used(w, now_unix))
        .reduce(f64::max)
}

/// Rail windows for one entry (v1 `railWindows`, #1912):
/// split 5h/Weekly only when both exist; a provider with
/// one window (weekly-only, 5h-only, or other quotas)
/// fills the whole ring from its tightest limit, so the
/// ring never paints as a lone half arc.
pub fn rail_windows(entry: &ProviderLimits, now_unix: i64) -> Vec<RailWindow> {
    let session: Vec<LimitWindow> = entry
        .limits
        .iter()
        .filter(|w| window_label(w) == "5h")
        .cloned()
        .collect();
    let weekly: Vec<LimitWindow> = entry
        .limits
        .iter()
        .filter(|w| window_label(w) == "Weekly")
        .cloned()
        .collect();
    if session.is_empty() || weekly.is_empty() {
        return vec![RailWindow {
            half: None,
            label: "",
            used: binding_used(&entry.limits, now_unix),
        }];
    }
    vec![
        RailWindow {
            half: Some(RailHalf::Top),
            label: "5h",
            used: binding_used(&session, now_unix),
        },
        RailWindow {
            half: Some(RailHalf::Bottom),
            label: "Weekly",
            used: binding_used(&weekly, now_unix),
        },
    ]
}

/// Values possibly out of date (v1 `limitsStale`): a stale
/// reason, stored from the last run, no/old timestamp
/// (>10 min). Stale rings dim, never hide.
pub fn limits_stale(entry: &ProviderLimits, now_unix: i64) -> bool {
    if entry.stale.is_some() || entry.source.as_deref() == Some("stored") {
        return true;
    }
    match entry.updated_at.as_deref().and_then(parse_iso_unix) {
        Some(at) => now_unix - at > 600,
        None => true,
    }
}

/// "38 percent used, 62 percent left" (v1
/// `limitScreenReaderText`).
pub fn limit_screen_reader_text(used: f64) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "percent 0..=100")]
    let rounded = used.clamp(0.0, 100.0).round() as i64;
    format!("{rounded} percent used, {} percent left", 100 - rounded)
}

/// SVG path for one ring arc (v1 `ringArc` at 2986c5c):
/// 24 box, radius 10.25, stroke 2. A half leaves room for
/// round caps + a gap each side and splits the drawable
/// circumference 40% (5h, centred at top) / 60% (Weekly,
/// centred at bottom); weekly fills past 180 degrees take
/// the large-arc flag. Full ring starts at 12 o'clock.
pub fn ring_arc_path(half: Option<RailHalf>, fraction: f64) -> String {
    let f = fraction.clamp(0.0, 1.0);
    let (size, radius, stroke) = (24.0_f64, 10.25_f64, 2.0_f64);
    let c = size / 2.0;
    let point = |a: f64| format!("{:.3} {:.3}", c + radius * a.sin(), c - radius * a.cos());
    match half {
        Some(half) => {
            let available = 2.0 * std::f64::consts::PI - 4.0 * stroke / radius;
            let span = available * if half == RailHalf::Top { 0.4 } else { 0.6 };
            let start = (if half == RailHalf::Top {
                0.0
            } else {
                std::f64::consts::PI
            }) - span / 2.0;
            let sweep = f * span;
            format!(
                "M {} A {radius} {radius} 0 {} 1 {}",
                point(start),
                u8::from(sweep > std::f64::consts::PI),
                point(start + sweep)
            )
        }
        None if f >= 0.9999 => format!(
            "M {} A {radius} {radius} 0 1 1 {} A {radius} {radius} 0 1 1 {}",
            point(0.0),
            point(std::f64::consts::PI),
            point(0.0)
        ),
        None => format!(
            "M {} A {radius} {radius} 0 {} 1 {}",
            point(0.0),
            u8::from(f > 0.5),
            point(f * 2.0 * std::f64::consts::PI)
        ),
    }
}

/// Which share a limit bar fills by (v1 LimitFillMode;
/// desktop default Remaining).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LimitFill {
    /// Fill by share remaining.
    #[default]
    Remaining,
    /// Fill by share used.
    Used,
}

/// Bar fill 0..=100 for the picked direction.
pub fn limit_fill_percent(used: f64, fill: LimitFill) -> f64 {
    let clamped = used.clamp(0.0, 100.0);
    match fill {
        LimitFill::Used => clamped,
        LimitFill::Remaining => 100.0 - clamped,
    }
}

impl LimitFill {
    /// Stored spelling (v1 `usage.fill-mode` value).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Remaining => "remaining",
            Self::Used => "used",
        }
    }

    /// Tolerant read (v1 `normalizeLimitFillMode`): only
    /// "used" switches; anything else is the desktop
    /// default, remaining.
    pub fn parse(value: Option<&str>) -> Self {
        if value == Some("used") {
            Self::Used
        } else {
            Self::Remaining
        }
    }
}

/// Device-local usage preferences (v1 shell persist keys
/// `usage.fill-mode` + `usage.tab`): limit-bar fill
/// direction and the Usage/Limits tab, remembered across
/// restarts. Stored beside `notify-prefs.json` as
/// `usage-prefs.json`; seeded scenes never load it, so
/// snaps keep the defaults (remaining, Usage tab).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsagePrefs {
    /// Limit bars fill by remaining/used.
    pub fill: LimitFill,
    /// Limits tab was the last one open.
    pub limits_tab: bool,
    /// Monthly plan price set by hand, per agent kind
    /// (v1 `usage.plan-costs`).
    pub plan_costs: Vec<(String, f64)>,
    /// Old single plan cost not yet assigned to an agent
    /// (v1 `usage.plan-cost`).
    pub plan_legacy: Option<f64>,
}

impl UsagePrefs {
    /// Tolerant parse: unrecognised values take defaults
    /// (v1 readers).
    pub fn parse(value: &Value) -> Self {
        Self {
            fill: LimitFill::parse(value.get("fill-mode").and_then(Value::as_str)),
            limits_tab: value.get("tab").and_then(Value::as_str) == Some("limits"),
            plan_costs: clean_plan_prices(value.get("plan-costs")),
            plan_legacy: value
                .get("plan-cost")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite() && *v > 0.0),
        }
    }

    /// The stored JSON document, v1 key spellings.
    pub fn to_json(&self) -> Value {
        let costs: serde_json::Map<String, Value> = self
            .plan_costs
            .iter()
            .map(|(kind, price)| (kind.clone(), json!(price)))
            .collect();
        json!({
            "fill-mode": self.fill.as_str(),
            "tab": if self.limits_tab { "limits" } else { "usage" },
            "plan-costs": costs,
            "plan-cost": self.plan_legacy,
        })
    }

    fn path() -> Option<std::path::PathBuf> {
        crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("usage-prefs.json"))
    }

    /// Loads the stored prefs; missing/unreadable is the
    /// defaults, never an error surface (v1 persist load).
    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    /// Persists; failure is returned so the caller can
    /// name it instead of pretending the choice stuck
    /// (v1 `savePreference` swallows; ours names it in
    /// the notice pill, the choice still holds this run).
    pub fn save(self) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| "no app data directory".to_owned())?;
        if let Some(root) = path.parent() {
            std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, self.to_json().to_string()).map_err(|e| e.to_string())
    }
}

/// Tone near a limit (v1 limitTone): warning at 75% used,
/// critical at 90%.
pub fn limit_tone(used: f64) -> &'static str {
    if used >= 90.0 {
        "critical"
    } else if used >= 75.0 {
        "warning"
    } else {
        "normal"
    }
}

/// Even-pace mark (v1 limitPace): share of the window
/// still to come, its label, and whether spending runs
/// out before reset. Skips the first 5% of a window.
pub fn limit_pace(window: &LimitWindow, now_unix: i64) -> Option<(f64, String, bool)> {
    let used = limit_used(window, now_unix)?;
    let window_secs = window.window_minutes.filter(|m| *m > 0)? * 60;
    let remaining = window.resets_at? - now_unix;
    if remaining <= 0 || remaining > window_secs {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    let elapsed = 1.0 - remaining as f64 / window_secs as f64;
    if elapsed < 0.05 {
        return None;
    }
    let even_left = (1.0 - elapsed) * 100.0;
    if used >= 100.0 {
        return Some((even_left, "Limit reached".to_owned(), true));
    }
    #[expect(clippy::cast_possible_truncation, reason = "percent points")]
    let reserve = (elapsed * 100.0 - used).round() as i64;
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    let secs_to_full = if used > 0.0 {
        (100.0 - used) / (used / (elapsed * window_secs as f64))
    } else {
        f64::INFINITY
    };
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    if secs_to_full < remaining as f64 {
        let minutes = (secs_to_full / 60.0).round().max(1.0);
        #[expect(clippy::cast_possible_truncation, reason = "display minutes")]
        let minutes = minutes as i64;
        let span = if minutes < 60 {
            format!("{minutes}m")
        } else if minutes < 24 * 60 {
            format!("{}h {}m", minutes / 60, minutes % 60)
        } else {
            format!("{}d {}h", minutes / 1440, (minutes % 1440) / 60)
        };
        return Some((even_left, format!("Runs out in {span}"), true));
    }
    Some((
        even_left,
        if reserve > 0 {
            format!("{reserve}% in reserve")
        } else {
            "On pace".to_owned()
        },
        false,
    ))
}

/// Reset line (v1 `resetLabel`/`resetIn`): relative
/// within a day, then the local weekday + clock inside
/// six days ("Resets Wed 3:04 PM"), then the local
/// month + day ("Resets Dec 30"); else the harness's
/// words, trimmed. The OS zone (DST included) comes
/// from Rune's `LocalTime`.
pub fn limit_reset_label(window: &LimitWindow, now_unix: i64) -> Option<String> {
    limit_reset_label_at(window, now_unix, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`limit_reset_label`] with the zone offset (seconds
/// east of UTC at an epoch second) supplied, so tests
/// pin a zone instead of reading the host's.
fn limit_reset_label_at(
    window: &LimitWindow,
    now_unix: i64,
    offset_at: impl Fn(i64) -> i32,
) -> Option<String> {
    if let Some(at) = window.resets_at {
        if at <= now_unix {
            return Some("Reset since last update".to_owned());
        }
        // v1 rounds the minute count (Math.round).
        let minutes = (at - now_unix + 30) / 60;
        if minutes <= 0 {
            return Some("Resets now".to_owned());
        }
        if minutes < 60 {
            return Some(format!("Resets in {minutes}m"));
        }
        if minutes < 24 * 60 {
            return Some(format!("Resets in {}h {}m", minutes / 60, minutes % 60));
        }
        let local = rune::LocalTime::at_offset(at.saturating_mul(1000), offset_at(at));
        if minutes >= 6 * 24 * 60 {
            const MONTHS: [&str; 12] = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ];
            let month = MONTHS
                .get(usize::try_from(local.month).unwrap_or(0).saturating_sub(1))
                .copied()
                .unwrap_or("");
            return Some(format!("Resets {month} {}", local.day));
        }
        // Weekday from the local civil date (1970-01-01
        // was a Thursday).
        let days = days_from_civil(
            i64::from(local.year),
            i64::from(local.month),
            i64::from(local.day),
        );
        const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        let weekday = DAYS[usize::try_from((days + 4).rem_euclid(7)).unwrap_or(0)];
        let (hour12, suffix) = match local.hour {
            0 => (12, "AM"),
            1..=11 => (local.hour, "AM"),
            12 => (12, "PM"),
            hour => (hour - 12, "PM"),
        };
        return Some(format!(
            "Resets {weekday} {hour12}:{:02} {suffix}",
            local.minute
        ));
    }
    window
        .resets_text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| format!("Resets {text}"))
}

/// Days from civil date (inverse of `since_rfc3339`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parses an ISO instant to unix seconds; `None` when the
/// shape is not one this build reads.
pub fn parse_iso_unix(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' {
        return None;
    }
    let num = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    let mut secs = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s;
    let tail = &text[19..];
    let tail = tail.strip_prefix('.').map_or(tail, |frac| {
        let digits = frac.chars().take_while(char::is_ascii_digit).count();
        &frac[digits..]
    });
    if tail.is_empty() || tail == "Z" {
        return Some(secs);
    }
    let (sign, offset) = match tail.strip_prefix('+') {
        Some(rest) => (1, rest),
        None => (-1, tail.strip_prefix('-')?),
    };
    let (oh, om) = offset.split_once(':')?;
    secs -= sign * (oh.parse::<i64>().ok()? * 3600 + om.parse::<i64>().ok()? * 60);
    Some(secs)
}

/// Age of a reading (v1 updatedAgo): "just now",
/// "4 min ago", "3 h ago", "2 days ago".
pub fn updated_ago(updated_at: Option<&str>, now_unix: i64) -> Option<String> {
    let at = parse_iso_unix(updated_at?)?;
    let minutes = (now_unix - at) / 60;
    Some(if minutes < 1 {
        "just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else if minutes < 48 * 60 {
        format!("{} h ago", minutes / 60)
    } else {
        format!("{} days ago", minutes / 1440)
    })
}

/// Why values are not current (v1 staleCaption); `None`
/// while reads succeed.
pub fn stale_caption(entry: &ProviderLimits, now_unix: i64) -> Option<String> {
    let name = provider_name(&entry.provider);
    let reason = match entry.stale.as_deref()? {
        "login_refresh" => format!("Waiting for {name} to refresh its sign-in."),
        "throttled" => match entry
            .retry_at
            .as_deref()
            .and_then(parse_iso_unix)
            .filter(|at| *at > now_unix)
        {
            Some(at) => format!(
                "Couldn’t read the latest limits. Next check at {} UTC.",
                &since_rfc3339(at, 0)[11..16]
            ),
            None => "Couldn’t read the latest limits.".to_owned(),
        },
        "unavailable" => "Couldn’t read the latest limits.".to_owned(),
        "signed_out" => format!("Sign in to {name} to update limits."),
        "from_last_run" => "From the last time Koko ran.".to_owned(),
        "network_edge" => {
            "Temporarily blocked by the network. Your login is fine; showing the last limits."
                .to_owned()
        }
        _ => return None,
    };
    Some(match updated_ago(entry.updated_at.as_deref(), now_unix) {
        Some(ago) => format!("Last updated {ago}. {reason}"),
        None => reason,
    })
}

/// The fix a signed-out card offers (v1 `staleFix`):
/// `sign_in` with the provider (and instance, when the
/// card is a named account). `None` for every other
/// stale reason — only signed-out has a sign-in to redo.
pub fn stale_fix(entry: &ProviderLimits) -> Option<(String, Option<String>)> {
    if entry.stale.as_deref() != Some("signed_out") {
        return None;
    }
    Some((entry.provider.clone(), entry.instance.clone()))
}

// ---------------------------------------------------------------- account sheet + provider marks
//
// v1 Add account sheet at 49fe014 (`dialogs/Account.tsx` +
// `useAccountLogin.ts`, `shared/lib/accounts.ts`,
// `usage/AccountMark.tsx`, `ui.tsx` ProviderMark): one
// sign-in on this computer through
// `providers.accounts.login.*` (browser / pasted code /
// device code / terminal), followed by the
// `providers.accounts.login.changed` notification plus a
// 1s poll, whichever arrives first. The multi-machine
// queue, borrow and authorize-only handoff legs are owed
// (named in docs/owed-account-marks-r11.md); nothing here
// fakes them.

/// Agents with an account to sign in to (v1
/// `SIGN_IN_KINDS`): omp/OpenCode/pi use whatever keys
/// the machine has, Grok Build signs in as itself.
pub const SIGN_IN_KINDS: [&str; 5] = ["claude-code", "codex", "cursor", "antigravity", "muse"];

/// Whether `kind` has a Koko sign-in (v1 `hasSignIn`).
pub fn has_sign_in(kind: &str) -> bool {
    SIGN_IN_KINDS.contains(&kind)
}

/// Browser sign-in kinds (v1 `supportsBrowserLogin`).
pub fn supports_browser_login(kind: &str) -> bool {
    matches!(kind, "claude-code" | "codex" | "cursor" | "muse")
}

/// Paste-code kinds (v1 `supportsPasteCode`).
pub fn supports_paste_code(kind: &str) -> bool {
    kind == "claude-code"
}

/// Device-code kinds (v1 `supportsDeviceCode`).
pub fn supports_device_code(kind: &str) -> bool {
    kind == "codex"
}

/// Daemon problem words from an error string, when it
/// carries JSON (`{title, body, action_label}`); else
/// the string itself under v1's generic title.
fn parse_problem(reason: &str) -> (String, String, Option<String>) {
    if let Ok(value) = serde_json::from_str::<Value>(reason) {
        let title = value.get("title").and_then(Value::as_str);
        let body = value.get("body").and_then(Value::as_str);
        if title.is_some() || body.is_some() {
            return (
                title.unwrap_or("Unable to sign in").to_owned(),
                body.unwrap_or_default().to_owned(),
                value
                    .get("action_label")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            );
        }
    }
    ("Unable to sign in".to_owned(), reason.to_owned(), None)
}

/// How a local sign-in starts (v1 `initialLoginMode`,
/// local leg): Antigravity and no-sign-in kinds run in a
/// terminal, the rest open the browser.
pub fn initial_login_mode(kind: &str) -> &'static str {
    if kind == "antigravity" || !has_sign_in(kind) {
        "terminal"
    } else {
        "browser"
    }
}

/// Account colour palette in assignment order (v1
/// `ACCOUNT_COLORS`; red/orange left out on purpose).
pub const ACCOUNT_COLORS: [&str; 6] = ["blue", "green", "purple", "pink", "teal", "amber"];

/// Whether `color` is a palette key (v1 `isAccountColor`).
pub fn is_account_color(color: Option<&str>) -> bool {
    color.is_some_and(|color| ACCOUNT_COLORS.contains(&color))
}

/// Account colour as sRGB (v1 `ACCOUNT_RGB`, light/dark);
/// `None` for an unknown key (no dot is drawn).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn account_color_rgb(color: Option<&str>, dark: bool) -> Option<u32> {
    let (light, dark_rgb) = match color? {
        "blue" => (0x0001_69CC, 0x0033_86D6),
        "green" => (0x0000_A240, 0x002F_BF63),
        "purple" => (0x0075_1ED9, 0x00B0_6DFF),
        "pink" => (0x00C2_307A, 0x00E8_6AA6),
        "teal" => (0x000F_8F86, 0x0033_BFB3),
        "amber" => (0x00D9_7706, 0x00F5_B44A),
        _ => return None,
    };
    Some(if dark { dark_rgb } else { light })
}

/// First palette key no other account uses; cycles once
/// all six are taken (v1 `nextFreeColor`).
pub fn next_free_color(used: &[Option<String>]) -> &'static str {
    for color in ACCOUNT_COLORS {
        if !used.iter().any(|entry| entry.as_deref() == Some(color)) {
            return color;
        }
    }
    ACCOUNT_COLORS[used.len() % ACCOUNT_COLORS.len()]
}

/// The implicit CLI instance (v1 `isCliInstance`).
pub fn is_cli_instance(instance: Option<&str>) -> bool {
    instance.is_none_or(|instance| instance == "default")
}

/// "CLI account" for the implicit instance, else the
/// account's own name (v1 `accountDisplayName`).
pub fn account_display_name(instance: Option<&str>, name: Option<&str>) -> String {
    if is_cli_instance(instance) {
        return "CLI account".to_owned();
    }
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("Account unavailable")
        .to_owned()
}

/// Name validity (v1 `isNameValid`): 1..=120 trimmed.
pub fn is_name_valid(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty() && trimmed.chars().count() <= 120
}

/// Host of a sign-in URL, `www.` dropped (v1 `loginHost`).
pub fn login_host(url: Option<&str>) -> Option<String> {
    let url = url?;
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .rsplit('@')
        .next()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default();
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    Some(host.strip_prefix("www.").unwrap_or(host).to_owned())
}

/// One daemon sign-in record (v1 `AccountLogin`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountLogin {
    /// Login id.
    pub id: String,
    /// Provider kind.
    pub kind: String,
    /// Account instance, when it signs one in again.
    pub instance: Option<String>,
    /// browser / paste / device_code / terminal.
    pub mode: String,
    /// starting / waiting / verifying / signed_in /
    /// failed / canceled.
    pub phase: String,
    /// Sign-in page, when issued.
    pub url: Option<String>,
    /// Device code to enter, when issued.
    pub user_code: Option<String>,
    /// Terminal running a terminal-mode sign-in.
    pub terminal_id: Option<String>,
    /// Signed-in email, when known.
    pub email: Option<String>,
    /// Suggested account name on success.
    pub suggested_name: Option<String>,
    /// Suggested account colour on success.
    pub suggested_color: Option<String>,
    /// Instance this sign-in duplicates, when it does.
    pub duplicate_of: Option<String>,
    /// Email the account had before, on a re-sign-in.
    pub previous_email: Option<String>,
    /// Daemon failure words, when failed.
    pub error: Option<String>,
    /// Technical problem detail behind the disclosure
    /// (v1 `login.problem.detail`); never the headline.
    pub problem_detail: Option<String>,
    /// The harness waits for a loopback redirect another
    /// machine's daemon can catch (v1 `handoff`).
    pub handoff: bool,
    /// Full terminal info for a terminal-mode sign-in.
    pub terminal: Option<crate::terminal::Info>,
}

impl AccountLogin {
    /// Still running (v1 `isLive`).
    pub fn is_live(&self) -> bool {
        matches!(self.phase.as_str(), "starting" | "waiting" | "verifying")
    }
}

/// Parses an `AccountLogin`; `None` without id/kind/mode/
/// phase (named by the caller, never painted as idle).
pub fn parse_login(value: &Value) -> Option<AccountLogin> {
    Some(AccountLogin {
        id: opt_str(value, "id").filter(|id| !id.is_empty())?,
        kind: opt_str(value, "kind")?,
        instance: opt_str(value, "instance"),
        mode: opt_str(value, "mode")?,
        phase: opt_str(value, "phase")?,
        url: opt_str(value, "url"),
        user_code: opt_str(value, "user_code"),
        terminal_id: value
            .pointer("/terminal/id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        email: value
            .pointer("/identity/email")
            .and_then(Value::as_str)
            .map(str::to_owned),
        suggested_name: opt_str(value, "suggested_name"),
        suggested_color: opt_str(value, "suggested_color"),
        duplicate_of: opt_str(value, "duplicate_of"),
        previous_email: opt_str(value, "previous_email"),
        error: opt_str(value, "error"),
        problem_detail: value
            .pointer("/problem/detail")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|detail| !detail.is_empty())
            .map(str::to_owned),
        handoff: value.get("handoff").is_some_and(|h| !h.is_null()),
        terminal: value.get("terminal").and_then(crate::terminal::parse_info),
    })
}

fn phase_rank(phase: &str) -> u8 {
    match phase {
        "starting" => 0,
        "waiting" => 1,
        "verifying" => 2,
        _ => 3,
    }
}

/// Whether `next` replaces `previous` (v1
/// `acceptLoginUpdate`): a late poll never pulls a login
/// back, but a new error at the same phase gets through.
pub fn accept_login_update(previous: Option<&AccountLogin>, next: &AccountLogin) -> bool {
    match previous {
        None => true,
        Some(previous) if previous.id != next.id => true,
        Some(previous) => {
            phase_rank(&next.phase) >= phase_rank(&previous.phase) || next.error != previous.error
        }
    }
}

/// Sheet step for a login (v1 `stepFor`); `None` =
/// canceled, nothing to show.
pub fn login_step(login: Option<&AccountLogin>) -> Option<&'static str> {
    let Some(login) = login else {
        return Some("pick");
    };
    match login.phase.as_str() {
        "signed_in" => Some(if login.duplicate_of.is_some() {
            "duplicate"
        } else {
            "success"
        }),
        "failed" => Some("error"),
        "canceled" => None,
        _ => Some(match login.mode.as_str() {
            "paste" => "paste",
            "device_code" => "device",
            "terminal" => "terminal",
            _ => "waiting",
        }),
    }
}

/// Start parameters kept for restart/retry (v1
/// `paramsRef`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginParams {
    /// Provider kind.
    pub kind: String,
    /// Instance signing in again; `default` for the
    /// agent's own login, named explicitly.
    pub instance: Option<String>,
    /// Mode this attempt runs in.
    pub mode: String,
    /// Existing folder to adopt, when picked.
    pub directory: Option<String>,
    /// Antigravity named account, apart from `agy`'s own.
    pub named: bool,
}

/// Feature: daemon stores shared account preferences.
pub const ACCOUNTS_SHARED_FEATURE: &str = "accounts.shared.v1";
/// Feature: account sign-ins from another machine.
pub const ACCOUNTS_WRITE_FEATURE: &str = "accounts.write.v1";
/// Feature: authorize-only redirect handoff.
pub const LOGIN_HANDOFF_FEATURE: &str = "accounts.login.handoff.v1";
/// Sign-in sharing (v1 `LOGIN_SHARING_FEATURE`): the
/// daemon can lend one machine's sign-ins to the others.
pub const LOGIN_SHARING_FEATURE: &str = "login.broker.v1";
/// Per-agent lenders (v1 `LOGIN_BROKER_PER_KIND_FEATURE`):
/// `login.broker.status` carries `lenders_by_kind` and
/// `login.broker.set` takes `provider`.
pub const LOGIN_BROKER_PER_KIND_FEATURE: &str = "login.broker.per_kind.v1";
/// Feature: named Antigravity accounts.
pub const ANTIGRAVITY_ACCOUNTS_FEATURE: &str = "antigravity.accounts.v1";

/// One machine the sheet can sign in on (v1
/// `MachineAccounts` subset): identity + online from
/// `network.status`, the rest read from that machine
/// when the sheet opens (remote reads ride the relay).
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMachine {
    /// Machine id (`local` sentinel when unknown).
    pub id: String,
    /// Display name.
    pub name: String,
    /// This computer (the dialled daemon).
    pub local: bool,
    /// Reachable now.
    pub online: bool,
    /// Paused members run no agents.
    pub paused: bool,
    /// reading / ready / legacy / unreachable.
    pub state: &'static str,
    /// `daemon.info.features` of that machine.
    pub features: Vec<String>,
    /// `daemon.info.scopes` of that machine.
    pub scopes: Vec<String>,
    /// Agent availability there; `None` until read.
    pub providers: Option<Vec<(String, bool)>>,
    /// Its accounts as last read.
    pub accounts: Vec<LimitAccount>,
    /// An account list has landed (empty then means
    /// none, not unread; offers never guess).
    pub accounts_read: bool,
    /// Reachable share of the last week (v1
    /// `MachineCard.online_ratio_7d`), lender fallback.
    pub online_ratio_7d: Option<f64>,
}

impl SheetMachine {
    /// The one local machine, before any status lands.
    pub fn local_only(name: &str) -> Self {
        Self {
            id: "local".to_owned(),
            name: if name.is_empty() {
                "This computer".to_owned()
            } else {
                name.to_owned()
            },
            local: true,
            online: true,
            paused: false,
            state: "ready",
            features: Vec::new(),
            scopes: Vec::new(),
            providers: None,
            accounts: Vec::new(),
            accounts_read: false,
            online_ratio_7d: None,
        }
    }
}

/// One sign-in in the queue (v1 `SignInItem`): one
/// machine, its own login, or a borrowed shared one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignInItem {
    /// Queue identity.
    pub id: String,
    /// Target machine id.
    pub machine_id: String,
    /// Target machine name.
    pub machine: String,
    /// Provider kind.
    pub kind: String,
    /// `sign_in` or `borrow`.
    pub method: &'static str,
    /// Existing account signing in again.
    pub instance: Option<String>,
    /// The computer's own `agy` login.
    pub own_login: bool,
    /// New named Antigravity account.
    pub named: bool,
    /// Account name; empty = email.
    pub name: Option<String>,
    /// Email this sign-in should end on.
    pub email: Option<String>,
    /// Colour settled by an earlier machine.
    pub color: Option<String>,
    /// Borrow: (lender machine name, lender account).
    pub lender: Option<(String, String)>,
    /// Existing folder (single-machine adds only).
    pub directory: Option<String>,
}

/// How a sign-in on a machine starts (v1
/// `loginModeFor`): remote without handoff pastes /
/// device-codes, Antigravity pastes its Google code,
/// own login runs in a terminal.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameters; an enum would only rename them"
)]
pub fn login_mode_for(item: &SignInItem, remote: bool, handoff: bool) -> &'static str {
    if item.own_login {
        return "terminal";
    }
    if item.kind == "antigravity" {
        return "paste";
    }
    if remote && handoff {
        return "browser";
    }
    if remote && supports_paste_code(&item.kind) {
        return "paste";
    }
    if remote && supports_device_code(&item.kind) {
        return "device_code";
    }
    initial_login_mode(&item.kind)
}

/// Code fallback when a handoff can't be done (v1
/// `fallbackModeFor`).
pub fn fallback_mode_for(kind: &str) -> &'static str {
    if supports_device_code(kind) {
        "device_code"
    } else {
        "paste"
    }
}

/// Whether authorize-only can run (v1 `canHandoff`):
/// Claude/Codex, both daemons carry the feature.
pub fn can_handoff(kind: &str, computer: &[String], target: &[String]) -> bool {
    matches!(kind, "claude-code" | "codex")
        && computer.iter().any(|f| f == LOGIN_HANDOFF_FEATURE)
        && target.iter().any(|f| f == LOGIN_HANDOFF_FEATURE)
}

/// Whether a daemon refuses sign-ins from another
/// machine (v1 `needsAccountsUpdate`).
pub fn needs_accounts_update(features: &[String], scopes: &[String]) -> bool {
    !features.iter().any(|f| f == ACCOUNTS_WRITE_FEATURE)
        && !scopes
            .iter()
            .any(|scope| scope == "accounts_write" || scope == "access_write")
}

/// Why a machine can't take a new sign-in (v1
/// `machineBlocker`); `None` when it can.
pub fn machine_blocker(machine: &SheetMachine, kind: Option<&str>) -> Option<&'static str> {
    if !machine.online || machine.paused {
        return Some("Offline");
    }
    if !machine.local
        && (machine.state == "legacy"
            || (machine.state == "ready"
                && needs_accounts_update(&machine.features, &machine.scopes)))
    {
        return Some("Update needed");
    }
    let kind = kind?;
    if let Some(providers) = &machine.providers
        && let Some((_, available)) = providers.iter().find(|(k, _)| k == kind)
        && !available
    {
        return Some("Not installed");
    }
    if kind == "antigravity"
        && machine.state == "ready"
        && !machine.features.is_empty()
        && !machine
            .features
            .iter()
            .any(|f| f == ANTIGRAVITY_ACCOUNTS_FEATURE)
    {
        return Some("Update needed");
    }
    None
}

/// "Add account" plan (v1 `planAdd`): one sign-in per
/// ticked machine; Antigravity always named; a folder
/// only rides a single-machine add.
pub fn plan_add(
    kind: &str,
    name: &str,
    machines: &[SheetMachine],
    directory: Option<String>,
) -> Vec<SignInItem> {
    let label = name.trim();
    machines
        .iter()
        .map(|machine| SignInItem {
            id: format!("{}:{kind}:new", machine.id),
            machine_id: machine.id.clone(),
            machine: machine.name.clone(),
            kind: kind.to_owned(),
            method: "sign_in",
            instance: None,
            own_login: false,
            named: kind == "antigravity",
            name: (!label.is_empty() && kind != "antigravity").then(|| label.to_owned()),
            email: None,
            color: None,
            lender: None,
            directory: if machines.len() == 1 {
                directory.clone()
            } else {
                None
            },
        })
        .collect()
}

/// Agents whose sign-in another machine can lend (v1
/// `LENDABLE_KINDS` / `SHAREABLE_KINDS`): never Claude.
pub const LENDABLE_KINDS: [&str; 2] = ["codex", "omp"];

/// The lender for one account on a target machine (v1
/// `lenderFor`): a usable sharing machine, not the
/// target, holding that email's lendable account.
/// `lendable` is (kind, instance, email) rows.
/// Sharing machine for `lender_for`: (id, name, usable, lendable rows).
pub type SharingMachine<'a> = (
    &'a str,
    &'a str,
    bool,
    &'a [(String, String, Option<String>)],
);

pub fn lender_for(
    kind: &str,
    email: Option<&str>,
    sharing: Option<SharingMachine<'_>>,
    target: &str,
) -> Option<(String, String)> {
    let (machine_id, machine, usable, lendable) = sharing?;
    if !usable || machine_id == target || !LENDABLE_KINDS.contains(&kind) {
        return None;
    }
    let wanted = email?.to_lowercase();
    lendable
        .iter()
        .find(|(k, _, e)| k == kind && e.as_deref().is_some_and(|e| e.to_lowercase() == wanted))
        .map(|(_, account, _)| (machine.to_owned(), account.clone()))
}

/// One "Set up" offer (v1 `new_machine` offer leg,
/// client-computed fallback): the queue items for one
/// target machine, borrowed where a lending machine
/// can lend, else signed in (v1 `planSetup` order:
/// borrows first, no clicks; browser steps last).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountOffer {
    /// Target machine id.
    pub machine_id: String,
    /// Target machine name.
    pub machine: String,
    /// Items `open_account_queue` runs on accept.
    pub items: Vec<SignInItem>,
}

/// Agents an offer can set up (v1 `OFFER_KINDS`).
pub const OFFER_KINDS: [&str; 6] = [
    "claude-code",
    "codex",
    "cursor",
    "antigravity",
    "grok-build",
    "muse",
];

/// Setup offers from per-machine account reads: an
/// account signed in on one machine and missing (no
/// signed-in account of that email) on another online
/// machine is offered there. Unknown is never
/// missing: both machines' lists must have landed,
/// the target must not be paused, and an agent the
/// target reports not installed is skipped (v1
/// `installed`: unknown providers also skip when the
/// target read them; unread providers do not block,
/// the sheet's own blocker names it at start).
/// A lender is a machine holding a `lending` account;
/// its signed-in lendable accounts lend by email
/// (v1 `lenderFor`). Daemon-computed offers, answers
/// (Not now/Never), always-on and terminal-login
/// offers stay owed; this is the new-machine leg.
pub fn account_offers(machines: &[SheetMachine]) -> Vec<AccountOffer> {
    let mut offers = Vec::new();
    for target in machines {
        if !target.online || target.paused || !target.accounts_read {
            continue;
        }
        let mut items: Vec<SignInItem> = Vec::new();
        for source in machines {
            if source.id == target.id || !source.online || source.paused || !source.accounts_read {
                continue;
            }
            let lendable: Vec<(String, String, Option<String>)> = source
                .accounts
                .iter()
                .filter(|a| {
                    a.status == "signed_in"
                        && a.broker_state.as_deref() == Some("lending")
                        && LENDABLE_KINDS.contains(&a.kind.as_str())
                })
                .filter_map(|a| {
                    a.instance
                        .clone()
                        .map(|instance| (a.kind.clone(), instance, a.email.clone()))
                })
                .collect();
            for account in &source.accounts {
                if account.status != "signed_in" || !OFFER_KINDS.contains(&account.kind.as_str()) {
                    continue;
                }
                let Some(email) = account.email.clone() else {
                    continue;
                };
                if let Some(providers) = &target.providers
                    && providers
                        .iter()
                        .any(|(kind, available)| kind == &account.kind && !available)
                {
                    continue;
                }
                let has = target.accounts.iter().any(|a| {
                    a.kind == account.kind
                        && a.status == "signed_in"
                        && a.email
                            .as_deref()
                            .is_some_and(|e| e.eq_ignore_ascii_case(&email))
                });
                if has {
                    continue;
                }
                let lender = lender_for(
                    &account.kind,
                    Some(&email),
                    Some((&source.id, &source.name, true, &lendable)),
                    &target.id,
                );
                let existing = items.iter_mut().find(|item| {
                    item.kind == account.kind
                        && item
                            .email
                            .as_deref()
                            .is_some_and(|e| e.eq_ignore_ascii_case(&email))
                });
                match existing {
                    // A later lending source upgrades a
                    // plain sign-in to a borrow.
                    Some(item) if item.method != "borrow" && lender.is_some() => {
                        item.method = "borrow";
                        item.lender = lender;
                    }
                    Some(_) => {}
                    None => items.push(SignInItem {
                        id: format!(
                            "{}:{}:offer:{}",
                            target.id,
                            account.kind,
                            email.to_lowercase()
                        ),
                        machine_id: target.id.clone(),
                        machine: target.name.clone(),
                        kind: account.kind.clone(),
                        method: if lender.is_some() {
                            "borrow"
                        } else {
                            "sign_in"
                        },
                        instance: None,
                        own_login: false,
                        named: account.kind == "antigravity",
                        name: (!account.name.is_empty() && account.name != email)
                            .then(|| account.name.clone()),
                        email: Some(email),
                        color: account.color.clone(),
                        lender,
                        directory: None,
                    }),
                }
            }
        }
        if items.is_empty() {
            continue;
        }
        items.sort_by(|a, b| {
            (a.method != "borrow", &a.kind, &a.email).cmp(&(
                b.method != "borrow",
                &b.kind,
                &b.email,
            ))
        });
        offers.push(AccountOffer {
            machine_id: target.id.clone(),
            machine: target.name.clone(),
            items,
        });
    }
    offers
}

/// What an update ask came to (v1 `updateLine`).
pub fn update_line(status: &str, machine: &str) -> String {
    match status {
        "waiting" => format!("{machine} updates when its running work finishes."),
        "current" => format!("{machine} has no newer version yet."),
        "unsupported" => format!("Update Koko on {machine} itself."),
        "failed" => format!("Couldn\u{2019}t update {machine}. Try again, or update Koko on it."),
        _ => format!("Updating Koko on {machine}\u{2026}"),
    }
}

/// Open Add account / sign-in sheet (queue over machines).
#[derive(Debug, Clone, PartialEq)]
pub struct AccountSheet {
    /// Picked agent kind (pick step).
    pub kind: Option<String>,
    /// Instance signing in again; direct sheets skip pick.
    pub instance: Option<String>,
    /// The agent's own terminal login (Accounts page).
    pub own_login: bool,
    /// Name typed on the pick step ("" = same as email).
    pub name_value: String,
    /// Display name of the account signing in again.
    pub target_name: Option<String>,
    /// Accounts of this machine as last read (colours,
    /// duplicate names, default) for the finish values.
    pub accounts: Vec<LimitAccount>,
    /// Advanced folder section open (pick step).
    pub advanced_open: bool,
    /// Current sign-in record, once started.
    pub login: Option<AccountLogin>,
    /// Parameters of the current attempt.
    pub params: Option<LoginParams>,
    /// A start call is in flight (one attempt at a time).
    pub starting: bool,
    /// Start/finish failure words, when they didn't land.
    pub failure: Option<String>,
    /// Running sign-in that can't be followed: `ended`
    /// (machine no longer knows it) or `offline`.
    pub lost: Option<&'static str>,
    /// Pasted-code state: idle/sending/wrong/unsent.
    pub code_state: &'static str,
    /// Codes refused so far (field clears on each).
    pub wrong_codes: u32,
    /// Code field shown in plain text.
    pub code_shown: bool,
    /// Problem-detail disclosure open (v1 `useDetails`).
    pub details_open: bool,
    /// A code is on its way: `sent`, or `unsure` when the
    /// connection dropped while sending it.
    pub submitted: Option<&'static str>,
    /// Login id whose browser page was already opened.
    pub opened_id: Option<String>,
    /// Attempt a restart replaced; its cancel stays silent.
    pub replaced_id: Option<String>,
    /// Signed in as someone else: the email to ask about.
    pub other_email: Option<String>,
    /// Finish (save) call in flight.
    pub finish_busy: bool,
    /// Finish failure words; retry saves again.
    pub finish_error: Option<String>,
    /// Login id already settled (finish/done) once.
    pub handled_id: Option<String>,
    /// Saved (or saving): closing leaves it alone.
    pub kept: bool,
    /// Success summary title, once done.
    pub done_title: Option<String>,
    /// Next poll instant (seconds, poll clock).
    pub poll_due: f64,
    /// A poll get is in flight since this instant.
    pub poll_sent_at: Option<f64>,
    /// First unanswered poll instant (offline clock).
    pub silent_since: Option<f64>,
    /// Lost-retry get in flight: pick up or restart.
    pub retry_pickup: bool,
    /// Machines known when the sheet opened (local first).
    pub machines: Vec<SheetMachine>,
    /// This computer's daemon features (handoff leg).
    pub local_features: Vec<String>,
    /// Pick-step machines unticked by hand.
    pub unticked: Vec<String>,
    /// Queue items; empty on the pick step.
    pub queue: Vec<SignInItem>,
    /// Current queue index.
    pub index: usize,
    /// Per-item result words, queue order.
    pub results: Vec<Option<&'static str>>,
    /// Email/name/colour the first sign-in settled on.
    pub settled_email: Option<String>,
    /// Settled name (see above).
    pub settled_name: Option<String>,
    /// Settled colour (see above).
    pub settled_color: Option<String>,
    /// Queue finished: summary paints.
    pub summary: bool,
    /// Current machine must update first (update step).
    pub update_step: bool,
    /// Start deferred until the machine's info lands
    /// (update/handoff decision needs its features).
    pub waiting_machine_info: bool,
    /// Update ask in flight.
    pub update_busy: bool,
    /// Update outcome line, once asked.
    pub update_line: Option<String>,
    /// Borrow in flight / its failure words.
    pub borrow_busy: bool,
    /// Borrow failure (title, body, sign-in-here label).
    pub borrow_error: Option<(String, String, String)>,
    /// Account instance the borrow is binding.
    pub borrow_instance: Option<String>,
    /// The borrow created that instance (discard on fail).
    pub borrow_created: bool,
    /// Stop-borrowing refusal before a sign-in.
    pub unbind_error: Option<String>,
    /// A start is owed once stop-borrowing settles.
    pub pending_start: bool,
    /// Authorize-only handoff for this item.
    pub handoff: bool,
    /// Authorize page opened here, once pressed.
    pub authorizing: Option<String>,
    /// Handoff ask in flight.
    pub handoff_asking: bool,
    /// Login whose redirect this computer catches.
    pub handed_off_id: Option<String>,
    /// When the handoff stall clock started (poll clock).
    pub handoff_wait_since: Option<f64>,
    /// Legacy daemon terminal sign-in id.
    pub legacy_terminal_id: Option<String>,
    /// Older daemon: terminal sign-in, no login record.
    pub legacy: bool,
    /// Shared defaults by kind, when read.
    pub shared_defaults: Vec<(String, String)>,
    /// Shared preferences were read (else no default set).
    pub shared_known: bool,
}

impl AccountSheet {
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn new(kind: Option<String>, instance: Option<String>, own_login: bool) -> Self {
        Self {
            kind,
            instance,
            own_login,
            name_value: String::new(),
            target_name: None,
            accounts: Vec::new(),
            advanced_open: false,
            login: None,
            params: None,
            starting: false,
            failure: None,
            lost: None,
            code_state: "idle",
            wrong_codes: 0,
            code_shown: false,
            details_open: false,
            submitted: None,
            opened_id: None,
            replaced_id: None,
            other_email: None,
            finish_busy: false,
            finish_error: None,
            handled_id: None,
            kept: false,
            done_title: None,
            poll_due: 0.0,
            poll_sent_at: None,
            silent_since: None,
            retry_pickup: false,
            machines: Vec::new(),
            local_features: Vec::new(),
            unticked: Vec::new(),
            queue: Vec::new(),
            index: 0,
            results: Vec::new(),
            settled_email: None,
            settled_name: None,
            settled_color: None,
            summary: false,
            update_step: false,
            waiting_machine_info: false,
            update_busy: false,
            update_line: None,
            borrow_busy: false,
            borrow_error: None,
            borrow_instance: None,
            borrow_created: false,
            unbind_error: None,
            pending_start: false,
            handoff: false,
            authorizing: None,
            handoff_asking: false,
            handed_off_id: None,
            handoff_wait_since: None,
            legacy_terminal_id: None,
            legacy: false,
            shared_defaults: Vec::new(),
            shared_known: false,
        }
    }

    /// Direct sheets (re-sign-in / own login) skip pick.
    pub fn direct(&self) -> bool {
        self.instance.is_some() || self.own_login
    }

    /// The agent's own login: nothing to name or finish.
    pub fn own(&self) -> bool {
        self.own_login
            || self.instance.as_deref() == Some("default")
            || self.kind.as_deref() == Some("grok-build")
    }

    /// Signing an existing named account in again.
    pub fn reauth(&self) -> bool {
        self.instance
            .as_deref()
            .is_some_and(|instance| instance != "default")
    }

    /// Current queue item, filled with what earlier
    /// machines settled (v1 `resolvedItem`).
    pub fn item(&self) -> Option<SignInItem> {
        let mut item = self.queue.get(self.index)?.clone();
        if item.email.is_none() {
            item.email.clone_from(&self.settled_email);
        }
        if item.name.is_none() {
            item.name.clone_from(&self.settled_name);
        }
        if item.color.is_none() {
            item.color.clone_from(&self.settled_color);
        }
        Some(item)
    }

    /// Target machine row for the current item.
    pub fn machine(&self) -> Option<&SheetMachine> {
        let item = self.queue.get(self.index)?;
        self.machines.iter().find(|m| m.id == item.machine_id)
    }

    /// Current item targets another machine.
    pub fn remote(&self) -> bool {
        self.machine().is_some_and(|m| !m.local)
            || self
                .queue
                .get(self.index)
                .is_some_and(|item| item.machine_id != "local")
                && self.machine().is_none()
    }

    /// Machine id calls route to; `None` = this computer.
    pub fn target_machine(&self) -> Option<String> {
        let item = self.queue.get(self.index)?;
        if self.machine().is_some_and(|m| m.local) || item.machine_id == "local" {
            None
        } else {
            Some(item.machine_id.clone())
        }
    }

    /// " on {machine}" suffix, empty here (v1).
    pub fn on_machine(&self) -> String {
        match self.queue.get(self.index) {
            Some(item) if self.remote() => format!(" on {}", item.machine),
            _ => String::new(),
        }
    }

    /// Several machines can be ticked (pick step).
    pub fn several(&self) -> bool {
        self.machines.len() > 1
    }
}

// ---------------------------------------------------------------- queued follow-ups
//
// v1 composer tray queued section (ComposerTray.tsx at
// a29d4c6, incl. 0bd4050 hover Steer): `queue.list`
// rows for the open thread, hold from `holds`, blocked
// reasons from `blocked`. Subagent/task/helper tray
// sections are pre-existing owed surfaces, not this lane.

/// One queued follow-up (v1 `QueuedMessage`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedItem {
    /// Message id.
    pub id: String,
    /// Owning thread.
    pub thread_id: String,
    /// `UserMessage` JSON, verbatim for steer/update.
    pub message: String,
    /// Paused on its own (dispatch skips it).
    pub paused: bool,
    /// Held reason from `queue.list` `blocked`.
    pub blocked_reason: Option<String>,
}

/// A fresh queued edit waiting on its daemon hold
/// (v1 `editQueuedItem`'s awaited `holdQueuedEdit`):
/// the edit opens only once the hold confirms, so
/// the row cannot dispatch half-edited. The draft
/// snapshot is v1's draft token: words typed while
/// the hold lands are a newer draft, and stashing
/// the stale copy would lose them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQueuedEdit {
    /// Owning thread.
    pub thread_id: String,
    /// Queued message id.
    pub id: String,
    /// `UserMessage` JSON to load once held.
    pub message: String,
    /// Draft text when Edit was pressed.
    pub draft_text: String,
    /// Attachment chip keys when Edit was pressed.
    pub draft_keys: Vec<u64>,
}

/// Whole-queue pause (v1 `QueueHold`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueHold {
    /// Turn whose settlement paused the queue.
    pub turn_id: String,
    /// stopped / failed / usage_limit.
    pub reason: String,
}

/// Agents whose running turn accepts steering (v1
/// 7d6028d `STEERABLE`); others only queue.
pub fn can_steer(kind: &str) -> bool {
    matches!(
        kind,
        "claude-code" | "codex" | "cursor" | "pi" | "omp" | "antigravity" | "grok-build" | "muse"
    )
}

/// Daemon feature: a Pal chat's queued message is handed
/// into the running turn by the daemon itself, so the
/// client offers no Steer for it (v1 9f61367
/// `PAL_QUEUE_JOIN_FEATURE`, a daemon feature, not a
/// network one). An older kokod (remote `KOKO_URL`
/// override) does not list it; Pal rows then keep the
/// ordinary Steer affordance.
pub const PAL_QUEUE_JOIN_FEATURE: &str = "pals.queue.join.v1";

/// Whether `daemon.info.features` carries queue-join
/// (v1 `supportsPalJoin`).
pub fn supports_pal_join(features: &[String]) -> bool {
    features.iter().any(|f| f == PAL_QUEUE_JOIN_FEATURE)
}

/// Cursor and Grok confirm a steer later, so the daemon
/// leaves their Pal messages queued (v1 `CONFIRMS_LATER`).
const CONFIRMS_LATER: [&str; 2] = ["cursor", "grok-build"];

/// `version` at least `floor`, dotted numeric compare
/// (v1 `versionAtLeast`): missing parts read as 0, a
/// non-numeric part reads as 0.
fn version_at_least(version: &str, floor: &str) -> bool {
    let parts = |v: &str| {
        v.split('.')
            .map(|part| {
                part.trim_start_matches(|c: char| !c.is_ascii_digit())
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect::<String>()
                    .parse::<u64>()
                    .unwrap_or(0)
            })
            .collect::<Vec<_>>()
    };
    let (have, want) = (parts(version), parts(floor));
    for i in 0..have.len().max(want.len()) {
        match have
            .get(i)
            .copied()
            .unwrap_or(0)
            .cmp(&want.get(i).copied().unwrap_or(0))
        {
            std::cmp::Ordering::Greater => return true,
            std::cmp::Ordering::Less => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    true
}

/// Why a message queued in a Pal chat is waiting, or
/// `None` when nothing needs saying: it is about to join
/// the running turn, or no turn is running (v1 9f61367
/// `palQueueNote`). `status` is the thread's wire status,
/// `version` the installed agent's (Antigravity takes
/// input mid-turn from 1.5).
pub fn pal_queue_note(
    name: &str,
    status: &str,
    kind: &str,
    version: Option<&str>,
) -> Option<String> {
    let who = if name.is_empty() { "your Pal" } else { name };
    if status == "awaiting-approval" {
        return Some(format!("Answer above and {who} reads this"));
    }
    if status != "running" {
        return None;
    }
    let too_old = kind == "antigravity"
        && version.is_some_and(|v| !v.is_empty() && !version_at_least(v, "1.5.0"));
    let joins = can_steer(kind) && !CONFIRMS_LATER.contains(&kind) && !too_old;
    (!joins).then(|| format!("{who} reads this next"))
}

/// "3 queued" / "3 queued \u{b7} 1 paused" / "3 queued
/// \u{b7} paused" (v1 `queuedSummary`).
pub fn queued_summary(count: usize, paused: usize, hold: Option<&QueueHold>) -> String {
    if count > 0 && (hold.is_some() || paused >= count) {
        format!("{count} queued \u{b7} paused")
    } else if paused > 0 {
        format!("{count} queued \u{b7} {paused} paused")
    } else {
        format!("{count} queued")
    }
}

/// Short hold label (v1 `queueHoldLabel`).
pub fn queue_hold_label(reason: &str) -> &'static str {
    match reason {
        "stopped" => "Paused \u{b7} turn stopped",
        "failed" => "Paused \u{b7} turn failed",
        "usage_limit" => "Paused \u{b7} usage limit",
        _ => "Paused",
    }
}

/// One plain line of markdown (v1 `plainLine`): first
/// non-fence line, links/images read as their text,
/// leading markers and emphasis stripped, capped at
/// `limit` graphemes at a word edge past 65% of the cap.
fn plain_line(text: &str, limit: usize) -> String {
    let source: String = text.chars().take(2048).collect();
    let first = source
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("```"))
        .unwrap_or("");
    // `![alt](url)` / `[text](url)` read as their text.
    let mut linked = String::new();
    let mut rest = first;
    loop {
        let Some(open) = rest.find('[') else {
            linked.push_str(rest);
            break;
        };
        let Some(close) = rest[open..].find("](") else {
            linked.push_str(rest);
            break;
        };
        let after = &rest[open + close + 2..];
        let Some(end) = after.find(')') else {
            linked.push_str(rest);
            break;
        };
        linked.push_str(rest[..open].trim_end_matches('!'));
        linked.push_str(&rest[open + 1..open + close]);
        rest = &after[end + 1..];
    }
    let stripped = linked.trim_start_matches(['#', '>', '-', '*', '+', ' ']);
    let plain = stripped
        .replace(['*', '`', '~'], "")
        .split_whitespace()
        .map(|word| word.trim_matches('_'))
        .collect::<Vec<_>>()
        .join(" ");
    if !crate::text::exceeds_graphemes(&plain, limit) {
        return plain;
    }
    let prefix = crate::text::grapheme_prefix(&plain, limit);
    let cut = match prefix.rfind(' ') {
        Some(space) if crate::text::exceeds_graphemes(&prefix[..space], limit * 13 / 20) => {
            &prefix[..space]
        }
        _ => prefix,
    };
    format!("{}\u{2026}", cut.trim_end())
}

/// A file path for a one-line row (v1 `fileLabel`):
/// short paths read whole; a long one keeps its folder
/// and file name, since end truncation would cut the
/// name that tells rows apart.
fn queued_file_label(path: &str) -> String {
    if path.chars().count() <= 32 {
        return format!("@{path}");
    }
    let segments: Vec<&str> = path.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
    if segments.is_empty() {
        return format!("@\u{2026}/{path}");
    }
    let tail = segments[segments.len().saturating_sub(2)..].join("/");
    if tail.chars().count() <= 30 {
        format!("@\u{2026}/{tail}")
    } else {
        format!("@\u{2026}/{}", segments.last().copied().unwrap_or(path))
    }
}

/// Row preview (v1 `queuedPreview`): a structured
/// update (relayed thread message, delegated-results
/// batch, Koko's own system row) reads from its parts
/// (`Question from Review sign-in`, `Results from 2
/// agents`); a prompt shows its words with mention
/// labels as the detail, else part labels, else
/// Image/N images, else the generic line. Returns
/// (text, detail, image_count, images_only, update).
pub fn queued_preview(message_json: &str) -> (String, Option<String>, usize, bool, bool) {
    let value: Value = serde_json::from_str(message_json).unwrap_or(Value::Null);
    let parts = value
        .get("parts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let image_count = parts
        .iter()
        .filter(|part| match part.get("type").and_then(Value::as_str) {
            Some("image") => true,
            Some("attachment") => part
                .get("media_type")
                .and_then(Value::as_str)
                .is_some_and(|media| media.starts_with("image/")),
            _ => false,
        })
        .count();
    // Structured arm first (v1 `structuredMessageSummary`
    // + detail): the row names who/what it is, never the
    // raw body words the message also carries.
    let part_of = |kind: &str| {
        parts
            .iter()
            .find(|part| part.get("type").and_then(Value::as_str) == Some(kind))
    };
    if let Some(inbound) = part_of("thread_message") {
        let purpose = match inbound.get("purpose").and_then(Value::as_str) {
            Some("task") => "Task",
            Some("question") => "Question",
            Some("reply") => "Reply",
            Some("warning") => "Warning",
            _ => "Message",
        };
        // `from_thread_id` absent: Koko itself sent it.
        let sender = match inbound.get("from_thread_id").and_then(Value::as_str) {
            None | Some("") => "Koko".to_owned(),
            Some(_) => {
                let title = inbound
                    .get("from_title")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                if title.is_empty() {
                    "Another thread".to_owned()
                } else {
                    title.to_owned()
                }
            }
        };
        let detail = plain_line(
            inbound.get("body").and_then(Value::as_str).unwrap_or(""),
            200,
        );
        return (
            format!("{purpose} from {sender}"),
            (!detail.is_empty()).then_some(detail),
            image_count,
            false,
            true,
        );
    }
    if let Some(results) = part_of("agent_results") {
        let items = results
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // v1 `structuredMessageBody`: one line per agent,
        // `Title: Done \u{2014} preview`; the preview is
        // `resultPreview` (error leads a failed/interrupted
        // child, a named terminal reason leads both, so a
        // quota-exhausted delegate says so, not just its
        // title).
        let detail = items
            .iter()
            .map(|item| {
                let word = match item.get("status").and_then(Value::as_str) {
                    Some("running") => "Working",
                    Some("failed") => "Failed",
                    Some("cancelled") => "Stopped",
                    Some("interrupted") => "Interrupted",
                    _ => "Done",
                };
                let label = match item.get("terminal_reason").and_then(Value::as_str) {
                    Some("model_unavailable") => "Model unavailable",
                    Some("quota_exhausted") => "Quota exhausted",
                    _ => "",
                };
                let text = |key: &str| item.get(key).and_then(Value::as_str).unwrap_or("");
                let preview = if matches!(word, "Failed" | "Interrupted") || !label.is_empty() {
                    let error = plain_line(text("error"), 100);
                    if !label.is_empty()
                        && !error.is_empty()
                        && !error.to_lowercase().contains(&label.to_lowercase())
                    {
                        plain_line(&format!("{label}: {error}"), 100)
                    } else if !error.is_empty() {
                        error
                    } else {
                        label.to_owned()
                    }
                } else {
                    let result = plain_line(text("result"), 100);
                    if result.is_empty() {
                        plain_line(text("error"), 100)
                    } else {
                        result
                    }
                };
                let title = text("title");
                if preview.is_empty() {
                    format!("{title}: {word}")
                } else {
                    format!("{title}: {word} \u{2014} {preview}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        return (
            if items.len() == 1 {
                "Result from 1 agent".to_owned()
            } else {
                format!("Results from {} agents", items.len())
            },
            (!detail.is_empty()).then_some(detail),
            image_count,
            false,
            true,
        );
    }
    if let Some(system) = part_of("system_row") {
        return (
            system
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            None,
            image_count,
            false,
            true,
        );
    }
    let mut images = 0_usize;
    let mut words: Vec<&str> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for part in &parts {
        match part.get("type").and_then(Value::as_str).unwrap_or("") {
            "text" => {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    words.push(text);
                }
            }
            "image" => images += 1,
            "attachment" => {
                let media = part.get("media_type").and_then(Value::as_str).unwrap_or("");
                if media.starts_with("image/") {
                    images += 1;
                } else if let Some(name) = part.get("name").and_then(Value::as_str) {
                    labels.push(name.to_owned());
                }
            }
            "file_mention" => {
                if let Some(path) = part.get("path").and_then(Value::as_str) {
                    labels.push(queued_file_label(path));
                }
            }
            "skill" => {
                if let Some(name) = part.get("name").and_then(Value::as_str) {
                    labels.push(format!("${name}"));
                }
            }
            "mention" => {
                if let Some(name) = part
                    .get("display_name")
                    .or_else(|| part.get("name"))
                    .and_then(Value::as_str)
                {
                    labels.push(format!("@{name}"));
                }
            }
            "thread_reference" => {
                if let Some(title) = part.get("title").and_then(Value::as_str) {
                    labels.push(format!("@{title}"));
                }
            }
            "pull_request_reference" => {
                let number = part.get("number").and_then(Value::as_u64).unwrap_or(0);
                let title = part.get("title").and_then(Value::as_str).unwrap_or("");
                labels.push(format!("#{number} {title}"));
            }
            _ => {}
        }
    }
    let text = words.join(" ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !text.is_empty() {
        let detail = (!labels.is_empty()).then(|| labels.join(" "));
        return (text, detail, images, false, false);
    }
    if !labels.is_empty() {
        return (labels.join(" "), None, images, false, false);
    }
    if images > 0 {
        return (
            if images == 1 {
                "Image".to_owned()
            } else {
                format!("{images} images")
            },
            None,
            images,
            true,
            false,
        );
    }
    ("Queued follow-up".to_owned(), None, 0, false, false)
}

/// Parts of a queued message JSON (empty when the
/// shape is not a message, as the preview reads it).
fn queued_parts(message_json: &str) -> Vec<Value> {
    let value: Value = serde_json::from_str(message_json).unwrap_or(Value::Null);
    value
        .get("parts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Whether a queued row may fold into a neighbor (v1
/// `isMergeableQueued`): a relayed thread message, a
/// delegated-results batch, or a Koko-added row carries
/// delivery semantics of its own; the daemon refuses
/// the same sources.
fn is_mergeable_queued(item: &QueuedItem) -> bool {
    !queued_parts(&item.message).iter().any(|part| {
        matches!(
            part.get("type").and_then(Value::as_str),
            Some("thread_message" | "agent_results" | "system_row")
        )
    })
}

/// Whether `id` can merge into the follow-up before it
/// (v1 `canMergeQueued`): rows whose paused states
/// differ never merge — a merge must not unpause a
/// paused follow-up or pause an unpaused one.
pub fn can_merge_queued(items: &[QueuedItem], id: &str) -> bool {
    let Some(at) = items.iter().position(|item| item.id == id) else {
        return false;
    };
    at > 0
        && items[at - 1].paused == items[at].paused
        && is_mergeable_queued(&items[at - 1])
        && is_mergeable_queued(&items[at])
}

/// One line naming a part in a confirmed merge order
/// (v1 `partLabel`).
fn merge_part_label(part: &Value) -> Option<String> {
    match part.get("type").and_then(Value::as_str)? {
        "text" => {
            let line = part.get("text")?.as_str()?.trim().lines().next()?.trim();
            if line.is_empty() {
                return None;
            }
            // v1 truncates at 60 graphemes: 57 + ellipsis,
            // a joined emoji at the cut stays whole.
            let shown: String = if crate::text::exceeds_graphemes(line, 60) {
                format!("{}\u{2026}", crate::text::grapheme_prefix(line, 57))
            } else {
                line.to_owned()
            };
            Some(format!("Text: {shown}"))
        }
        "attachment" => {
            let name = part.get("name").and_then(Value::as_str).unwrap_or("");
            let media = part.get("media_type").and_then(Value::as_str).unwrap_or("");
            Some(if media.starts_with("image/") {
                format!("Image: {name}")
            } else {
                format!("File: {name}")
            })
        }
        "image" | "media" => Some("Image".to_owned()),
        "file_mention" => Some(format!(
            "File: {}",
            part.get("path").and_then(Value::as_str).unwrap_or("")
        )),
        _ => None,
    }
}

/// The order a merge will send in, when the person must
/// confirm it first (v1 `mergeConfirmation`): editing
/// the merged message would change which paragraph an
/// attachment belongs to — an attachment sits before
/// text in its own message, or the later message opens
/// with an attachment over the first message's text.
/// `None` when attachments keep their paragraph either
/// way. Labels name body, images, and files in the
/// exact order the daemon will keep.
pub fn merge_confirmation(items: &[QueuedItem], id: &str) -> Option<Vec<String>> {
    let at = items.iter().position(|item| item.id == id)?;
    if at == 0 {
        return None;
    }
    let first = queued_parts(&items[at - 1].message);
    let second = queued_parts(&items[at].message);
    let is_attachment = |part: &Value| {
        matches!(
            part.get("type").and_then(Value::as_str),
            Some("attachment" | "image" | "media")
        )
    };
    let has_text = |parts: &[Value]| {
        parts.iter().any(|part| {
            part.get("type").and_then(Value::as_str) == Some("text")
                && part
                    .get("text")
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.trim().is_empty())
        })
    };
    let interleaved = |parts: &[Value]| {
        parts
            .iter()
            .enumerate()
            .any(|(index, part)| is_attachment(part) && has_text(&parts[index + 1..]))
    };
    let opens_with_attachment = second.first().is_some_and(is_attachment) && has_text(&first);
    if !interleaved(&first) && !interleaved(&second) && !opens_with_attachment {
        return None;
    }
    let order: Vec<String> = first
        .iter()
        .chain(second.iter())
        .filter_map(merge_part_label)
        .collect();
    (!order.is_empty()).then_some(order)
}

/// Open merge-confirmation dialog (v1 QueuedRow
/// `confirming`/`merging`): the row asking to fold
/// into the one before it, busy while `queue.merge`
/// is in flight (Cancel/Escape held, as v1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueMergeConfirm {
    /// Row that would fold into its predecessor.
    pub id: String,
    /// Merge call in flight.
    pub busy: bool,
}

/// First inline image's base64 data (v1
/// `queuedPreview.images[0]`, the row thumbnail
/// source). Image attachments carry no bytes here, so
/// they yield `None` and the row paints v1's
/// paperclip trailing instead.
pub fn queued_thumb_data(message_json: &str) -> Option<String> {
    let value: Value = serde_json::from_str(message_json).ok()?;
    value.get("parts")?.as_array()?.iter().find_map(|part| {
        (part.get("type").and_then(Value::as_str) == Some("image"))
            .then(|| part.get("data").and_then(Value::as_str))
            .flatten()
            .filter(|data| !data.is_empty())
            .map(str::to_owned)
    })
}

/// One attachment a queued edit seeds back into the
/// composer (v1 `AttachmentSeed`, borrowed: the upload
/// is the queued row's, removing the chip drops only
/// the reference).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedSeed {
    pub asset_id: String,
    pub name: String,
    pub media_type: String,
    pub size: u64,
}

/// A queued message as an editable draft (v1
/// `partsToDraft`): text concatenates, file mentions
/// and skills return as their `@path` / `$name` words,
/// attachments seed chips (deduped by asset). `None`
/// when a part cannot round-trip here yet — inline
/// image/media bytes (v1 re-uploads them) and
/// mention/thread/pull references (v1 rebuilds them
/// from completion references rune does not model) —
/// so editing refuses instead of silently dropping
/// the part on save. Unknown parts drop, as in v1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedDraft {
    pub text: String,
    pub attachments: Vec<QueuedSeed>,
}

pub fn queued_draft(message_json: &str) -> Option<QueuedDraft> {
    let value: Value = serde_json::from_str(message_json).ok()?;
    let parts = value.get("parts")?.as_array()?;
    let mut draft = QueuedDraft {
        text: String::new(),
        attachments: Vec::new(),
    };
    for part in parts {
        match part.get("type").and_then(Value::as_str) {
            Some("text") => {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    draft.text.push_str(text);
                }
            }
            Some("file_mention") => {
                if let Some(path) = part.get("path").and_then(Value::as_str) {
                    draft.text.push('@');
                    draft.text.push_str(path);
                }
            }
            Some("skill") => {
                if let Some(name) = part.get("name").and_then(Value::as_str) {
                    draft.text.push('$');
                    draft.text.push_str(name);
                }
            }
            Some("attachment") => {
                let seed = QueuedSeed {
                    asset_id: opt_str(part, "asset_id")?,
                    name: opt_str(part, "name").unwrap_or_default(),
                    media_type: opt_str(part, "media_type").unwrap_or_default(),
                    size: part.get("size").and_then(Value::as_u64).unwrap_or(0),
                };
                if !draft
                    .attachments
                    .iter()
                    .any(|held| held.asset_id == seed.asset_id)
                {
                    draft.attachments.push(seed);
                }
            }
            Some("image" | "media" | "mention" | "thread_reference" | "pull_request_reference") => {
                return None;
            }
            _ => {}
        }
    }
    Some(draft)
}

/// Parses `queue.list` for one thread: (rows, hold).
pub fn parse_queue(value: &Value, thread_id: &str) -> (Vec<QueuedItem>, Option<QueueHold>) {
    let blocked: Vec<(String, String)> = value
        .get("blocked")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        opt_str(row, "message_id")?,
                        opt_str(row, "reason").unwrap_or_default(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let rows = value
        .get("messages")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| opt_str(row, "thread_id").as_deref() == Some(thread_id))
                .filter_map(|row| {
                    let id = opt_str(row, "id")?;
                    Some(QueuedItem {
                        blocked_reason: blocked
                            .iter()
                            .find(|(mid, _)| *mid == id)
                            .map(|(_, reason)| reason.clone()),
                        id,
                        thread_id: thread_id.to_owned(),
                        message: row
                            .get("message")
                            .map_or_else(|| "{}".to_owned(), Value::to_string),
                        paused: row.get("paused").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let hold = value
        .get("holds")
        .and_then(Value::as_array)
        .and_then(|holds| {
            holds
                .iter()
                .find(|h| opt_str(h, "thread_id").as_deref() == Some(thread_id))
        })
        .map(|h| QueueHold {
            turn_id: opt_str(h, "turn_id").unwrap_or_default(),
            reason: opt_str(h, "reason").unwrap_or_default(),
        });
    (rows, hold)
}

/// Settings document carried through a pricing save;
/// debug-redacted (the document is the daemon's whole
/// settings, never a log line).
#[derive(Clone, PartialEq)]
pub struct DocValue(pub Value);

impl std::fmt::Debug for DocValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocValue(..)")
    }
}

/// Custom per-model price, USD per million tokens
/// (v1 `ModelPrice`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPrice {
    /// Model id.
    pub model: String,
    /// Input price per million.
    pub input_per_million: f64,
    /// Output price per million.
    pub output_per_million: f64,
    /// Cache-read price; absent = input price.
    pub cache_read_per_million: Option<f64>,
    /// Cache-write price; absent = input price.
    pub cache_write_per_million: Option<f64>,
    /// One-hour cache-write price; absent = cache-write
    /// price (v1 d80a6a2).
    pub cache_write_1h_per_million: Option<f64>,
}

/// Count one model id toward another (v1 `ModelMapping`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelMapping {
    /// Model id as reported.
    pub from: String,
    /// Model id it counts as.
    pub to: String,
}

/// One configured quota source as the daemon returns it;
/// the bearer itself is never returned (v1
/// `QuotaSourceView`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaSourceView {
    /// Source id.
    pub id: String,
    /// Source name.
    pub name: String,
    /// Endpoint URL.
    pub url: String,
    /// Provider kind it feeds.
    pub provider: String,
    /// Bound account instance, when named.
    pub instance: Option<String>,
    /// A bearer is stored daemon-side.
    pub has_bearer: bool,
}

/// One quota source on its way to
/// `usage.quota_sources.set` (v1 `QuotaSourceInput`):
/// absent bearer keeps the stored one, empty clears it.
/// Debug redacts the bearer.
#[derive(Clone, PartialEq, Eq)]
pub struct QuotaSourceInput {
    /// Existing id; absent for a new source.
    pub id: Option<String>,
    /// Source name.
    pub name: String,
    /// Endpoint URL.
    pub url: String,
    /// Provider kind it feeds.
    pub provider: String,
    /// Bound account instance, when named.
    pub instance: Option<String>,
    /// Bearer to store/clear; absent keeps stored.
    pub bearer: Option<String>,
}

impl std::fmt::Debug for QuotaSourceInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuotaSourceInput")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("provider", &self.provider)
            .field("bearer", &self.bearer.as_ref().map(|_| ".."))
            .finish_non_exhaustive()
    }
}

impl From<&QuotaSourceView> for QuotaSourceInput {
    fn from(source: &QuotaSourceView) -> Self {
        Self {
            id: Some(source.id.clone()),
            name: source.name.clone(),
            url: source.url.clone(),
            provider: source.provider.clone(),
            instance: source.instance.clone(),
            bearer: None,
        }
    }
}

/// Bearer edit field, debug-redacted: the typed value
/// goes to the daemon and nowhere else.
#[derive(Default, Clone, PartialEq)]
pub struct BearerEdit(pub TextEdit);

impl std::fmt::Debug for BearerEdit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BearerEdit(..)")
    }
}

/// Price field parse (v1 `numeric` + `parsePrice`):
/// digits and dots only, finite, non-negative.
pub fn parse_price(value: &str) -> Option<f64> {
    if value.trim().is_empty() {
        return None;
    }
    let filtered: String = value
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    filtered
        .parse::<f64>()
        .ok()
        .filter(|price| price.is_finite() && *price >= 0.0)
}

/// Prices/mappings out of a settings document
/// (`usage.model_prices` / `model_mappings`).
pub fn parse_pricing(doc: &Value) -> (Vec<ModelPrice>, Vec<ModelMapping>) {
    let usage = doc.get("usage");
    let prices = usage
        .and_then(|usage| usage.get("model_prices"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(ModelPrice {
                        model: opt_str(row, "model")?,
                        input_per_million: row.get("input_per_million")?.as_f64()?,
                        output_per_million: row.get("output_per_million")?.as_f64()?,
                        cache_read_per_million: row
                            .get("cache_read_per_million")
                            .and_then(Value::as_f64),
                        cache_write_per_million: row
                            .get("cache_write_per_million")
                            .and_then(Value::as_f64),
                        cache_write_1h_per_million: row
                            .get("cache_write_1h_per_million")
                            .and_then(Value::as_f64),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let mappings = usage
        .and_then(|usage| usage.get("model_mappings"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(ModelMapping {
                        from: opt_str(row, "from")?,
                        to: opt_str(row, "to")?,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    (prices, mappings)
}

/// `usage.quota_sources.get` result: sources + health.
pub fn parse_quota_sources(value: &Value) -> Option<(Vec<QuotaSourceView>, Vec<QuotaSource>)> {
    let sources = value.get("sources")?.as_array()?;
    Some((
        sources
            .iter()
            .filter_map(|row| {
                Some(QuotaSourceView {
                    id: opt_str(row, "id")?,
                    name: opt_str(row, "name").unwrap_or_default(),
                    url: opt_str(row, "url").unwrap_or_default(),
                    provider: opt_str(row, "provider").unwrap_or_default(),
                    instance: opt_str(row, "instance"),
                    has_bearer: row
                        .get("has_bearer")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                })
            })
            .collect(),
        value
            .get("status")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| QuotaSource {
                        id: opt_str(row, "id").unwrap_or_default(),
                        name: opt_str(row, "name").unwrap_or_default(),
                        provider: opt_str(row, "provider").unwrap_or_default(),
                        ok: row.get("ok").and_then(Value::as_bool).unwrap_or(false),
                        error: opt_str(row, "error"),
                        updated_at: opt_str(row, "updated_at"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    ))
}

// ---------------------------------------------------------------- wire calls

/// One lane-C daemon call. Settled via
/// `daemon::Event::Feature`; offline settles named in poll.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// `threads.aside {thread_id, question}` (`/btw`).
    Aside {
        /// Card id to settle.
        card: u64,
        /// Thread asked from.
        thread_id: String,
        /// Question.
        question: String,
    },
    /// `git.branches {project_id}` for the composer
    /// branch-resume notice (v1 `BranchNotice`): the
    /// daemon arm applies the negative-cache rule, so
    /// the settle carries `current` or keeps the stale
    /// branch on a transient failure.
    BranchCurrent {
        /// Own project whose checkout is read.
        project_id: String,
    },
    /// `threads.goal.get {thread_id}`.
    GoalGet {
        /// Thread whose goal loads.
        thread_id: String,
    },
    /// `threads.goal.set {thread_id, text, paused?,
    /// expected_revision}`.
    GoalSet {
        /// Thread whose goal saves.
        thread_id: String,
        /// Goal text.
        text: String,
        /// Pause/resume when `Some`.
        paused: Option<bool>,
        /// Revision the edit was based on.
        expected_revision: i64,
    },
    /// `threads.goal.clear {thread_id, expected_revision}`.
    GoalClear {
        /// Thread whose goal clears.
        thread_id: String,
        /// Revision the clear was based on.
        expected_revision: i64,
    },
    /// `usage.summary {since?, group_by, pooled,
    /// split_by_provider, api_equivalent}`.
    Usage {
        /// Period index into `USAGE_PERIODS`.
        period: usize,
        /// Group index into `USAGE_GROUPS`.
        group: usize,
        /// `since` bound, omitted for all time.
        since: Option<String>,
        /// Timeline fetch for the activity chart (v1 second
        /// call): `day_hour` for 24h, else `day`.
        timeline: bool,
    },
    /// `usage.summary` for the Profile tiles/calendar
    /// (v1 UsageProfile): `project`/`model` breakdowns
    /// for the period, or `day_hour` over 26 weeks
    /// (`offset_minutes` set only for the calendar).
    UsageProfile {
        /// Wire `group_by`.
        group_by: &'static str,
        /// `since` bound, omitted for all time.
        since: Option<String>,
        /// Minutes east of UTC (calendar only).
        offset_minutes: Option<i64>,
    },
    /// `usage.summary {group_by: day_hour, since,
    /// utc_offset_minutes}` for Active hours (v1).
    UsageHours {
        /// Cached-window lower bound (local Monday).
        since: String,
        /// Minutes east of UTC on this machine.
        offset_minutes: i64,
    },
    /// `usage.limits {cached, all_accounts, pooled,
    /// refresh?, untracked_providers}` (+ accounts list
    /// sequenced by the client).
    Limits {
        /// Re-read every provider now (v1 Refresh).
        refresh: bool,
        /// Untracked providers the daemon folds out.
        untracked: Vec<String>,
        /// Defaults epoch when queued (#2442): a read
        /// started before a saved default landed must
        /// not revert it in the card summaries.
        at_defaults: u64,
    },
    /// `settings.get {}` for the pricing dialog (v1 reads
    /// the document fresh on open).
    PricingLoad,
    /// `settings.update {settings, base}` saving prices +
    /// mappings into `usage` (v1 PricingDialog save).
    PricingSave {
        /// Edited document.
        settings: DocValue,
        /// Document it was edited from.
        base: DocValue,
    },
    /// `usage.quota_sources.get {}` (v1 dialog load).
    QuotaLoad,
    /// `usage.quota_sources.set {sources}` (v1 saveAll:
    /// the whole list, every save).
    QuotaSave {
        /// Full source list after the edit.
        sources: Vec<QuotaSourceInput>,
    },
    /// `usage.reset_credit.redeem {provider:{kind,instance},
    /// window, confirm:true}` (v1 RedeemDialog; spends one
    /// banked credit, cannot be undone).
    RedeemReset {
        /// Provider kind of the card.
        provider: String,
        /// Account instance (`default` when unset, v1).
        instance: String,
        /// Window name chosen in the dialog.
        window: String,
    },
    /// `queue.list {thread_id}` for the open thread.
    QueueList {
        /// Thread whose queue loads.
        thread_id: String,
    },
    /// `queue.remove {thread_id, id}`.
    QueueRemove {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
    },
    /// `queue.move {thread_id, id, anchor_id}`.
    QueueMove {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Neighbor it crosses.
        anchor_id: String,
    },
    /// `queue.merge {thread_id, id, into_id}`.
    QueueMerge {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Previous follow-up it folds into.
        into_id: String,
    },
    /// `queue.set_paused {thread_id, id, paused}`.
    QueueSetPaused {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// New paused state.
        paused: bool,
    },
    /// `queue.resume {thread_id, turn_id}`.
    QueueResume {
        /// Owning thread.
        thread_id: String,
        /// Hold acknowledgement key.
        turn_id: String,
    },
    /// `queue.update` one edited follow-up in place.
    QueueUpdate {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Replacement `UserMessage` JSON.
        message: String,
    },
    /// `queue.edit_lock {thread_id, id, session_id}`:
    /// hold one queued follow-up against dispatch
    /// while it is edited (v1 `queuedEditHold.ts`).
    QueueEditLock {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Hold session id.
        session_id: String,
    },
    /// `queue.edit_unlock` with the confirmed
    /// receipt; resent unlock-only until it lands.
    QueueEditUnlock {
        /// Confirmed hold receipt.
        receipt: crate::queued_edit_hold::Receipt,
    },
    /// Steer one queued follow-up now: `queue.remove`
    /// then `threads.steer`, sequenced by the client
    /// (v1 `steerQueued`).
    QueueSteer {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// `UserMessage` JSON to steer with.
        message: String,
    },
    /// Migrate: `threads.get` the original (its provider,
    /// permission, model, effort, title and transcript,
    /// v1 migrateThread reads the thread itself, never
    /// the selection), `threads.create` seeded in the
    /// target project, then optionally `threads.archive`
    /// the original.
    Migrate {
        /// Original thread id.
        thread_id: String,
        /// Machine owning the thread; `None` = local
        /// daemon. The sequenced get/create/archive
        /// routes there (v1 `rpc({thread})`), and
        /// `project_id` is that machine's own id for
        /// the target (v1 `migrationTargets` only
        /// offers same-machine projects).
        machine: Option<String>,
        /// Target project id on that machine.
        project_id: String,
        /// Source project name for the seed framing;
        /// `None` for free chat (v1 `migrationSeed`).
        from_name: Option<String>,
        /// Target project name for the seed framing.
        to_name: String,
        /// Target project folder for the seed framing.
        to_path: String,
        /// Archive the original after creation.
        archive: bool,
    },
    /// Hand off: `threads.get` the original (its project,
    /// permission and transcript, v1 `handOff` reads the
    /// thread itself), then `threads.create` in the same
    /// project on the picked agent, seeded with the
    /// conversation so far.
    HandOff {
        /// Original thread id.
        thread_id: String,
        /// Machine owning the thread; `None` = local
        /// daemon. The sequenced get/create routes
        /// there (v1 `rpc({thread})`), so a remote
        /// row seeds from its own daemon and the new
        /// thread lands in its project there.
        machine: Option<String>,
        /// Picked agent kind (never the thread's own,
        /// except another ACP agent).
        kind: String,
        /// Picked account instance: an ACP agent pins
        /// itself; others hand off on `default` (v1
        /// `handOff` provider instance).
        instance: String,
        /// Picked agent's default model, when it lists one
        /// (v1 `model?.id`, omitted when absent).
        model: Option<String>,
    },
    /// Move to another machine: one
    /// `threads.move_to_machine` call naming only the
    /// thread, machine and project (v1 `moveParams`
    /// after `3f970aa` — no note, agent or model; the
    /// daemon writes the hand-off itself).
    MoveThread {
        /// Thread to move.
        thread_id: String,
        /// Machine owning the thread; `None` = local
        /// daemon. The call routes there (v1
        /// `callThread(..., machineId)`).
        machine: Option<String>,
        /// Target machine id.
        target_machine: String,
        /// Target machine display name (queued copy
        /// fallback when the answer names none).
        target_name: String,
        /// The project id on the target machine.
        project_id: String,
        /// Target reachable when picked (queued copy).
        online: bool,
    },
    /// `providers.accounts.list {}` for the account
    /// sheet's finish values (colours/default/duplicates),
    /// on `machine` (`None` = this computer).
    AccountList {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Defaults epoch when queued (#2442), as on
        /// `Limits`.
        at_defaults: u64,
    },
    /// `providers.accounts.login.start` (account sheet).
    LoginStart {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Start parameters.
        params: LoginParams,
    },
    /// `providers.accounts.login.get {id}` (1s poll /
    /// lost retry pickup).
    LoginGet {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Login id.
        id: String,
    },
    /// `providers.accounts.login.input {id, code}`.
    /// Debug-redacted: the code never prints.
    LoginInput {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Login id.
        id: String,
        /// Pasted code (single use).
        code: Box<BearerEdit>,
    },
    /// `providers.accounts.login.cancel {id}`.
    LoginCancel {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Login id.
        id: String,
    },
    /// `providers.accounts.login.finish {id, name,
    /// color, make_default}` saving a new account.
    LoginFinish {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Login id.
        id: String,
        /// Account name to save.
        name: String,
        /// Account colour key, when assigned.
        color: Option<String>,
        /// Become the kind's default account.
        make_default: bool,
    },
    /// `daemon.info {}` on another machine (features /
    /// scopes for blockers + handoff).
    MachineInfo {
        /// Target machine.
        machine: String,
    },
    /// `providers.list {}` on another machine
    /// (installed agents there, pick-step blockers).
    MachineProviders {
        /// Target machine.
        machine: String,
    },
    /// `daemon_update.run {}` on a machine that must
    /// update before it takes sign-ins.
    MachineUpdate {
        /// Target machine.
        machine: String,
    },
    /// `providers.accounts.create {kind, name}`: the
    /// local account a borrow binds into.
    AccountCreate {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Provider kind.
        kind: String,
        /// Account name.
        name: String,
    },
    /// `providers.accounts.remove {kind, instance}`:
    /// discard an unfinished borrow's account.
    AccountRemove {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Provider kind.
        kind: String,
        /// Account instance.
        instance: String,
    },
    /// `login.broker.bind {provider, instance,
    /// broker_account}`; `None` broker stops borrowing.
    BrokerBind {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Provider kind.
        kind: String,
        /// Account instance binding.
        instance: String,
        /// Lender account, or `None` to stop.
        broker_account: Option<String>,
    },
    /// `login.broker.status {}` on this computer's
    /// daemon (v1 sharing read, Accounts entry).
    BrokerStatus,
    /// `login.broker.set {machine_id, sign_out_old:
    /// false, provider?}`: choose the sharing machine,
    /// or clear it with `None` (v1 `setSharing`).
    BrokerSet {
        /// Lending machine; `None` stops sharing.
        machine_id: Option<String>,
        /// Agent kind, per-kind daemons only.
        provider: Option<String>,
        /// Lender name for the settle announcement.
        name: String,
        /// Last leg of a multi-call clear: announce and
        /// re-read only when it settles.
        last: bool,
    },
    /// `providers.accounts.login.handoff {machine_id,
    /// login_id}` on this computer's daemon: catch the
    /// redirect for another machine's sign-in.
    Handoff {
        /// Machine being signed in.
        machine_id: String,
        /// Its login id.
        login_id: String,
    },
    /// `providers.accounts.login.handoff.cancel
    /// {login_id}` on this computer's daemon.
    HandoffCancel {
        /// Login id to stop catching.
        login_id: String,
    },
    /// Legacy daemon sign-in
    /// `providers.accounts.sign_in {kind, instance}`:
    /// answers a TerminalInfo, ends on its exit.
    LegacySignIn {
        /// Target machine; `None` = local daemon.
        machine: Option<String>,
        /// Provider kind.
        kind: String,
        /// Account instance.
        instance: String,
    },
    /// `settings.get {}` locally for shared defaults
    /// (finish make-default leg).
    SharedDefaults,
    /// `github.pr.detail {project_id, number, repo?}` —
    /// one pull-follow poller read (v1 `prCall`).
    PullDetail {
        /// Followed target the read settles.
        target: crate::pull_follow::Target,
    },
    /// `threads.worktree.merge_preview {thread_id,
    /// target_branch?}` (v1 MergeBranch; gated on
    /// `threads.worktree.merge.v1` at the menu row).
    WtMergePreview {
        /// Owning machine; `None` = local daemon.
        machine: Option<String>,
        /// Thread whose worktree branch previews.
        thread_id: String,
        /// Picked target; omitted = daemon default.
        target_branch: Option<String>,
        /// Dialog request id; stale settles drop.
        request: u64,
    },
    /// `threads.worktree.merge {thread_id,
    /// target_branch, expected_source_head,
    /// expected_target_head}`: confirm carries the
    /// previewed heads, the daemon refuses on a move.
    /// `threads.export {thread_id}` (v1 ExportThread):
    /// build the ZIP on the thread's own machine.
    ExportThread {
        /// Owning machine; `None` = local daemon.
        machine: Option<String>,
        /// Thread being exported.
        thread_id: String,
        /// Dialog request id; stale settles drop.
        request: u64,
    },
    /// `diagnostics.unrecognized {}` (v1 ReportProblem
    /// mount effect; refusal stays silent).
    ReportDiagnostics {
        /// Sheet request id; stale settles drop.
        request: u64,
    },
    WtMerge {
        /// Owning machine; `None` = local daemon.
        machine: Option<String>,
        /// Thread whose worktree branch merges.
        thread_id: String,
        /// Target branch from the preview.
        target_branch: String,
        /// Previewed source head.
        expected_source_head: String,
        /// Previewed target head.
        expected_target_head: String,
    },
}

impl Call {
    /// Machine this call routes to; `None` = the dialled
    /// (local) daemon. Handoff runs locally by design:
    /// this computer's daemon catches the redirect.
    pub fn machine(&self) -> Option<&str> {
        match self {
            Self::AccountList { machine, .. }
            | Self::LoginStart { machine, .. }
            | Self::LoginGet { machine, .. }
            | Self::LoginInput { machine, .. }
            | Self::LoginCancel { machine, .. }
            | Self::LoginFinish { machine, .. }
            | Self::AccountCreate { machine, .. }
            | Self::AccountRemove { machine, .. }
            | Self::BrokerBind { machine, .. }
            | Self::LegacySignIn { machine, .. }
            | Self::WtMergePreview { machine, .. }
            | Self::ExportThread { machine, .. }
            | Self::Migrate { machine, .. }
            | Self::HandOff { machine, .. }
            | Self::MoveThread { machine, .. }
            | Self::WtMerge { machine, .. } => machine.as_deref(),
            Self::MachineInfo { machine }
            | Self::MachineProviders { machine }
            | Self::MachineUpdate { machine } => Some(machine),
            _ => None,
        }
    }

    /// Wire method + params for the single-call variants;
    /// migrate is two calls sequenced by the client loop.
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::Aside {
                thread_id,
                question,
                ..
            } => (
                "threads.aside",
                json!({ "thread_id": thread_id, "question": question }),
            ),
            Self::BranchCurrent { project_id } => {
                ("git.branches", json!({ "project_id": project_id }))
            }
            Self::GoalGet { thread_id } => ("threads.goal.get", json!({ "thread_id": thread_id })),
            Self::GoalSet {
                thread_id,
                text,
                paused,
                expected_revision,
            } => {
                let mut params = json!({
                    "thread_id": thread_id,
                    "text": text,
                    "expected_revision": expected_revision,
                });
                if let (Some(paused), Some(obj)) = (paused, params.as_object_mut()) {
                    obj.insert("paused".into(), json!(paused));
                }
                ("threads.goal.set", params)
            }
            Self::GoalClear {
                thread_id,
                expected_revision,
            } => (
                "threads.goal.clear",
                json!({ "thread_id": thread_id, "expected_revision": expected_revision }),
            ),
            Self::Usage {
                period,
                group,
                since,
                timeline,
            } => {
                let group_by = if *timeline {
                    if *period == 0 { "day_hour" } else { "day" }
                } else {
                    USAGE_GROUPS[(*group).min(USAGE_GROUPS.len() - 1)].0
                };
                let mut params = json!({
                    "group_by": group_by,
                    "pooled": true,
                    "split_by_provider": true,
                    "api_equivalent": true,
                });
                if let (Some(since), Some(obj)) = (since, params.as_object_mut()) {
                    obj.insert("since".into(), json!(since));
                }
                ("usage.summary", params)
            }
            Self::UsageProfile {
                group_by,
                since,
                offset_minutes,
            } => {
                let mut params = json!({
                    "group_by": group_by,
                    "pooled": true,
                    "split_by_provider": true,
                    "api_equivalent": true,
                });
                if let (Some(since), Some(obj)) = (since, params.as_object_mut()) {
                    obj.insert("since".into(), json!(since));
                }
                if let (Some(offset), Some(obj)) = (offset_minutes, params.as_object_mut()) {
                    obj.insert("utc_offset_minutes".into(), json!(offset));
                }
                ("usage.summary", params)
            }
            Self::UsageHours {
                since,
                offset_minutes,
            } => (
                "usage.summary",
                json!({
                    "group_by": "day_hour",
                    "pooled": true,
                    "split_by_provider": true,
                    "api_equivalent": true,
                    "since": since,
                    "utc_offset_minutes": offset_minutes,
                }),
            ),
            Self::Limits {
                refresh, untracked, ..
            } => {
                let mut params = json!({
                    "cached": true,
                    "all_accounts": true,
                    "pooled": true,
                    "untracked_providers": untracked,
                });
                if *refresh && let Some(obj) = params.as_object_mut() {
                    obj.insert("refresh".into(), json!(true));
                }
                ("usage.limits", params)
            }
            Self::PricingLoad => ("settings.get", json!({})),
            Self::PricingSave { settings, base } => (
                "settings.update",
                json!({ "settings": settings.0, "base": base.0 }),
            ),
            Self::QuotaLoad => ("usage.quota_sources.get", json!({})),
            Self::QuotaSave { sources } => (
                "usage.quota_sources.set",
                json!({
                    "sources": sources.iter().map(|source| {
                        let mut row = json!({
                            "name": source.name,
                            "url": source.url,
                            "provider": source.provider,
                        });
                        if let Some(obj) = row.as_object_mut() {
                            if let Some(id) = &source.id {
                                obj.insert("id".into(), json!(id));
                            }
                            if let Some(instance) = &source.instance {
                                obj.insert("instance".into(), json!(instance));
                            }
                            if let Some(bearer) = &source.bearer {
                                obj.insert("bearer".into(), json!(bearer));
                            }
                        }
                        row
                    }).collect::<Vec<_>>(),
                }),
            ),
            Self::RedeemReset {
                provider,
                instance,
                window,
            } => (
                "usage.reset_credit.redeem",
                json!({
                    "provider": { "kind": provider, "instance": instance },
                    "window": window,
                    "confirm": true,
                }),
            ),
            Self::QueueList { thread_id } => ("queue.list", json!({ "thread_id": thread_id })),
            Self::QueueRemove { thread_id, id } => {
                ("queue.remove", json!({ "thread_id": thread_id, "id": id }))
            }
            Self::QueueMove {
                thread_id,
                id,
                anchor_id,
            } => (
                "queue.move",
                json!({ "thread_id": thread_id, "id": id, "anchor_id": anchor_id }),
            ),
            Self::QueueMerge {
                thread_id,
                id,
                into_id,
            } => (
                "queue.merge",
                json!({ "thread_id": thread_id, "id": id, "into_id": into_id }),
            ),
            Self::QueueSetPaused {
                thread_id,
                id,
                paused,
            } => (
                "queue.set_paused",
                json!({ "thread_id": thread_id, "id": id, "paused": paused }),
            ),
            Self::QueueResume { thread_id, turn_id } => (
                "queue.resume",
                json!({ "thread_id": thread_id, "turn_id": turn_id }),
            ),
            Self::QueueUpdate {
                thread_id,
                id,
                message,
            } => (
                "queue.update",
                json!({
                    "id": id,
                    "thread_id": thread_id,
                    "message": serde_json::from_str::<Value>(message)
                        .unwrap_or_else(|_| json!({ "parts": [] })),
                }),
            ),
            Self::QueueEditLock {
                thread_id,
                id,
                session_id,
            } => (
                "queue.edit_lock",
                json!({ "thread_id": thread_id, "id": id, "session_id": session_id }),
            ),
            Self::QueueEditUnlock { receipt } => (
                "queue.edit_unlock",
                json!({
                    "thread_id": receipt.thread_id,
                    "id": receipt.id,
                    "session_id": receipt.session_id,
                    "queue_version": receipt.queue_version,
                }),
            ),
            Self::QueueSteer { thread_id, id, .. } => {
                ("queue.remove", json!({ "thread_id": thread_id, "id": id }))
            }
            Self::Migrate { thread_id, .. } | Self::HandOff { thread_id, .. } => {
                ("threads.get", json!({ "thread_id": thread_id }))
            }
            Self::MoveThread {
                thread_id,
                target_machine,
                project_id,
                ..
            } => (
                "threads.move_to_machine",
                json!({
                    "thread_id": thread_id,
                    "machine": target_machine,
                    "project": project_id,
                }),
            ),
            Self::AccountList { .. } => ("providers.accounts.list", json!({})),
            Self::MachineInfo { .. } => ("daemon.info", json!({})),
            Self::MachineProviders { .. } => ("providers.list", json!({})),
            Self::MachineUpdate { .. } => ("daemon_update.run", json!({})),
            Self::AccountCreate { kind, name, .. } => (
                "providers.accounts.create",
                json!({ "kind": kind, "name": name }),
            ),
            Self::AccountRemove { kind, instance, .. } => (
                "providers.accounts.remove",
                json!({ "kind": kind, "instance": instance }),
            ),
            Self::BrokerBind {
                kind,
                instance,
                broker_account,
                ..
            } => (
                "login.broker.bind",
                json!({
                    "provider": kind,
                    "instance": instance,
                    "broker_account": broker_account,
                }),
            ),
            Self::BrokerStatus => ("login.broker.status", json!({})),
            Self::BrokerSet {
                machine_id,
                provider,
                ..
            } => {
                let mut body = json!({
                    "machine_id": machine_id,
                    "sign_out_old": false,
                });
                if let Some(provider) = provider
                    && let Some(obj) = body.as_object_mut()
                {
                    obj.insert("provider".into(), json!(provider));
                }
                ("login.broker.set", body)
            }
            Self::Handoff {
                machine_id,
                login_id,
            } => (
                "providers.accounts.login.handoff",
                json!({ "machine_id": machine_id, "login_id": login_id }),
            ),
            Self::HandoffCancel { login_id } => (
                "providers.accounts.login.handoff.cancel",
                json!({ "login_id": login_id }),
            ),
            Self::LegacySignIn { kind, instance, .. } => (
                "providers.accounts.sign_in",
                json!({ "kind": kind, "instance": instance }),
            ),
            Self::SharedDefaults => ("settings.get", json!({})),
            Self::LoginStart { params, .. } => {
                let mut body = json!({ "kind": params.kind, "mode": params.mode });
                if let Some(obj) = body.as_object_mut() {
                    if let Some(instance) = &params.instance {
                        obj.insert("instance".into(), json!(instance));
                    }
                    if let Some(directory) = &params.directory {
                        obj.insert("directory".into(), json!(directory));
                    }
                    if params.named {
                        obj.insert("named".into(), json!(true));
                    }
                }
                ("providers.accounts.login.start", body)
            }
            Self::LoginGet { id, .. } => ("providers.accounts.login.get", json!({ "id": id })),
            Self::LoginInput { id, code, .. } => (
                "providers.accounts.login.input",
                json!({ "id": id, "code": code.0.text.trim() }),
            ),
            Self::LoginCancel { id, .. } => {
                ("providers.accounts.login.cancel", json!({ "id": id }))
            }
            Self::LoginFinish {
                id,
                name,
                color,
                make_default,
                ..
            } => (
                "providers.accounts.login.finish",
                json!({
                    "id": id,
                    "name": name,
                    "color": color,
                    "make_default": make_default,
                }),
            ),
            Self::PullDetail { target } => {
                let mut params = json!({
                    "project_id": target.project_id,
                    "number": target.number,
                });
                if let (Some(repo), Some(obj)) = (&target.repo, params.as_object_mut()) {
                    obj.insert("repo".into(), json!(repo));
                }
                ("github.pr.detail", params)
            }
            Self::WtMergePreview {
                thread_id,
                target_branch,
                ..
            } => {
                let mut params = json!({ "thread_id": thread_id });
                if let (Some(target), Some(obj)) = (target_branch, params.as_object_mut()) {
                    obj.insert("target_branch".into(), json!(target));
                }
                ("threads.worktree.merge_preview", params)
            }
            Self::ExportThread { thread_id, .. } => {
                ("threads.export", json!({ "thread_id": thread_id }))
            }
            Self::ReportDiagnostics { .. } => ("diagnostics.unrecognized", json!({})),
            Self::WtMerge {
                thread_id,
                target_branch,
                expected_source_head,
                expected_target_head,
                ..
            } => (
                "threads.worktree.merge",
                json!({
                    "thread_id": thread_id,
                    "target_branch": target_branch,
                    "expected_source_head": expected_source_head,
                    "expected_target_head": expected_target_head,
                }),
            ),
        }
    }

    /// `threads.create` params for a migrate (v1 shape:
    /// the original thread's own provider/permission/
    /// model/effort/title off its `threads.get` row,
    /// unset optionals omitted, never null).
    pub fn migrate_create_params(&self, thread: &Value, seed: &str) -> Value {
        let Self::Migrate { project_id, .. } = self else {
            return Value::Null;
        };
        let word = |path: &str| {
            thread
                .pointer(path)
                .and_then(Value::as_str)
                .filter(|word| !word.trim().is_empty())
        };
        let mut params = json!({
            "project_id": project_id,
            "provider": {
                "kind": word("/provider/kind").unwrap_or("claude-code"),
                "instance": word("/provider/instance").unwrap_or("default"),
            },
            "message": { "parts": [{ "type": "text", "text": seed }] },
        });
        if let Some(obj) = params.as_object_mut() {
            for (key, path) in [
                ("permission_mode", "/permission_mode"),
                ("model", "/model"),
                ("effort", "/effort"),
                ("title", "/title"),
            ] {
                if let Some(value) = word(path) {
                    obj.insert(key.into(), json!(value));
                }
            }
        }
        params
    }

    /// `threads.create` params for a hand-off (v1
    /// `handOff` shape: the original's project and
    /// permission off its `threads.get` row, the picked
    /// agent on its picked instance, its default model
    /// when listed; no title/effort carry over).
    pub fn handoff_create_params(&self, thread: &Value, seed: &str) -> Value {
        let Self::HandOff {
            kind,
            instance,
            model,
            ..
        } = self
        else {
            return Value::Null;
        };
        let word = |path: &str| {
            thread
                .pointer(path)
                .and_then(Value::as_str)
                .filter(|word| !word.trim().is_empty())
        };
        let mut params = json!({
            "project_id": word("/project_id").unwrap_or_default(),
            "provider": { "kind": kind, "instance": instance },
            "message": { "parts": [{ "type": "text", "text": seed }] },
        });
        if let Some(obj) = params.as_object_mut() {
            if let Some(value) = word("/permission_mode") {
                obj.insert("permission_mode".into(), json!(value));
            }
            if let Some(model) = model {
                obj.insert("model".into(), json!(model));
            }
        }
        params
    }
}

// ---------------------------------------------------------------- state

/// Quota source being edited (v1 `editing`): text fields
/// live on `Features` (`quota_edits` + `quota_bearer`),
/// this holds the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaEditing {
    /// Existing source id; `None` = adding.
    pub id: Option<String>,
    /// Provider kind picked in the select.
    pub provider: String,
    /// A bearer is already stored (placeholder words).
    pub has_bearer: bool,
    /// Bearer field was typed in: send it (empty clears);
    /// untouched keeps the stored bearer (v1 absent key).
    pub bearer_touched: bool,
}

/// Open usage dialog (v1 `PooledDialogs.tsx` at 49fe014):
/// the card entry is snapshotted at open, as v1 holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum UsageDialog {
    /// Where a pooled card's numbers came from.
    Pooled {
        /// Card entry at open.
        entry: ProviderLimits,
        /// Account display name (v1 dialogName).
        account_name: String,
    },
    /// Spend one banked reset credit (confirm first).
    Redeem {
        /// Card entry at open.
        entry: ProviderLimits,
        /// Account display name (v1 dialogName).
        account_name: String,
        /// Chosen window name (v1: first window default).
        window: String,
        /// Redeem call in flight; close is refused (v1).
        busy: bool,
        /// Provider answer verbatim, or the failure line.
        answer: Option<String>,
        /// Answer is a failure (red, retry offered, v1).
        failed: bool,
    },
    /// Custom per-model prices + mappings (v1
    /// PricingDialog, 560 wide). Fields: `pricing_edits`
    /// [model, input, output, cache read, cache write,
    /// map from, map to] on `Features`.
    Pricing {
        /// Settings document read on open; save is
        /// disabled until it lands (v1 `!doc`).
        doc: Option<DocValue>,
        /// Prices being edited.
        prices: Vec<ModelPrice>,
        /// Mappings being edited.
        mappings: Vec<ModelMapping>,
        /// Unpriced model candidates (v1 chips, first 6).
        models: Vec<String>,
        /// Save in flight; close refused.
        busy: bool,
        /// Error line (load, validation, save).
        error: Option<String>,
    },
    /// HTTP quota sources (v1 QuotaSourcesDialog, 560).
    /// Fields: `quota_edits` [name, url, instance] +
    /// `quota_bearer` on `Features`.
    Quota {
        /// Configured sources as last read.
        sources: Vec<QuotaSourceView>,
        /// Health per source id.
        status: Vec<QuotaSource>,
        /// Source being added/edited, when the form is up.
        editing: Option<QuotaEditing>,
        /// Save in flight; close refused.
        busy: bool,
        /// Error line (load, validation, save).
        error: Option<String>,
    },
}

impl UsageDialog {
    /// Redeem windows: `(name, label)` per v1 — the wire
    /// name, falling back to the painted label when unnamed.
    pub fn redeem_windows(entry: &ProviderLimits) -> Vec<(String, String)> {
        entry
            .limits
            .iter()
            .map(|window| {
                let label = limit_label(window);
                let name = if window.name.trim().is_empty() {
                    label.clone()
                } else {
                    window.name.clone()
                };
                (name, label)
            })
            .collect()
    }
}

/// Lane-C UI state (one slot on `State`).
#[derive(Debug)]
pub struct Features {
    /// `/btw` cards, oldest first (all threads; paint
    /// filters to the open one).
    pub asides: Vec<Aside>,
    /// Next aside card id.
    pub next_aside: u64,
    /// Open thread's goal; `None` = none/unknown.
    pub goal: Option<Goal>,
    /// Thread `goal` belongs to.
    pub goal_thread: String,
    /// Goal editor open (dialog).
    pub goal_open: bool,
    /// Goal editor draft.
    pub goal_draft: TextEdit,
    /// Goal editor busy (a goal call in flight).
    pub goal_busy: bool,
    /// Goal editor error line.
    pub goal_error: Option<String>,
    /// Goal loaded for the editor (save gate).
    pub goal_loaded: bool,
    /// Usage page data; `None` = not loaded yet.
    pub usage: Option<UsageSummary>,
    /// Usage load in flight.
    pub usage_loading: bool,
    /// Usage error line (last data stays painted, v1).
    pub usage_error: Option<String>,
    /// Selected period / group indices.
    pub usage_period: usize,
    /// Selected group index.
    pub usage_group: usize,
    /// Usage fetch requested for the current selection.
    pub usage_requested: bool,
    /// Activity-chart timeline rows (v1 second summary).
    pub usage_timeline: Vec<UsageRow>,
    /// Fetch instant for bucket edges (v1 `now`).
    pub usage_now: i64,
    /// Chart metric index into `USAGE_METRICS`.
    pub usage_metric: usize,
    /// Provider filter (v1 selected; empty = all).
    pub usage_provider: String,
    /// Active-hours snapshot: (since, day_hour rows).
    pub usage_hours: Option<(String, Vec<UsageRow>)>,
    /// Last hours read failed (grid stays, v1).
    pub usage_hours_failed: bool,
    /// Weeks back the grid shows (v1 page.back).
    pub usage_hours_back: usize,
    /// Oldest cached week (v1 page.oldest, +3 chunks).
    pub usage_hours_oldest: usize,
    /// Since last requested, so poll asks once.
    pub usage_hours_requested: Option<String>,
    /// Hovered hour cell key (v1 HourRow active).
    pub usage_hours_hover: Option<String>,
    /// Activity section view: false = By hour,
    /// true = By day calendar (v1 `usage.activity-view`;
    /// persistence owed).
    pub usage_activity_days: bool,
    /// Reveal retries left for the Most active section.
    /// Only the seeded usage-profile scene sets it — the
    /// v1 v052 ref frame is scrolled to Most active,
    /// while a real Usage open stays at the page top
    /// like v1. Retried like v1 `revealHeader`: a
    /// just-mounted list drops the first reveal, so a
    /// one-shot left the seeded snap at the page top
    /// (r81 usage-profile 72.55 framing drag).
    pub usage_profile_reveal: u8,
    /// Profile project breakdown; `None` = not loaded.
    pub usage_profile_projects: Option<Vec<UsageRow>>,
    /// Profile model breakdown (also feeds Top agent).
    pub usage_profile_models: Option<Vec<UsageRow>>,
    /// Profile calendar `day_hour` rows (26 weeks).
    pub usage_profile_days: Option<Vec<UsageRow>>,
    /// A profile read failed (v1 `failed`).
    pub usage_profile_failed: bool,
    /// Hovered calendar day (v1 `hovered`).
    pub usage_profile_hover: Option<String>,
    /// Monthly plan prices set by hand, per agent kind
    /// (v1 PlanValue `manual`).
    pub plan_costs: Vec<(String, f64)>,
    /// Old single plan cost awaiting assignment.
    pub plan_legacy: Option<f64>,
    /// Agent the old cost moved to, named once (v1
    /// `movedTo`).
    pub plan_moved_to: Option<String>,
    /// Agent whose plan cost is being edited.
    pub plan_edit: Option<String>,
    /// Plan-cost edit field (digits and dot only).
    pub plan_draft: TextEdit,
    /// Plan-cost save failure line (v1 `error`).
    pub plan_error: Option<String>,
    /// Legacy migration already ran this run (v1 ref).
    pub plan_migrated: bool,
    /// Limits tab selected (v1 TABS; default Usage).
    pub limits_tab: bool,
    /// Limits page data; `None` = not loaded yet.
    pub limits: Option<UsageLimits>,
    /// Limits load in flight.
    pub limits_loading: bool,
    /// Limits error line (last cards stay painted).
    pub limits_error: Option<String>,
    /// Limits fetch requested for this tab entry.
    pub limits_requested: bool,
    /// Bar fill direction (default remaining, v1;
    /// persisted device-locally once loaded live).
    pub limits_fill: LimitFill,
    /// Usage prefs were loaded from disk (live only):
    /// only then do fill/tab changes persist back, so
    /// seeded scenes never write the file.
    pub usage_prefs_loaded: bool,
    /// Open usage dialog, when one is up.
    pub usage_dialog: Option<UsageDialog>,
    /// Pricing dialog fields: model, input, output,
    /// cache read, cache write, map from, map to.
    pub pricing_edits: Vec<TextEdit>,
    /// Quota dialog fields: name, url, instance.
    pub quota_edits: Vec<TextEdit>,
    /// Quota bearer field (debug-redacted).
    pub quota_bearer: BearerEdit,
    /// Untracked providers (v1
    /// `settings.usage.untracked_providers`), synced from
    /// the settings document; folded out of cards, quota
    /// sources, forecast, and sent on `usage.limits`.
    pub untracked: Vec<String>,
    /// Tracked-providers menu open (limits toolbar).
    pub tracking_open: bool,
    /// Tracking save failure line (v1 tracking-error).
    pub tracking_error: Option<String>,
    /// Cross-account forecast section open (v1 toggle,
    /// closed by default).
    pub forecast_open: bool,
    /// Forecast view per provider: true = by model.
    pub forecast_views: Vec<(String, bool)>,
    /// Settings document a pricing save returned; main
    /// adopts it into the settings state (v1 setSettings).
    pub saved_settings: Option<Value>,
    /// Migrate dialog open.
    pub migrate_open: bool,
    /// Thread the migrate dialog targets (v1
    /// `migrate: {threadId}`); `None` = the palette
    /// entry, which targets the open thread.
    pub migrate_thread: Option<String>,
    /// Migrate project search.
    pub migrate_query: TextEdit,
    /// Archive-the-original checkbox (ticked by default).
    pub migrate_archive: bool,
    /// Project id a migrate is in flight to.
    pub migrate_busy: Option<String>,
    /// Migrate error line.
    pub migrate_error: Option<String>,
    /// Hand-off dialog open.
    pub handoff_open: bool,
    /// Thread the hand-off dialog targets (v1
    /// `handoff: {threadId}`).
    pub handoff_thread: Option<String>,
    /// Agent kind a hand-off is in flight to.
    pub handoff_busy: Option<String>,
    /// Hand-off error line.
    pub handoff_error: Option<String>,
    /// Move sheet open (v1 `move` dialog kind).
    pub move_open: bool,
    /// Thread the move sheet targets.
    pub move_thread: Option<String>,
    /// Picked target machine id; `None` = the first
    /// target (v1 `forkSheetDefaults`).
    pub move_target: Option<String>,
    /// A move call is in flight (sheet refuses close).
    pub move_busy: bool,
    /// Move error line.
    pub move_error: Option<String>,
    /// Thread a settled migrate/hand-off created; main
    /// selects it (v1 `selectThread(created.id)`).
    pub created_thread: Option<String>,
    /// Queued follow-ups of `queued_thread`.
    pub queued: Vec<QueuedItem>,
    /// Thread `queued` belongs to.
    pub queued_thread: String,
    /// Whole-queue hold, when the daemon reports one.
    pub queued_hold: Option<QueueHold>,
    /// Queue fetch requested for the open thread.
    pub queue_requested: bool,
    /// Optimistic follow-ups whose `queue.add` has
    /// not answered yet, by id (v1 `queueing`): a
    /// queue reload keeps their row instead of
    /// blinking them out.
    pub queueing: Vec<String>,
    /// Local accounts for the composer model-chip
    /// account tip (v1 `props.accounts`); read once
    /// when a non-default instance is picked.
    pub composer_accounts: Vec<LimitAccount>,
    /// That read is out / landed.
    pub composer_accounts_requested: bool,
    /// Saved-defaults generation (v1 `defaultsEpoch`,
    /// #2442): bumped each time a settings document's
    /// `default_account` values are applied locally, so
    /// an account/limits read queued before the save
    /// cannot revert the new default when it lands.
    pub defaults_epoch: u64,
    /// Last applied `providers` document (v1
    /// `knownProviders`), projected onto such stale
    /// reads instead of re-probing CLIs.
    pub known_providers: Option<Value>,
    /// Last queue action failure, named above the tray.
    pub queue_error: Option<String>,
    /// Reader's tray open choice; `None` = v1 default
    /// (open while <= 7 rows).
    pub tray_open: Option<bool>,
    /// Hovered queued row (actions reveal).
    pub queue_hover: Option<String>,
    /// Keyboard-focused queued row (actions reveal).
    pub queue_focus: Option<String>,
    /// Merge-confirmation dialog, when one is up.
    pub queue_merge_confirm: Option<QueueMergeConfirm>,
    /// Queued follow-up being edited in the
    /// composer, with its parts fingerprint (v1
    /// `queuedEdit.ts`); persisted with the draft.
    pub queued_editing: Option<crate::drafts::QueuedEditRef>,
    /// Daemon edit holds behind open queued edits
    /// (v1 `queuedEditHolds`); outlives the composer,
    /// so switching threads never lets a row dispatch
    /// half-edited. Only the edit ending releases.
    pub queued_holds: crate::queued_edit_hold::QueuedEditHolds,
    /// Quit flush signal: false while unlocks owed
    /// at quit are still landing, true once the hold
    /// machine is quiescent (or nothing was owed).
    /// Shared with the quit-cleanup worker, which
    /// holds the process open until it flips or its
    /// bounded grace runs out.
    pub quit_unlocks_settled: Arc<AtomicBool>,
    /// Daemon carries `queue.edit_lock.v1`; without
    /// it a queued edit opens unlocked, as before.
    pub queue_edit_lock_supported: bool,
    /// Fresh edit waiting on its hold to confirm.
    pub queued_edit_pending: Option<PendingQueuedEdit>,
    /// Confirmed fresh edit for main to open (the
    /// draft/thread checks live with the composer).
    pub queued_edit_settled: Option<PendingQueuedEdit>,
    /// Hold session sequence (session ids are opaque).
    pub queued_hold_seq: u64,
    /// (thread, row) the restored-edit acquire last
    /// ran for: v1's effect re-runs on thread/edit
    /// change only, so a hold released by a row
    /// change is not silently re-taken by poll.
    pub queued_hold_acquired_for: Option<(String, String)>,
    /// Daemon carries `queue.pause.v1`.
    pub queue_pause_supported: bool,
    /// Daemon carries `pals.queue.join.v1`: Pal queued
    /// rows get no Steer and carry the wait note instead.
    pub pal_queue_join_supported: bool,
    /// Pull-follow poller (records + schedule).
    pub follow: crate::pull_follow::Follow,
    /// Open account sheet, when one is up.
    pub account_sheet: Option<AccountSheet>,
    /// Pick-step name field (sheet).
    pub account_name: TextEdit,
    /// Pick-step advanced folder field (sheet).
    pub account_folder: TextEdit,
    /// Pasted-code field (sheet, single use).
    pub account_code: TextEdit,
    /// Browser page poll must open (v1 `openExternal` on
    /// adopt; the settle path has no `Tx`).
    pub open_url_pending: Option<String>,
    /// Machines the account sheet can target, synced
    /// from `network.status` by poll (local first).
    pub account_machines: Vec<SheetMachine>,
    /// This computer's daemon features, synced by poll.
    pub local_features: Vec<String>,
    /// Last `login.broker.status` read (v1 sharing /
    /// lenders / options); `None` until one lands, and
    /// a failed read keeps the last good one.
    pub broker: Option<crate::machines_rpc::BrokerStatus>,
    /// A `login.broker.set` is in flight.
    pub broker_busy: bool,
    /// Stop-sharing confirm pending: outer `Some` =
    /// asking, inner = the agent kind (`None` = all).
    pub sharing_stop_confirm: Option<Option<String>>,
    /// Sharing refusal words, painted on the section.
    pub sharing_error: Option<String>,
    /// Embedded login terminal session (sheet-owned).
    pub login_term: Option<crate::terminal::Session>,
    /// Machine the login terminal runs on.
    pub login_term_machine: Option<String>,
    /// Login-terminal requests for poll to drain:
    /// (machine, request); `None` machine = local.
    pub login_term_outbox: Vec<(Option<String>, crate::terminal::Out)>,
    /// Login-terminal focus anchor field.
    pub account_term_input: TextEdit,
    /// Embedded login terminal holds keyboard focus:
    /// root chords yield to the PTY.
    pub login_term_focused: bool,
    /// Terminal id focus was already sent to.
    pub login_term_focus_id: Option<String>,
    /// Unfinished borrow accounts by slot
    /// (`machine:kind:lender_account` -> instance), v1
    /// `unfinished`: the next try reuses or discards.
    pub unfinished_borrows: Vec<(String, String)>,
    /// Open worktree-merge dialog, when one is up
    /// (v1 MergeBranch; `crate::wt_merge`).
    pub wt_merge: Option<crate::wt_merge::Dialog>,
    /// Open export-thread dialog, when one is up
    /// (v1 ExportThread; `crate::export_thread`).
    pub export: Option<crate::export_thread::Dialog>,
    /// Archive fetches for poll to drain (Save press).
    pub export_fetch_outbox: Vec<crate::export_thread::Fetch>,
    /// Fetched archive waiting for the save panel.
    pub export_pending_save: Option<crate::export_thread::PendingSave>,
    /// Open crash offer / report sheet, when one is up
    /// (v1 CrashOffer / ReportProblem;
    /// `crate::report_dialog`).
    pub report: Option<crate::report_dialog::Dialog>,
    /// Next report sheet request id.
    pub report_next_request: u64,
    /// GitHub issue address for poll to open (v1
    /// `openExternal`); the sheet closes on success.
    pub report_open_url_pending: Option<String>,
    /// Edit fallback if a field edit lands after the
    /// sheet closed (paint only edits an open sheet).
    pub report_scratch: TextEdit,
    /// Thread header actions menu open (the dots
    /// button; merge row gated in main).
    pub thread_menu_open: bool,
    /// Composer branch-notice reads (v1
    /// `BranchNotice` cache/refresh state).
    pub branch_reads: crate::branch_notice::Reads,
    /// Queued calls for poll to drain.
    pub outbox: Vec<Call>,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            asides: Vec::new(),
            next_aside: 1,
            goal: None,
            goal_thread: String::new(),
            goal_open: false,
            goal_draft: TextEdit::default(),
            goal_busy: false,
            goal_error: None,
            goal_loaded: false,
            usage: None,
            usage_loading: false,
            usage_error: None,
            usage_period: 1, // Last 7 days (v1 useState('7'))
            usage_group: 0,
            usage_requested: false,
            usage_timeline: Vec::new(),
            usage_now: 0,
            usage_metric: 0,
            usage_provider: String::new(),
            usage_hours: None,
            usage_hours_failed: false,
            usage_hours_back: 0,
            usage_hours_oldest: 3,
            usage_hours_requested: None,
            usage_hours_hover: None,
            usage_activity_days: false,
            usage_profile_reveal: 0,
            usage_profile_projects: None,
            usage_profile_models: None,
            usage_profile_days: None,
            usage_profile_failed: false,
            usage_profile_hover: None,
            plan_costs: Vec::new(),
            plan_legacy: None,
            plan_moved_to: None,
            plan_edit: None,
            plan_draft: TextEdit::default(),
            plan_error: None,
            plan_migrated: false,
            limits_tab: false,
            limits: None,
            limits_loading: false,
            limits_error: None,
            limits_requested: false,
            limits_fill: LimitFill::Remaining,
            usage_prefs_loaded: false,
            usage_dialog: None,
            pricing_edits: vec![TextEdit::default(); 8],
            quota_edits: vec![TextEdit::default(); 3],
            quota_bearer: BearerEdit::default(),
            untracked: Vec::new(),
            tracking_open: false,
            tracking_error: None,
            forecast_open: false,
            forecast_views: Vec::new(),
            saved_settings: None,
            migrate_open: false,
            migrate_thread: None,
            migrate_query: TextEdit::default(),
            migrate_archive: true,
            migrate_busy: None,
            migrate_error: None,
            handoff_open: false,
            handoff_thread: None,
            handoff_busy: None,
            handoff_error: None,
            move_open: false,
            move_thread: None,
            move_target: None,
            move_busy: false,
            move_error: None,
            created_thread: None,
            queued: Vec::new(),
            queued_thread: String::new(),
            queued_hold: None,
            queue_requested: false,
            queueing: Vec::new(),
            composer_accounts: Vec::new(),
            composer_accounts_requested: false,
            defaults_epoch: 0,
            known_providers: None,
            queue_error: None,
            tray_open: None,
            queue_hover: None,
            queue_focus: None,
            queue_merge_confirm: None,
            queued_editing: None,
            queued_holds: crate::queued_edit_hold::QueuedEditHolds::default(),
            quit_unlocks_settled: Arc::new(AtomicBool::new(true)),
            queue_edit_lock_supported: false,
            queued_edit_pending: None,
            queued_edit_settled: None,
            queued_hold_seq: 0,
            queued_hold_acquired_for: None,
            queue_pause_supported: false,
            pal_queue_join_supported: false,
            follow: crate::pull_follow::Follow::default(),
            account_sheet: None,
            account_name: TextEdit::default(),
            account_folder: TextEdit::default(),
            account_code: TextEdit::default(),
            open_url_pending: None,
            account_machines: Vec::new(),
            local_features: Vec::new(),
            broker: None,
            broker_busy: false,
            sharing_stop_confirm: None,
            sharing_error: None,
            login_term: None,
            login_term_machine: None,
            login_term_outbox: Vec::new(),
            account_term_input: TextEdit::default(),
            login_term_focused: false,
            login_term_focus_id: None,
            unfinished_borrows: Vec::new(),
            wt_merge: None,
            export: None,
            export_fetch_outbox: Vec::new(),
            report: None,
            report_next_request: 1,
            report_open_url_pending: None,
            report_scratch: TextEdit::default(),
            export_pending_save: None,
            thread_menu_open: false,
            branch_reads: crate::branch_notice::Reads::default(),
            outbox: Vec::new(),
        }
    }
}

impl Features {
    /// Queue hold-machine actions as daemon calls.
    fn queue_hold_actions(&mut self, actions: Vec<crate::queued_edit_hold::Action>) {
        for action in actions {
            self.outbox.push(match action {
                crate::queued_edit_hold::Action::Lock {
                    thread_id,
                    id,
                    session_id,
                } => Call::QueueEditLock {
                    thread_id,
                    id,
                    session_id,
                },
                crate::queued_edit_hold::Action::Unlock(receipt) => {
                    Call::QueueEditUnlock { receipt }
                }
            });
        }
    }

    /// Take (or renew) the daemon hold for a queued
    /// edit (v1 `holdQueuedEdit`). False when an
    /// older daemon has no hold and the edit opens
    /// unlocked, as before.
    pub fn hold_queued_edit(
        &mut self,
        thread_id: &str,
        id: &str,
        fingerprint: Option<&str>,
        now_ms: u64,
    ) -> bool {
        if !self.queue_edit_lock_supported {
            return false;
        }
        self.queued_hold_acquired_for = Some((thread_id.to_owned(), id.to_owned()));
        self.queued_hold_seq += 1;
        let session_id = format!(
            "{:x}-{:x}-{:x}",
            now_ms,
            std::process::id(),
            self.queued_hold_seq
        );
        let actions = self
            .queued_holds
            .acquire(thread_id, id, fingerprint, session_id, now_ms);
        self.queue_hold_actions(actions);
        true
    }

    /// End the hold for one queued edit (save,
    /// cancel, or the row leaving or changing).
    pub fn release_queued_hold(&mut self, thread_id: &str, id: &str) {
        let actions = self.queued_holds.release(thread_id, id);
        self.queue_hold_actions(actions);
    }

    /// Set the open queued edit on its own thread:
    /// ending the previous edit, however it ends,
    /// releases its hold (v1 `setEditingQueued`).
    /// Thread switches restore the arriving thread's
    /// edit by direct assignment instead, so the
    /// leaving thread's hold survives the switch.
    pub fn set_queued_editing(
        &mut self,
        thread_id: &str,
        next: Option<crate::drafts::QueuedEditRef>,
    ) {
        if let Some(previous) = &self.queued_editing
            && next.as_ref().is_none_or(|next| next.id != previous.id)
        {
            let previous_id = previous.id.clone();
            self.release_queued_hold(thread_id, &previous_id);
        }
        self.queued_editing = next;
    }

    /// End the open queued edit on its thread,
    /// releasing its hold.
    pub fn end_queued_edit(&mut self, thread_id: &str) {
        self.set_queued_editing(thread_id, None);
    }

    /// A queued row changed elsewhere: its hold ends
    /// when the parts no longer match the edit.
    pub fn note_queued_row_changed(&mut self, thread_id: &str, id: &str, fingerprint: &str) {
        let actions = self
            .queued_holds
            .note_row_changed(thread_id, id, fingerprint);
        self.queue_hold_actions(actions);
    }

    /// Archiving a thread releases only its holds.
    pub fn release_queued_thread_holds(&mut self, thread_id: &str) {
        let actions = self.queued_holds.release_thread(thread_id);
        self.queue_hold_actions(actions);
    }

    /// Renew/retry beat for open holds and pending
    /// unlocks (v1's timers, driven by poll).
    pub fn tick_queued_holds(&mut self, now_ms: u64) {
        let actions = self.queued_holds.tick(now_ms);
        self.queue_hold_actions(actions);
    }

    /// Window closing (v1 `beforeExit` ->
    /// `releaseAll`): release every hold and resend
    /// pending unlocks now, queueing the calls for
    /// main to send at once. The settled signal
    /// drops until the machine is quiescent, so the
    /// quit grace can hold the process open for the
    /// unlocks to land; the daemon lease is the
    /// backstop when they cannot.
    pub fn release_all_queued_holds(&mut self) {
        let actions = self.queued_holds.release_all();
        self.queue_hold_actions(actions);
        let actions = self.queued_holds.flush_pending_unlocks();
        self.queue_hold_actions(actions);
        self.quit_unlocks_settled
            .store(self.queued_holds.quiescent(), Ordering::SeqCst);
    }

    /// Nothing can land (offline or the client is
    /// gone): stop the quit grace waiting on unlocks
    /// that cannot be sent; the lease is the
    /// backstop, as in v1 when the process cannot
    /// finish the unlock.
    pub fn abandon_quit_unlocks(&self) {
        self.quit_unlocks_settled.store(true, Ordering::SeqCst);
    }

    /// Poll beat after the outbox drain: once every
    /// unlock owed at quit has been answered (and
    /// none is still queued unsent), raise the
    /// settled signal for the quit-cleanup worker.
    pub fn note_quit_unlocks_settled(&self) {
        if !self.quit_unlocks_settled.load(Ordering::SeqCst)
            && self.queued_holds.quiescent()
            && !self
                .outbox
                .iter()
                .any(|call| matches!(call, Call::QueueEditUnlock { .. }))
        {
            self.quit_unlocks_settled.store(true, Ordering::SeqCst);
        }
    }

    /// Cards for one thread, oldest first.
    pub fn asides_of(&self, thread_id: &str) -> Vec<&Aside> {
        self.asides
            .iter()
            .filter(|a| a.thread_id == thread_id)
            .collect()
    }

    /// Opens the worktree-merge dialog for a thread and
    /// queues its first preview (v1 MergeBranch mount).
    pub fn open_wt_merge(
        &mut self,
        thread_id: String,
        machine: Option<String>,
        source_seed: Option<String>,
    ) {
        self.thread_menu_open = false;
        self.wt_merge = Some(crate::wt_merge::Dialog::new(
            thread_id,
            machine,
            source_seed,
        ));
        self.wt_merge_refresh();
    }

    /// Queues a preview fetch for the open dialog
    /// (open / target pick / Refresh / refused confirm).
    pub fn wt_merge_refresh(&mut self) {
        let Some(dialog) = &mut self.wt_merge else {
            return;
        };
        let request = dialog.begin_preview();
        self.outbox.push(Call::WtMergePreview {
            machine: dialog.machine.clone(),
            thread_id: dialog.thread_id.clone(),
            target_branch: dialog.target.clone(),
            request,
        });
    }

    /// Picks a target branch and refetches its preview.
    pub fn wt_merge_pick(&mut self, branch: String) {
        if let Some(dialog) = &mut self.wt_merge {
            if dialog.busy {
                return;
            }
            dialog.pick_target(branch);
        } else {
            return;
        }
        self.wt_merge_refresh();
    }

    /// Confirms the merge with the previewed heads;
    /// the dialog gate refuses anything else.
    pub fn wt_merge_confirm(&mut self) {
        let Some(dialog) = &mut self.wt_merge else {
            return;
        };
        let Some(confirm) = dialog.confirm() else {
            return;
        };
        self.outbox.push(Call::WtMerge {
            machine: dialog.machine.clone(),
            thread_id: dialog.thread_id.clone(),
            target_branch: confirm.target_branch,
            expected_source_head: confirm.expected_source_head,
            expected_target_head: confirm.expected_target_head,
        });
    }

    /// Closes the merge dialog; never while merging.
    pub fn close_wt_merge(&mut self) {
        if self.wt_merge.as_ref().is_some_and(|d| d.dismissible()) {
            self.wt_merge = None;
        }
    }

    /// Opens the migrate dialog on one thread (v1
    /// `setNav({migrate: {threadId}})`; `None` = palette,
    /// the open thread). Fresh query/error and the
    /// archive tick back on, as v1 mounts it.
    pub fn open_migrate(&mut self, thread_id: Option<String>) {
        self.migrate_open = true;
        self.migrate_thread = thread_id;
        self.migrate_query = TextEdit::default();
        self.migrate_archive = true;
        self.migrate_error = None;
    }

    /// Opens the hand-off dialog on one thread (v1
    /// `setNav({handoff: {threadId, target: null}})`).
    /// Fresh error, as v1 mounts it.
    pub fn open_handoff(&mut self, thread_id: String) {
        self.handoff_open = true;
        self.handoff_thread = Some(thread_id);
        self.handoff_error = None;
    }

    /// Opens the move sheet on one thread (v1
    /// `showDialog({kind: 'move', threadId})`). Machine
    /// only: no note is fetched or asked for, and no
    /// agent/model pick exists to reset.
    pub fn open_move(&mut self, thread_id: String) {
        self.move_open = true;
        self.move_thread = Some(thread_id);
        self.move_target = None;
        self.move_busy = false;
        self.move_error = None;
    }

    /// Opens the export dialog for a thread and queues
    /// its build (v1 ExportThread mount effect).
    pub fn open_export(&mut self, thread_id: String, machine: Option<String>, title: String) {
        self.thread_menu_open = false;
        self.export = Some(crate::export_thread::Dialog::new(thread_id, machine, title));
        self.export_build();
    }

    /// Opens the crash offer with its redacted draft
    /// (v1 `offerCrashReport` at startup).
    pub fn open_crash(&mut self, draft: crate::report_dialog::Draft) {
        self.report = Some(crate::report_dialog::Dialog::Crash { draft });
    }

    /// "Report a bug": the offer becomes the review
    /// sheet and its diagnostics fetch queues (v1
    /// CrashOffer -> ReportProblem mount effect).
    pub fn report_from_crash(&mut self) {
        let Some(crate::report_dialog::Dialog::Crash { draft }) = self.report.take() else {
            return;
        };
        let (_, names) = crate::report_dialog::local_context(crate::whats_new::APP_VERSION, None);
        self.open_problem_report(draft, names);
    }

    /// Opens the review sheet on an already-redacted
    /// draft (v1 `reportProblem` -> `showDialog({kind:
    /// 'report'})`); the diagnostics fetch queues with
    /// it, as on the crash path.
    pub fn open_problem_report(
        &mut self,
        draft: crate::report_dialog::Draft,
        names: crate::report_dialog::Names,
    ) {
        let request = self.report_next_request;
        self.report_next_request += 1;
        self.report = Some(crate::report_dialog::Dialog::sheet(draft, names, request));
        self.outbox.push(Call::ReportDiagnostics { request });
    }

    /// Closes the crash offer / report sheet (v1
    /// dismiss; staged state discards with it).
    pub fn close_report(&mut self) {
        self.report = None;
    }

    /// Queues a build for the open dialog (open / Try
    /// again after a refusal, v1 `attempt`).
    pub fn export_build(&mut self) {
        let Some(dialog) = &mut self.export else {
            return;
        };
        let request = dialog.begin();
        self.outbox.push(Call::ExportThread {
            machine: dialog.machine.clone(),
            thread_id: dialog.thread_id.clone(),
            request,
        });
    }

    /// Save ZIP: fetch the built archive (v1 `save`);
    /// the save panel follows the fetch in poll.
    pub fn export_save(&mut self) {
        let Some(dialog) = &mut self.export else {
            return;
        };
        if !dialog.can_save() {
            return;
        }
        let Some(built) = &dialog.built else {
            return;
        };
        dialog.busy = true;
        self.export_fetch_outbox.push(crate::export_thread::Fetch {
            thread_id: dialog.thread_id.clone(),
            machine: dialog.machine.clone(),
            export_id: built.export_id.clone(),
        });
    }

    /// Folds one archive fetch: bytes wait for the save
    /// panel; a refusal returns the toast line (v1
    /// `toast.error('Unable to save export', …)`) and
    /// the dialog stands ready again. A settle naming
    /// another dialog drops silently.
    pub fn apply_export_fetch(
        &mut self,
        thread_id: &str,
        export_id: &str,
        result: Result<Vec<u8>, String>,
    ) -> Option<String> {
        let dialog = self.export.as_mut()?;
        let current = dialog
            .built
            .as_ref()
            .is_some_and(|built| built.export_id == export_id);
        if dialog.thread_id != thread_id || !current || !dialog.busy {
            return None;
        }
        match result {
            Ok(bytes) => {
                let file_name = dialog
                    .built
                    .as_ref()
                    .map(|built| built.file_name.clone())
                    .unwrap_or_default();
                self.export_pending_save =
                    Some(crate::export_thread::PendingSave { file_name, bytes });
                None
            }
            Err(reason) => {
                dialog.busy = false;
                Some(format!("Unable to save export: {reason}"))
            }
        }
    }

    /// Closes the export dialog; never while saving.
    pub fn close_export(&mut self) {
        if self.export.as_ref().is_some_and(|d| d.dismissible()) {
            self.export = None;
        }
    }

    /// Queues a `/btw` card (cap `MAX_ASIDES` per thread,
    /// oldest dropped) and its daemon call.
    pub fn ask_aside(&mut self, thread_id: &str, question: String) {
        let mine = self
            .asides
            .iter()
            .filter(|a| a.thread_id == thread_id)
            .count();
        if mine >= MAX_ASIDES
            && let Some(pos) = self.asides.iter().position(|a| a.thread_id == thread_id)
        {
            self.asides.remove(pos);
        }
        let card = self.next_aside;
        self.next_aside += 1;
        self.asides.push(Aside {
            id: card,
            thread_id: thread_id.to_owned(),
            question: question.clone(),
            state: AsideState::Asking,
        });
        self.outbox.push(Call::Aside {
            card,
            thread_id: thread_id.to_owned(),
            question,
        });
    }

    /// Adopts stored usage prefs at live startup (v1
    /// module-level `load` in fillMode.ts/UsagePage.tsx):
    /// fill direction + last tab, and persistence arms.
    pub fn load_usage_prefs(&mut self) {
        let prefs = UsagePrefs::load();
        self.limits_fill = prefs.fill;
        self.limits_tab = prefs.limits_tab;
        self.plan_costs = prefs.plan_costs;
        self.plan_legacy = prefs.plan_legacy;
        self.usage_prefs_loaded = true;
    }

    /// Persists fill + tab after either changes (v1
    /// `setLimitFillMode` / `changeTab` save). No-op
    /// before the live load; failure returned to name.
    pub fn save_usage_prefs(&self) -> Result<(), String> {
        if !self.usage_prefs_loaded {
            return Ok(());
        }
        UsagePrefs {
            fill: self.limits_fill,
            limits_tab: self.limits_tab,
            plan_costs: self.plan_costs.clone(),
            plan_legacy: self.plan_legacy,
        }
        .save()
    }

    /// Agents for Subscription value (v1 PlanValue
    /// `agents`): provider breakdown recombined from
    /// the profile model rows for the same period,
    /// agents with turns only; none with turns falls
    /// back to one All agents row at the total cost.
    /// `None` until the model breakdown lands.
    pub fn plan_agents(&self) -> Option<Vec<(String, f64)>> {
        let models = self.usage_profile_models.as_ref()?;
        let named: Vec<UsageRow> = models
            .iter()
            .cloned()
            .map(|mut row| {
                if row.provider.is_none() {
                    row.provider = Some("unknown".to_owned());
                }
                row
            })
            .collect();
        let agents: Vec<(String, f64)> = combine_usage(&named, "", 1)
            .into_iter()
            .filter(|row| row.turns > 0)
            .map(|row| (row.key, row.cost_usd))
            .collect();
        if agents.is_empty() {
            let total = self.usage.as_ref().map_or(0.0, |u| u.total.cost_usd);
            Some(vec![("all".to_owned(), total)])
        } else {
            Some(agents)
        }
    }

    /// Hand-set monthly price for an agent, when usable.
    pub fn plan_price(&self, kind: &str) -> Option<f64> {
        self.plan_costs
            .iter()
            .find(|(k, _)| k == kind)
            .map(|(_, price)| *price)
            .filter(|v| v.is_finite() && *v > 0.0)
    }

    /// Persists plan prices (v1 `persist`): failure
    /// names itself and the edit stays open.
    fn persist_plan(&mut self, before: (Vec<(String, f64)>, Option<f64>)) -> bool {
        match self.save_usage_prefs() {
            Ok(()) => {
                self.plan_error = None;
                true
            }
            Err(_) => {
                // v1 applies state only after the save lands.
                (self.plan_costs, self.plan_legacy) = before;
                self.plan_error = Some(
                    "Unable to save plan cost. Check your local preferences folder and try again."
                        .to_owned(),
                );
                false
            }
        }
    }

    /// Migrate the old single cost once the agents with
    /// turns are known (v1 effect); cleared from its old
    /// key either way so it never counts twice. An
    /// unassigned remainder stays for the picker rows.
    pub fn migrate_plan_legacy(&mut self) {
        if self.plan_migrated || self.plan_legacy.is_none() {
            return;
        }
        let Some(agents) = self.plan_agents() else {
            return;
        };
        if agents.is_empty() {
            return;
        }
        self.plan_migrated = true;
        let before = (self.plan_costs.clone(), self.plan_legacy);
        if !self.plan_costs.is_empty() {
            self.plan_legacy = None;
            self.persist_plan(before);
            return;
        }
        let kinds: Vec<String> = agents
            .into_iter()
            .map(|(kind, _)| kind)
            .filter(|kind| kind != "all")
            .collect();
        let (prices, unassigned) = migrate_legacy_plan(self.plan_legacy, &kinds);
        if unassigned.is_none() {
            let moved = prices.first().map(|(kind, _)| kind.clone());
            self.plan_costs = prices;
            self.plan_legacy = None;
            if self.persist_plan(before) {
                self.plan_moved_to = moved;
            }
        }
    }

    /// Save the edit field as an agent's monthly price;
    /// blank/invalid clears it (v1 `save`).
    pub fn save_plan_cost(&mut self, kind: &str) {
        let draft: String = self
            .plan_draft
            .text
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let before = (self.plan_costs.clone(), self.plan_legacy);
        self.plan_costs.retain(|(k, _)| k != kind);
        if let Ok(price) = draft.parse::<f64>()
            && price.is_finite()
            && price > 0.0
        {
            self.plan_costs.push((kind.to_owned(), price));
        }
        if self.persist_plan(before) {
            self.plan_edit = None;
        }
    }

    /// Assign the unassigned old cost to an agent (v1
    /// `assignLegacy`).
    pub fn assign_plan_legacy(&mut self, kind: &str) {
        let Some(legacy) = self.plan_legacy else {
            return;
        };
        let before = (self.plan_costs.clone(), self.plan_legacy);
        self.plan_costs.retain(|(k, _)| k != kind);
        self.plan_costs.push((kind.to_owned(), legacy));
        self.plan_legacy = None;
        if self.persist_plan(before) {
            self.plan_moved_to = Some(kind.to_owned());
        }
    }

    /// Limits call carrying the untracked fold.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn limits_call(&self, refresh: bool) -> Call {
        Call::Limits {
            refresh,
            untracked: self.untracked.clone(),
            at_defaults: self.defaults_epoch,
        }
    }

    /// Queue an accounts read stamped with the current
    /// defaults epoch (#2442 stale-read guard).
    pub fn queue_account_list(&mut self, machine: Option<String>) {
        self.outbox.push(Call::AccountList {
            machine,
            at_defaults: self.defaults_epoch,
        });
    }

    /// Apply a settings document's saved `default_account`
    /// values to every cached local account list at once
    /// (v1 `applyLocalDefaults` via `adoptSettings` /
    /// `settings.changed`, #2442) — no `providers.accounts
    /// .list` re-probe is queued. Remote machines keep
    /// their own defaults; only local rows project.
    pub fn apply_local_defaults(&mut self, doc: &Value) {
        let Some(providers) = doc.get("providers").filter(|p| p.is_object()) else {
            return;
        };
        self.defaults_epoch += 1;
        self.known_providers = Some(providers.clone());
        with_default_accounts(&mut self.composer_accounts, providers);
        if let Some(limits) = &mut self.limits {
            with_default_accounts(&mut limits.summaries, providers);
        }
        for row in &mut self.account_machines {
            if row.local {
                with_default_accounts(&mut row.accounts, providers);
            }
        }
        if let Some(sheet) = &mut self.account_sheet {
            for row in &mut sheet.machines {
                if row.local {
                    with_default_accounts(&mut row.accounts, providers);
                }
            }
            if sheet.target_machine().is_none() {
                with_default_accounts(&mut sheet.accounts, providers);
            }
        }
    }

    /// Week navigation (v1 ActiveHours `move`):
    /// direction -1 = previous, +1 = next (never past
    /// the current week); going back past the cached
    /// window expands it by three more weeks, which
    /// re-asks via the requested-since check in poll.
    pub fn move_usage_hours(&mut self, direction: i64) {
        #[expect(clippy::cast_possible_wrap, reason = "week count is small")]
        let back = (self.usage_hours_back as i64 - direction).max(0);
        self.usage_hours_back = usize::try_from(back).unwrap_or(0);
        if self.usage_hours_back > self.usage_hours_oldest {
            self.usage_hours_oldest = self.usage_hours_back + 3;
        }
        self.usage_hours_hover = None;
    }

    /// Opens the pricing dialog (v1 Prices / Set price):
    /// fresh `settings.get`, focus model seeded.
    pub fn open_pricing(&mut self, focus_model: Option<String>, models: Vec<String>) {
        self.pricing_edits = vec![TextEdit::default(); 8];
        if let Some(model) = focus_model {
            self.pricing_edits[0] = TextEdit::new(&model);
        }
        self.usage_dialog = Some(UsageDialog::Pricing {
            doc: None,
            prices: Vec::new(),
            mappings: Vec::new(),
            models,
            busy: false,
            error: None,
        });
        self.outbox.push(Call::PricingLoad);
    }

    /// Add-price button (v1 addPrice): replaces any price
    /// for the model, validation named.
    pub fn add_price(&mut self) {
        let text = |at: usize| self.pricing_edits[at].text.clone();
        let (model, input, output) = (text(0), text(1), text(2));
        let (Some(input_price), Some(output_price)) = (parse_price(&input), parse_price(&output))
        else {
            self.pricing_error("A price needs a model, an input price, and an output price.");
            return;
        };
        if model.trim().is_empty() {
            self.pricing_error("A price needs a model, an input price, and an output price.");
            return;
        }
        let price = ModelPrice {
            model: model.trim().to_owned(),
            input_per_million: input_price,
            output_per_million: output_price,
            cache_read_per_million: parse_price(&text(3)),
            cache_write_per_million: parse_price(&text(4)),
            cache_write_1h_per_million: parse_price(&text(7)),
        };
        if let Some(UsageDialog::Pricing { prices, error, .. }) = &mut self.usage_dialog {
            prices.retain(|entry| entry.model != price.model);
            prices.push(price);
            *error = None;
        }
    }

    /// Add-mapping button (v1 addMapping).
    pub fn add_mapping(&mut self) {
        let from = self.pricing_edits[5].text.trim().to_owned();
        let to = self.pricing_edits[6].text.trim().to_owned();
        if from.is_empty() || to.is_empty() {
            self.pricing_error("A mapping needs both model ids.");
            return;
        }
        if let Some(UsageDialog::Pricing {
            mappings, error, ..
        }) = &mut self.usage_dialog
        {
            mappings.retain(|entry| entry.from != from);
            mappings.push(ModelMapping { from, to });
            *error = None;
        }
        self.pricing_edits[5] = TextEdit::default();
        self.pricing_edits[6] = TextEdit::default();
    }

    fn pricing_error(&mut self, message: &str) {
        if let Some(UsageDialog::Pricing { error, .. }) = &mut self.usage_dialog {
            *error = Some(message.to_owned());
        }
    }

    /// Save prices (v1 save): whole document back with
    /// `usage.model_prices`/`model_mappings` replaced,
    /// every other usage key kept, base attached.
    pub fn save_pricing(&mut self) {
        let Some(UsageDialog::Pricing {
            doc: Some(doc),
            prices,
            mappings,
            busy,
            ..
        }) = &mut self.usage_dialog
        else {
            return;
        };
        if *busy {
            return;
        }
        *busy = true;
        let mut settings = doc.0.clone();
        let price_rows: Vec<Value> = prices
            .iter()
            .map(|price| {
                let mut row = json!({
                    "model": price.model,
                    "input_per_million": price.input_per_million,
                    "output_per_million": price.output_per_million,
                });
                if let Some(obj) = row.as_object_mut() {
                    if let Some(read) = price.cache_read_per_million {
                        obj.insert("cache_read_per_million".into(), json!(read));
                    }
                    if let Some(write) = price.cache_write_per_million {
                        obj.insert("cache_write_per_million".into(), json!(write));
                    }
                    if let Some(write_1h) = price.cache_write_1h_per_million {
                        obj.insert("cache_write_1h_per_million".into(), json!(write_1h));
                    }
                }
                row
            })
            .collect();
        let mapping_rows: Vec<Value> = mappings
            .iter()
            .map(|mapping| json!({ "from": mapping.from, "to": mapping.to }))
            .collect();
        if let Some(obj) = settings.as_object_mut() {
            let usage = obj.entry("usage".to_owned()).or_insert_with(|| json!({}));
            if !usage.is_object() {
                *usage = json!({});
            }
            if let Some(usage) = usage.as_object_mut() {
                usage.insert("model_prices".into(), json!(price_rows));
                usage.insert("model_mappings".into(), json!(mapping_rows));
            }
        }
        let base = doc.clone();
        self.outbox.push(Call::PricingSave {
            settings: DocValue(settings),
            base,
        });
    }

    /// Opens the quota-sources dialog (v1 Manage): reads
    /// sources + health.
    pub fn open_quota(&mut self) {
        self.usage_dialog = Some(UsageDialog::Quota {
            sources: Vec::new(),
            status: Vec::new(),
            editing: None,
            busy: false,
            error: None,
        });
        self.outbox.push(Call::QuotaLoad);
    }

    /// Add/Edit source: seed the form (v1 setEditing).
    pub fn edit_quota_source(&mut self, source: Option<&QuotaSourceView>) {
        let (name, url, instance, editing) = match source {
            Some(source) => (
                source.name.clone(),
                source.url.clone(),
                source.instance.clone().unwrap_or_default(),
                QuotaEditing {
                    id: Some(source.id.clone()),
                    provider: source.provider.clone(),
                    has_bearer: source.has_bearer,
                    bearer_touched: false,
                },
            ),
            None => (
                String::new(),
                String::new(),
                String::new(),
                QuotaEditing {
                    id: None,
                    provider: "codex".to_owned(),
                    has_bearer: false,
                    bearer_touched: false,
                },
            ),
        };
        self.quota_edits = vec![
            TextEdit::new(&name),
            TextEdit::new(&url),
            TextEdit::new(&instance),
        ];
        self.quota_bearer = BearerEdit::default();
        if let Some(UsageDialog::Quota { editing: slot, .. }) = &mut self.usage_dialog {
            *slot = Some(editing);
        }
    }

    /// Save source (v1 saveEditing): name+URL required,
    /// whole list back with this source last.
    pub fn save_quota_source(&mut self) {
        let name = self.quota_edits[0].text.clone();
        let url = self.quota_edits[1].text.clone();
        if name.trim().is_empty() || url.trim().is_empty() {
            if let Some(UsageDialog::Quota { error, .. }) = &mut self.usage_dialog {
                *error = Some("A quota source needs a name and a URL.".to_owned());
            }
            return;
        }
        let instance = self.quota_edits[2].text.clone();
        let bearer = self.quota_bearer.0.text.clone();
        let Some(UsageDialog::Quota {
            sources,
            editing: Some(editing),
            busy,
            ..
        }) = &mut self.usage_dialog
        else {
            return;
        };
        if *busy {
            return;
        }
        *busy = true;
        let mut next: Vec<QuotaSourceInput> = sources
            .iter()
            .filter(|source| Some(&source.id) != editing.id.as_ref())
            .map(QuotaSourceInput::from)
            .collect();
        next.push(QuotaSourceInput {
            id: editing.id.clone(),
            name,
            url,
            provider: editing.provider.clone(),
            instance: (!instance.is_empty()).then_some(instance),
            bearer: editing.bearer_touched.then_some(bearer),
        });
        self.outbox.push(Call::QuotaSave { sources: next });
    }

    /// Remove source (v1 remove): whole list without it.
    pub fn remove_quota_source(&mut self, id: &str) {
        let Some(UsageDialog::Quota { sources, busy, .. }) = &mut self.usage_dialog else {
            return;
        };
        if *busy {
            return;
        }
        *busy = true;
        let next: Vec<QuotaSourceInput> = sources
            .iter()
            .filter(|source| source.id != id)
            .map(QuotaSourceInput::from)
            .collect();
        self.outbox.push(Call::QuotaSave { sources: next });
    }

    /// Tracked toggle (v1 toggle): returns the new
    /// untracked list for the settings write; the fold
    /// lands locally at once (v1 optimistic emit).
    pub fn toggle_tracked(&mut self, kind: &str) -> Vec<String> {
        if self.untracked.iter().any(|entry| entry == kind) {
            self.untracked.retain(|entry| entry != kind);
        } else {
            self.untracked.push(kind.to_owned());
        }
        self.tracking_error = None;
        // v1 re-asks pooled limits on the exclusion change.
        self.limits_loading = true;
        self.limits_requested = true;
        let call = self.limits_call(false);
        self.outbox.push(call);
        self.untracked.clone()
    }

    // ------------------------------------------------ account sheet

    /// Machines for a fresh sheet: synced rows, or the
    /// one local machine before any status lands.
    fn sheet_machines(&self) -> Vec<SheetMachine> {
        if self.account_machines.is_empty() {
            vec![SheetMachine::local_only("")]
        } else {
            let mut machines = self.account_machines.clone();
            machines.sort_by_key(|m| !m.local);
            machines
        }
    }

    /// Reads the other machines (info + providers +
    /// accounts) so pick-step blockers are real, plus
    /// shared defaults for the finish leg.
    fn read_sheet_machines(&mut self) {
        let remotes: Vec<String> = self
            .account_sheet
            .as_ref()
            .map(|sheet| {
                sheet
                    .machines
                    .iter()
                    .filter(|m| !m.local && m.online && !m.paused)
                    .map(|m| m.id.clone())
                    .collect()
            })
            .unwrap_or_default();
        for machine in remotes {
            self.outbox.push(Call::MachineInfo {
                machine: machine.clone(),
            });
            self.outbox.push(Call::MachineProviders {
                machine: machine.clone(),
            });
            self.queue_account_list(Some(machine));
        }
        self.outbox.push(Call::SharedDefaults);
    }

    /// Opens the sheet. With an instance (or the agent's
    /// own login) it signs in at once, v1 direct items;
    /// without one it picks agent + name + machines
    /// first. Accounts are read either way.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn open_account_sheet(
        &mut self,
        kind: Option<String>,
        instance: Option<String>,
        own_login: bool,
        target_name: Option<String>,
    ) {
        self.account_name = TextEdit::default();
        self.account_folder = TextEdit::default();
        self.account_code = TextEdit::default();
        self.account_term_input = TextEdit::default();
        self.login_term = None;
        self.login_term_focus_id = None;
        self.login_term_focused = false;
        self.login_term_machine = None;
        let mut sheet = AccountSheet::new(kind.clone(), instance.clone(), own_login);
        sheet.target_name = target_name;
        sheet.machines = self.sheet_machines();
        sheet.local_features.clone_from(&self.local_features);
        let direct = sheet.direct() || kind.as_deref() == Some("grok-build");
        if direct {
            let here = sheet.machines[0].clone();
            let kind = kind.unwrap_or_default();
            let named = kind == "antigravity"
                && !own_login
                && instance.as_deref().is_none_or(|i| i == "default");
            sheet.queue = vec![SignInItem {
                id: format!(
                    "{}:{kind}:{}",
                    here.id,
                    instance.as_deref().unwrap_or("new")
                ),
                machine_id: here.id,
                machine: here.name,
                kind,
                method: "sign_in",
                instance: if named { None } else { instance },
                own_login,
                named,
                name: None,
                email: None,
                color: None,
                lender: None,
                directory: None,
            }];
            sheet.results = vec![None];
        }
        self.account_sheet = Some(sheet);
        self.read_sheet_machines();
        if direct {
            self.start_item();
        } else {
            self.queue_account_list(None);
        }
    }

    /// Reads every machine's accounts for the setup
    /// offers (Accounts tab entry, live multi-machine
    /// only by construction: a single local machine
    /// offers nothing and reads nothing extra).
    pub fn read_account_offers(&mut self) {
        if self.account_machines.len() < 2 {
            return;
        }
        let targets: Vec<Option<String>> = self
            .account_machines
            .iter()
            .filter(|m| m.online && !m.paused)
            .map(|m| if m.local { None } else { Some(m.id.clone()) })
            .collect();
        for machine in targets {
            self.queue_account_list(machine);
        }
        if self
            .local_features
            .iter()
            .any(|f| f == LOGIN_SHARING_FEATURE)
        {
            self.outbox.push(Call::BrokerStatus);
        }
    }
    /// Lend sign-ins from `machine_id`, or stop with
    /// `None` (v1 `shareSignIns` / `setSharing`): for
    /// every agent, or only `provider`'s. Neither signs
    /// the previous lender out of its own accounts
    /// (`sign_out_old: false`). Clearing one agent while
    /// a network-wide lender exists pins every other
    /// agent to its current lender, clears that default,
    /// then clears this agent's own — the daemon reads a
    /// cleared agent as "follow the network-wide lender"
    /// (v1 adapter). Busy refuses a second choice.
    pub fn share_sign_ins(
        &mut self,
        machine_id: Option<String>,
        name: String,
        provider: Option<String>,
    ) {
        if self.broker_busy {
            return;
        }
        self.sharing_error = None;
        self.sharing_stop_confirm = None;
        let mut legs: Vec<(Option<String>, Option<String>)> = Vec::new();
        if machine_id.is_none()
            && let Some(kind) = &provider
            && let Some(broker) = &self.broker
            && broker.sharing.is_some()
        {
            for other in LENDABLE_KINDS {
                if other != kind
                    && let Some(lender) = broker.lender_of(other)
                {
                    legs.push((Some(lender.machine_id.clone()), Some(other.to_owned())));
                }
            }
            legs.push((None, None));
        }
        legs.push((machine_id, provider));
        self.broker_busy = true;
        let last = legs.len() - 1;
        for (index, (machine_id, provider)) in legs.into_iter().enumerate() {
            self.outbox.push(Call::BrokerSet {
                machine_id,
                provider,
                name: name.clone(),
                last: index == last,
            });
        }
    }

    /// "Each machine signs in" chosen while a lender is
    /// set: v1 asks first (stop-sharing confirm).
    pub fn request_stop_sharing(&mut self, provider: Option<String>) {
        self.sharing_stop_confirm = Some(provider);
    }

    /// Stop-sharing confirm dismissed; sharing stands.
    pub fn cancel_stop_sharing(&mut self) {
        self.sharing_stop_confirm = None;
    }

    /// Opens the queue directly (v1 `signIn(items)`:
    /// set-up / sign-in-on-a-machine, borrow items
    /// included). Antigravity's own login is kept safe:
    /// an unnamed item becomes a named account.
    pub fn open_account_queue(&mut self, items: Vec<SignInItem>) {
        if items.is_empty() {
            return;
        }
        self.account_name = TextEdit::default();
        self.account_folder = TextEdit::default();
        self.account_code = TextEdit::default();
        self.account_term_input = TextEdit::default();
        self.login_term = None;
        self.login_term_focus_id = None;
        self.login_term_focused = false;
        self.login_term_machine = None;
        let first = items[0].clone();
        let mut sheet = AccountSheet::new(
            Some(first.kind.clone()),
            first.instance.clone(),
            first.own_login,
        );
        sheet.machines = self.sheet_machines();
        sheet.local_features.clone_from(&self.local_features);
        sheet.queue = items
            .into_iter()
            .map(|mut item| {
                if item.kind == "antigravity"
                    && !item.own_login
                    && item.instance.as_deref().is_none_or(|i| i == "default")
                {
                    item.instance = None;
                    item.named = true;
                }
                item
            })
            .collect();
        sheet.results = vec![None; sheet.queue.len()];
        self.account_sheet = Some(sheet);
        self.read_sheet_machines();
        self.start_item();
    }

    /// Pick-step machine row toggled (v1 `MachineChecks`).
    pub fn account_sheet_toggle_machine(&mut self, machine_id: &str) {
        if let Some(sheet) = &mut self.account_sheet {
            if sheet.unticked.iter().any(|id| id == machine_id) {
                sheet.unticked.retain(|id| id != machine_id);
            } else {
                sheet.unticked.push(machine_id.to_owned());
            }
        }
    }

    /// "Update" on a pick-step machine row (v1
    /// `startUpdate`): ask it, toast the line.
    pub fn account_sheet_update_machine(&mut self, machine_id: &str) {
        self.outbox.push(Call::MachineUpdate {
            machine: machine_id.to_owned(),
        });
    }

    /// Pick-step Continue: plan one sign-in per ticked
    /// machine (v1 `planAdd`), then run the queue.
    pub fn account_sheet_go(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(kind) = sheet.kind.clone() else {
            return;
        };
        if kind != "antigravity" {
            sheet.name_value = self.account_name.text.trim().to_owned();
        }
        let name = sheet.name_value.clone();
        let targets: Vec<SheetMachine> = if sheet.several() {
            sheet
                .machines
                .iter()
                .filter(|m| {
                    machine_blocker(m, Some(&kind)).is_none()
                        && !sheet.unticked.iter().any(|id| id == &m.id)
                })
                .cloned()
                .collect()
        } else {
            vec![sheet.machines[0].clone()]
        };
        if targets.is_empty() {
            return;
        }
        let folder = self.account_folder.text.trim().to_owned();
        let directory = (!folder.is_empty()).then_some(folder);
        sheet.queue = plan_add(&kind, &name, &targets, directory);
        sheet.results = vec![None; sheet.queue.len()];
        sheet.index = 0;
        self.start_item();
    }

    /// Starts the current queue item: update step when
    /// the machine must update first, borrow when the
    /// item borrows, else its own sign-in. Per-item
    /// state resets; its machine's accounts re-read.
    fn start_item(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(item) = sheet.item() else {
            return;
        };
        sheet.kind = Some(item.kind.clone());
        sheet.instance.clone_from(&item.instance);
        sheet.own_login = item.own_login;
        sheet.login = None;
        sheet.params = None;
        sheet.failure = None;
        sheet.finish_error = None;
        sheet.other_email = None;
        sheet.lost = None;
        sheet.done_title = None;
        sheet.handled_id = None;
        sheet.kept = false;
        sheet.borrow_error = None;
        sheet.borrow_busy = false;
        sheet.borrow_instance = None;
        sheet.borrow_created = false;
        sheet.unbind_error = None;
        sheet.pending_start = false;
        sheet.authorizing = None;
        sheet.handoff_asking = false;
        sheet.handoff_wait_since = None;
        sheet.legacy_terminal_id = None;
        sheet.update_line = None;
        sheet.update_busy = false;
        sheet.code_state = "idle";
        sheet.submitted = None;
        self.account_code = TextEdit::default();
        self.login_term = None;
        self.login_term_focus_id = None;
        self.login_term_focused = false;
        self.login_term_machine = None;
        let machine = sheet.machine().cloned();
        let remote = sheet.remote();
        sheet.handoff = remote
            && !item.own_login
            && machine
                .as_ref()
                .is_some_and(|m| can_handoff(&item.kind, &sheet.local_features, &m.features));
        sheet.update_step = remote
            && machine.as_ref().is_some_and(|m| {
                m.online
                    && (m.state == "legacy"
                        || (m.state == "ready" && needs_accounts_update(&m.features, &m.scopes)))
            });
        if let Some(machine) = &machine {
            if !machine.accounts.is_empty() {
                sheet.accounts.clone_from(&machine.accounts);
            } else if remote {
                // Unknown until that machine's read lands;
                // never finish with this computer's rows.
                sheet.accounts.clear();
            }
        }
        let target = sheet.target_machine();
        let update_step = sheet.update_step;
        let waiting = remote && machine.as_ref().is_some_and(|m| m.state == "reading");
        if !update_step {
            sheet.waiting_machine_info = waiting;
        }
        let borrow = item.method == "borrow";
        self.queue_account_list(target);
        if update_step || waiting {
            return;
        }
        if borrow {
            self.start_borrow();
        } else {
            self.start_sheet_login(None);
        }
    }

    /// Current item done; move to the next, or the
    /// summary (v1 `advance`). All skipped closes.
    fn advance_item(
        &mut self,
        result: &'static str,
        settled: (Option<String>, Option<String>, Option<String>),
    ) {
        self.release_handoff();
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.index >= sheet.queue.len() {
            return;
        }
        sheet.results[sheet.index] = Some(result);
        let one_account = sheet.queue.iter().all(|item| {
            item.kind == sheet.queue[0].kind
                && item.instance.is_none()
                && item.email.is_none()
                && item.name == sheet.queue[0].name
        });
        if one_account || sheet.queue.len() == 1 {
            if sheet.settled_email.is_none() {
                sheet.settled_email = settled.0;
            }
            if sheet.settled_name.is_none() {
                sheet.settled_name = settled.1;
            }
            if sheet.settled_color.is_none() {
                sheet.settled_color = settled.2;
            }
        }
        sheet.index += 1;
        if sheet.index >= sheet.queue.len() {
            if sheet.results.iter().all(|r| *r == Some("skipped")) {
                self.account_sheet = None;
                self.login_term = None;
                self.login_term_focus_id = None;
                self.login_term_focused = false;
                return;
            }
            sheet.summary = true;
            sheet.login = None;
            self.login_term = None;
            self.login_term_focus_id = None;
            self.login_term_focused = false;
            // Summary re-reads limits (v1 refreshAll).
            self.limits_loading = true;
            self.limits_requested = true;
            let call = self.limits_call(true);
            self.outbox.push(call);
            return;
        }
        self.start_item();
    }

    /// Skip the current machine (v1 `skip`): abandon
    /// its sign-in, advance as skipped.
    pub fn account_sheet_skip(&mut self) {
        self.abandon_item();
        self.advance_item("skipped", (None, None, None));
    }

    /// Abandon the current item without closing (v1
    /// `abandon`): borrow discard, running sign-in
    /// cancel, finished unsaved saves.
    fn abandon_item(&mut self) {
        self.release_handoff();
        let Some(sheet) = self.account_sheet.clone() else {
            return;
        };
        if sheet.kept || sheet.done_title.is_some() || sheet.summary {
            return;
        }
        let Some(item) = sheet.item() else {
            return;
        };
        if item.method == "borrow" {
            self.discard_borrow(&item);
        }
        if let Some(legacy_id) = &sheet.legacy_terminal_id {
            self.login_term_outbox.push((
                sheet.target_machine(),
                crate::terminal::Out::Close {
                    terminal_id: legacy_id.clone(),
                },
            ));
            return;
        }
        let Some(login) = sheet.login.clone() else {
            return;
        };
        let already_saved = sheet.own() || login.instance.is_some();
        if login.phase == "signed_in"
            && !already_saved
            && login.duplicate_of.is_none()
            && sheet.other_email.is_none()
            && sheet.handled_id.as_deref() != Some(login.id.as_str())
        {
            let (name, color, make_default) = self.finish_values(&sheet, &login);
            self.outbox.push(Call::LoginFinish {
                machine: sheet.target_machine(),
                id: login.id,
                name,
                color,
                make_default,
            });
            return;
        }
        let settled = login.phase == "signed_in"
            && login.instance.is_some()
            && login.previous_email.is_none()
            && login.duplicate_of.is_none()
            && sheet.other_email.is_none();
        if login.phase != "canceled" && !settled {
            self.outbox.push(Call::LoginCancel {
                machine: sheet.target_machine(),
                id: login.id,
            });
        }
    }

    /// Starts (or restarts in `mode`) the current
    /// item's sign-in. One attempt at a time. A
    /// borrowing account stops borrowing first (v1
    /// `stopBorrowing`); its refusal names itself.
    fn start_sheet_login(&mut self, mode: Option<&str>) {
        let Some(sheet) = &self.account_sheet else {
            return;
        };
        if sheet.starting {
            return;
        }
        let Some(item) = sheet.item() else {
            return;
        };
        if mode.is_none() {
            // Stop borrowing before signing in itself.
            let borrowing = sheet.accounts.iter().find(|account| {
                account.kind == item.kind
                    && account.instance == item.instance
                    && account.broker_account.is_some()
                    && account.broker_state.as_deref() != Some("lending")
            });
            if let Some(account) = borrowing {
                let instance = account.instance.clone().unwrap_or_default();
                let target = sheet.target_machine();
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.pending_start = true;
                    sheet.starting = true;
                }
                self.outbox.push(Call::BrokerBind {
                    machine: target,
                    kind: item.kind.clone(),
                    instance,
                    broker_account: None,
                });
                return;
            }
        }
        self.start_login_now(mode);
    }

    fn start_login_now(&mut self, mode: Option<&str>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(item) = sheet.item() else {
            return;
        };
        let remote = sheet.remote();
        let handoff = sheet.handoff;
        let params = LoginParams {
            mode: mode
                .map(str::to_owned)
                .unwrap_or_else(|| login_mode_for(&item, remote, handoff).to_owned()),
            instance: if item.own_login {
                Some("default".to_owned())
            } else {
                item.instance.clone()
            },
            directory: if item.instance.is_some() || item.own_login {
                None
            } else {
                item.directory.clone()
            },
            named: item.named,
            kind: item.kind,
        };
        sheet.params = Some(params.clone());
        sheet.starting = true;
        sheet.failure = None;
        sheet.finish_error = None;
        sheet.other_email = None;
        sheet.lost = None;
        sheet.done_title = None;
        sheet.handled_id = None;
        sheet.kept = false;
        sheet.unbind_error = None;
        if sheet.code_state != "wrong" {
            sheet.code_state = "idle";
        }
        let machine = sheet.target_machine();
        self.outbox.push(Call::LoginStart { machine, params });
    }

    /// Restart in another mode (paste/device/terminal):
    /// cancel the current attempt, start the new one; the
    /// replaced cancel stays silent (v1 `restart`).
    pub fn account_sheet_restart(&mut self, mode: &str) {
        self.release_handoff();
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.handoff = false;
        sheet.authorizing = None;
        sheet.replaced_id = sheet.login.as_ref().map(|login| login.id.clone());
        let machine = sheet.target_machine();
        if let Some(login) = &sheet.login {
            let id = login.id.clone();
            self.outbox.push(Call::LoginCancel { machine, id });
        }
        if let Some(sheet) = &mut self.account_sheet {
            sheet.submitted = None;
            sheet.code_state = "idle";
            sheet.login = None;
            sheet.legacy_terminal_id = None;
        }
        self.account_code = TextEdit::default();
        self.login_term = None;
        self.login_term_focus_id = None;
        self.login_term_focused = false;
        self.start_login_now(Some(mode));
    }

    /// Try again (v1 `retry`): borrow again, legacy
    /// again, a lost sign-in picked up first, else the
    /// same parameters start over.
    pub fn account_sheet_retry(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.failure = None;
        sheet.unbind_error = None;
        if sheet.finish_error.take().is_some() {
            self.settle_signed_in();
            return;
        }
        let item = sheet.item();
        if item.as_ref().is_some_and(|item| item.method == "borrow") && sheet.login.is_none() {
            self.start_borrow();
            return;
        }
        if sheet.lost.is_some()
            && let Some(login) = &sheet.login
        {
            let id = login.id.clone();
            let machine = sheet.target_machine();
            sheet.retry_pickup = true;
            self.outbox.push(Call::LoginGet { machine, id });
            return;
        }
        if sheet.login.is_none() {
            sheet.starting = false;
            self.start_sheet_login(None);
            return;
        }
        let mode = sheet
            .params
            .as_ref()
            .map(|params| params.mode.clone())
            .unwrap_or_else(|| "browser".to_owned());
        self.account_sheet_restart(&mode);
    }

    /// Sends the pasted code (v1 `submitCode`).
    pub fn account_sheet_submit_code(&mut self) {
        let code = self.account_code.text.trim().to_owned();
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(login) = &sheet.login else {
            return;
        };
        if code.is_empty() || sheet.code_state == "sending" {
            return;
        }
        let id = login.id.clone();
        let machine = sheet.target_machine();
        sheet.submitted = Some("sent");
        sheet.code_state = "sending";
        self.outbox.push(Call::LoginInput {
            machine,
            id,
            code: Box::new(BearerEdit(TextEdit::new(&code))),
        });
    }

    /// Keep a re-sign-in that landed on someone else
    /// (v1 `keep`): name/colour stay, never default.
    pub fn account_sheet_keep(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(login) = sheet.login.clone() else {
            return;
        };
        sheet.other_email = None;
        let item = sheet.item();
        let target = sheet
            .accounts
            .iter()
            .find(|account| account.kind == login.kind && account.instance == sheet.instance)
            .cloned();
        let name = target
            .as_ref()
            .map(|account| account.name.clone())
            .filter(|name| !name.is_empty())
            .or_else(|| sheet.target_name.clone())
            .unwrap_or_else(|| account_display_name(sheet.instance.as_deref(), None));
        let color = target
            .and_then(|account| account.color)
            .or_else(|| item.as_ref().and_then(|item| item.color.clone()));
        sheet.kept = true;
        sheet.finish_busy = true;
        let machine = sheet.target_machine();
        self.outbox.push(Call::LoginFinish {
            machine,
            id: login.id,
            name,
            color,
            make_default: false,
        });
    }

    /// Closes the sheet (v1 `abandon` + close).
    pub fn close_account_sheet(&mut self) {
        if self.account_sheet.is_none() {
            return;
        }
        self.abandon_item();
        self.account_sheet = None;
        self.login_term = None;
        self.login_term_focus_id = None;
        self.login_term_focused = false;
        self.login_term_machine = None;
    }

    /// Finish values for a new account (v1
    /// `finishValues`): settled/typed name, else email,
    /// else suggested; item colour, else suggested when
    /// free, else next free; first usable account of
    /// the kind becomes default unless one is shared.
    fn finish_values(
        &self,
        sheet: &AccountSheet,
        login: &AccountLogin,
    ) -> (String, Option<String>, bool) {
        let used: Vec<Option<String>> = sheet
            .accounts
            .iter()
            .filter(|account| account.kind == login.kind)
            .map(|account| account.color.clone())
            .collect();
        let item = sheet.item();
        let suggested = login.suggested_color.as_deref();
        let color = if let Some(color) = item.as_ref().and_then(|item| item.color.clone()) {
            color
        } else if is_account_color(suggested)
            && !used.iter().any(|entry| entry.as_deref() == suggested)
        {
            suggested.unwrap_or_default().to_owned()
        } else {
            next_free_color(&used).to_owned()
        };
        let name = if let Some(name) = item
            .as_ref()
            .and_then(|item| item.name.clone())
            .filter(|name| !name.trim().is_empty())
        {
            name.trim().to_owned()
        } else if !sheet.name_value.trim().is_empty() {
            sheet.name_value.trim().to_owned()
        } else if let Some(email) = &login.email {
            email.clone()
        } else {
            login
                .suggested_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("New account")
                .to_owned()
        };
        let shared_default = sheet
            .local_features
            .iter()
            .any(|f| f == ACCOUNTS_SHARED_FEATURE)
            && sheet
                .shared_defaults
                .iter()
                .any(|(kind, _)| kind == &login.kind);
        let make_default = sheet.shared_known
            && !shared_default
            && !sheet
                .accounts
                .iter()
                .any(|account| account.kind == login.kind && account.status == "signed_in");
        (name, Some(color), make_default)
    }

    /// Adopts one login report (start/get/input settle or
    /// the changed notification; v1 `adopt` + settle).
    fn adopt_login(&mut self, next: AccountLogin) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if !accept_login_update(sheet.login.as_ref(), &next) {
            return;
        }
        if next.phase == "canceled" && sheet.replaced_id.as_deref() != Some(next.id.as_str()) {
            sheet.failure = Some("The sign-in stopped before it finished. Try again.".to_owned());
        }
        if sheet.replaced_id.as_deref() != Some(next.id.as_str()) && next.is_live() {
            sheet.replaced_id = None;
            sheet.failure = None;
        }
        sheet.lost = None;
        sheet.silent_since = None;
        // The browser opens on this machine, unless a
        // handoff opens its own page (v1 `openPage`).
        if !sheet.handoff
            && next.mode == "browser"
            && next.phase != "failed"
            && let Some(url) = &next.url
            && sheet.opened_id.as_deref() != Some(next.id.as_str())
        {
            sheet.opened_id = Some(next.id.clone());
            self.open_url_pending = Some(url.clone());
        }
        if matches!(next.phase.as_str(), "verifying" | "signed_in") && sheet.code_state == "unsent"
        {
            sheet.code_state = "idle";
        }
        let mut restart = false;
        if next.mode == "paste" && sheet.submitted.is_some() {
            if next.phase == "signed_in" {
                sheet.submitted = None;
            } else if (next.phase == "failed" && sheet.submitted == Some("sent"))
                || (next.error.is_some() && next.phase != "verifying" && next.phase != "failed")
            {
                sheet.submitted = None;
                sheet.code_state = "wrong";
                sheet.wrong_codes += 1;
                self.account_code = TextEdit::default();
                restart = next.phase == "failed";
            }
        }
        let signed_in = next.phase == "signed_in";
        let terminal = next.terminal.clone();
        sheet.login = Some(next);
        if let Some(info) = terminal {
            self.adopt_login_terminal(info);
        }
        if restart {
            let mode = self
                .account_sheet
                .as_ref()
                .and_then(|sheet| sheet.params.as_ref().map(|params| params.mode.clone()))
                .unwrap_or_else(|| "paste".to_owned());
            if let Some(sheet) = &mut self.account_sheet {
                sheet.replaced_id = sheet.login.as_ref().map(|login| login.id.clone());
                sheet.login = None;
            }
            self.login_term = None;
            self.login_term_focus_id = None;
            self.login_term_focused = false;
            self.start_login_now(Some(&mode));
            return;
        }
        if signed_in {
            self.settle_signed_in();
        }
    }

    /// Embedded login terminal for `info` (v1
    /// `TerminalScreen` 382x256): subscribe with replay,
    /// resize to the box, paint + keys in-sheet.
    fn adopt_login_terminal(&mut self, info: crate::terminal::Info) {
        if self
            .login_term
            .as_ref()
            .is_some_and(|session| session.info.id == info.id)
        {
            return;
        }
        let machine = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.target_machine());
        let mut session = crate::terminal::Session::embedded(info.clone());
        // 382px at a 7.2px mono cell, 256px at 21px rows.
        session.resize(53, 12);
        self.login_term = Some(session);
        self.login_term_machine.clone_from(&machine);
        self.login_term_outbox.push((
            machine.clone(),
            crate::terminal::Out::Subscribe {
                terminal_id: info.id.clone(),
            },
        ));
        self.login_term_outbox.push((
            machine,
            crate::terminal::Out::Resize {
                terminal_id: info.id,
                cols: 53,
                rows: 12,
            },
        ));
    }

    /// Folds one login-terminal settle/notification.
    /// True when it belonged to the embedded terminal.
    pub fn apply_login_terminal(&mut self, incoming: &crate::terminal::In) -> bool {
        use crate::terminal::In;
        let Some(session) = &mut self.login_term else {
            return false;
        };
        let id = session.info.id.clone();
        match incoming {
            In::Output {
                terminal_id,
                bytes,
                replay,
            } if *terminal_id == id => {
                let feed = if *replay {
                    crate::terminal::Feed::Replay
                } else {
                    crate::terminal::Feed::Live
                };
                let reply = session.feed(bytes, feed);
                if !reply.is_empty() {
                    let machine = self.login_term_machine.clone();
                    self.login_term_outbox.push((
                        machine,
                        crate::terminal::Out::Input {
                            terminal_id: id,
                            bytes: reply,
                            restore: None,
                        },
                    ));
                }
                true
            }
            In::Exited {
                terminal_id,
                exit_code,
            } if *terminal_id == id => {
                session.exited(*exit_code);
                let legacy = self
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.legacy_terminal_id.as_deref() == Some(&id));
                if legacy {
                    // Older daemon: exit ends the sign-in.
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.legacy_terminal_id = None;
                    }
                    self.advance_item("signed_in", (None, None, None));
                }
                true
            }
            In::Lagged { terminal_id } if *terminal_id == id => {
                // Dropped output: reset + replay, as the
                // pane does (v1 Screen `terminal.lagged`);
                // the sheet keeps its tab either way.
                session.reset_for_replay();
                let machine = self.login_term_machine.clone();
                self.login_term_outbox
                    .push((machine, crate::terminal::Out::Subscribe { terminal_id: id }));
                true
            }
            In::Subscribed { terminal_id, .. }
            | In::InputSettled { terminal_id, .. }
            | In::Resized { terminal_id, .. }
            | In::Closed { terminal_id, .. }
                if *terminal_id == id =>
            {
                true
            }
            _ => false,
        }
    }

    /// One key into the embedded login terminal.
    /// True when bytes queued (caller consumes).
    pub fn login_term_key(&mut self, event: &rune::KeyEvent) -> bool {
        if event.mods.logo {
            return false;
        }
        let Some(session) = &self.login_term else {
            return false;
        };
        if !session.info.alive {
            return false;
        }
        let Some(bytes) = session.key_bytes(event) else {
            return false;
        };
        let terminal_id = session.info.id.clone();
        let machine = self.login_term_machine.clone();
        // Typing restarts the cursor solid (v1).
        if let Some(session) = &mut self.login_term {
            session.restart_blink();
        }
        self.login_term_outbox.push((
            machine,
            crate::terminal::Out::Input {
                terminal_id,
                bytes,
                restore: None,
            },
        ));
        true
    }

    /// Paste into the embedded login terminal
    /// (bracketed when the program asked).
    pub fn login_term_paste(&mut self, text: &str) -> bool {
        let Some(session) = &self.login_term else {
            return false;
        };
        if !session.info.alive || text.is_empty() {
            return false;
        }
        let mode = if session.bracketed_paste {
            crate::terminal::Paste::Bracketed
        } else {
            crate::terminal::Paste::Plain
        };
        let bytes = crate::terminal::paste_bytes(text, mode);
        let terminal_id = session.info.id.clone();
        let machine = self.login_term_machine.clone();
        self.login_term_outbox.push((
            machine,
            crate::terminal::Out::Input {
                terminal_id,
                bytes,
                restore: None,
            },
        ));
        true
    }

    /// A signed-in login settles once (v1 effect): ask
    /// about someone else, report a duplicate, save a
    /// new account, or finish an own/reauth login.
    fn settle_signed_in(&mut self) {
        let Some(sheet) = self.account_sheet.clone() else {
            return;
        };
        let Some(login) = sheet.login.clone() else {
            return;
        };
        if sheet.handled_id.as_deref() == Some(login.id.as_str()) {
            return;
        }
        let item = sheet.item();
        let expected = item
            .as_ref()
            .and_then(|item| item.email.clone())
            .or_else(|| {
                if sheet.reauth() {
                    login.previous_email.clone()
                } else {
                    None
                }
            });
        let other = match (&expected, &login.email) {
            (Some(previous), Some(email)) if !previous.eq_ignore_ascii_case(email) => {
                Some(email.clone())
            }
            _ => None,
        };
        if let Some(sheet) = &mut self.account_sheet {
            sheet.handled_id = Some(login.id.clone());
        }
        if let Some(other) = other
            && !(login.duplicate_of.is_some() && !sheet.reauth())
        {
            if let Some(sheet) = &mut self.account_sheet {
                sheet.other_email = Some(other);
            }
            return;
        }
        if login.duplicate_of.is_some() && !sheet.reauth() {
            if sheet.queue.len() > 1 {
                self.advance_item("already", (login.email.clone(), None, None));
            }
            return;
        }
        let already_saved = sheet.own() || login.instance.is_some();
        if already_saved {
            self.finish_sheet_done(&login);
            return;
        }
        let (name, color, make_default) = self.finish_values(&sheet, &login);
        if let Some(sheet) = &mut self.account_sheet {
            sheet.kept = true;
            sheet.finish_busy = true;
        }
        self.outbox.push(Call::LoginFinish {
            machine: sheet.target_machine(),
            id: login.id.clone(),
            name,
            color,
            make_default,
        });
    }

    /// Success: single item paints its summary title;
    /// a queue advances (v1 `onResult('signed_in')`).
    fn finish_sheet_done(&mut self, login: &AccountLogin) {
        let sheet = self.account_sheet.clone();
        let Some(sheet) = sheet else {
            return;
        };
        if sheet.queue.len() > 1 {
            let item = sheet.item();
            let name = item
                .as_ref()
                .and_then(|item| item.name.clone())
                .or_else(|| {
                    if sheet.own() || login.instance.is_some() {
                        None
                    } else {
                        Some(self.finish_values(&sheet, login).0)
                    }
                });
            let color = item
                .as_ref()
                .and_then(|item| item.color.clone())
                .or_else(|| self.finish_values(&sheet, login).1);
            self.advance_item("signed_in", (login.email.clone(), name, color));
            return;
        }
        let title = match &login.email {
            Some(email) => format!("Signed in as {email}"),
            None => format!("{} is signed in", provider_name(&login.kind)),
        };
        if let Some(sheet) = &mut self.account_sheet {
            sheet.done_title = Some(title);
            sheet.finish_busy = false;
            sheet.kept = true;
            sheet.results = vec![Some("signed_in")];
        }
        self.limits_loading = true;
        self.limits_requested = true;
        let call = self.limits_call(true);
        self.outbox.push(call);
    }

    /// Changed notification (`providers.accounts.login.
    /// changed`, params are a full AccountLogin).
    pub fn account_login_changed(&mut self, value: &Value) {
        let Some(next) = parse_login(value) else {
            return;
        };
        let mine = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.login.as_ref().map(|login| login.id.clone()));
        if mine.as_deref() == Some(next.id.as_str()) {
            self.adopt_login(next);
        }
    }

    // ------------------------------------------------ borrow

    fn borrow_slot(item: &SignInItem) -> String {
        format!(
            "{}:{}:{}",
            item.machine_id,
            item.kind,
            item.lender.as_ref().map_or("", |(_, account)| account)
        )
    }

    /// Borrow the lender's sign-in (v1 `borrow`): reuse
    /// the machine's account of that email / an
    /// unfinished / already-borrowing / leftover one,
    /// create only when none, then bind. Failure keeps
    /// its words and offers signing in here instead.
    fn start_borrow(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(item) = sheet.item() else {
            return;
        };
        if item.lender.is_none() {
            sheet.borrow_error = Some((
                "Unable to sign in".to_owned(),
                "There is no sign-in to borrow.".to_owned(),
                format!("Sign in on {} instead", item.machine),
            ));
            return;
        }
        sheet.borrow_busy = true;
        sheet.borrow_error = None;
        sheet.borrow_created = false;
        sheet.borrow_instance = None;
        // A named existing account binds directly;
        // otherwise read the machine fresh first.
        if let Some(instance) = item
            .instance
            .clone()
            .filter(|instance| instance != "default")
        {
            sheet.borrow_instance = Some(instance.clone());
            let lender_account = item
                .lender
                .as_ref()
                .map(|(_, account)| account.clone())
                .unwrap_or_default();
            self.outbox.push(Call::BrokerBind {
                machine: sheet.target_machine(),
                kind: item.kind,
                instance,
                broker_account: Some(lender_account),
            });
            return;
        }
        let target = sheet.target_machine();
        self.queue_account_list(target);
    }

    /// Fresh account list landed during a borrow:
    /// pick or create the account to bind.
    fn borrow_pick(&mut self, accounts: &[LimitAccount]) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(item) = sheet.item() else {
            return;
        };
        if item.method != "borrow" || !sheet.borrow_busy || sheet.borrow_instance.is_some() {
            return;
        }
        let lender_account = item
            .lender
            .as_ref()
            .map(|(_, account)| account.clone())
            .unwrap_or_default();
        let name = item
            .name
            .clone()
            .or_else(|| item.email.clone())
            .unwrap_or_else(|| lender_account.clone());
        let slot = Self::borrow_slot(&item);
        let unfinished = self
            .unfinished_borrows
            .iter()
            .find(|(s, _)| s == &slot)
            .map(|(_, instance)| instance.clone());
        let mine: Vec<&LimitAccount> = accounts
            .iter()
            .filter(|a| a.kind == item.kind && a.instance.as_deref() != Some("default"))
            .collect();
        let same_email = |a: &LimitAccount| {
            a.email.is_none()
                || item.email.is_none()
                || a.email.as_deref().is_some_and(|e| {
                    item.email
                        .as_deref()
                        .is_some_and(|w| e.eq_ignore_ascii_case(w))
                })
        };
        let leftover = |a: &LimitAccount| {
            a.name == name
                && a.managed
                && a.broker_account.is_none()
                && a.status != "signed_in"
                && a.email.is_none()
                && !a.is_default
                && a.projects == 0
        };
        let picked = mine
            .iter()
            .find(|a| a.instance == unfinished)
            .or_else(|| {
                mine.iter().find(|a| {
                    item.email.as_deref().is_some_and(|email| {
                        a.key.as_deref().is_some_and(|key| {
                            key.eq_ignore_ascii_case(&format!("{}:{email}", item.kind))
                        })
                    })
                })
            })
            .or_else(|| {
                mine.iter().find(|a| {
                    a.broker_account.as_deref() == Some(lender_account.as_str()) && same_email(a)
                })
            })
            .or_else(|| mine.iter().find(|a| leftover(a)))
            .and_then(|a| a.instance.clone());
        match picked {
            Some(instance) => {
                sheet.borrow_instance = Some(instance.clone());
                sheet.borrow_created = unfinished.as_deref() == Some(instance.as_str());
                self.outbox.push(Call::BrokerBind {
                    machine: sheet.target_machine(),
                    kind: item.kind.clone(),
                    instance,
                    broker_account: Some(lender_account),
                });
            }
            None => {
                self.outbox.push(Call::AccountCreate {
                    machine: sheet.target_machine(),
                    kind: item.kind.clone(),
                    name,
                });
            }
        }
    }

    /// Take away the account a borrow made and didn't
    /// finish (v1 `discardBorrow`); remembered while
    /// the machine can't be reached.
    fn discard_borrow(&mut self, item: &SignInItem) {
        let slot = Self::borrow_slot(item);
        let created = self
            .account_sheet
            .as_ref()
            .is_some_and(|sheet| sheet.borrow_created);
        let instance = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.borrow_instance.clone())
            .filter(|_| created)
            .or_else(|| {
                self.unfinished_borrows
                    .iter()
                    .find(|(s, _)| s == &slot)
                    .map(|(_, instance)| instance.clone())
            });
        let Some(instance) = instance else {
            return;
        };
        if !self
            .unfinished_borrows
            .iter()
            .any(|(s, i)| s == &slot && i == &instance)
        {
            self.unfinished_borrows.push((slot, instance.clone()));
        }
        let machine = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.target_machine());
        self.outbox.push(Call::AccountRemove {
            machine,
            kind: item.kind.clone(),
            instance,
        });
    }

    /// Borrow failed: sign this machine in itself
    /// (v1 `signInInstead` from the borrow card).
    pub fn account_sheet_sign_in_instead(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(item) = sheet.item() else {
            return;
        };
        self.discard_borrow(&item);
        if let Some(sheet) = &mut self.account_sheet {
            if let Some(current) = sheet.queue.get_mut(sheet.index) {
                current.method = "sign_in";
                current.lender = None;
            }
            sheet.borrow_error = None;
            sheet.borrow_busy = false;
            sheet.starting = false;
        }
        self.start_sheet_login(None);
    }

    // ------------------------------------------------ handoff

    /// "Authorize" pressed (v1 `authorize`): this
    /// computer's daemon catches the redirect; the
    /// page it returns opens here. Failure falls back
    /// to a code.
    pub fn account_sheet_authorize(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(login) = &sheet.login else {
            return;
        };
        if sheet.handoff_asking {
            return;
        }
        let login_id = login.id.clone();
        let machine_id = sheet
            .queue
            .get(sheet.index)
            .map(|item| item.machine_id.clone())
            .unwrap_or_default();
        sheet.handoff_asking = true;
        self.outbox.push(Call::Handoff {
            machine_id,
            login_id,
        });
    }

    /// Handoff off, same sign-in again with a code
    /// (v1 `useCode`).
    pub fn account_sheet_use_code(&mut self) {
        let kind = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.item().map(|item| item.kind))
            .unwrap_or_default();
        self.account_sheet_restart(fallback_mode_for(&kind));
    }

    /// Let go of a caught redirect (v1
    /// `releaseHandoff`).
    fn release_handoff(&mut self) {
        let id = self
            .account_sheet
            .as_mut()
            .and_then(|sheet| sheet.handed_off_id.take());
        if let Some(login_id) = id {
            self.outbox.push(Call::HandoffCancel { login_id });
        }
    }

    /// Update step's Update button (v1 `UpdateStep`).
    pub fn account_sheet_update(&mut self) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.update_busy {
            return;
        }
        let Some(item) = sheet.queue.get(sheet.index).cloned() else {
            return;
        };
        sheet.update_busy = true;
        self.outbox.push(Call::MachineUpdate {
            machine: item.machine_id,
        });
    }

    /// 1s poll while a sign-in is live (v1 interval):
    /// one question at a time; 10s of silence is lost;
    /// a handoff that never waits for a redirect falls
    /// back to a code after 4s. True while ticking.
    pub fn tick_account_sheet(&mut self, now: f64) -> bool {
        // Handoff stall (v1 HANDOFF_WAIT_MS).
        let stalled = self.account_sheet.as_ref().is_some_and(|sheet| {
            sheet.handoff
                && sheet.authorizing.is_none()
                && sheet.login.as_ref().is_some_and(|login| {
                    login.phase == "waiting" && login.url.is_some() && !login.handoff
                })
        });
        if stalled {
            let since = self
                .account_sheet
                .as_mut()
                .map(|sheet| *sheet.handoff_wait_since.get_or_insert(now));
            if since.is_some_and(|since| now - since >= 4.0) {
                self.account_sheet_use_code();
                return true;
            }
        } else if let Some(sheet) = &mut self.account_sheet {
            sheet.handoff_wait_since = None;
        }
        let Some(sheet) = &mut self.account_sheet else {
            return false;
        };
        let live = sheet.login.as_ref().is_some_and(|login| login.is_live())
            && sheet.lost.is_none()
            && sheet.done_title.is_none()
            && !sheet.summary;
        if !live {
            return sheet.starting || sheet.finish_busy || sheet.borrow_busy;
        }
        if let Some(sent_at) = sheet.poll_sent_at {
            if now - sent_at >= 10.0 {
                sheet.lost = Some("offline");
                sheet.poll_sent_at = None;
            }
            return true;
        }
        if now >= sheet.poll_due {
            sheet.poll_due = now + 1.0;
            sheet.poll_sent_at = Some(now);
            let id = sheet
                .login
                .as_ref()
                .map(|login| login.id.clone())
                .unwrap_or_default();
            let machine = sheet.target_machine();
            self.outbox.push(Call::LoginGet { machine, id });
        }
        true
    }

    /// Folds one settled call. Errors land named on their
    /// surface; a dismissed aside's late answer is dropped.
    /// Returns an announcement when one should paint
    /// (migrate, pull-follow). `prefs` (incl. master) gates
    /// followed notices (per-event switches + master
    /// setting, v1); pull-follow announcements also carry
    /// the OS-notification fields (src/notify.rs).
    pub fn apply(
        &mut self,
        call: &Call,
        result: Result<Value, String>,
        prefs: &NotifyPrefs,
    ) -> Option<crate::notify::Announce> {
        match (call, result) {
            (Call::Aside { card, .. }, Ok(value)) => {
                if let Some(aside) = self.asides.iter_mut().find(|a| a.id == *card) {
                    aside.state = AsideState::Answered {
                        answer: value
                            .get("answer")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        running: value
                            .get("running")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    };
                }
                None
            }
            (Call::Aside { card, .. }, Err(reason)) => {
                if let Some(aside) = self.asides.iter_mut().find(|a| a.id == *card) {
                    aside.state = AsideState::Failed(reason);
                }
                None
            }
            (Call::BranchCurrent { project_id }, Ok(value)) => {
                let current = value
                    .get("current")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|branch| !branch.is_empty())
                    .map(str::to_owned);
                self.branch_reads
                    .settle(project_id, current, crate::thread_cue::now_ms());
                None
            }
            (Call::BranchCurrent { project_id }, Err(_)) => {
                // Transient (or connection lost): the last
                // known branch stays, as v1's read returns
                // the cached hit.
                self.branch_reads
                    .settle_keep(project_id, crate::thread_cue::now_ms());
                None
            }
            (Call::GoalGet { thread_id }, Ok(value)) => {
                self.goal = parse_goal(&value);
                self.goal_thread.clone_from(thread_id);
                self.goal_loaded = true;
                if self.goal_open {
                    self.goal_draft =
                        TextEdit::new(self.goal.as_ref().map_or("", |g| g.text.as_str()));
                }
                None
            }
            (Call::GoalGet { .. }, Err(reason)) => {
                self.goal_loaded = true;
                self.goal_error = Some(format!("Couldn't load the goal. {reason}"));
                None
            }
            (Call::GoalSet { thread_id, .. }, Ok(value)) => {
                self.goal = parse_goal(&value);
                self.goal_thread.clone_from(thread_id);
                self.goal_busy = false;
                self.goal_open = false;
                self.goal_error = None;
                None
            }
            (Call::GoalClear { thread_id, .. }, Ok(_)) => {
                self.goal = None;
                self.goal_thread.clone_from(thread_id);
                self.goal_busy = false;
                self.goal_open = false;
                self.goal_error = None;
                None
            }
            (Call::GoalSet { .. }, Err(reason)) => {
                self.goal_busy = false;
                self.goal_error = Some(format!("Couldn't save the goal. {reason}"));
                None
            }
            (Call::GoalClear { .. }, Err(reason)) => {
                self.goal_busy = false;
                self.goal_error = Some(format!("Couldn't clear the goal. {reason}"));
                None
            }
            (Call::Usage { timeline: true, .. }, Ok(value)) => {
                // Chart series only; the summary settle owns
                // loading/error so a timeline answer never
                // relabels the table (v1 keeps one frame).
                if let Some(summary) = parse_usage(&value) {
                    self.usage_timeline = summary.rows;
                }
                None
            }
            (Call::Usage { timeline: true, .. }, Err(_)) => None,
            (Call::Usage { .. }, Ok(value)) => {
                self.usage_loading = false;
                match parse_usage(&value) {
                    Some(summary) => {
                        self.usage = Some(summary);
                        self.usage_error = None;
                    }
                    None => {
                        self.usage_error = Some(
                            "The daemon answered usage in a shape this build cannot read."
                                .to_owned(),
                        );
                    }
                }
                None
            }
            (Call::Usage { .. }, Err(reason)) => {
                self.usage_loading = false;
                self.usage_error = Some(format!("Couldn't load usage. {reason}"));
                None
            }
            (Call::UsageProfile { group_by, .. }, Ok(value)) => {
                match parse_usage(&value) {
                    Some(summary) => {
                        match *group_by {
                            "project" => self.usage_profile_projects = Some(summary.rows),
                            "model" => {
                                self.usage_profile_models = Some(summary.rows);
                                self.migrate_plan_legacy();
                            }
                            _ => self.usage_profile_days = Some(summary.rows),
                        }
                        self.usage_profile_failed = false;
                    }
                    None => self.usage_profile_failed = true,
                }
                None
            }
            (Call::UsageProfile { .. }, Err(_)) => {
                self.usage_profile_failed = true;
                None
            }
            (Call::UsageHours { since, .. }, Ok(value)) => {
                if let Some(summary) = parse_usage(&value) {
                    self.usage_hours = Some((since.clone(), summary.rows));
                    self.usage_hours_failed = false;
                } else {
                    self.usage_hours_failed = true;
                }
                None
            }
            (Call::UsageHours { .. }, Err(_)) => {
                self.usage_hours_failed = true;
                None
            }
            (Call::Limits { at_defaults, .. }, Ok(value)) => {
                self.limits_loading = false;
                match parse_limits(&value) {
                    Some(mut limits) => {
                        // Card summaries from a read queued
                        // before a default was saved keep
                        // the saved default (#2442).
                        if *at_defaults != self.defaults_epoch
                            && let Some(providers) = &self.known_providers
                        {
                            with_default_accounts(&mut limits.summaries, providers);
                        }
                        self.limits = Some(limits);
                        self.limits_error = None;
                    }
                    None => {
                        self.limits_error = Some(
                            "The daemon answered limits in a shape this build cannot read."
                                .to_owned(),
                        );
                    }
                }
                None
            }
            (Call::Limits { .. }, Err(reason)) => {
                self.limits_loading = false;
                self.limits_error = Some(format!("Couldn't load limits. {reason}"));
                None
            }
            (Call::RedeemReset { .. }, Ok(value)) => {
                // Provider's answer verbatim (v1); a missing
                // message is named, never faked as success copy.
                let message = value
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        "The daemon answered the redeem without a message.".to_owned()
                    });
                if let Some(UsageDialog::Redeem {
                    busy,
                    answer,
                    failed,
                    ..
                }) = &mut self.usage_dialog
                {
                    *busy = false;
                    *answer = Some(message);
                    *failed = false;
                }
                // v1 onDone = refreshAll: re-read limits so
                // the spent credit / reset window paints true.
                self.limits_loading = true;
                let call = self.limits_call(true);
                self.outbox.push(call);
                None
            }
            (Call::RedeemReset { .. }, Err(reason)) => {
                if let Some(UsageDialog::Redeem {
                    busy,
                    answer,
                    failed,
                    ..
                }) = &mut self.usage_dialog
                {
                    *busy = false;
                    *answer = Some(reason);
                    *failed = true;
                }
                None
            }
            (Call::PricingLoad, Ok(value)) => {
                if let Some(UsageDialog::Pricing {
                    doc,
                    prices,
                    mappings,
                    ..
                }) = &mut self.usage_dialog
                {
                    let (read_prices, read_mappings) = parse_pricing(&value);
                    *prices = read_prices;
                    *mappings = read_mappings;
                    *doc = Some(DocValue(value));
                }
                None
            }
            (Call::PricingLoad, Err(reason)) => {
                self.pricing_error(&reason);
                None
            }
            (Call::PricingSave { .. }, Ok(value)) => {
                // v1 setSettings(saved) + onSaved refresh +
                // close. Main adopts the document.
                self.saved_settings = Some(value);
                self.usage_dialog = None;
                self.usage_requested = false;
                None
            }
            (Call::PricingSave { .. }, Err(reason)) => {
                if let Some(UsageDialog::Pricing { busy, error, .. }) = &mut self.usage_dialog {
                    *busy = false;
                    *error = Some(reason);
                }
                None
            }
            (Call::QuotaLoad, Ok(value)) => {
                if let Some(UsageDialog::Quota {
                    sources,
                    status,
                    busy,
                    ..
                }) = &mut self.usage_dialog
                {
                    *busy = false;
                    match parse_quota_sources(&value) {
                        Some((read_sources, read_status)) => {
                            *sources = read_sources;
                            *status = read_status;
                        }
                        None => {
                            if let Some(UsageDialog::Quota { error, .. }) = &mut self.usage_dialog {
                                *error = Some(
                                    "The daemon answered quota sources in a shape this build cannot read."
                                        .to_owned(),
                                );
                            }
                        }
                    }
                }
                None
            }
            (Call::QuotaLoad, Err(reason)) => {
                if let Some(UsageDialog::Quota { busy, error, .. }) = &mut self.usage_dialog {
                    *busy = false;
                    *error = Some(reason);
                }
                None
            }
            (Call::QuotaSave { .. }, Ok(_)) => {
                // v1 saveAll: reload sources, onChanged
                // re-asks pooled limits. Busy holds until
                // the reload settles.
                if let Some(UsageDialog::Quota { editing, .. }) = &mut self.usage_dialog {
                    *editing = None;
                }
                self.quota_bearer = BearerEdit::default();
                self.outbox.push(Call::QuotaLoad);
                self.limits_loading = true;
                self.limits_requested = true;
                let call = self.limits_call(false);
                self.outbox.push(call);
                None
            }
            (Call::QuotaSave { .. }, Err(reason)) => {
                if let Some(UsageDialog::Quota { busy, error, .. }) = &mut self.usage_dialog {
                    *busy = false;
                    *error = Some(reason);
                }
                None
            }
            (Call::QueueList { thread_id }, Ok(value)) => {
                if *thread_id == self.queued_thread {
                    let (mut rows, hold) = parse_queue(&value, thread_id);
                    // Follow-ups still on their way to
                    // `queue.add` keep their place (v1
                    // loadQueue): a reload must not
                    // blink the optimistic row out.
                    for local in std::mem::take(&mut self.queued) {
                        if self.queueing.contains(&local.id)
                            && !rows.iter().any(|row| row.id == local.id)
                        {
                            rows.push(local);
                        }
                    }
                    self.queued = rows;
                    self.queued_hold = hold;
                    // A remembered edit settles against
                    // the loaded rows (v1
                    // `queuedEditState`): gone or
                    // changed elsewhere clears the lock,
                    // the text stays as an ordinary
                    // draft, never a duplicate send.
                    if let Some(edit) = &self.queued_editing {
                        let state = match self.queued.iter().find(|row| row.id == edit.id) {
                            None => Some(
                                "That follow-up left the queue, your text stays here as a draft",
                            ),
                            Some(row)
                                if crate::drafts::fingerprint_message(&row.message)
                                    != edit.fingerprint =>
                            {
                                Some(
                                    "That follow-up changed elsewhere, your text stays here as a draft",
                                )
                            }
                            Some(_) => None,
                        };
                        if let Some(words) = state {
                            let thread_id = thread_id.clone();
                            self.end_queued_edit(&thread_id);
                            return Some(crate::notify::Announce::plain(words.to_owned()));
                        }
                    }
                }
                None
            }
            (Call::QueueList { .. }, Err(_)) => {
                // Older daemons have no queue (v1 loadQueue
                // catch): rows stay as painted, no error line.
                None
            }
            (
                Call::QueueEditLock {
                    thread_id,
                    id,
                    session_id,
                },
                result,
            ) => {
                let now_ms = crate::thread_cue::now_ms();
                let fresh = self
                    .queued_edit_pending
                    .as_ref()
                    .is_some_and(|pending| pending.thread_id == *thread_id && pending.id == *id);
                match result {
                    Ok(value) => {
                        let queue_version = value
                            .get("queue_version")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned();
                        let actions = self.queued_holds.lock_settled(
                            thread_id,
                            id,
                            session_id,
                            Ok(queue_version),
                            now_ms,
                        );
                        self.queue_hold_actions(actions);
                        if fresh {
                            // The hold confirms first; main
                            // opens the edit (or releases
                            // it if the composer moved on).
                            self.queued_edit_settled = self.queued_edit_pending.take();
                        }
                    }
                    Err(reason) => {
                        let actions = self.queued_holds.lock_settled(
                            thread_id,
                            id,
                            session_id,
                            Err(reason.clone()),
                            now_ms,
                        );
                        self.queue_hold_actions(actions);
                        if fresh {
                            // The row is already sending,
                            // removed, or unreachable: no
                            // edit opens unheld, the retry
                            // is cancelled, and the tray
                            // re-reads so it shows the row
                            // as it stands (v1).
                            self.queued_edit_pending = None;
                            let (thread_id, id) = (thread_id.clone(), id.clone());
                            self.release_queued_hold(&thread_id, &id);
                            self.queue_error = Some(format!(
                                "Couldn't hold that follow-up for editing. {reason}"
                            ));
                            self.queue_requested = false;
                        }
                        // A restored edit keeps wanting
                        // the hold; the retry takes it.
                    }
                }
                None
            }
            (Call::QueueEditUnlock { receipt }, result) => {
                let now_ms = crate::thread_cue::now_ms();
                let actions = self
                    .queued_holds
                    .unlock_settled(receipt, result.is_ok(), now_ms);
                self.queue_hold_actions(actions);
                None
            }
            (Call::QueueMerge { .. }, Ok(_)) => {
                self.queue_error = None;
                // v1 mergeQueued then: the confirmation
                // closes once the daemon took the merge.
                self.queue_merge_confirm = None;
                self.queue_requested = false;
                None
            }
            (
                Call::QueueRemove { .. }
                | Call::QueueMove { .. }
                | Call::QueueSetPaused { .. }
                | Call::QueueResume { .. }
                | Call::QueueUpdate { .. }
                | Call::QueueSteer { .. },
                Ok(_),
            ) => {
                self.queue_error = None;
                // Re-read either way: the tray shows the
                // daemon's truth, never the optimistic guess.
                self.queue_requested = false;
                None
            }
            (Call::QueueMerge { .. }, Err(reason)) => {
                // v1 mergeQueued catch: "Unable to merge
                // follow-ups"; the confirmation stays up
                // (busy cleared) so the order can be
                // re-read or cancelled, and the re-read
                // restores the daemon's queue.
                self.queue_error = Some(format!("Unable to merge follow-ups. {reason}"));
                if let Some(confirm) = &mut self.queue_merge_confirm {
                    confirm.busy = false;
                }
                self.queue_requested = false;
                None
            }
            (Call::QueueSteer { .. }, Err(reason)) => {
                self.queue_error = Some(format!(
                    "Couldn\u{2019}t steer with this follow-up. If the turn just ended it was already sent; otherwise try again. {reason}"
                ));
                self.queue_requested = false;
                None
            }
            (Call::QueueMove { .. }, Err(reason)) => {
                // v1 moveQueued catch: "Unable to move
                // follow-up"; clearing `queue_requested`
                // re-reads, restoring the daemon's order
                // over the optimistic swap.
                self.queue_error = Some(format!("Unable to move follow-up. {reason}"));
                self.queue_requested = false;
                None
            }
            // Each refusal names its own action (v1
            // `reportError` per handler in QueuedRow /
            // the hold row), never a generic queue line.
            (Call::QueueRemove { .. }, Err(reason)) => {
                self.queue_error = Some(format!("Unable to remove follow-up. {reason}"));
                self.queue_requested = false;
                None
            }
            (Call::QueueSetPaused { paused, .. }, Err(reason)) => {
                self.queue_error = Some(format!(
                    "Unable to {} follow-up. {reason}",
                    if *paused { "pause" } else { "resume" }
                ));
                self.queue_requested = false;
                None
            }
            (Call::QueueResume { .. }, Err(reason)) => {
                self.queue_error = Some(format!("Unable to resume the queued messages. {reason}"));
                self.queue_requested = false;
                None
            }
            (Call::QueueUpdate { .. }, Err(reason)) => {
                self.queue_error = Some(format!("Unable to edit follow-up. {reason}"));
                self.queue_requested = false;
                None
            }
            (Call::Migrate { .. }, Ok(value)) => {
                self.created_thread = value
                    .get("thread_id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned);
                self.migrate_busy = None;
                self.migrate_open = false;
                self.migrate_error = None;
                // Archive refusal is named, never buried: the
                // new thread runs either way (v1).
                match value.get("archive_error").and_then(Value::as_str) {
                    Some(reason) => Some(crate::notify::Announce::plain(format!(
                        "Migrated. The original thread was not archived: {reason}"
                    ))),
                    None => Some(crate::notify::Announce::plain(
                        "Migrated to the new project.".to_owned(),
                    )),
                }
            }
            (Call::Migrate { .. }, Err(reason)) => {
                self.migrate_busy = None;
                self.migrate_error = Some(format!("Couldn't migrate the thread. {reason}"));
                None
            }
            (Call::HandOff { .. }, Ok(value)) => {
                self.created_thread = value
                    .get("thread_id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned);
                self.handoff_busy = None;
                self.handoff_open = false;
                self.handoff_error = None;
                Some(crate::notify::Announce::plain(
                    "Handed off to the new agent.".to_owned(),
                ))
            }
            (Call::HandOff { .. }, Err(reason)) => {
                self.handoff_busy = None;
                self.handoff_error = Some(format!("Couldn't hand off the thread. {reason}"));
                None
            }
            (
                Call::MoveThread {
                    target_name,
                    online,
                    ..
                },
                Ok(value),
            ) => {
                self.move_busy = false;
                self.move_open = false;
                self.move_error = None;
                // The daemon's name for the target wins
                // (v1 `result.target_name`); the copy
                // carries the cancel rule either way.
                let name = value
                    .get("target_name")
                    .and_then(Value::as_str)
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(target_name);
                Some(crate::notify::Announce::plain(format!(
                    "{} {}",
                    move_queued_text(name, *online),
                    move_queued_description(*online)
                )))
            }
            (Call::MoveThread { .. }, Err(reason)) => {
                self.move_busy = false;
                self.move_error = Some(format!("Couldn't move the thread. {reason}"));
                None
            }
            (
                Call::AccountList {
                    machine,
                    at_defaults,
                },
                Ok(value),
            ) => {
                // Finish values read the machine's accounts;
                // a failure leaves them unknown, never faked.
                let rows = value
                    .get("accounts")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut accounts: Vec<LimitAccount> =
                    rows.iter().filter_map(parse_limit_account).collect();
                // A local read queued before a default was
                // saved keeps the saved default (#2442).
                if machine.is_none()
                    && *at_defaults != self.defaults_epoch
                    && let Some(providers) = &self.known_providers
                {
                    with_default_accounts(&mut accounts, providers);
                }
                if machine.is_none() {
                    self.composer_accounts.clone_from(&accounts);
                }
                for row in &mut self.account_machines {
                    let row_target = if row.local {
                        None
                    } else {
                        Some(row.id.clone())
                    };
                    if row_target == *machine {
                        row.accounts.clone_from(&accounts);
                        row.accounts_read = true;
                    }
                }
                let mut borrow = None;
                if let Some(sheet) = &mut self.account_sheet {
                    for row in &mut sheet.machines {
                        let row_target = if row.local {
                            None
                        } else {
                            Some(row.id.clone())
                        };
                        if row_target == *machine {
                            row.accounts.clone_from(&accounts);
                            row.accounts_read = true;
                        }
                    }
                    if sheet.target_machine() == *machine {
                        sheet.accounts.clone_from(&accounts);
                        if sheet.borrow_busy {
                            borrow = Some(accounts.clone());
                        }
                    }
                }
                if let Some(accounts) = borrow {
                    self.borrow_pick(&accounts);
                }
                None
            }
            (Call::AccountList { machine, .. }, Err(reason)) => {
                // A borrow that cannot read its machine
                // fails named; finish values stay unknown.
                let failed = self
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.borrow_busy && sheet.target_machine() == *machine);
                if failed {
                    let label = self
                        .account_sheet
                        .as_ref()
                        .and_then(|sheet| sheet.item().map(|item| item.machine))
                        .unwrap_or_default();
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.borrow_busy = false;
                        sheet.borrow_error = Some((
                            "Unable to sign in".to_owned(),
                            reason,
                            format!("Sign in on {label} instead"),
                        ));
                    }
                }
                None
            }
            (Call::BrokerStatus, Ok(value)) => {
                let members: Vec<(String, String, Option<f64>)> = self
                    .account_machines
                    .iter()
                    .map(|m| (m.id.clone(), m.name.clone(), m.online_ratio_7d))
                    .collect();
                self.broker = Some(crate::machines_rpc::parse_broker_status(&value, &members));
                None
            }
            (Call::BrokerStatus, Err(_)) => {
                // A failed read keeps the last good sharing
                // (v1 store #786); never flash nobody.
                None
            }
            (
                Call::BrokerSet {
                    machine_id,
                    provider,
                    name,
                    last,
                },
                Ok(_),
            ) => {
                if !last {
                    return None;
                }
                self.broker_busy = false;
                // v1 shareSignIns: refresh accounts, then
                // say who lends now.
                self.read_account_offers();
                let agent = provider.as_deref().map(provider_name);
                let words = match (agent, machine_id) {
                    (Some(agent), Some(_)) => {
                        format!("Your machines use {name}\u{2019}s {agent} sign-ins")
                    }
                    (Some(agent), None) => {
                        format!("Each machine signs in to {agent} itself")
                    }
                    (None, Some(_)) => {
                        format!("Your machines can use {name}\u{2019}s sign-ins")
                    }
                    (None, None) => {
                        format!("{name} stopped sharing its sign-ins")
                    }
                };
                Some(crate::notify::Announce::plain(words))
            }
            (
                Call::BrokerSet {
                    machine_id,
                    provider,
                    name,
                    ..
                },
                Err(reason),
            ) => {
                self.broker_busy = false;
                // Refusal named on the section, never a
                // faked lender (v1 toastProblem action).
                let agent = provider.as_deref().map(provider_name);
                let action = match (agent, machine_id) {
                    (Some(agent), Some(_)) => {
                        format!("share {name}\u{2019}s {agent} sign-ins")
                    }
                    (Some(agent), None) => {
                        format!("stop sharing {agent} sign-ins")
                    }
                    (None, Some(_)) => {
                        format!("share {name}\u{2019}s sign-ins")
                    }
                    (None, None) => {
                        format!("stop sharing {name}\u{2019}s sign-ins")
                    }
                };
                self.sharing_error = Some(format!("Couldn\u{2019}t {action}. {reason}"));
                // Later legs of a multi-call clear must not
                // run past a refusal (v1 awaits each).
                self.outbox
                    .retain(|call| !matches!(call, Call::BrokerSet { .. }));
                self.outbox.push(Call::BrokerStatus);
                None
            }
            (Call::MachineInfo { machine }, Ok(value)) => {
                let features: Vec<String> = value
                    .get("features")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|row| row.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                let scopes: Vec<String> = value
                    .get("scopes")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|row| row.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut restart = false;
                if let Some(sheet) = &mut self.account_sheet {
                    for row in &mut sheet.machines {
                        if row.id == *machine {
                            row.features = features;
                            row.scopes = scopes;
                            row.state = "ready";
                            break;
                        }
                    }
                    if sheet.waiting_machine_info
                        && sheet
                            .queue
                            .get(sheet.index)
                            .is_some_and(|item| item.machine_id == *machine)
                    {
                        sheet.waiting_machine_info = false;
                        restart = true;
                    }
                    // Current item may now know it must
                    // update / can hand off; re-decide
                    // only before its sign-in started.
                    let item = sheet.item();
                    let before_start = sheet.login.is_none()
                        && !sheet.starting
                        && !sheet.update_step
                        && !sheet.summary
                        && sheet.done_title.is_none();
                    if before_start
                        && item
                            .as_ref()
                            .is_some_and(|item| item.machine_id == *machine)
                    {
                        let needs = sheet.machine().is_some_and(|m| {
                            m.state == "legacy"
                                || (m.state == "ready"
                                    && needs_accounts_update(&m.features, &m.scopes))
                        });
                        if needs && sheet.remote() {
                            sheet.update_step = true;
                        }
                        if let Some(item) = item
                            && sheet.remote()
                            && !item.own_login
                            && sheet.machine().is_some_and(|m| {
                                can_handoff(&item.kind, &sheet.local_features, &m.features)
                            })
                        {
                            sheet.handoff = true;
                        }
                    }
                }
                if restart {
                    self.start_item();
                }
                None
            }
            (Call::MachineInfo { machine }, Err(_)) => {
                let mut restart = false;
                if let Some(sheet) = &mut self.account_sheet {
                    for row in &mut sheet.machines {
                        if row.id == *machine && row.state == "reading" {
                            row.state = "unreachable";
                        }
                    }
                    restart = sheet.waiting_machine_info
                        && sheet
                            .queue
                            .get(sheet.index)
                            .is_some_and(|item| item.machine_id == *machine);
                    if restart {
                        sheet.waiting_machine_info = false;
                    }
                }
                if restart {
                    self.start_item();
                }
                None
            }
            (Call::MachineProviders { machine }, Ok(value)) => {
                let kinds: Vec<(String, bool)> = value
                    .get("providers")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|row| {
                                let kind = row.get("kind").and_then(Value::as_str)?;
                                let available = row
                                    .get("available")
                                    .and_then(Value::as_bool)
                                    .or_else(|| row.get("installed").and_then(Value::as_bool))
                                    .unwrap_or(true);
                                Some((kind.to_owned(), available))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if let Some(sheet) = &mut self.account_sheet {
                    for row in &mut sheet.machines {
                        if row.id == *machine {
                            row.providers = Some(kinds);
                            break;
                        }
                    }
                }
                None
            }
            (Call::MachineProviders { .. }, Err(_)) => None,
            (Call::MachineUpdate { machine }, result) => {
                let machine_name = self
                    .account_sheet
                    .as_ref()
                    .and_then(|sheet| {
                        sheet
                            .machines
                            .iter()
                            .find(|row| row.id == *machine)
                            .map(|row| row.name.clone())
                    })
                    .unwrap_or_else(|| machine.clone());
                let line = match &result {
                    Ok(value) => update_line(
                        value.get("status").and_then(Value::as_str).unwrap_or(""),
                        &machine_name,
                    ),
                    Err(_) => update_line("failed", &machine_name),
                };
                let mut note = None;
                if let Some(sheet) = &mut self.account_sheet {
                    let current = sheet
                        .queue
                        .get(sheet.index)
                        .is_some_and(|item| item.machine_id == *machine);
                    if sheet.update_step && current {
                        sheet.update_busy = false;
                        sheet.update_line = Some(line);
                    } else if let Some(row) = sheet.machines.iter().find(|row| row.id == *machine) {
                        note = Some(crate::notify::Announce::plain(format!(
                            "{}: {line}",
                            row.name
                        )));
                    }
                }
                note
            }
            (Call::AccountCreate { .. }, Ok(value)) => {
                let instance = value
                    .get("instance")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| {
                        value
                            .get("account")
                            .and_then(|a| a.get("instance"))
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    });
                let mut bind = None;
                if let Some(sheet) = &mut self.account_sheet
                    && let Some(item) = sheet.item()
                    && let Some(instance) = instance
                {
                    sheet.borrow_instance = Some(instance.clone());
                    sheet.borrow_created = true;
                    let slot = Self::borrow_slot(&item);
                    if !self
                        .unfinished_borrows
                        .iter()
                        .any(|(s, i)| s == &slot && i == &instance)
                    {
                        self.unfinished_borrows.push((slot, instance.clone()));
                    }
                    bind = Some((item, instance));
                }
                if let Some((item, instance)) = bind {
                    let lender_account = item
                        .lender
                        .as_ref()
                        .map(|(_, account)| account.clone())
                        .unwrap_or_default();
                    let machine = self
                        .account_sheet
                        .as_ref()
                        .and_then(|sheet| sheet.target_machine());
                    self.outbox.push(Call::BrokerBind {
                        machine,
                        kind: item.kind,
                        instance,
                        broker_account: Some(lender_account),
                    });
                }
                None
            }
            (Call::AccountCreate { .. }, Err(reason)) => {
                let label = self
                    .account_sheet
                    .as_ref()
                    .and_then(|sheet| sheet.item().map(|item| item.machine))
                    .unwrap_or_default();
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.borrow_busy = false;
                    sheet.borrow_error = Some((
                        "Unable to sign in".to_owned(),
                        reason,
                        format!("Sign in on {label} instead"),
                    ));
                }
                None
            }
            (Call::AccountRemove { instance, .. }, Ok(_)) => {
                self.unfinished_borrows.retain(|(_, held)| held != instance);
                None
            }
            (Call::AccountRemove { .. }, Err(_)) => None,
            (Call::BrokerBind { broker_account, .. }, Ok(value)) => {
                let bound = value
                    .get("broker_account")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let pending = self
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.pending_start);
                if pending && broker_account.is_none() {
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.pending_start = false;
                        sheet.starting = false;
                    }
                    self.start_login_now(None);
                    return None;
                }
                let borrowing = self
                    .account_sheet
                    .as_ref()
                    .and_then(|sheet| sheet.item())
                    .is_some_and(|item| item.method == "borrow");
                if borrowing {
                    if bound == *broker_account {
                        let item = self.account_sheet.as_ref().and_then(|sheet| sheet.item());
                        if let Some(item) = item {
                            let slot = Self::borrow_slot(&item);
                            self.unfinished_borrows.retain(|(s, _)| s != &slot);
                        }
                        if let Some(sheet) = &mut self.account_sheet {
                            sheet.borrow_busy = false;
                            sheet.borrow_created = false;
                        }
                        self.advance_item("borrowed", (None, None, None));
                    } else {
                        let label = self
                            .account_sheet
                            .as_ref()
                            .and_then(|sheet| sheet.item().map(|item| item.machine))
                            .unwrap_or_default();
                        if let Some(sheet) = &mut self.account_sheet {
                            sheet.borrow_busy = false;
                            sheet.borrow_error = Some((
                                "Unable to sign in".to_owned(),
                                "The sign-in could not be borrowed.".to_owned(),
                                format!("Sign in on {label} instead"),
                            ));
                        }
                    }
                }
                None
            }
            (Call::BrokerBind { broker_account, .. }, Err(reason)) => {
                let pending = self
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.pending_start);
                if pending && broker_account.is_none() {
                    // Refused: it is still borrowing; the
                    // sheet names it and offers Try again.
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.pending_start = false;
                        sheet.starting = false;
                        sheet.unbind_error = Some(reason);
                    }
                    return None;
                }
                let item = self.account_sheet.as_ref().and_then(|sheet| sheet.item());
                if let Some(item) = item.filter(|item| item.method == "borrow") {
                    self.discard_borrow(&item);
                    let problem = parse_problem(&reason);
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.borrow_busy = false;
                        sheet.borrow_error = Some((
                            problem.0,
                            problem.1,
                            problem
                                .2
                                .unwrap_or_else(|| format!("Sign in on {} instead", item.machine)),
                        ));
                    }
                }
                None
            }
            (Call::Handoff { login_id, .. }, Ok(value)) => {
                let url = value.get("url").and_then(Value::as_str).map(str::to_owned);
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.handoff_asking = false;
                    sheet.authorizing = Some(login_id.clone());
                    sheet.handed_off_id = Some(login_id.clone());
                }
                if let Some(url) = url {
                    self.open_url_pending = Some(url);
                }
                None
            }
            (Call::Handoff { .. }, Err(_)) => {
                // The catch failed; a code still works.
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.handoff_asking = false;
                }
                self.account_sheet_use_code();
                None
            }
            (Call::HandoffCancel { .. }, _) => None,
            (Call::LegacySignIn { .. }, Ok(value)) => {
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.starting = false;
                    sheet.failure = None;
                }
                match crate::terminal::parse_info(&value) {
                    Some(info) => {
                        if let Some(sheet) = &mut self.account_sheet {
                            sheet.legacy_terminal_id = Some(info.id.clone());
                        }
                        self.adopt_login_terminal(info);
                    }
                    None => {
                        if let Some(sheet) = &mut self.account_sheet {
                            sheet.failure = Some(
                                "The daemon answered the sign-in in a shape this build cannot read."
                                    .to_owned(),
                            );
                        }
                    }
                }
                None
            }
            (Call::LegacySignIn { .. }, Err(reason)) => {
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.starting = false;
                    sheet.failure = Some(reason);
                }
                None
            }
            (Call::SharedDefaults, Ok(value)) => {
                let defaults: Vec<(String, String)> = value
                    .get("settings")
                    .and_then(|s| s.get("accounts_shared"))
                    .and_then(|s| s.get("defaults"))
                    .and_then(Value::as_object)
                    .map(|map| {
                        map.iter()
                            .filter_map(|(kind, email)| {
                                email.as_str().map(|email| (kind.clone(), email.to_owned()))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.shared_defaults = defaults;
                    sheet.shared_known = true;
                }
                None
            }
            (Call::SharedDefaults, Err(_)) => None,
            (Call::LoginStart { params, .. }, Ok(value)) => {
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.starting = false;
                    sheet.lost = None;
                }
                match parse_login(&value) {
                    Some(login) => self.adopt_login(login),
                    None => {
                        if let Some(sheet) = &mut self.account_sheet {
                            sheet.failure = Some(
                                "The daemon answered the sign-in in a shape this build cannot read."
                                    .to_owned(),
                            );
                        }
                    }
                }
                let _ = params;
                None
            }
            (Call::LoginStart { params, .. }, Err(reason)) => {
                // Older daemon with no login records: a
                // re-sign-in falls back to its terminal.
                let legacy = reason.contains("unknown method")
                    || reason.contains("not implemented")
                    || reason.contains("method not found");
                let item = self.account_sheet.as_ref().and_then(|sheet| sheet.item());
                if legacy && let Some(item) = item.filter(|item| item.instance.is_some()) {
                    if let Some(sheet) = &mut self.account_sheet {
                        sheet.legacy = true;
                    }
                    let machine = self
                        .account_sheet
                        .as_ref()
                        .and_then(|sheet| sheet.target_machine());
                    self.outbox.push(Call::LegacySignIn {
                        machine,
                        kind: item.kind,
                        instance: item.instance.unwrap_or_default(),
                    });
                    let _ = params;
                    return None;
                }
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.starting = false;
                    sheet.failure = Some(reason);
                }
                None
            }
            (Call::LoginGet { id, .. }, Ok(value)) => {
                let pickup = self
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.retry_pickup);
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.poll_sent_at = None;
                    sheet.retry_pickup = false;
                }
                match parse_login(&value) {
                    Some(login) if &login.id == id => {
                        if pickup && !login.is_live() && login.phase != "signed_in" {
                            let mode = self
                                .account_sheet
                                .as_ref()
                                .and_then(|sheet| sheet.params.as_ref().map(|p| p.mode.clone()))
                                .unwrap_or_else(|| "browser".to_owned());
                            if let Some(sheet) = &mut self.account_sheet {
                                sheet.lost = None;
                                sheet.login = Some(login);
                            }
                            self.account_sheet_restart(&mode);
                        } else {
                            self.adopt_login(login);
                        }
                    }
                    _ => {}
                }
                None
            }
            (Call::LoginGet { machine, .. }, Err(reason)) => {
                let answered = !reason.starts_with("connection lost")
                    && !reason.starts_with("Not connected")
                    && !reason.contains("daemon client stopped")
                    && !reason.contains("could not reach");
                let mut restart = false;
                if let Some(sheet) = &mut self.account_sheet {
                    let pickup = sheet.retry_pickup;
                    sheet.retry_pickup = false;
                    sheet.poll_sent_at = None;
                    if pickup {
                        restart = true;
                        sheet.lost = None;
                    } else if answered {
                        sheet.lost = Some("ended");
                    } else if sheet.silent_since.is_none() {
                        sheet.silent_since = Some(sheet.poll_due);
                    }
                }
                let _ = machine;
                if restart {
                    let mode = self
                        .account_sheet
                        .as_ref()
                        .and_then(|sheet| sheet.params.as_ref().map(|p| p.mode.clone()))
                        .unwrap_or_else(|| "browser".to_owned());
                    self.account_sheet_restart(&mode);
                }
                None
            }
            (Call::LoginInput { .. }, Ok(value)) => {
                if let Some(sheet) = &mut self.account_sheet
                    && sheet.code_state == "sending"
                {
                    sheet.code_state = "idle";
                }
                if let Some(login) = parse_login(&value) {
                    self.adopt_login(login);
                }
                None
            }
            (Call::LoginInput { id, machine, .. }, Err(reason)) => {
                let answered = !reason.starts_with("connection lost")
                    && !reason.starts_with("Not connected")
                    && !reason.contains("daemon client stopped")
                    && !reason.contains("could not reach");
                if let Some(sheet) = &mut self.account_sheet {
                    if answered {
                        sheet.submitted = None;
                    } else {
                        sheet.submitted = Some("unsure");
                    }
                    sheet.code_state = "unsent";
                }
                if answered {
                    self.outbox.push(Call::LoginGet {
                        machine: machine.clone(),
                        id: id.clone(),
                    });
                }
                None
            }
            (Call::LoginCancel { .. }, _) => None,
            (Call::LoginFinish { .. }, Ok(value)) => {
                let login = self
                    .account_sheet
                    .as_ref()
                    .and_then(|sheet| sheet.login.clone())
                    .or_else(|| parse_login(&value));
                match login {
                    Some(login) if self.account_sheet.is_some() => {
                        self.finish_sheet_done(&login);
                    }
                    _ => {
                        self.limits_loading = true;
                        self.limits_requested = true;
                        let call = self.limits_call(true);
                        self.outbox.push(call);
                    }
                }
                None
            }
            (Call::LoginFinish { .. }, Err(reason)) => {
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.finish_busy = false;
                    sheet.kept = false;
                    sheet.handled_id = None;
                    sheet.finish_error = Some(reason);
                }
                None
            }
            (
                Call::ExportThread {
                    thread_id, request, ..
                },
                result,
            ) => {
                if let Some(dialog) = &mut self.export
                    && dialog.thread_id == *thread_id
                {
                    let parsed = result.and_then(|value| {
                        crate::export_thread::parse_built(&value).ok_or_else(|| {
                            "The daemon answered the export in a shape this build cannot read."
                                .to_owned()
                        })
                    });
                    dialog.apply(*request, parsed);
                }
                None
            }
            (Call::ReportDiagnostics { request }, result) => {
                if let Some(dialog) = &mut self.report {
                    let entries = result
                        .map(|value| crate::report_dialog::parse_diagnostics(&value))
                        .unwrap_or_default();
                    dialog.apply_diagnostics(*request, entries);
                }
                None
            }
            (
                Call::WtMergePreview {
                    thread_id, request, ..
                },
                result,
            ) => {
                if let Some(dialog) = &mut self.wt_merge
                    && dialog.thread_id == *thread_id
                {
                    let parsed = result.and_then(|value| {
                        crate::wt_merge::parse_preview(&value).ok_or_else(|| {
                            "The daemon answered the merge preview in a shape this build cannot read."
                                .to_owned()
                        })
                    });
                    dialog.apply_preview(*request, parsed);
                }
                None
            }
            (Call::WtMerge { thread_id, .. }, result) => {
                let refresh = if let Some(dialog) = &mut self.wt_merge
                    && dialog.thread_id == *thread_id
                {
                    let parsed = result.and_then(|value| {
                        crate::wt_merge::parse_result(&value).ok_or_else(|| {
                            "The daemon answered the merge in a shape this build cannot read."
                                .to_owned()
                        })
                    });
                    dialog.apply_merge(parsed)
                } else {
                    false
                };
                if refresh {
                    // Refused confirm: fresh preview beside
                    // the refusal (v1 reload), never a blind
                    // retry of the same heads.
                    self.wt_merge_refresh();
                }
                None
            }
            (Call::PullDetail { target }, result) => {
                let notice = self
                    .follow
                    .apply(prefs, target, result, crate::daemon::now_unix());
                // Master gate (v1 announce): followed notices
                // ride the same `notifications` setting.
                notice.filter(|_| prefs.master)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aside_parse_matches_v1() {
        assert_eq!(parse_aside("/btw why?").as_deref(), Some("why?"));
        assert_eq!(parse_aside("/btw").as_deref(), Some(""));
        assert_eq!(parse_aside("  /btw /btw why?").as_deref(), Some("why?"));
        assert_eq!(parse_aside("/btwfoo"), None);
        assert_eq!(parse_aside("say /btw why"), None);
        // Next-line repeat stays part of the question.
        assert_eq!(parse_aside("/btw\n/btw why").as_deref(), Some("/btw why"));
    }

    #[test]
    fn goal_command_parse() {
        assert_eq!(parse_goal_command("/goal"), Some(GoalCommand::Edit));
        assert_eq!(
            parse_goal_command("/goal ship it"),
            Some(GoalCommand::Set("ship it".into()))
        );
        assert_eq!(parse_goal_command("/goals"), None);
        assert_eq!(parse_goal_command("goal"), None);
    }

    #[test]
    fn prompt_link_round_trip_and_cleaning() {
        let href = prompt_link_href("fix the \u{200b}bug & test", Some("koko"));
        let link = parse_prompt_link(&href).expect("parses");
        assert_eq!(link.text, "fix the bug & test");
        assert_eq!(link.repo.as_deref(), Some("koko"));
        // Tag characters spelling hidden text are stripped+counted.
        let evil = "koko://prompt?text=hi%F3%A0%81%A1there&permission=full";
        let link = parse_prompt_link(evil).expect("parses");
        assert_eq!(link.text, "hithere");
        assert_eq!(link.removed_invisible, 1);
        assert_eq!(parse_prompt_link("koko://thread?text=x"), None);
        assert_eq!(parse_prompt_link("koko://prompt?text=%20"), None);
        assert_eq!(parse_prompt_link("https://example.com/?text=x"), None);
    }

    #[test]
    fn prompt_link_cap_never_splits_a_character() {
        // v1 prompt-links.test.mjs at 4dcaca7: the cap is
        // 8000 UTF-16 code units, so an emoji straddling
        // it drops whole; one ending exactly at it stays.
        let straddling = format!("{}\u{1f600}tail", "a".repeat(7999));
        let link = parse_prompt_link(&prompt_link_href(&straddling, None)).expect("parses");
        assert_eq!(link.text, "a".repeat(7999));
        let exact = format!("{}\u{1f600}", "a".repeat(7998));
        let link = parse_prompt_link(&prompt_link_href(&exact, None)).expect("parses");
        assert_eq!(link.text, exact);
        // Named fields cap the same way (model: 128 units).
        let href = format!(
            "koko://prompt?text=hi&model={}%F0%9F%98%80",
            "m".repeat(127)
        );
        let link = parse_prompt_link(&href).expect("parses");
        assert_eq!(link.model.as_deref(), Some("m".repeat(127).as_str()));
    }

    #[test]
    fn prompt_link_vendor_urls_resolve_to_their_origin() {
        // v1 prompt-links.test.mjs at 4dcaca7.
        for (value, want) in [
            (
                "https://github.com/Efrizalde/Koko",
                "github.com/efrizalde/koko",
            ),
            (
                "https://github.com/efrizalde/koko/pull/45",
                "github.com/efrizalde/koko",
            ),
            (
                "https://www.github.com/efrizalde/koko/tree/main/apps",
                "github.com/efrizalde/koko",
            ),
            (
                "git@github.com:efrizalde/koko.git",
                "github.com/efrizalde/koko",
            ),
            (
                "ssh://git@ssh.github.com:443/efrizalde/koko.git",
                "github.com/efrizalde/koko",
            ),
            ("github.com/efrizalde/koko", "github.com/efrizalde/koko"),
            (
                "https://bitbucket.org/team/api/pull-requests/7",
                "bitbucket.org/team/api",
            ),
            (
                "https://codeberg.org/team/api/src/branch/main",
                "codeberg.org/team/api",
            ),
            (
                "https://gitlab.com/team/sub/app/-/merge_requests/3",
                "gitlab.com/team/sub/app",
            ),
            ("git@gitlab.com:team/sub/app.git", "gitlab.com/team/sub/app"),
            (
                "https://code.example.org:8443/team/sub/app.git",
                "code.example.org/team/sub/app",
            ),
            (
                "https://user:secret@github.com/efrizalde/koko",
                "github.com/efrizalde/koko",
            ),
            (
                "github.com/efrizalde/koko?token=secret",
                "github.com/efrizalde/koko",
            ),
            (
                "git@github.com:efrizalde/koko.git#secret",
                "github.com/efrizalde/koko",
            ),
        ] {
            assert_eq!(
                prompt_link_repo_remote(value).as_deref(),
                Some(want),
                "{value}"
            );
        }
        // Plain names and paths are not origins.
        for value in [
            "koko",
            "efrizalde/koko",
            "/Users/efri/dev/koko",
            "dev/koko",
            "https://github.com/efrizalde",
            "ftp://github.com/efrizalde/koko",
        ] {
            assert_eq!(prompt_link_repo_remote(value), None, "{value}");
        }
        // A credential in the link is never shown.
        assert_eq!(
            prompt_link_repo_label("https://user:secret@github.com/efrizalde/koko/pull/45"),
            "github.com/efrizalde/koko"
        );
        assert!(!prompt_link_repo_label("https://user:secret@example.com/").contains("secret"));
        assert_eq!(
            prompt_link_repo_label("github.com/efrizalde?token=secret"),
            "github.com/efrizalde"
        );
        // A vendor URL matches only its origin project,
        // group members included; plain names as before.
        let koko_remotes = ["github.com/efrizalde/koko".to_owned()];
        let group_remotes = ["gitlab.com/team/sub/app".to_owned()];
        let plain_remotes: [String; 0] = [];
        let projects = [
            ("p1", "koko", "/Users/efri/dev/koko", &koko_remotes[..]),
            ("p2", "group", "/Users/efri/dev/group", &group_remotes[..]),
            ("p3", "plain", "/Users/efri/dev/plain", &plain_remotes[..]),
        ];
        let find = |repo: &str| prompt_link_project_index(projects, repo);
        assert_eq!(find("https://github.com/efrizalde/koko/pull/45"), Some(0));
        assert_eq!(find("https://gitlab.com/team/sub/app/-/issues/1"), Some(1));
        assert_eq!(find("https://github.com/someone-else/koko"), None);
        assert_eq!(find("https://evil.example/efrizalde/koko"), None);
        assert_eq!(find("Koko"), Some(0));
        assert_eq!(find("dev/plain"), Some(2));
    }

    #[test]
    fn migrate_seed_and_path_label() {
        let seed = migration_seed(Some("old"), "/a/old", "new", "/b/new", "User:\nhi");
        assert!(seed.contains("old (`/a/old`)"));
        assert!(seed.contains("continues in new (`/b/new`)"));
        assert!(seed.ends_with("User:\nhi"));
        assert!(migration_seed(None, "/a", "n", "/b", "").ends_with("(no messages yet)"));
        // Hand-off seed framing is v1 `handOff` verbatim,
        // and its create params keep the original's
        // project/permission on the picked agent's
        // default instance (no title/effort).
        let seed = handoff_seed("User:\nhi");
        assert!(seed.starts_with("You are taking over a coding session"));
        assert!(seed.ends_with("Transcript so far:\n\nUser:\nhi"));
        let call = Call::HandOff {
            thread_id: "t1".into(),
            machine: Some("m-studio".into()),
            kind: "claude-code".into(),
            instance: "default".into(),
            model: Some("opus".into()),
        };
        // A remote hand-off names its machine, so the
        // daemon sequences get/create there instead of
        // seeding from the local daemon.
        assert_eq!(call.machine(), Some("m-studio"));
        let params = call.handoff_create_params(
            &json!({"project_id": "p1", "permission_mode": "auto",
                    "title": "Fix it", "effort": "high"}),
            &seed,
        );
        assert_eq!(params["project_id"], json!("p1"));
        assert_eq!(
            params["provider"],
            json!({"kind": "claude-code", "instance": "default"})
        );
        assert_eq!(params["permission_mode"], json!("auto"));
        assert_eq!(params["model"], json!("opus"));
        // An ACP hand-off pins the picked agent instance.
        let acp = Call::HandOff {
            thread_id: "t1".into(),
            machine: None,
            kind: "acp".into(),
            instance: "goose".into(),
            model: None,
        };
        let params = acp.handoff_create_params(&json!({"project_id": "p1"}), &seed);
        assert_eq!(
            params["provider"],
            json!({"kind": "acp", "instance": "goose"})
        );
        assert!(params.get("model").is_none());
        assert!(params.get("title").is_none() && params.get("effort").is_none());
        // A remote migrate names its machine too, so
        // get/create/archive sequence there and the
        // target id is that machine's own.
        let migrate = Call::Migrate {
            thread_id: "t1".into(),
            machine: Some("m-studio".into()),
            project_id: "p-there".into(),
            from_name: None,
            to_name: "Beta".into(),
            to_path: "/there/beta".into(),
            archive: true,
        };
        assert_eq!(migrate.machine(), Some("m-studio"));
        assert_eq!(migration_path_label("/short"), "/short");
        let long = migration_path_label(&format!("/{}", "x".repeat(80)));
        assert_eq!(long.chars().count(), 48);
        assert!(long.contains('…'));
    }

    #[test]
    fn move_sheet_is_machine_only_and_copy_names_the_cancel() {
        use crate::merged::ProjectInstance;
        let copy = |machine: &str, project: &str| ProjectInstance {
            machine_id: machine.into(),
            project_id: project.into(),
        };
        let instances = vec![
            copy("m-home", "p-home"),
            copy("m-zed", "p-zed"),
            copy("m-aye", "p-aye"),
            copy("m-paused", "p-paused"),
        ];
        let machines = vec![
            ("m-home".into(), "Home".into(), true, false),
            ("m-zed".into(), "Zed".into(), false, false),
            ("m-aye".into(), "Aye".into(), true, false),
            ("m-paused".into(), "Paused".into(), true, true),
        ];
        // Owner and paused machines stay out; online
        // first, then name (v1 `forkTargets`).
        let targets = move_targets(&instances, &machines, None, Some("m-home"));
        assert_eq!(
            targets
                .iter()
                .map(|target| target.machine_id.as_str())
                .collect::<Vec<_>>(),
            ["m-aye", "m-zed"]
        );
        assert_eq!(targets[0].project_id, "p-aye");
        assert!(targets[0].online && !targets[1].online);
        // One machine: no targets, no menu row.
        assert!(move_targets(&instances, &machines[..1], None, Some("m-home")).is_empty());
        // The call names only thread, machine, project:
        // no note/agent/model rides along (`3f970aa`).
        let call = Call::MoveThread {
            thread_id: "t1".into(),
            machine: None,
            target_machine: "m-aye".into(),
            target_name: "Aye".into(),
            project_id: "p-aye".into(),
            online: true,
        };
        let (method, params) = call.rpc();
        assert_eq!(method, "threads.move_to_machine");
        assert_eq!(
            params,
            json!({"thread_id": "t1", "machine": "m-aye", "project": "p-aye"})
        );
        // Queued copy: v1 words plus the cancel rule,
        // online and offline alike.
        assert_eq!(
            move_queued_text("Aye", true),
            "Moving to Aye when this turn ends…"
        );
        assert_eq!(
            move_queued_text("Zed", false),
            "Moving to Zed when it is back online."
        );
        for online in [true, false] {
            assert!(
                move_queued_description(online)
                    .contains("Sending a new message before it moves cancels the move."),
                "{online}"
            );
        }
        // Settle closes the sheet and announces with
        // the daemon's target name; a refusal keeps the
        // sheet open with the error named.
        let mut f = Features::default();
        f.open_move("t1".into());
        f.move_busy = true;
        let note = f
            .apply(
                &call,
                Ok(json!({"target_name": "Aye box"})),
                &NotifyPrefs::default(),
            )
            .expect("queued move announces");
        assert!(!f.move_open && !f.move_busy);
        assert!(
            note.notice
                .starts_with("Moving to Aye box when this turn ends…")
        );
        assert!(note.notice.contains("cancels the move."));
        f.open_move("t1".into());
        f.move_busy = true;
        assert!(
            f.apply(&call, Err("no route".into()), &NotifyPrefs::default())
                .is_none()
        );
        assert!(f.move_open && !f.move_busy);
        assert_eq!(
            f.move_error.as_deref(),
            Some("Couldn't move the thread. no route")
        );
    }

    #[test]
    fn quiet_hours_window_wraps_midnight() {
        let quiet = QuietHours {
            enabled: true,
            start: 22,
            end: 7,
        };
        assert!(quiet.contains(23) && quiet.contains(3));
        assert!(!quiet.contains(12) && !quiet.contains(7));
        assert!(!QuietHours::default().contains(23), "off by default");
        let equal = QuietHours {
            enabled: true,
            start: 7,
            end: 7,
        };
        assert!(!equal.contains(7), "equal is no window");
    }

    #[test]
    fn notify_prefs_tolerant_parse_and_round_trip() {
        let prefs = NotifyPrefs::parse(&json!({
            "auto_follow": false,
            "events": { "merged": false, "bogus": false },
            "quiet": { "enabled": true, "start": 23, "end": 99 },
        }));
        assert!(!prefs.auto_follow);
        assert!(!prefs.events[5], "merged off");
        assert!(prefs.events[0], "checks default on");
        assert_eq!(prefs.quiet.start, 23);
        assert_eq!(prefs.quiet.end, 7, "out-of-range hour falls back");
        assert_eq!(NotifyPrefs::parse(&prefs.to_json()), prefs);
    }

    #[test]
    fn usage_prefs_round_trip_and_stale_fix() {
        // Defaults: remaining + Usage tab (v1 desktop).
        assert_eq!(UsagePrefs::parse(&json!({})), UsagePrefs::default());
        assert_eq!(
            UsagePrefs::parse(&json!({"fill-mode": "used", "tab": "limits"})),
            UsagePrefs {
                fill: LimitFill::Used,
                limits_tab: true,
                ..UsagePrefs::default()
            }
        );
        // Junk falls back, never errors (v1 readers).
        assert_eq!(
            UsagePrefs::parse(&json!({"fill-mode": "sideways", "tab": 3})),
            UsagePrefs::default()
        );
        let prefs = UsagePrefs {
            fill: LimitFill::Used,
            limits_tab: true,
            plan_costs: vec![("codex".into(), 20.0)],
            plan_legacy: Some(200.0),
        };
        assert_eq!(UsagePrefs::parse(&prefs.to_json()), prefs);
        assert_eq!(prefs.to_json()["fill-mode"], "used");
        assert_eq!(prefs.to_json()["tab"], "limits");
        // Persistence arms only after the live load.
        let features = Features {
            limits_fill: LimitFill::Used,
            ..Features::default()
        };
        assert!(features.save_usage_prefs().is_ok());
        assert!(!features.usage_prefs_loaded);
        // staleFix: only signed_out, provider + instance.
        let mut entry = ProviderLimits {
            provider: "claude-code".into(),
            limits: Vec::new(),
            updated_at: None,
            plan: None,
            stale: Some("signed_out".into()),
            source: None,
            retry_at: None,
            instance: Some("work".into()),
            account_key: None,
            machine_name: None,
            pooled_from: Vec::new(),
            reset_credits: None,
        };
        assert_eq!(
            stale_fix(&entry),
            Some(("claude-code".to_owned(), Some("work".to_owned())))
        );
        entry.stale = Some("throttled".into());
        assert_eq!(stale_fix(&entry), None);
        entry.stale = None;
        assert_eq!(stale_fix(&entry), None);
    }

    #[test]
    fn usage_parse_and_format() {
        let summary = parse_usage(&json!({
            "rows": [{
                "key": "claude-code", "turns": 12,
                "usage": { "input_tokens": 1500, "output_tokens": 950,
                           "cache_read_tokens": 2000, "cache_write_tokens": 500 },
                "cost_usd": 3.456, "cache_saved_usd": 1.2, "cost_estimated": true,
            }],
            "total": { "key": "", "turns": 12, "usage": {}, "cost_usd": 3.456 },
            "unreadable_turns": 2,
        }))
        .expect("parses");
        assert_eq!(summary.rows[0].input, 2000);
        assert_eq!(summary.rows[0].cached, 2000);
        // Cache reads count in the token total (v1
        // fcd3d08): 2000 in + 950 out + 2000 cached.
        assert_eq!(summary.rows[0].total_tokens(), 4950);
        assert_eq!(usage_amount(&summary.rows[0], 1), 4950.0);
        assert_eq!(summary.unreadable_turns, 2);
        assert_eq!(parse_usage(&json!({})), None);
        assert_eq!(format_tokens(950), "950");
        assert_eq!(format_tokens(12_400), "12.4K");
        assert_eq!(format_tokens(3_000_000), "3M");
        // v1 activity.test.ts billions cases.
        assert_eq!(format_tokens(280_600_000), "280.6M");
        assert_eq!(format_tokens(999_950_000), "1.00B");
        assert_eq!(format_tokens(1_000_000_000), "1.00B");
        assert_eq!(format_tokens(2_543_100_000), "2.54B");
        assert_eq!(format_usd(3.456), "$3.46");
        assert_eq!(format_usd(123.4), "$123");
    }

    #[test]
    fn since_rfc3339_known_instants() {
        // 2026-12-23T00:00:00Z = 1797984000.
        assert_eq!(since_rfc3339(1_797_984_000, 0), "2026-12-23T00:00:00Z");
        assert_eq!(since_rfc3339(1_797_984_000, 30), "2026-11-23T00:00:00Z");
        assert_eq!(since_rfc3339(0, 1), "1969-12-31T00:00:00Z");
    }

    #[test]
    fn activity_buckets_match_v1() {
        // 2026-12-26T12:00:00Z.
        let now = 1_798_286_400;
        assert_eq!(usage_since(now, 0).unwrap(), "2026-12-25T12:00:00Z");
        assert_eq!(usage_since(now, 1).unwrap(), "2026-12-20T00:00:00Z");
        assert_eq!(usage_since(now, 3), None);
        let row = |key: &str, provider: &str, cost: f64| {
            parse_usage(&json!({
                "rows": [{ "key": key, "provider": provider, "turns": 2,
                           "usage": { "input_tokens": 10, "output_tokens": 5 },
                           "cost_usd": cost }],
                "total": { "key": "", "turns": 0, "usage": {} },
            }))
            .unwrap()
            .rows
            .remove(0)
        };
        let rows = vec![
            row("2026-12-26", "codex", 4.0),
            row("2026-12-26", "pi", 1.0),
            row("2026-12-20", "codex", 2.0),
            row("unknown", "codex", 9.0),
            row("2026-12-19", "codex", 9.0),
        ];
        let daily = activity_buckets(&rows, 1, now, 0, "");
        assert_eq!(daily.buckets.len(), 7);
        assert_eq!(daily.buckets[0].label, "Dec 20");
        assert_eq!(daily.buckets[6].parts.len(), 2);
        assert_eq!(daily.unknown, 2);
        let filtered = activity_buckets(&rows, 1, now, 0, "pi");
        assert_eq!(filtered.buckets[6].parts, vec![("pi".to_owned(), 1.0)]);
        let hourly = activity_buckets(&[row("2026-12-26T12", "codex", 1.0)], 0, now, 2, "");
        assert_eq!(hourly.buckets.len(), 25);
        assert_eq!(hourly.buckets[24].label, "12:00");
        assert_eq!(hourly.buckets[24].parts[0].1, 2.0);
        let monthly = activity_buckets(&[row("2024-01-15", "codex", 1.0)], 3, now, 0, "");
        assert!(monthly.stride > 1 && monthly.buckets.len() <= 30);
        assert_eq!(usage_ceiling(0.0, 0), 0.0);
        assert_eq!(usage_ceiling(9.0, 0), 10.0);
        let providers = combine_usage(&rows, "", 1);
        assert_eq!(
            providers.iter().find(|r| r.key == "codex").unwrap().turns,
            8
        );
    }

    #[test]
    fn wt_merge_dialog_flow_and_refusal_refresh() {
        let mut f = Features::default();
        f.open_wt_merge("t1".into(), None, Some("koko/t1".into()));
        assert_eq!(f.outbox.len(), 1);
        let preview_call = f.outbox.remove(0);
        assert_eq!(
            preview_call.rpc(),
            (
                "threads.worktree.merge_preview",
                json!({ "thread_id": "t1" })
            ),
            "default target omitted"
        );
        let preview = json!({
            "source_branch": "koko/t1", "targets": ["main"],
            "target_branch": "main",
            "commits": [{"id": "abcdef1234567", "subject": "fix"}],
            "commit_count": 1, "verdict": "fast_forward",
            "message": "main can fast-forward by 1 commit.",
            "source_head": "abcdef1234567", "target_head": "9999999aaaaaa"
        });
        f.apply(&preview_call, Ok(preview), &NotifyPrefs::default());
        assert!(f.wt_merge.as_ref().unwrap().can_merge());
        f.wt_merge_confirm();
        assert_eq!(f.outbox.len(), 1);
        let merge_call = f.outbox.remove(0);
        assert_eq!(
            merge_call.rpc(),
            (
                "threads.worktree.merge",
                json!({
                    "thread_id": "t1", "target_branch": "main",
                    "expected_source_head": "abcdef1234567",
                    "expected_target_head": "9999999aaaaaa"
                })
            ),
            "confirm carries the previewed heads"
        );
        // Refusal queues a fresh preview; the refetch
        // clears the problem line as v1's effect does
        // (setError(null) on reload), fresh state paints.
        f.apply(
            &merge_call,
            Err("main moved since the preview".into()),
            &NotifyPrefs::default(),
        );
        let dialog = f.wt_merge.as_ref().unwrap();
        assert!(!dialog.busy);
        assert_eq!(dialog.error, None);
        assert_eq!(f.outbox.len(), 1, "preview refetch queued");
        assert_eq!(f.outbox[0].rpc().0, "threads.worktree.merge_preview");
        // A settle for another thread never folds in.
        let other = Call::WtMergePreview {
            machine: None,
            thread_id: "t2".into(),
            target_branch: None,
            request: 99,
        };
        f.apply(&other, Err("nope".into()), &NotifyPrefs::default());
        assert_eq!(f.wt_merge.as_ref().unwrap().error, None);
        f.close_wt_merge();
        assert!(f.wt_merge.is_none());
    }

    #[test]
    fn export_dialog_flow_fetch_and_refusal() {
        let mut f = Features::default();
        f.open_export("t1".into(), Some("m2".into()), "Fix login".into());
        assert_eq!(f.outbox.len(), 1);
        let call = f.outbox.remove(0);
        assert_eq!(call.machine(), Some("m2"), "builds on its machine");
        assert_eq!(call.rpc(), ("threads.export", json!({ "thread_id": "t1" })));
        f.apply(
            &call,
            Ok(json!({
                "export_id": "exp-1", "file_name": "fix-login.zip",
                "size_bytes": 2048, "entries": 4,
                "attachments_included": 1, "attachments_listed": 0,
                "through_seq": 9
            })),
            &NotifyPrefs::default(),
        );
        assert!(f.export.as_ref().unwrap().can_save());
        f.export_save();
        assert_eq!(f.export_fetch_outbox.len(), 1);
        assert_eq!(f.export_fetch_outbox[0].export_id, "exp-1");
        assert_eq!(f.export_fetch_outbox[0].machine.as_deref(), Some("m2"));
        f.export_save();
        assert_eq!(f.export_fetch_outbox.len(), 1, "busy save is one fetch");
        // Refused fetch: toast line, dialog ready again.
        let notice = f.apply_export_fetch(
            "t1",
            "exp-1",
            Err("The export expired. Build it again.".into()),
        );
        assert_eq!(
            notice.as_deref(),
            Some("Unable to save export: The export expired. Build it again.")
        );
        assert!(f.export.as_ref().unwrap().can_save());
        assert!(f.export_pending_save.is_none());
        // A settle for another archive drops.
        f.export_save();
        assert_eq!(f.apply_export_fetch("t1", "exp-other", Ok(vec![1])), None);
        assert!(f.export_pending_save.is_none());
        // Bytes wait for the save panel, busy throughout.
        assert_eq!(f.apply_export_fetch("t1", "exp-1", Ok(vec![80, 75])), None);
        let pending = f.export_pending_save.as_ref().unwrap();
        assert_eq!(pending.file_name, "fix-login.zip");
        assert_eq!(pending.bytes, vec![80, 75]);
        f.close_export();
        assert!(f.export.is_some(), "never closes while saving");
    }

    #[test]
    fn crash_offer_becomes_report_sheet_with_diagnostics() {
        let mut f = Features::default();
        f.open_crash(crate::report_dialog::Draft {
            title: "Crash: boom".into(),
            body: "body".into(),
        });
        assert!(f.outbox.is_empty(), "the offer itself asks nothing");
        f.report_from_crash();
        assert_eq!(f.outbox.len(), 1);
        let call = f.outbox.remove(0);
        assert_eq!(call.rpc(), ("diagnostics.unrecognized", json!({})));
        f.apply(
            &call,
            Ok(json!({ "entries": [
                { "harness": "claude", "native_type": "x", "count": 1, "last_seen": 0 }
            ] })),
            &NotifyPrefs::default(),
        );
        let dialog = f.report.as_ref().expect("sheet");
        assert!(dialog.can_submit());
        assert_eq!(
            dialog.spoken(),
            "1 unrecognized provider event can be added to the report."
        );
        // A refusal settles silent, sheet stays usable.
        f.apply(&call, Err("unknown method".into()), &NotifyPrefs::default());
        assert!(f.report.as_ref().expect("sheet").can_submit());
        f.close_report();
        assert!(f.report.is_none());
    }

    #[test]
    fn aside_cap_and_settle() {
        let mut f = Features::default();
        for i in 0..4 {
            f.ask_aside("t1", format!("q{i}"));
        }
        assert_eq!(f.asides_of("t1").len(), MAX_ASIDES);
        assert_eq!(f.asides_of("t1")[0].question, "q1", "oldest dropped");
        let call = f.outbox.pop().expect("queued");
        f.apply(
            &call,
            Ok(json!({ "answer": "because", "through_seq": 9, "running": true })),
            &NotifyPrefs::default(),
        );
        let last = f.asides_of("t1").pop().expect("card");
        assert!(matches!(
            last.state,
            AsideState::Answered { running: true, .. }
        ));
    }

    #[test]
    fn queued_merge_gate_and_confirmation_follow_v1() {
        // v1 queueMerge.ts: paused mismatch or a
        // relayed/results/system part on either row
        // never merges; confirmation only when an
        // attachment would change paragraph.
        let row = |id: &str, paused: bool, parts: &str| QueuedItem {
            id: id.to_owned(),
            thread_id: "t1".to_owned(),
            message: format!("{{\"parts\":{parts}}}"),
            paused,
            blocked_reason: None,
        };
        let text = |words: &str| format!(r#"[{{"type":"text","text":"{words}"}}]"#);
        let plain = vec![
            row("a", false, &text("first")),
            row("b", false, &text("second")),
        ];
        assert!(can_merge_queued(&plain, "b"));
        assert!(
            !can_merge_queued(&plain, "a"),
            "first row has no predecessor"
        );
        assert!(!can_merge_queued(&plain, "gone"));
        assert_eq!(
            merge_confirmation(&plain, "b"),
            None,
            "text keeps its paragraph"
        );
        let paused = vec![
            row("a", false, &text("first")),
            row("b", true, &text("second")),
        ];
        assert!(
            !can_merge_queued(&paused, "b"),
            "paused mismatch never merges"
        );
        for kind in ["thread_message", "agent_results", "system_row"] {
            let relayed = vec![
                row("a", false, &text("first")),
                row("b", false, &format!(r#"[{{"type":"{kind}"}}]"#)),
            ];
            assert!(!can_merge_queued(&relayed, "b"), "{kind} never folds");
        }
        // Later message opens with an attachment over
        // the first message's text: confirm, in order.
        let opens = vec![
            row("a", false, &text("look at this")),
            row(
                "b",
                false,
                r#"[{"type":"attachment","name":"shot.png","media_type":"image/png"},{"type":"text","text":"and this"}]"#,
            ),
        ];
        assert_eq!(
            merge_confirmation(&opens, "b"),
            Some(vec![
                "Text: look at this".to_owned(),
                "Image: shot.png".to_owned(),
                "Text: and this".to_owned(),
            ])
        );
        // Attachment before text inside one message is
        // interleaved; trailing attachments are not.
        let interleaved = vec![
            row(
                "a",
                false,
                r#"[{"type":"image"},{"type":"text","text":"caption"}]"#,
            ),
            row("b", false, &text("next")),
        ];
        assert_eq!(
            merge_confirmation(&interleaved, "b"),
            Some(vec![
                "Image".to_owned(),
                "Text: caption".to_owned(),
                "Text: next".to_owned(),
            ])
        );
        let trailing = vec![
            row(
                "a",
                false,
                r#"[{"type":"text","text":"see attached"},{"type":"attachment","name":"notes.txt","media_type":"text/plain"}]"#,
            ),
            row("b", false, &text("next")),
        ];
        assert_eq!(merge_confirmation(&trailing, "b"), None);
        // Long first lines truncate at 57 + ellipsis.
        let long = vec![
            row("a", false, &text(&"x".repeat(70))),
            row("b", false, r#"[{"type":"media"}]"#),
        ];
        assert_eq!(
            merge_confirmation(&long, "b"),
            Some(vec![
                format!("Text: {}\u{2026}", "x".repeat(57)),
                "Image".to_owned()
            ])
        );
        // A shortened merge label never splits a
        // character at the cut (v1 queueMerge).
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}";
        let joined = vec![
            row(
                "a",
                false,
                r#"[{"type":"attachment","name":"shot.png","media_type":"image/png"},{"type":"text","text":"see"}]"#,
            ),
            row(
                "b",
                false,
                &text(&format!("{}{family}bbbbb", "a".repeat(56))),
            ),
        ];
        assert_eq!(
            merge_confirmation(&joined, "b"),
            Some(vec![
                "Image: shot.png".to_owned(),
                "Text: see".to_owned(),
                format!("Text: {}{family}\u{2026}", "a".repeat(56)),
            ])
        );
        // Within the limit in characters is not cut for
        // its byte/code-point length.
        let flags = "\u{1F1EF}\u{1F1F5}".repeat(20);
        let flagged = vec![
            row(
                "a",
                false,
                r#"[{"type":"attachment","name":"shot.png","media_type":"image/png"},{"type":"text","text":"see"}]"#,
            ),
            row("b", false, &text(&flags)),
        ];
        assert_eq!(
            merge_confirmation(&flagged, "b"),
            Some(vec![
                "Image: shot.png".to_owned(),
                "Text: see".to_owned(),
                format!("Text: {flags}")
            ])
        );
        // Settle: success closes the confirmation, a
        // refusal keeps it up unbusied with v1 words.
        let mut f = Features {
            queue_merge_confirm: Some(QueueMergeConfirm {
                id: "b".to_owned(),
                busy: true,
            }),
            ..Features::default()
        };
        let call = Call::QueueMerge {
            thread_id: "t1".to_owned(),
            id: "b".to_owned(),
            into_id: "a".to_owned(),
        };
        f.apply(&call, Err("rows moved".to_owned()), &NotifyPrefs::default());
        assert_eq!(
            f.queue_error.as_deref(),
            Some("Unable to merge follow-ups. rows moved")
        );
        assert_eq!(
            f.queue_merge_confirm,
            Some(QueueMergeConfirm {
                id: "b".to_owned(),
                busy: false,
            })
        );
        f.apply(&call, Ok(json!({})), &NotifyPrefs::default());
        assert!(f.queue_merge_confirm.is_none());
        assert!(f.queue_error.is_none());
    }

    #[test]
    fn remembered_queued_edit_settles_gone_changed_attached() {
        let message = r#"{"parts":[{"type":"text","text":"later"}]}"#;
        let list = |text: &str| {
            json!({ "messages": [
                { "id": "q1", "thread_id": "t1",
                  "message": { "parts": [{ "type": "text", "text": text }] } },
            ] })
        };
        let mut f = Features {
            queued_thread: "t1".into(),
            queued_editing: Some(crate::drafts::queued_edit_ref("q1", message)),
            ..Features::default()
        };
        let call = Call::QueueList {
            thread_id: "t1".into(),
        };
        // Row unchanged: edit stays attached, silent.
        let note = f.apply(&call, Ok(list("later")), &NotifyPrefs::default());
        assert!(note.is_none() && f.queued_editing.is_some());
        // Row changed elsewhere: lock clears, named.
        let note = f.apply(&call, Ok(list("changed")), &NotifyPrefs::default());
        assert!(f.queued_editing.is_none());
        assert!(note.is_some_and(|n| n.notice.contains("changed elsewhere")));
        // Row gone: same, with the left-the-queue line.
        f.queued_editing = Some(crate::drafts::queued_edit_ref("q1", message));
        let note = f.apply(
            &call,
            Ok(json!({ "messages": [] })),
            &NotifyPrefs::default(),
        );
        assert!(f.queued_editing.is_none());
        assert!(note.is_some_and(|n| n.notice.contains("left the queue")));
    }

    #[test]
    fn queue_reload_keeps_delivering_optimistic_rows() {
        // v1 loadQueue: a follow-up still on its way
        // to `queue.add` keeps its place across a
        // reload; once listed it is not duplicated.
        let mut f = Features {
            queued_thread: "t1".into(),
            queued: vec![QueuedItem {
                id: "q-new".into(),
                thread_id: "t1".into(),
                message: r#"{"parts":[{"type":"text","text":"soon"}]}"#.into(),
                paused: false,
                blocked_reason: None,
            }],
            queueing: vec!["q-new".into()],
            ..Features::default()
        };
        let call = Call::QueueList {
            thread_id: "t1".into(),
        };
        f.apply(
            &call,
            Ok(json!({ "messages": [] })),
            &NotifyPrefs::default(),
        );
        assert_eq!(f.queued.len(), 1, "optimistic row survives reload");
        f.apply(
            &call,
            Ok(json!({ "messages": [
                { "id": "q-new", "thread_id": "t1",
                  "message": { "parts": [{ "type": "text", "text": "soon" }] } },
            ] })),
            &NotifyPrefs::default(),
        );
        assert_eq!(f.queued.len(), 1, "listed row not duplicated");
    }

    #[test]
    fn uncatalogued_model_names_read_like_v1() {
        // v1 modelName.test.ts cases (7d6028d).
        assert_eq!(uncatalogued_name("muse-spark-1.3"), "Muse Spark 1.3");
        assert_eq!(
            uncatalogued_name("muse-spark-1.3[x=1]"),
            "muse-spark-1.3[x=1]"
        );
        assert_eq!(
            uncatalogued_name("grok-4.7[context=500000,fast=true]"),
            "Grok 4.7"
        );
        assert_eq!(uncatalogued_name("composer-2.5"), "Composer 2.5");
        assert_eq!(
            uncatalogued_name("grok-4.7-high-fast"),
            "grok-4.7-high-fast"
        );
        assert_eq!(uncatalogued_name("claude-opus-5-6"), "Claude Opus 5.6");
        assert_eq!(uncatalogued_name("claude-fable-5-1"), "Claude Fable 5.1");
        assert_eq!(uncatalogued_name("claude-opus-5-20260101"), "Claude Opus 5");
        assert_eq!(uncatalogued_name("opus-5-6"), "opus-5-6");
        assert_eq!(uncatalogued_name("muse-1.3"), "muse-1.3");
    }

    #[test]
    fn queue_parse_preview_summary_and_steer_gate() {
        let value = json!({
            "messages": [
                { "id": "a", "thread_id": "t1", "message": { "parts": [
                    { "type": "text", "text": "first  follow-up" } ] } },
                { "id": "b", "thread_id": "t1", "paused": true, "message": { "parts": [
                    { "type": "image", "media_type": "image/png", "data": "x" } ] } },
                { "id": "c", "thread_id": "other", "message": { "parts": [] } },
            ],
            "blocked": [{ "message_id": "a", "reason": "model cannot see images" }],
            "holds": [{ "thread_id": "t1", "turn_id": "turn9", "reason": "stopped" }],
        });
        let (rows, hold) = parse_queue(&value, "t1");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].blocked_reason.as_deref(),
            Some("model cannot see images")
        );
        assert!(rows[1].paused);
        assert_eq!(hold.as_ref().map(|h| h.turn_id.as_str()), Some("turn9"));
        assert_eq!(queue_hold_label("stopped"), "Paused \u{b7} turn stopped");
        assert_eq!(
            queued_preview(&rows[0].message),
            ("first follow-up".to_owned(), None, 0, false, false)
        );
        assert_eq!(
            queued_preview(&rows[1].message),
            ("Image".to_owned(), None, 1, true, false)
        );
        // Thumbnail source: first inline image only;
        // image attachments have no bytes to paint.
        assert_eq!(queued_thumb_data(&rows[1].message).as_deref(), Some("x"));
        assert_eq!(queued_thumb_data(&rows[0].message), None);
        let attached = json!({ "parts": [
            { "type": "attachment", "name": "shot.png",
              "media_type": "image/png" },
            { "type": "image", "media_type": "image/png", "data": "first" },
            { "type": "image", "media_type": "image/png", "data": "second" },
        ] });
        assert_eq!(
            queued_thumb_data(&attached.to_string()).as_deref(),
            Some("first")
        );
        // Words keep their mention labels as the detail, in
        // prompt order (v1 d80a6a2 tray test).
        let labelled = json!({ "parts": [
            { "type": "mention", "name": "opus", "display_name": "Claude Opus" },
            { "type": "text", "text": "review this" },
            { "type": "skill", "name": "review" },
            { "type": "file_mention", "path": "src/a.ts" },
            { "type": "thread_reference", "title": "Sign-in fix" },
            { "type": "pull_request_reference", "number": 42, "title": "Tray labels" },
        ] });
        assert_eq!(
            queued_preview(&labelled.to_string()),
            (
                "review this".to_owned(),
                Some("@Claude Opus $review @src/a.ts @Sign-in fix #42 Tray labels".to_owned()),
                0,
                false,
                false
            )
        );
        // Structured updates read from their parts, never
        // the raw words riding along (v1 queuedPreview):
        // relayed question, results batch, system row,
        // Koko-sent and untitled senders.
        let inbound = json!({ "parts": [
            { "type": "text", "text": "raw body words" },
            { "type": "thread_message", "purpose": "question",
              "from_thread_id": "t9", "from_title": "Review sign-in",
              "body": "\n# **Can** [this](https://x) wait?\nsecond line" },
        ] });
        assert_eq!(
            queued_preview(&inbound.to_string()),
            (
                "Question from Review sign-in".to_owned(),
                Some("Can this wait?".to_owned()),
                0,
                false,
                true
            )
        );
        let koko_sent = json!({ "parts": [
            { "type": "thread_message", "purpose": "warning", "body": "heads_up" },
        ] });
        assert_eq!(
            queued_preview(&koko_sent.to_string()).0,
            "Warning from Koko"
        );
        assert_eq!(
            queued_preview(&koko_sent.to_string()).1.as_deref(),
            Some("heads_up")
        );
        let results = json!({ "parts": [
            { "type": "agent_results", "items": [
                { "title": "Audit" }, { "title": "Fix" } ] },
            { "type": "image", "media_type": "image/png", "data": "x" },
        ] });
        assert_eq!(
            queued_preview(&results.to_string()),
            (
                "Results from 2 agents".to_owned(),
                Some("Audit: Done\nFix: Done".to_owned()),
                1,
                false,
                true
            )
        );
        // A quota-exhausted delegate names the reason
        // ahead of its error (v1 `resultPreview`).
        let quota = json!({ "parts": [
            { "type": "agent_results", "items": [
                { "title": "Audit", "status": "failed",
                  "terminal_reason": "quota_exhausted",
                  "error": "usage limit reached" } ] },
        ] });
        assert_eq!(
            queued_preview(&quota.to_string()).1.as_deref(),
            Some("Audit: Failed \u{2014} Quota exhausted: usage limit reached")
        );
        let one = json!({ "parts": [
            { "type": "agent_results", "items": [{ "title": "Audit" }] },
        ] });
        assert_eq!(queued_preview(&one.to_string()).0, "Result from 1 agent");
        let system = json!({ "parts": [
            { "type": "system_row", "text": "Setup started" },
        ] });
        assert_eq!(
            queued_preview(&system.to_string()),
            ("Setup started".to_owned(), None, 0, false, true)
        );
        // Long file mentions keep folder + name (fileLabel).
        let long_path = json!({ "parts": [
            { "type": "text", "text": "see" },
            { "type": "file_mention",
              "path": "apps/gpuix/src/requests/ComposerTray.tsx" },
        ] });
        assert_eq!(
            queued_preview(&long_path.to_string()).1.as_deref(),
            Some("@\u{2026}/requests/ComposerTray.tsx")
        );
        // Refusals name their own action (v1 reportError).
        let mut f = Features::default();
        for (call, words) in [
            (
                Call::QueueRemove {
                    thread_id: "t1".to_owned(),
                    id: "a".to_owned(),
                },
                "Unable to remove follow-up. no",
            ),
            (
                Call::QueueSetPaused {
                    thread_id: "t1".to_owned(),
                    id: "a".to_owned(),
                    paused: true,
                },
                "Unable to pause follow-up. no",
            ),
            (
                Call::QueueSetPaused {
                    thread_id: "t1".to_owned(),
                    id: "a".to_owned(),
                    paused: false,
                },
                "Unable to resume follow-up. no",
            ),
            (
                Call::QueueResume {
                    thread_id: "t1".to_owned(),
                    turn_id: "turn9".to_owned(),
                },
                "Unable to resume the queued messages. no",
            ),
        ] {
            f.apply(&call, Err("no".to_owned()), &NotifyPrefs::default());
            assert_eq!(f.queue_error.as_deref(), Some(words));
        }
        assert_eq!(
            queued_draft(&rows[0].message).map(|d| d.text).as_deref(),
            Some("first  follow-up")
        );
        // Inline image bytes cannot round-trip yet.
        assert_eq!(queued_draft(&rows[1].message), None);
        // Attachment rows seed borrowed chips (deduped
        // by asset); mentions/skills return as words.
        let with_file = json!({ "parts": [
            { "type": "text", "text": "see " },
            { "type": "file_mention", "path": "src/a.ts" },
            { "type": "text", "text": " " },
            { "type": "skill", "name": "review" },
            { "type": "attachment", "asset_id": "a1", "name": "shot.png",
              "media_type": "image/png", "size": 42 },
            { "type": "attachment", "asset_id": "a1", "name": "shot.png",
              "media_type": "image/png", "size": 42 },
        ] });
        let draft = queued_draft(&with_file.to_string()).expect("editable");
        assert_eq!(draft.text, "see @src/a.ts $review");
        assert_eq!(
            draft.attachments,
            vec![QueuedSeed {
                asset_id: "a1".into(),
                name: "shot.png".into(),
                media_type: "image/png".into(),
                size: 42,
            }]
        );
        assert_eq!(queued_summary(3, 0, None), "3 queued");
        assert_eq!(queued_summary(3, 1, None), "3 queued \u{b7} 1 paused");
        assert_eq!(queued_summary(3, 3, None), "3 queued \u{b7} paused");
        assert_eq!(
            queued_summary(2, 0, hold.as_ref()),
            "2 queued \u{b7} paused"
        );
        assert!(can_steer("claude-code"));
        assert!(!can_steer("opencode"));
        // 9f61367 STEERABLE gains grok-build.
        assert!(can_steer("grok-build"));
        // 7d6028d STEERABLE gains muse.
        assert!(can_steer("muse"));
        // Queue-join gating + palQueueNote (v1 steering.ts).
        assert!(supports_pal_join(&[PAL_QUEUE_JOIN_FEATURE.into()]));
        assert!(!supports_pal_join(&["queue.pause.v1".into()]));
        assert!(!supports_pal_join(&[]));
        assert_eq!(
            pal_queue_note("Miso", "awaiting-approval", "codex", None).as_deref(),
            Some("Answer above and Miso reads this")
        );
        assert_eq!(pal_queue_note("Miso", "idle", "codex", None), None);
        // Joins the running turn: silence.
        assert_eq!(pal_queue_note("Miso", "running", "codex", None), None);
        // Confirms later / cannot steer: waits, named.
        assert_eq!(
            pal_queue_note("Miso", "running", "cursor", None).as_deref(),
            Some("Miso reads this next")
        );
        assert_eq!(
            pal_queue_note("", "running", "opencode", None).as_deref(),
            Some("your Pal reads this next")
        );
        // Antigravity joins only from 1.5.
        assert_eq!(
            pal_queue_note("Miso", "running", "antigravity", Some("1.4.2")).as_deref(),
            Some("Miso reads this next")
        );
        assert_eq!(
            pal_queue_note("Miso", "running", "antigravity", Some("1.5.0")),
            None
        );
        assert_eq!(pal_queue_note("Miso", "running", "antigravity", None), None);
        // Pal always-send wait reasons (v1 palQueueNote):
        // joining providers say nothing, the rest name
        // when the Pal reads it.
        assert_eq!(pal_queue_note("Riri", "running", "claude-code", None), None);
        assert_eq!(
            pal_queue_note("Riri", "running", "cursor", None).as_deref(),
            Some("Riri reads this next")
        );
        assert_eq!(
            pal_queue_note("", "running", "grok-build", None).as_deref(),
            Some("your Pal reads this next")
        );
        assert_eq!(
            pal_queue_note("Riri", "running", "opencode", None).as_deref(),
            Some("Riri reads this next")
        );
        assert_eq!(
            pal_queue_note("Riri", "awaiting-approval", "claude-code", None).as_deref(),
            Some("Answer above and Riri reads this")
        );
        assert_eq!(pal_queue_note("Riri", "idle", "cursor", None), None);
        assert_eq!(
            pal_queue_note("Riri", "running", "antigravity", Some("1.4.2")).as_deref(),
            Some("Riri reads this next")
        );
        assert_eq!(
            pal_queue_note("Riri", "running", "antigravity", Some("1.5.0")),
            None
        );
        // Wire shapes (v1 store.ts).
        let (method, params) = Call::QueueMove {
            thread_id: "t1".into(),
            id: "b".into(),
            anchor_id: "a".into(),
        }
        .rpc();
        assert_eq!(method, "queue.move");
        assert_eq!(params["anchor_id"], "a");
        let (method, _) = Call::QueueSteer {
            thread_id: "t1".into(),
            id: "a".into(),
            message: "{}".into(),
        }
        .rpc();
        assert_eq!(method, "queue.remove", "steer leaves queue first");
    }

    #[test]
    fn rail_windows_split_5h_weekly_and_ring_arcs() {
        let now = 1_800_000_000;
        let win = |name: &str, used: f64, minutes: Option<i64>| LimitWindow {
            name: name.into(),
            used_percent: used,
            window_minutes: minutes,
            resets_at: None,
            resets_text: None,
        };
        let entry = ProviderLimits {
            provider: "claude-code".into(),
            limits: vec![
                win("five_hour", 30.0, Some(300)),
                win("Opus this week", 80.0, None),
                win("seven_day", 55.0, Some(10_080)),
                win("monthly", 99.0, Some(43_200)),
            ],
            updated_at: Some("2026-12-23T00:00:00Z".into()),
            plan: None,
            stale: None,
            source: None,
            retry_at: None,
            instance: None,
            account_key: None,
            machine_name: None,
            pooled_from: Vec::new(),
            reset_credits: None,
        };
        let windows = rail_windows(&entry, now);
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].label, "5h");
        assert_eq!(windows[0].used, Some(30.0));
        // Weekly takes the tightest weekly reading (Opus).
        assert_eq!(windows[1].label, "Weekly");
        assert_eq!(windows[1].used, Some(80.0));
        // Other quotas alone keep one full ring.
        let other = ProviderLimits {
            limits: vec![win("monthly", 40.0, Some(43_200))],
            ..entry
        };
        let windows = rail_windows(&other, now);
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].half, None);
        assert_eq!(windows[0].used, Some(40.0));
        // One window alone fills the whole ring (#1912):
        // weekly-only and 5h-only providers, tightest of
        // everything they report, no half label.
        for limits in [
            vec![win("Weekly", 1.0, Some(10_080))],
            vec![win("5 hours", 20.0, Some(300))],
            vec![
                win("Weekly", 1.0, Some(10_080)),
                win("monthly", 70.0, Some(43_200)),
            ],
        ] {
            let single = ProviderLimits {
                limits,
                ..other.clone()
            };
            let windows = rail_windows(&single, now);
            assert_eq!(windows.len(), 1, "{windows:?}");
            assert_eq!(windows[0].half, None);
            assert_eq!(windows[0].label, "");
        }
        let weekly_only = ProviderLimits {
            limits: vec![win("Weekly", 1.0, Some(10_080))],
            ..other
        };
        assert_eq!(rail_windows(&weekly_only, now)[0].used, Some(1.0));
        // Bare primary without a length is not a 5h window.
        assert_eq!(window_label(&win("primary", 1.0, None)), "primary");
        assert_eq!(window_label(&win("primary", 1.0, Some(300))), "5h");
        // Arc geometry: 5h track is the shorter top arc,
        // weekly the longer bottom one; full weekly fill
        // past 180 degrees uses the large-arc flag.
        let top = ring_arc_path(Some(RailHalf::Top), 1.0);
        let bottom = ring_arc_path(Some(RailHalf::Bottom), 1.0);
        assert!(top.starts_with("M 2.863 7.356"), "{top}");
        assert!(bottom.contains(" 0 1 1 "), "{bottom}");
        assert!(ring_arc_path(None, 1.0).matches('A').count() == 2);
        assert_eq!(
            limit_screen_reader_text(38.4),
            "38 percent used, 62 percent left"
        );
    }

    #[test]
    fn limits_parse_groups_labels_pace_stale() {
        let limits = parse_limits(&json!({
            "providers": [{ "provider": "codex", "plan": "Pro",
                "limits": [{ "name": "primary", "used_percent": 38.0,
                             "window_minutes": 300, "resets_at": 1_800_000_000 }] }],
            "accounts": [{ "provider": "claude-code", "instance": "work",
                "account_key": "claude-code:a@example.com",
                "pooled_from": ["m1", "m2"], "reset_credits": { "available": 1 },
                "updated_at": "2026-12-23T00:00:00Z", "stale": "signed_out",
                "limits": [
                    { "name": "five_hour", "used_percent": 80.0,
                      "window_minutes": 300, "resets_at": 1_800_000_000 },
                    { "name": "seven_day_opus", "used_percent": 10.0,
                      "window_minutes": 10080, "resets_at": 1_800_100_000 },
                    { "name": "Cursor meters", "used_percent": 150.0,
                      "window_minutes": null, "resets_at": null,
                      "resets_text": "Jan 1" }] }],
            "account_summaries": [{ "key": "claude-code:a@example.com",
                "provider": { "kind": "claude-code", "instance": "work" },
                "name": "Work", "is_default": true,
                "identity": { "plan": "Max" } }],
            "machines": [{ "name": "desk", "stale": false },
                         { "name": "lap", "stale": true,
                           "updated_at": "2026-12-22T00:00:00Z" }],
            "quota_sources": [{ "id": "q1", "name": "Mine",
                "provider": "codex", "ok": false, "error": "boom" }],
            "refreshing": ["codex"],
        }))
        .expect("parses");
        assert_eq!(parse_limits(&json!({})), None);
        let groups = limits.groups_excluding(&[]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "codex", "provider order first-seen");
        assert_eq!(groups[1].1.len(), 1, "pooled account card");
        assert_eq!(limit_card_title(groups[1].1[0]), "Work");
        let windows = &groups[1].1[0].entry.limits;
        assert_eq!(limit_label(&windows[0]), "5h");
        assert_eq!(limit_label(&windows[1]), "Opus");
        assert_eq!(
            limit_label(&windows[2]),
            "Cursor meters",
            "custom untouched"
        );
        assert_eq!(limit_label(&groups[0].1[0].entry.limits[0]), "5h");
        let now = 1_800_000_000 - 150 * 60; // half the 5h window gone
        assert_eq!(limit_usage_label(&windows[0], now), "80% used · 20% left");
        assert_eq!(limit_fill_percent(80.0, LimitFill::Remaining), 20.0);
        assert_eq!(limit_fill_percent(80.0, LimitFill::Used), 80.0);
        assert_eq!(limit_tone(80.0), "warning");
        let (even_left, pace, short) = limit_pace(&windows[0], now).expect("pace");
        assert!((even_left - 50.0).abs() < 0.01);
        assert!(short && pace.starts_with("Runs out in"), "{pace}");
        assert_eq!(
            limit_reset_label(&windows[0], now).as_deref(),
            Some("Resets in 2h 30m")
        );
        assert_eq!(
            limit_reset_label(&windows[2], now).as_deref(),
            Some("Resets Jan 1")
        );
        // v1 resetIn past a day, on the reader's clock:
        // weekday + clock inside six days, month + day
        // beyond, both shifting with the zone. Reset
        // 2026-12-30T15:04Z is Wed 3:04 PM UTC, Thu
        // 12:04 AM in Tokyo; 2027-01-05T20:00Z is Jan 5
        // UTC, Jan 6 in Tokyo.
        let window = |resets_at: i64| LimitWindow {
            name: String::new(),
            used_percent: 0.0,
            window_minutes: None,
            resets_at: Some(resets_at),
            resets_text: None,
        };
        let reset = parse_iso_unix("2026-12-30T15:04:00Z").expect("instant");
        let two_days_before = reset - 2 * 86_400;
        assert_eq!(
            limit_reset_label_at(&window(reset), two_days_before, |_| 0).as_deref(),
            Some("Resets Wed 3:04 PM")
        );
        assert_eq!(
            limit_reset_label_at(&window(reset), two_days_before, |_| 9 * 3600).as_deref(),
            Some("Resets Thu 12:04 AM")
        );
        let far = parse_iso_unix("2027-01-05T20:00:00Z").expect("instant");
        assert_eq!(
            limit_reset_label_at(&window(far), far - 7 * 86_400, |_| 0).as_deref(),
            Some("Resets Jan 5")
        );
        assert_eq!(
            limit_reset_label_at(&window(far), far - 7 * 86_400, |_| 9 * 3600).as_deref(),
            Some("Resets Jan 6")
        );
        // Harness words are trimmed; blank paints nothing.
        let words = LimitWindow {
            resets_at: None,
            resets_text: Some("  Dec 19, 3:10am (Asia/Jakarta)  ".to_owned()),
            ..window(0)
        };
        assert_eq!(
            limit_reset_label_at(&words, now, |_| 0).as_deref(),
            Some("Resets Dec 19, 3:10am (Asia/Jakarta)")
        );
        let blank = LimitWindow {
            resets_text: Some("   ".to_owned()),
            ..words
        };
        assert_eq!(limit_reset_label_at(&blank, now, |_| 0), None);
        // Reset since reading: number unknown, named.
        assert_eq!(
            limit_usage_label(&windows[0], 1_800_000_001),
            "Not read since reset"
        );
        let caption = stale_caption(groups[1].1[0].entry, now).expect("stale");
        assert!(caption.contains("Sign in to Claude Code"), "{caption}");
        assert_eq!(
            parse_iso_unix("2026-12-23T09:00:00+09:00"),
            parse_iso_unix("2026-12-23T00:00:00Z")
        );
        assert_eq!(
            updated_ago(Some("2026-12-23T00:00:00Z"), 1_797_984_000 + 4 * 60).as_deref(),
            Some("4 min ago")
        );
        let (method, params) = Call::Limits {
            refresh: true,
            untracked: vec!["pi".into()],
            at_defaults: 0,
        }
        .rpc();
        assert_eq!(method, "usage.limits");
        assert_eq!(
            params,
            json!({ "cached": true, "all_accounts": true,
                    "pooled": true, "refresh": true,
                    "untracked_providers": ["pi"] })
        );
        let (_, params) = Call::Limits {
            refresh: false,
            untracked: Vec::new(),
            at_defaults: 0,
        }
        .rpc();
        assert!(params.get("refresh").is_none(), "cached entry read");
    }

    #[test]
    fn call_rpc_shapes() {
        let (method, params) = Call::GoalSet {
            thread_id: "t".into(),
            text: "ship".into(),
            paused: Some(true),
            expected_revision: 3,
        }
        .rpc();
        assert_eq!(method, "threads.goal.set");
        assert_eq!(params["paused"], json!(true));
        assert_eq!(params["expected_revision"], json!(3));
        let (method, params) = Call::Usage {
            period: 3,
            group: 1,
            since: None,
            timeline: false,
        }
        .rpc();
        let (_, timeline) = Call::Usage {
            period: 0,
            group: 0,
            since: None,
            timeline: true,
        }
        .rpc();
        assert_eq!(timeline["group_by"], json!("day_hour"));
        assert_eq!(method, "usage.summary");
        assert_eq!(params["group_by"], json!("model"));
        assert!(params.get("since").is_none(), "all time omits since");
    }

    #[test]
    fn active_hours_grid_and_week() {
        // 2026-12-27 is a Sunday; Tokyo (UTC+9) Monday
        // of that week is 2026-12-21, since = Dec 20
        // 15:00Z. Pinned offset, host zone irrelevant.
        let now = parse_iso_unix("2026-12-27T03:00:00Z").expect("iso");
        let tokyo = |_: i64| 9 * 3600;
        assert_eq!(usage_hours_since(now, 0, tokyo), "2026-12-20T15:00:00Z");
        assert_eq!(usage_hours_since(now, 3, tokyo), "2026-11-29T15:00:00Z");
        let monday = local_week_start(now, 0, tokyo);
        let row = |key: &str, turns: u64, input: u64, unmeasured: u64| UsageRow {
            key: key.into(),
            turns,
            input,
            output: 0,
            cached: 0,
            cost_usd: 0.0,
            cache_saved_usd: None,
            estimated: false,
            unpriced: false,
            provider: Some("codex".into()),
            unmeasured_turns: unmeasured,
            partial_turns: 0,
        };
        let rows = vec![
            row("2026-12-21T09", 2, 100, 0),
            row("2026-12-21T10", 5, 400, 1),
            row("2026-12-27T10", 5, 0, 5),
            row("unknown", 3, 0, 3),
            row("2026-12-20T10", 9, 900, 0),
        ];
        let grid = hour_grid(&rows, monday);
        assert_eq!(grid.days.len(), 7);
        assert_eq!(grid.days[0].day, "2026-12-21");
        assert_eq!(grid.days[6].day, "2026-12-27");
        assert_eq!(grid.max_tokens, 400);
        assert_eq!(grid.unknown_turns, 3);
        // Hour 10 has 10 turns, hour 9 has 2.
        assert_eq!(grid.busiest_hour, Some(10));
        let cell = &grid.days[0].cells[10];
        assert_eq!(hour_cell_level(cell, grid.max_tokens), 1.0);
        assert_eq!(
            hour_cell_summary(cell, "Dec 21"),
            "Dec 21, 10:00: 5 turns, 400 tokens, 1 without usage"
        );
        let unknown = &grid.days[6].cells[10];
        assert_eq!(hour_cell_level(unknown, grid.max_tokens), 0.0);
        assert_eq!(
            hour_cell_summary(unknown, "Dec 27"),
            "Dec 27, 10:00: 5 turns, usage unknown"
        );
        assert_eq!(
            hour_cell_summary(&grid.days[0].cells[0], "Dec 21"),
            "Dec 21, 00:00: no turns"
        );
        // RPC shape (v1 ActiveHours call).
        let (method, params) = Call::UsageHours {
            since: "2026-11-29T15:00:00Z".into(),
            offset_minutes: 540,
        }
        .rpc();
        assert_eq!(method, "usage.summary");
        assert_eq!(params["group_by"], json!("day_hour"));
        assert_eq!(params["utc_offset_minutes"], json!(540));
        assert_eq!(params["since"], json!("2026-11-29T15:00:00Z"));
        // Week move: back expands cache in +3 chunks,
        // forward clamps at the current week.
        let mut f = Features::default();
        for _ in 0..4 {
            f.move_usage_hours(-1);
        }
        assert_eq!((f.usage_hours_back, f.usage_hours_oldest), (4, 7));
        for _ in 0..9 {
            f.move_usage_hours(1);
        }
        assert_eq!(f.usage_hours_back, 0);
    }

    #[test]
    fn plan_value_multiples_and_migration() {
        // Mirrors v1 usage/planValue.test.ts at a29d4c6.
        // 30 days: each monthly price is the period cost.
        assert_eq!(plan_value_multiple(400.0, 20.0, 2), Some(20.0));
        assert_eq!(plan_value_multiple(600.0, 200.0, 2), Some(3.0));
        let combined =
            plan_combined_multiple(&[(400.0, Some(20.0)), (600.0, Some(200.0))], 2).unwrap();
        assert!((combined - 1000.0 / 220.0).abs() < 1e-9);
        // An agent with no price stays out of the combined.
        assert_eq!(
            plan_combined_multiple(&[(400.0, Some(20.0)), (600.0, None)], 2),
            Some(20.0)
        );
        assert_eq!(plan_combined_multiple(&[(400.0, None)], 2), None);
        assert_eq!(
            plan_combined_multiple(&[(400.0, Some(20.0))], 3),
            None,
            "all time shows no multiple"
        );
        // 24h counts one day, 7 days counts seven.
        assert_eq!(plan_period_cost(300.0, 0), Some(10.0));
        assert_eq!(plan_period_cost(300.0, 1), Some(70.0));
        assert_eq!(plan_multiple_label(5.64), "5.6\u{d7}");
        assert_eq!(plan_multiple_label(23.6), "24\u{d7}");
        assert_eq!(plan_multiple_label(1234.6), "1,235\u{d7}");
        // Legacy migration: one agent takes it, else stays.
        assert_eq!(
            migrate_legacy_plan(Some(200.0), &["codex".into()]),
            (vec![("codex".into(), 200.0)], None)
        );
        assert_eq!(
            migrate_legacy_plan(Some(200.0), &["codex".into(), "claude-code".into()]),
            (Vec::new(), Some(200.0))
        );
        assert_eq!(
            migrate_legacy_plan(Some(200.0), &[]),
            (Vec::new(), Some(200.0))
        );
        assert_eq!(
            migrate_legacy_plan(None, &["codex".into()]),
            (Vec::new(), None)
        );
        assert_eq!(
            migrate_legacy_plan(Some(0.0), &["codex".into()]),
            (Vec::new(), None)
        );
        // Stored prices keep only usable numbers.
        assert_eq!(
            clean_plan_prices(Some(
                &json!({"codex": 20, "omp": "nope", "pi": -5, "cursor": 0, "claude-code": "200"})
            )),
            vec![("codex".into(), 20.0), ("claude-code".into(), 200.0)]
        );
        assert!(clean_plan_prices(None).is_empty());
        assert!(clean_plan_prices(Some(&json!(200))).is_empty());
    }

    #[test]
    fn plan_cost_save_clear_and_assign() {
        let mut f = Features {
            plan_draft: TextEdit::new("$25.50/mo"),
            ..Features::default()
        };
        f.save_plan_cost("codex");
        assert_eq!(f.plan_price("codex"), Some(25.50));
        assert!(f.plan_edit.is_none());
        // Blank clears back to unpriced.
        f.plan_draft = TextEdit::new("");
        f.save_plan_cost("codex");
        assert_eq!(f.plan_price("codex"), None);
        // Unassigned legacy assigns once and names the move.
        f.plan_legacy = Some(200.0);
        f.assign_plan_legacy("claude-code");
        assert_eq!(f.plan_price("claude-code"), Some(200.0));
        assert_eq!(f.plan_legacy, None);
        assert_eq!(f.plan_moved_to.as_deref(), Some("claude-code"));
    }

    #[test]
    fn usage_profile_highlights_and_calendar() {
        // Mirrors v1 usage/profile.test.ts at a29d4c6.
        let row = |key: &str, turns: u64, tokens: u64, unmeasured: u64| UsageRow {
            key: key.into(),
            turns,
            input: tokens,
            output: 0,
            cached: 0,
            cost_usd: 0.0,
            cache_saved_usd: None,
            estimated: false,
            unpriced: false,
            provider: None,
            unmeasured_turns: unmeasured,
            partial_turns: 0,
        };
        // Most worked is by turns, never token telemetry.
        let rows = [row("api", 3, 10, 0), row("web", 5, 0, 5)];
        assert_eq!(most_worked(&rows).map(|(r, _)| r.key.as_str()), Some("web"));
        assert!(most_worked(&[]).is_none());
        let tiles = usage_highlights(
            &[row("unknown", 6, 0, 0), row("api", 4, 0, 0)],
            &[row("codex", 1, 0, 0), row("claude-code", 9, 0, 0)],
            &[],
        );
        let got: Vec<(&str, &str, &str)> = tiles
            .iter()
            .map(|t| (t.title, t.value.as_str(), t.detail.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("Most-worked project", "Unknown project", "60% of 10 turns"),
                ("Top agent", "Claude Code", "90% of 10 turns"),
            ]
        );
        assert_eq!(
            (
                tiles[0].share,
                tiles[0].total_turns,
                tiles[0].winner_key.as_str()
            ),
            (60, 10, "unknown")
        );
        assert_eq!(tiles[1].winner_key, "claude-code");
        // Sunday 2026-12-27, Tokyo: two Monday-first
        // weeks fold local hours into days.
        let now = parse_iso_unix("2026-12-27T03:00:00Z").expect("iso");
        let tokyo = |_: i64| 9 * 3600;
        let calendar = token_calendar(
            &[
                row("2026-12-21T09", 2, 100, 0),
                row("2026-12-21T22", 1, 50, 0),
                row("2026-12-27T08", 1, 0, 1),
                row("unknown", 4, 0, 0),
            ],
            2,
            local_week_start(now, 1, tokyo),
            local_today_days(now, tokyo),
        );
        assert_eq!(calendar.weeks.len(), 2);
        assert_eq!(calendar.weeks[0][0].day, "2026-12-14");
        let monday = &calendar.weeks[1][0];
        assert_eq!(
            (monday.day.as_str(), monday.turns, monday.tokens),
            ("2026-12-21", 3, 150)
        );
        assert!(day_unknown(&calendar.weeks[1][6]));
        assert_eq!(
            (
                calendar.tokens,
                calendar.turns,
                calendar.unknown_turns,
                calendar.active_days,
                calendar.max_tokens
            ),
            (150, 4, 5, 2, 150)
        );
        assert_eq!(
            calendar_caption(&calendar),
            "150 tokens · 2 active days · 5 turns with unknown usage"
        );
        // A week running past today marks the rest future.
        let wed = parse_iso_unix("2026-12-23T00:00:00Z").expect("iso");
        let calendar = token_calendar(
            &[],
            1,
            local_week_start(wed, 0, tokyo),
            local_today_days(wed, tokyo),
        );
        let future: Vec<bool> = calendar.weeks[0].iter().map(|c| c.future).collect();
        assert_eq!(future, [false, false, false, true, true, true, true]);
        assert_eq!(calendar_caption(&calendar), "No turns in the last 26 weeks");
        // Levels grow with tokens; unknown days unfilled.
        let cell = |turns: u64, tokens: u64, unmeasured: u64| DayCell {
            day: "d".into(),
            turns,
            tokens,
            unmeasured,
            future: false,
        };
        assert_eq!(day_level(&cell(0, 0, 0), 100), 0);
        assert_eq!(day_level(&cell(2, 0, 2), 100), 0);
        assert_eq!(day_level(&cell(1, 1, 0), 100), 1);
        assert_eq!(day_level(&cell(1, 100, 0), 100), 4);
        assert_eq!(
            day_summary(&cell(2, 0, 2), "Dec 27"),
            "Dec 27: 2 turns, tokens unknown"
        );
        assert_eq!(
            day_summary(&cell(3, 90, 1), "Dec 27"),
            "Dec 27: 3 turns, 90 tokens, 1 without usage"
        );
        // RPC shapes (v1 UsageProfile calls).
        let (method, params) = Call::UsageProfile {
            group_by: "project",
            since: Some("2026-12-20T00:00:00Z".into()),
            offset_minutes: None,
        }
        .rpc();
        assert_eq!(method, "usage.summary");
        assert_eq!(params["group_by"], json!("project"));
        assert!(params.get("utc_offset_minutes").is_none());
        let (_, params) = Call::UsageProfile {
            group_by: "day_hour",
            since: Some("2026-06-28T15:00:00Z".into()),
            offset_minutes: Some(540),
        }
        .rpc();
        assert_eq!(params["utc_offset_minutes"], json!(540));
    }

    #[test]
    fn redeem_dialog_rpc_and_settle() {
        let (method, params) = Call::RedeemReset {
            provider: "codex".into(),
            instance: "default".into(),
            window: "primary".into(),
        }
        .rpc();
        assert_eq!(method, "usage.reset_credit.redeem");
        assert_eq!(
            params,
            json!({ "provider": { "kind": "codex", "instance": "default" },
                    "window": "primary", "confirm": true })
        );
        // Unnamed windows redeem by their painted label (v1).
        let entry = parse_provider_limits(&json!({
            "provider": "codex",
            "limits": [{ "used_percent": 90.0, "window_minutes": 300 },
                       { "name": "weekly", "used_percent": 10.0,
                         "window_minutes": 10080 }],
            "reset_credits": { "available": 2, "redeemable": true },
        }))
        .expect("entry");
        assert_eq!(
            UsageDialog::redeem_windows(&entry),
            [
                ("5h".to_owned(), "5h".to_owned()),
                ("weekly".to_owned(), "Weekly".to_owned())
            ]
        );
        let mut f = Features {
            usage_dialog: Some(UsageDialog::Redeem {
                entry,
                account_name: "Work".into(),
                window: "primary".into(),
                busy: true,
                answer: None,
                failed: false,
            }),
            ..Features::default()
        };
        let call = Call::RedeemReset {
            provider: "codex".into(),
            instance: "default".into(),
            window: "primary".into(),
        };
        // Failure: verbatim line, retry stays offered, no
        // limits re-read queued.
        f.apply(
            &call,
            Err("no credits left".into()),
            &NotifyPrefs::default(),
        );
        assert!(f.outbox.is_empty());
        assert!(matches!(
            &f.usage_dialog,
            Some(UsageDialog::Redeem { busy: false, failed: true, answer: Some(a), .. })
                if a == "no credits left"
        ));
        // Success: answer verbatim + limits re-read (v1
        // onDone = refreshAll).
        f.apply(
            &call,
            Ok(json!({ "message": "Reset applied." })),
            &NotifyPrefs::default(),
        );
        assert!(matches!(
            &f.usage_dialog,
            Some(UsageDialog::Redeem { busy: false, failed: false, answer: Some(a), .. })
                if a == "Reset applied."
        ));
        assert_eq!(
            f.outbox,
            [Call::Limits {
                refresh: true,
                untracked: Vec::new(),
                at_defaults: 0,
            }]
        );
    }
    #[test]
    fn saved_defaults_project_without_reprobe() {
        // v1 defaultSwitch.test.ts (#2442): keyless
        // Antigravity switches by saved default_account.
        let row = |kind: &str, instance: &str, is_default: bool| {
            parse_limit_account(&json!({
                "provider": { "kind": kind, "instance": instance },
                "name": instance, "is_default": is_default,
            }))
            .expect("row")
        };
        let flags = |rows: &[LimitAccount]| {
            rows.iter()
                .map(|a| (a.instance.clone().unwrap_or_default(), a.is_default))
                .collect::<Vec<_>>()
        };
        let mut rows = vec![
            row("antigravity", "default", true),
            row("antigravity", "sbj", false),
        ];
        assert!(with_default_accounts(
            &mut rows,
            &json!({ "antigravity": { "env": {}, "default_account": "sbj" } }),
        ));
        assert_eq!(
            flags(&rows),
            [("default".into(), false), ("sbj".into(), true)]
        );
        // Null and omitted both read back as `default`.
        for providers in [
            json!({ "antigravity": { "env": {}, "default_account": null } }),
            json!({ "antigravity": { "env": {} } }),
        ] {
            rows[0].is_default = false;
            rows[1].is_default = true;
            assert!(with_default_accounts(&mut rows, &providers));
            assert_eq!(
                flags(&rows),
                [("default".into(), true), ("sbj".into(), false)]
            );
            // Unchanged projection reports no change.
            assert!(!with_default_accounts(&mut rows, &providers));
        }
        // Missing provider defaults its `default` row;
        // ACP instances never become default this way.
        let mut mixed = vec![
            row("antigravity", "sbj", true),
            row("acp", "custom-agent", true),
            row("codex", "work", false),
        ];
        assert!(with_default_accounts(
            &mut mixed,
            &json!({ "codex": { "env": {}, "default_account": "work" } }),
        ));
        assert_eq!(
            mixed.iter().map(|a| a.is_default).collect::<Vec<_>>(),
            [false, false, true]
        );

        // apply_local_defaults projects onto cached lists
        // and queues no accounts re-probe; a read queued
        // before the save cannot revert it when it lands.
        let mut f = Features {
            composer_accounts: vec![
                row("antigravity", "default", true),
                row("antigravity", "sbj", false),
            ],
            ..Features::default()
        };
        f.queue_account_list(None);
        let stale = f.outbox.pop().expect("queued read");
        f.apply_local_defaults(&json!({
            "providers": { "antigravity": { "env": {}, "default_account": "sbj" } },
        }));
        assert!(f.outbox.is_empty(), "no re-probe queued");
        assert_eq!(
            flags(&f.composer_accounts),
            [("default".into(), false), ("sbj".into(), true)]
        );
        f.apply(
            &stale,
            Ok(json!({ "accounts": [
                { "provider": { "kind": "antigravity", "instance": "default" },
                  "name": "CLI account", "is_default": true },
                { "provider": { "kind": "antigravity", "instance": "sbj" },
                  "name": "SBJ", "is_default": false },
            ] })),
            &NotifyPrefs::default(),
        );
        assert_eq!(
            flags(&f.composer_accounts),
            [("default".into(), false), ("sbj".into(), true)],
            "stale read keeps the saved default"
        );
    }

    #[test]
    fn pricing_quota_forecast_and_tracked() {
        // Pricing: load seeds prices/mappings, add replaces,
        // save keeps sibling usage keys + base.
        let mut f = Features::default();
        f.open_pricing(Some("m-new".into()), vec!["m-new".into()]);
        assert_eq!(f.outbox, [Call::PricingLoad]);
        assert_eq!(f.pricing_edits[0].text, "m-new");
        f.apply(
            &Call::PricingLoad,
            Ok(json!({ "usage": {
                "untracked_providers": ["pi"],
                "model_prices": [{ "model": "m-old",
                    "input_per_million": 1.0, "output_per_million": 2.0,
                    "cache_write_1h_per_million": 9.0 }],
                "model_mappings": [{ "from": "a", "to": "b" }],
            } })),
            &NotifyPrefs::default(),
        );
        f.pricing_edits[1] = TextEdit::new("3.5");
        f.pricing_edits[2] = TextEdit::new("7");
        f.pricing_edits[7] = TextEdit::new("11");
        f.add_price();
        f.pricing_edits[5] = TextEdit::new("preview");
        f.pricing_edits[6] = TextEdit::new("release");
        f.add_mapping();
        f.outbox.clear();
        f.save_pricing();
        let Some(Call::PricingSave { settings, base }) = f.outbox.last() else {
            unreachable!("pricing save queued: {:?}", f.outbox);
        };
        assert_eq!(settings.0["usage"]["untracked_providers"], json!(["pi"]));
        assert_eq!(
            settings.0["usage"]["model_prices"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            settings.0["usage"]["model_mappings"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert!(base.0["usage"]["model_prices"].as_array().unwrap().len() == 1);
        let saved = settings.0["usage"]["model_prices"].as_array().unwrap();
        assert_eq!(saved[0]["cache_write_1h_per_million"], json!(9.0));
        assert_eq!(saved[1]["cache_write_1h_per_million"], json!(11.0));
        let (method, params) = f.outbox.last().unwrap().rpc();
        assert_eq!(method, "settings.update");
        assert!(params.get("base").is_some());
        // Bad price names the validation, adds nothing.
        let mut f = Features::default();
        f.open_pricing(None, Vec::new());
        f.add_price();
        assert!(matches!(
            &f.usage_dialog,
            Some(UsageDialog::Pricing { error: Some(e), prices, .. })
                if e.contains("needs a model") && prices.is_empty()
        ));
        assert_eq!(parse_price(""), None);
        assert_eq!(parse_price("1.2.3"), None);
        assert_eq!(parse_price("$4.50"), Some(4.5));

        // Quota: load, edit with untouched bearer (absent
        // key keeps stored), save reloads + re-reads limits.
        let mut f = Features::default();
        f.open_quota();
        assert_eq!(f.outbox, [Call::QuotaLoad]);
        f.apply(
            &Call::QuotaLoad,
            Ok(json!({
                "sources": [{ "id": "q1", "name": "Team",
                    "url": "https://example.com/quota",
                    "provider": "codex", "has_bearer": true }],
                "status": [{ "id": "q1", "ok": true }],
            })),
            &NotifyPrefs::default(),
        );
        let source = match &f.usage_dialog {
            Some(UsageDialog::Quota { sources, .. }) => sources[0].clone(),
            other => unreachable!("quota dialog: {other:?}"),
        };
        f.edit_quota_source(Some(&source));
        f.quota_edits[0] = TextEdit::new("Team 2");
        f.outbox.clear();
        f.save_quota_source();
        let (method, params) = f.outbox.last().unwrap().rpc();
        assert_eq!(method, "usage.quota_sources.set");
        assert_eq!(params["sources"][0]["name"], json!("Team 2"));
        assert!(
            params["sources"][0].get("bearer").is_none(),
            "untouched keeps stored"
        );
        assert!(!format!("{:?}", f.outbox.last().unwrap()).contains("example.com"));
        f.outbox.clear();
        f.apply(
            &Call::QuotaSave {
                sources: Vec::new(),
            },
            Ok(json!({})),
            &NotifyPrefs::default(),
        );
        assert!(matches!(f.outbox.first(), Some(Call::QuotaLoad)));
        assert!(matches!(f.outbox.get(1), Some(Call::Limits { .. })));

        // Forecast parse + words + untracked fold.
        let limits = parse_limits(&json!({
            "providers": [
                { "provider": "codex", "limits": [{ "name": "weekly",
                    "used_percent": 50.0, "window_minutes": 10080 }] },
                { "provider": "pi", "limits": [{ "name": "weekly",
                    "used_percent": 10.0, "window_minutes": 10080 }] },
            ],
            "forecast": {
                "pools": [
                    { "provider": "codex", "window": "weekly",
                      "window_minutes": 10080, "short": false,
                      "remaining_percent": 52.0, "estimated": true,
                      "members": [
                        { "instance": "a", "capacity": "plan",
                          "used_percent": 40.0, "share": 0.5, "exhausted": false },
                        { "instance": "b", "capacity": "plan",
                          "used_percent": 56.0, "share": 0.5, "exhausted": true }],
                      "waves": [{ "at": 1_800_007_200_i64,
                          "accounts": ["a"], "remaining_before": 52.0,
                          "remaining_after": 76.0 }] },
                    { "provider": "pi", "window": "weekly",
                      "window_minutes": 10080, "short": false,
                      "remaining_percent": 90.0, "estimated": false,
                      "members": [
                        { "capacity": "measured", "used_percent": 10.0,
                          "share": 0.5, "exhausted": false },
                        { "capacity": "measured", "used_percent": 10.0,
                          "share": 0.5, "exhausted": false }] },
                ],
                "headlines": [{ "provider": "codex", "window": "weekly",
                    "window_minutes": 10080, "remaining_percent": 52.0,
                    "estimated": true, "accounts": 2, "pools_compared": 2,
                    "waves": [{ "at": 1_800_007_200_i64, "accounts": ["a"],
                        "remaining_before": 52.0, "remaining_after": 76.0 }] }],
                "use_before_reset": [{ "provider": "codex",
                    "instance": "work", "window": "weekly",
                    "resets_at": 1_800_086_400_i64, "unused_percent": 41.0 }],
            },
        }))
        .expect("limits parse");
        let excluded = vec!["pi".to_owned()];
        assert_eq!(limits.groups_excluding(&excluded).len(), 1);
        let providers = forecast_providers(limits.forecast.as_ref(), &excluded);
        assert_eq!(providers.len(), 1, "pi folded out");
        assert_eq!(providers[0].provider, "codex");
        let headline = providers[0].headline.expect("headline");
        assert_eq!(
            headline_label(headline),
            "Most left: Weekly, about 52% across 2 accounts"
        );
        assert_eq!(
            headline_next_label(headline, 1_800_000_000).as_deref(),
            Some("In 2h 0m, 1 account resets: about 52% \u{2192} about 76%")
        );
        let pool = providers[0].all_models[0];
        assert_eq!(pool_level_label(pool), "About 52% left across 2 accounts");
        assert_eq!(pool_basis_label(pool), "Estimate: weighted by plan size");
        assert!(
            exhausted_note(pool)
                .unwrap()
                .contains("1 account is used up")
        );
        let hint = use_before_reset_label(limits.forecast.as_ref(), &excluded, &[], 1_800_000_000)
            .expect("hint");
        assert!(
            hint.contains("Codex \u{b7} work Weekly resets in 1d 0h"),
            "{hint}"
        );

        // Tracked toggle folds + re-asks with the exclusion.
        let mut f = Features::default();
        assert_eq!(f.toggle_tracked("pi"), ["pi"]);
        assert!(matches!(
            f.outbox.last(),
            Some(Call::Limits { untracked, .. }) if untracked == &["pi".to_owned()]
        ));
        assert!(f.toggle_tracked("pi").is_empty());
    }

    #[test]
    fn account_sheet_pick_start_browser_finish() {
        let mut f = Features::default();
        f.open_account_sheet(None, None, false, None);
        assert!(
            f.outbox
                .iter()
                .any(|c| matches!(c, Call::AccountList { .. }))
        );
        if let Some(sheet) = &mut f.account_sheet {
            sheet.kind = Some("claude-code".into());
            sheet.accounts = vec![LimitAccount {
                key: None,
                kind: "claude-code".into(),
                instance: Some("work".into()),
                name: "Work".into(),
                plan: None,
                color: Some("blue".into()),
                email: None,
                is_default: true,
                status: "signed_in".into(),
                managed: true,
                broker_account: None,
                broker_state: None,
                projects: 0,
            }];
        }
        f.account_name = TextEdit::new("Home");
        f.account_sheet_go();
        let start = f.outbox.pop().expect("start queued");
        let (method, params) = start.rpc();
        assert_eq!(method, "providers.accounts.login.start");
        assert_eq!(params["kind"], "claude-code");
        assert_eq!(params["mode"], "browser");
        assert!(params.get("instance").is_none(), "new account: {params}");
        // Waiting with a page: browser opens once.
        f.apply(
            &start,
            Ok(
                json!({ "id": "l1", "kind": "claude-code", "mode": "browser",
                       "phase": "waiting", "url": "https://www.claude.com/auth",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        assert_eq!(
            f.open_url_pending.as_deref(),
            Some("https://www.claude.com/auth")
        );
        assert_eq!(
            login_host(Some("https://www.claude.com/auth")).as_deref(),
            Some("claude.com")
        );
        // Poll tick queues one get; signed_in saves with
        // typed name + next free colour, not default.
        f.open_url_pending = None;
        assert!(f.tick_account_sheet(10.0));
        assert!(matches!(f.outbox.last(), Some(Call::LoginGet { id, .. }) if id == "l1"));
        f.account_login_changed(&json!({
            "id": "l1", "kind": "claude-code", "mode": "browser",
            "phase": "signed_in", "identity": { "email": "a@example.com" },
            "suggested_name": "A", "suggested_color": "blue",
            "expires_at": "2026-12-24T00:00:00Z" }));
        let finish = f.outbox.pop().expect("finish queued");
        let (method, params) = finish.rpc();
        assert_eq!(method, "providers.accounts.login.finish");
        assert_eq!(params["name"], "Home");
        assert_eq!(params["color"], "green", "blue taken, cycles next free");
        assert_eq!(params["make_default"], false);
        f.apply(
            &finish,
            Ok(json!({ "kind": "claude-code", "instance": "home" })),
            &NotifyPrefs::default(),
        );
        let sheet = f.account_sheet.as_ref().expect("sheet stays for summary");
        assert_eq!(
            sheet.done_title.as_deref(),
            Some("Signed in as a@example.com")
        );
        assert!(matches!(
            f.outbox.last(),
            Some(Call::Limits { refresh: true, .. })
        ));
        f.close_account_sheet();
        assert!(f.account_sheet.is_none());
    }

    #[test]
    fn account_sheet_paste_wrong_code_and_lost() {
        let mut f = Features::default();
        f.open_account_sheet(Some("claude-code".into()), Some("work".into()), false, None);
        let start = f.outbox.pop().expect("direct start");
        assert_eq!(start.rpc().1["instance"], "work");
        f.apply(
            &start,
            Ok(
                json!({ "id": "l2", "kind": "claude-code", "instance": "work",
                       "mode": "browser", "phase": "waiting",
                       "url": "https://claude.com/auth",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        // Paste instead: cancel + restart in paste mode.
        f.account_sheet_restart("paste");
        assert!(
            f.outbox
                .iter()
                .any(|c| matches!(c, Call::LoginCancel { id, .. } if id == "l2"))
        );
        let start = f.outbox.pop().expect("paste start");
        assert_eq!(start.rpc().1["mode"], "paste");
        f.apply(
            &start,
            Ok(
                json!({ "id": "l3", "kind": "claude-code", "instance": "work",
                       "mode": "paste", "phase": "waiting",
                       "url": "https://claude.com/auth",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        f.account_code = TextEdit::new("  wrong-code  ");
        f.account_sheet_submit_code();
        let input = f.outbox.pop().expect("input queued");
        assert_eq!(input.rpc().1["code"], "wrong-code");
        assert!(
            !format!("{input:?}").contains("wrong-code"),
            "code redacted"
        );
        // Failed after a sent code = wrong code: field
        // clears, attempt restarts in paste mode.
        f.apply(
            &input,
            Ok(
                json!({ "id": "l3", "kind": "claude-code", "instance": "work",
                       "mode": "paste", "phase": "failed", "error": "bad code",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        let sheet = f.account_sheet.as_ref().expect("sheet");
        assert_eq!(sheet.code_state, "wrong");
        assert_eq!(sheet.wrong_codes, 1);
        assert_eq!(f.account_code.text, "");
        let restart = f.outbox.pop().expect("restart queued");
        assert_eq!(restart.rpc().1["mode"], "paste");
        f.apply(
            &restart,
            Ok(
                json!({ "id": "l4", "kind": "claude-code", "instance": "work",
                       "mode": "paste", "phase": "waiting",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        // Answered poll error = ended; retry picks up,
        // still gone = restart.
        assert!(f.tick_account_sheet(20.0));
        let get = f.outbox.pop().expect("poll get");
        f.apply(&get, Err("unknown login".into()), &NotifyPrefs::default());
        assert_eq!(f.account_sheet.as_ref().expect("sheet").lost, Some("ended"));
        f.account_sheet_retry();
        let pickup = f.outbox.pop().expect("pickup get");
        assert!(matches!(pickup, Call::LoginGet { .. }));
        f.apply(
            &pickup,
            Err("unknown login".into()),
            &NotifyPrefs::default(),
        );
        assert!(
            f.outbox
                .iter()
                .any(|c| matches!(c, Call::LoginCancel { .. }))
        );
        assert!(matches!(f.outbox.last(), Some(Call::LoginStart { .. })));
        // Provider marks helpers.
        assert!(has_sign_in("cursor") && !has_sign_in("omp"));
        assert!(has_sign_in("muse") && supports_browser_login("muse"));
        assert_eq!(provider_name("muse"), "Muse Code");
        assert_eq!(initial_login_mode("antigravity"), "terminal");
        assert_eq!(initial_login_mode("codex"), "browser");
        assert_eq!(account_color_rgb(Some("blue"), false), Some(0x0001_69CC));
        assert_eq!(account_color_rgb(Some("red"), false), None);
        assert_eq!(next_free_color(&[Some("blue".into())]), "green");
        assert_eq!(account_display_name(Some("default"), None), "CLI account");
        assert!(is_name_valid("Work") && !is_name_valid("  "));
    }

    #[test]
    fn account_sheet_close_cancels_and_saves() {
        // Running sign-in cancels on close.
        let mut f = Features::default();
        f.open_account_sheet(Some("codex".into()), Some("default".into()), false, None);
        let start = f.outbox.pop().expect("start");
        assert_eq!(start.rpc().1["mode"], "browser");
        f.apply(
            &start,
            Ok(json!({ "id": "l5", "kind": "codex", "instance": "default",
                       "mode": "browser", "phase": "waiting",
                       "expires_at": "2026-12-24T00:00:00Z" })),
            &NotifyPrefs::default(),
        );
        f.close_account_sheet();
        assert!(matches!(f.outbox.last(), Some(Call::LoginCancel { id, .. }) if id == "l5"));
        // Canceled by nobody = failure words, not idle.
        let mut f = Features::default();
        f.open_account_sheet(Some("cursor".into()), None, false, None);
        f.account_sheet_go();
        let start = f.outbox.pop().expect("start");
        f.apply(
            &start,
            Ok(json!({ "id": "l6", "kind": "cursor", "mode": "browser",
                       "phase": "canceled",
                       "expires_at": "2026-12-24T00:00:00Z" })),
            &NotifyPrefs::default(),
        );
        assert_eq!(
            f.account_sheet.as_ref().expect("sheet").failure.as_deref(),
            Some("The sign-in stopped before it finished. Try again.")
        );
        // Stale poll never pulls signed_in back.
        let signed = parse_login(&json!({ "id": "l6", "kind": "cursor",
            "mode": "browser", "phase": "signed_in",
            "expires_at": "2026-12-24T00:00:00Z" }))
        .expect("login");
        let waiting = parse_login(&json!({ "id": "l6", "kind": "cursor",
            "mode": "browser", "phase": "waiting",
            "expires_at": "2026-12-24T00:00:00Z" }))
        .expect("login");
        assert!(!accept_login_update(Some(&signed), &waiting));
        assert_eq!(login_step(Some(&signed)), Some("success"));
        // Problem detail rides the login for the sheet
        // disclosure; blank/absent never paints a toggle.
        let failed = parse_login(&json!({ "id": "l7", "kind": "claude-code",
            "mode": "paste", "phase": "failed", "error": "refused",
            "problem": { "kind": "permission", "detail": "  scope missing  " } }))
        .expect("login");
        assert_eq!(failed.problem_detail.as_deref(), Some("scope missing"));
        assert_eq!(signed.problem_detail, None);
        assert_eq!(login_step(None), Some("pick"));
    }

    #[expect(clippy::fn_params_excessive_bools, reason = "test fixture flag")]
    fn sheet_machine(id: &str, name: &str, local: bool) -> SheetMachine {
        SheetMachine {
            id: id.into(),
            name: name.into(),
            local,
            online: true,
            paused: false,
            state: "ready",
            features: vec![
                ACCOUNTS_WRITE_FEATURE.into(),
                LOGIN_HANDOFF_FEATURE.into(),
                ANTIGRAVITY_ACCOUNTS_FEATURE.into(),
            ],
            scopes: Vec::new(),
            providers: Some(vec![
                ("claude-code".into(), true),
                ("codex".into(), true),
                ("cursor".into(), true),
                ("antigravity".into(), true),
            ]),
            accounts: Vec::new(),
            accounts_read: false,
            online_ratio_7d: None,
        }
    }

    fn sign_in_item(machine: &SheetMachine, kind: &str) -> SignInItem {
        SignInItem {
            id: format!("{}:{kind}:new", machine.id),
            machine_id: machine.id.clone(),
            machine: machine.name.clone(),
            kind: kind.into(),
            method: "sign_in",
            instance: None,
            own_login: false,
            named: false,
            name: None,
            email: None,
            color: None,
            lender: None,
            directory: None,
        }
    }

    #[test]
    fn account_offers_borrow_first_and_never_guess() {
        let account = |kind: &str, email: &str, broker: Option<&str>| LimitAccount {
            key: Some(format!("{kind}:{email}")),
            kind: kind.into(),
            instance: Some(format!("{kind}-1")),
            name: "Work".into(),
            plan: None,
            color: Some("blue".into()),
            email: Some(email.into()),
            is_default: true,
            status: "signed_in".into(),
            managed: false,
            broker_account: None,
            broker_state: broker.map(str::to_owned),
            projects: 0,
        };
        let mut here = sheet_machine("m-here", "Here", true);
        here.accounts_read = true;
        here.accounts = vec![
            account("codex", "a@example.com", Some("lending")),
            account("claude-code", "a@example.com", None),
        ];
        let mut there = sheet_machine("m-there", "There", false);
        there.accounts_read = true;
        // Unread target: unknown is never missing.
        let mut unread = there.clone();
        unread.accounts_read = false;
        assert!(account_offers(&[here.clone(), unread]).is_empty());
        let offers = account_offers(&[here.clone(), there.clone()]);
        // Only There is missing accounts; Here has both.
        assert_eq!(offers.len(), 1);
        assert_eq!(offers[0].machine, "There");
        // Borrow first (codex lends), Claude signs in.
        assert_eq!(offers[0].items.len(), 2);
        assert_eq!(offers[0].items[0].method, "borrow");
        assert_eq!(
            offers[0].items[0].lender,
            Some(("Here".into(), "codex-1".into()))
        );
        assert_eq!(offers[0].items[1].method, "sign_in");
        assert_eq!(offers[0].items[1].kind, "claude-code");
        // Already signed in there: no offer for it.
        there.accounts = vec![account("codex", "A@Example.com", None)];
        let offers = account_offers(&[here, there]);
        assert_eq!(offers[0].items.len(), 1);
        assert_eq!(offers[0].items[0].kind, "claude-code");
    }

    #[test]
    fn share_sign_ins_legs_and_refusal() {
        let prefs = NotifyPrefs::default();
        let mut f = Features::default();
        // Choose a lender for every agent: one set call,
        // sign_out_old false, no provider.
        f.share_sign_ins(Some("m-here".into()), "Here".into(), None);
        assert!(f.broker_busy);
        assert_eq!(f.outbox.len(), 1);
        let (method, params) = f.outbox[0].rpc();
        assert_eq!(method, "login.broker.set");
        assert_eq!(params["machine_id"], "m-here");
        assert_eq!(params["sign_out_old"], false);
        assert!(params.get("provider").is_none());
        // Busy refuses a second choice.
        f.share_sign_ins(Some("m-there".into()), "There".into(), None);
        assert_eq!(f.outbox.len(), 1);
        let call = f.outbox.remove(0);
        let note = f.apply(&call, Ok(json!({})), &prefs);
        assert!(!f.broker_busy);
        assert!(
            note.is_some_and(|n| n.notice.contains("can use Here")),
            "settle says who lends"
        );
        // Clearing one agent under a network-wide lender
        // pins the other agent, clears the default, then
        // clears this agent (v1 setSharing).
        f.broker = Some(crate::machines_rpc::parse_broker_status(
            &json!({
                "broker": {"machine_id": "m-here", "name": "Here"},
                "lenders_by_kind": {
                    "codex": {"machine_id": "m-here", "name": "Here"},
                    "omp": {"machine_id": "m-there", "name": "There"},
                },
            }),
            &[],
        ));
        f.outbox.clear();
        f.share_sign_ins(None, "Here".into(), Some("codex".into()));
        let legs: Vec<(Value, Value)> = f
            .outbox
            .iter()
            .map(|call| {
                let (_, params) = call.rpc();
                (params["machine_id"].clone(), params["provider"].clone())
            })
            .collect();
        assert_eq!(
            legs,
            vec![
                (json!("m-there"), json!("omp")),
                (Value::Null, Value::Null),
                (Value::Null, json!("codex")),
            ]
        );
        // A refusal names itself, drops later legs, and
        // re-reads the status; no lender is faked. The
        // pin leg settles silent; the clear leg refuses.
        let pin = f.outbox.remove(0);
        assert!(f.apply(&pin, Ok(json!({})), &prefs).is_none());
        assert!(f.broker_busy);
        let call = f.outbox.remove(0);
        let note = f.apply(&call, Err("daemon said no".into()), &prefs);
        assert!(note.is_none());
        assert!(!f.broker_busy);
        assert!(
            f.sharing_error
                .as_deref()
                .is_some_and(|e| e.contains("stop sharing Here\u{2019}s sign-ins")
                    && e.contains("daemon said no"))
        );
        assert_eq!(f.outbox.len(), 1);
        assert!(matches!(f.outbox[0], Call::BrokerStatus));
        // Status settle keeps the last good read on error.
        let before = f.broker.clone();
        f.apply(&Call::BrokerStatus, Err("offline".into()), &prefs);
        assert_eq!(f.broker, before);
    }

    #[test]
    fn multi_machine_plan_blockers_modes() {
        let here = sheet_machine("m-here", "Here", true);
        let mut there = sheet_machine("m-there", "There", false);
        let plan = plan_add(
            "antigravity",
            "Work",
            &[here.clone(), there.clone()],
            Some("~/.agy-work".into()),
        );
        assert_eq!(plan.len(), 2);
        assert!(plan.iter().all(|item| item.named && item.name.is_none()));
        assert!(
            plan.iter().all(|item| item.directory.is_none()),
            "folder only rides a single-machine add"
        );
        let single = plan_add(
            "codex",
            " Work ",
            std::slice::from_ref(&here),
            Some("~/x".into()),
        );
        assert_eq!(single[0].name.as_deref(), Some("Work"));
        assert_eq!(single[0].directory.as_deref(), Some("~/x"));

        assert_eq!(machine_blocker(&here, Some("codex")), None);
        there.online = false;
        assert_eq!(machine_blocker(&there, Some("codex")), Some("Offline"));
        there.online = true;
        there.features.clear();
        assert_eq!(
            machine_blocker(&there, Some("codex")),
            Some("Update needed")
        );
        there.features = vec![ACCOUNTS_WRITE_FEATURE.into()];
        there.providers = Some(vec![("codex".into(), false)]);
        assert_eq!(
            machine_blocker(&there, Some("codex")),
            Some("Not installed")
        );
        assert!(needs_accounts_update(&[], &[]));
        assert!(!needs_accounts_update(&[], &["access_write".into()]));
        assert!(update_line("waiting", "There").contains("updates when"));
        assert!(update_line("current", "There").contains("no newer version"));
        assert!(update_line("unsupported", "There").contains("on There itself"));
        assert!(update_line("failed", "There").contains("update Koko on it"));
        assert!(update_line("", "There").starts_with("Updating Koko on There"));

        let mut item = sign_in_item(&there, "claude-code");
        assert_eq!(login_mode_for(&item, false, false), "browser");
        assert_eq!(login_mode_for(&item, true, false), "paste");
        assert_eq!(login_mode_for(&item, true, true), "browser");
        item.kind = "codex".into();
        assert_eq!(login_mode_for(&item, true, false), "device_code");
        assert_eq!(fallback_mode_for("codex"), "device_code");
        assert_eq!(fallback_mode_for("claude-code"), "paste");
        item.kind = "antigravity".into();
        assert_eq!(login_mode_for(&item, false, false), "paste");
        item.own_login = true;
        assert_eq!(login_mode_for(&item, true, true), "terminal");
        assert!(can_handoff(
            "codex",
            &[LOGIN_HANDOFF_FEATURE.into()],
            &[LOGIN_HANDOFF_FEATURE.into()]
        ));
        assert!(!can_handoff(
            "cursor",
            &[LOGIN_HANDOFF_FEATURE.into()],
            &[LOGIN_HANDOFF_FEATURE.into()]
        ));

        let lendable = vec![(
            "codex".to_owned(),
            "broker-1".to_owned(),
            Some("A@Example.com".to_owned()),
        )];
        assert_eq!(
            lender_for(
                "codex",
                Some("a@example.com"),
                Some(("m-lender", "Laptop", true, &lendable)),
                "m-there",
            ),
            Some(("Laptop".into(), "broker-1".into()))
        );
        assert_eq!(
            lender_for(
                "claude-code",
                Some("a@example.com"),
                Some(("m-lender", "Laptop", true, &lendable)),
                "m-there",
            ),
            None,
            "Claude never lends"
        );
    }

    #[test]
    fn multi_machine_queue_handoff_summary() {
        let mut f = Features {
            local_features: vec![LOGIN_HANDOFF_FEATURE.into()],
            account_machines: vec![
                sheet_machine("m-here", "Here", true),
                sheet_machine("m-there", "There", false),
            ],
            ..Features::default()
        };
        f.open_account_sheet(None, None, false, None);
        // Remote reads ride the relay at open.
        assert!(f.outbox.iter().any(|c| matches!(
            c,
            Call::MachineInfo { machine } if machine == "m-there"
        )));
        assert!(f.outbox.iter().any(|c| matches!(
            c,
            Call::AccountList { machine: Some(machine), .. } if machine == "m-there"
        )));
        if let Some(sheet) = &mut f.account_sheet {
            sheet.kind = Some("codex".into());
        }
        f.outbox.clear();
        f.account_sheet_go();
        assert_eq!(
            f.account_sheet.as_ref().expect("sheet").queue.len(),
            2,
            "one sign-in per ticked machine"
        );
        let start = f.outbox.pop().expect("local start");
        assert_eq!(start.machine(), None);
        assert_eq!(start.rpc().1["mode"], "browser");
        f.apply(
            &start,
            Ok(json!({ "id": "l1", "kind": "codex", "mode": "browser",
                       "phase": "waiting", "url": "https://auth.example.com",
                       "expires_at": "2026-12-24T00:00:00Z" })),
            &NotifyPrefs::default(),
        );
        f.open_url_pending = None;
        f.account_login_changed(&json!({
            "id": "l1", "kind": "codex", "mode": "browser",
            "phase": "signed_in", "identity": { "email": "a@example.com" },
            "suggested_color": "blue",
            "expires_at": "2026-12-24T00:00:00Z" }));
        let finish = f.outbox.pop().expect("local finish");
        assert_eq!(finish.machine(), None);
        f.apply(
            &finish,
            Ok(json!({ "kind": "codex", "instance": "a" })),
            &NotifyPrefs::default(),
        );
        // Advanced to There: handoff browser start there,
        // settled email/name/colour carried.
        let start = f.outbox.pop().expect("remote start");
        assert_eq!(start.machine(), Some("m-there"));
        assert_eq!(start.rpc().1["mode"], "browser");
        let sheet = f.account_sheet.as_ref().expect("sheet");
        assert_eq!(sheet.index, 1);
        assert_eq!(sheet.settled_email.as_deref(), Some("a@example.com"));
        assert_eq!(
            sheet.item().expect("item").email.as_deref(),
            Some("a@example.com")
        );
        f.apply(
            &start,
            Ok(json!({ "id": "l2", "kind": "codex", "mode": "browser",
                       "phase": "waiting", "url": "https://auth.example.com",
                       "handoff": { "port": 43123, "path": "/callback" },
                       "expires_at": "2026-12-24T00:00:00Z" })),
            &NotifyPrefs::default(),
        );
        assert!(
            f.open_url_pending.is_none(),
            "handoff page opens only on Authorize"
        );
        f.account_sheet_authorize();
        let handoff = f.outbox.pop().expect("handoff ask");
        assert_eq!(handoff.machine(), None, "catch runs on this computer");
        let (method, params) = handoff.rpc();
        assert_eq!(method, "providers.accounts.login.handoff");
        assert_eq!(params["machine_id"], "m-there");
        assert_eq!(params["login_id"], "l2");
        f.apply(
            &handoff,
            Ok(json!({ "url": "https://auth.example.com/handoff",
                       "expires_at": "2026-12-24T00:00:00Z" })),
            &NotifyPrefs::default(),
        );
        assert_eq!(
            f.open_url_pending.as_deref(),
            Some("https://auth.example.com/handoff")
        );
        f.account_login_changed(&json!({
            "id": "l2", "kind": "codex", "mode": "browser",
            "phase": "signed_in", "identity": { "email": "a@example.com" },
            "expires_at": "2026-12-24T00:00:00Z" }));
        let finish = f.outbox.pop().expect("remote finish");
        assert_eq!(finish.machine(), Some("m-there"));
        f.apply(
            &finish,
            Ok(json!({ "kind": "codex", "instance": "a" })),
            &NotifyPrefs::default(),
        );
        let sheet = f.account_sheet.as_ref().expect("summary sheet");
        assert!(sheet.summary);
        assert_eq!(sheet.results, [Some("signed_in"), Some("signed_in")]);
        // Handoff released on advance.
        assert!(f.outbox.iter().any(|c| matches!(
            c,
            Call::HandoffCancel { login_id } if login_id == "l2"
        )));
    }

    #[test]
    fn handoff_stall_falls_back_to_code() {
        let mut f = Features {
            local_features: vec![LOGIN_HANDOFF_FEATURE.into()],
            ..Features::default()
        };
        let here = sheet_machine("m-here", "Here", true);
        let there = sheet_machine("m-there", "There", false);
        f.account_machines = vec![here, there.clone()];
        f.open_account_queue(vec![sign_in_item(&there, "claude-code")]);
        let start = f.outbox.pop().expect("remote start");
        assert_eq!(start.rpc().1["mode"], "browser");
        f.apply(
            &start,
            Ok(
                json!({ "id": "l1", "kind": "claude-code", "mode": "browser",
                       "phase": "waiting", "url": "https://claude.com/auth",
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        assert!(f.tick_account_sheet(100.0));
        assert!(f.tick_account_sheet(103.0));
        assert!(
            !f.outbox
                .iter()
                .any(|c| matches!(c, Call::LoginStart { .. })),
            "no fallback before 4s"
        );
        assert!(f.tick_account_sheet(104.5));
        let restart = f.outbox.pop().expect("code restart");
        assert_eq!(restart.rpc().1["mode"], "paste");
        assert_eq!(restart.machine(), Some("m-there"));
    }

    #[test]
    fn update_step_and_skip_all_closes() {
        let mut f = Features::default();
        let here = sheet_machine("m-here", "Here", true);
        let mut old = sheet_machine("m-old", "Old", false);
        old.features.clear();
        f.account_machines = vec![here.clone(), old.clone()];
        f.open_account_queue(vec![
            sign_in_item(&old, "codex"),
            sign_in_item(&here, "codex"),
        ]);
        let sheet = f.account_sheet.as_ref().expect("sheet");
        assert!(sheet.update_step, "old daemon updates first");
        assert!(sheet.login.is_none());
        f.outbox.clear();
        f.account_sheet_update();
        let update = f.outbox.pop().expect("update ask");
        assert_eq!(update.machine(), Some("m-old"));
        assert_eq!(update.rpc().0, "daemon_update.run");
        f.apply(
            &update,
            Ok(json!({ "status": "waiting" })),
            &NotifyPrefs::default(),
        );
        assert!(
            f.account_sheet
                .as_ref()
                .expect("sheet")
                .update_line
                .as_deref()
                .is_some_and(|line| line.contains("updates when"))
        );
        f.account_sheet_skip();
        assert_eq!(f.account_sheet.as_ref().expect("sheet").index, 1);
        f.account_sheet_skip();
        assert!(f.account_sheet.is_none(), "all skipped closes, no summary");
    }

    #[test]
    fn borrow_create_bind_failure_and_sign_in_instead() {
        let mut f = Features::default();
        let here = sheet_machine("m-here", "Here", true);
        let there = sheet_machine("m-there", "There", false);
        f.account_machines = vec![here, there.clone()];
        let mut item = sign_in_item(&there, "codex");
        item.method = "borrow";
        item.name = Some("Work".into());
        item.email = Some("a@example.com".into());
        item.lender = Some(("Laptop".into(), "broker-1".into()));
        f.open_account_queue(vec![item]);
        // Fresh account list on There first.
        let list = f
            .outbox
            .iter()
            .find(|c| matches!(c, Call::AccountList { machine: Some(m), .. } if m == "m-there"))
            .cloned()
            .expect("remote account list");
        f.outbox.clear();
        f.apply(
            &list,
            Ok(json!({ "accounts": [] })),
            &NotifyPrefs::default(),
        );
        let create = f.outbox.pop().expect("create queued");
        assert_eq!(create.machine(), Some("m-there"));
        assert_eq!(create.rpc().0, "providers.accounts.create");
        assert_eq!(create.rpc().1["name"], "Work");
        f.apply(
            &create,
            Ok(json!({ "instance": "work-1" })),
            &NotifyPrefs::default(),
        );
        let bind = f.outbox.pop().expect("bind queued");
        let (method, params) = bind.rpc();
        assert_eq!(method, "login.broker.bind");
        assert_eq!(params["instance"], "work-1");
        assert_eq!(params["broker_account"], "broker-1");
        f.apply(
            &bind,
            Err(
                json!({ "title": "Can't borrow", "body": "Laptop is offline.",
                        "action_label": "Sign in on There instead" })
                .to_string(),
            ),
            &NotifyPrefs::default(),
        );
        let sheet = f.account_sheet.as_ref().expect("sheet");
        assert_eq!(
            sheet
                .borrow_error
                .as_ref()
                .map(|(title, _, _)| title.as_str()),
            Some("Can't borrow")
        );
        // Created account discarded, remembered unfinished.
        assert!(f.outbox.iter().any(|c| matches!(
            c,
            Call::AccountRemove { instance, .. } if instance == "work-1"
        )));
        assert_eq!(f.unfinished_borrows.len(), 1);
        f.account_sheet_sign_in_instead();
        let start = f.outbox.pop().expect("sign-in start");
        assert_eq!(start.machine(), Some("m-there"));
        assert_eq!(start.rpc().1["mode"], "device_code", "remote Codex code");
    }

    #[test]
    fn borrow_named_instance_binds_and_advances() {
        let mut f = Features::default();
        let here = sheet_machine("m-here", "Here", true);
        let there = sheet_machine("m-there", "There", false);
        f.account_machines = vec![here, there.clone()];
        let mut item = sign_in_item(&there, "codex");
        item.method = "borrow";
        item.instance = Some("work".into());
        item.email = Some("a@example.com".into());
        item.lender = Some(("Laptop".into(), "broker-1".into()));
        f.open_account_queue(vec![item]);
        let bind = f.outbox.pop().expect("direct bind");
        assert_eq!(bind.rpc().1["instance"], "work");
        f.apply(
            &bind,
            Ok(json!({ "broker_account": "broker-1" })),
            &NotifyPrefs::default(),
        );
        let sheet = f.account_sheet.as_ref().expect("summary");
        assert!(sheet.summary);
        assert_eq!(sheet.results, [Some("borrowed")]);
    }

    #[test]
    fn embedded_login_terminal_and_legacy_exit() {
        // Terminal-mode login embeds its PTY in the sheet.
        let mut f = Features::default();
        f.open_account_sheet(Some("antigravity".into()), None, true, None);
        let start = f.outbox.pop().expect("own start");
        assert_eq!(start.rpc().1["mode"], "terminal");
        f.apply(
            &start,
            Ok(
                json!({ "id": "l1", "kind": "antigravity", "mode": "terminal",
                       "phase": "waiting",
                       "terminal": { "id": "t1", "cols": 80, "rows": 24,
                                     "alive": true },
                       "expires_at": "2026-12-24T00:00:00Z" }),
            ),
            &NotifyPrefs::default(),
        );
        assert!(f.login_term.is_some(), "PTY embedded");
        assert!(f.login_term_outbox.iter().any(|(_, out)| matches!(
            out,
            crate::terminal::Out::Subscribe { terminal_id } if terminal_id == "t1"
        )));
        assert!(f.login_term_outbox.iter().any(|(_, out)| matches!(
            out,
            crate::terminal::Out::Resize {
                cols: 53,
                rows: 12,
                ..
            }
        )));
        f.login_term_outbox.clear();
        assert!(f.apply_login_terminal(&crate::terminal::In::Output {
            terminal_id: "t1".into(),
            bytes: b"hello\r\n".to_vec(),
            replay: false,
        }));
        assert!(
            !f.apply_login_terminal(&crate::terminal::In::Output {
                terminal_id: "other".into(),
                bytes: b"x".to_vec(),
                replay: false,
            }),
            "dock terminal output is not the sheet's"
        );
        let key = rune::KeyEvent {
            key: rune::Key::Text("a".into()),
            mods: rune::Mods::default(),
        };
        assert!(f.login_term_key(&key));
        assert!(f.login_term_paste("code-123"));
        assert_eq!(f.login_term_outbox.len(), 2);

        // Legacy daemon: login.start unknown, re-sign-in
        // falls back to providers.accounts.sign_in and
        // its terminal exit settles the item.
        let mut f = Features::default();
        f.open_account_sheet(Some("codex".into()), Some("work".into()), false, None);
        let start = f.outbox.pop().expect("start");
        f.outbox.clear();
        f.apply(
            &start,
            Err("unknown method providers.accounts.login.start".into()),
            &NotifyPrefs::default(),
        );
        let legacy = f.outbox.pop().expect("legacy sign-in");
        assert_eq!(legacy.rpc().0, "providers.accounts.sign_in");
        assert_eq!(legacy.rpc().1["instance"], "work");
        f.apply(
            &legacy,
            Ok(json!({ "id": "t9", "cols": 80, "rows": 24, "alive": true })),
            &NotifyPrefs::default(),
        );
        assert_eq!(
            f.account_sheet
                .as_ref()
                .expect("sheet")
                .legacy_terminal_id
                .as_deref(),
            Some("t9")
        );
        assert!(f.apply_login_terminal(&crate::terminal::In::Exited {
            terminal_id: "t9".into(),
            exit_code: Some(0),
        }));
        let sheet = f.account_sheet.as_ref().expect("summary");
        assert!(sheet.summary);
        assert_eq!(sheet.results, [Some("signed_in")]);
    }
}
