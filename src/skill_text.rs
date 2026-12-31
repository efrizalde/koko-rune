//! Skill completion + insert-as-text (v1
//! `composer/Completion.tsx` skill arms +
//! `composer/skillText.ts` at `a29d4c6`, #857):
//! typing `$` or `/` lists the chat machine's
//! skills for its project and agent
//! (`skills.list`, other agents' folders after
//! its own on `$`); Enter/Tab picks the
//! `$name` chip token, Shift+Enter replaces the
//! typed trigger with the skill's instructions
//! as editable plain text (`skills.read`, front
//! matter left out, 64 KB cap), and Send waits
//! while that read is in flight.
//!
//! Named deltas from the full v1 completion:
//! no `@` mention list (so no plugin-skill rows
//! or attached group yet — the Shift+Enter hint
//! still paints on attached `$`/`/` rows), no
//! slash commands ranked beside skills, no
//! other-machine "Copy here" rows, no ACP
//! agent commands, no fenced-code chip
//! relocation, and picked tokens paint as
//! plain text (no token chip editor here).

use serde_json::Value;

/// The most of a SKILL.md inserted as text
/// (v1 `SKILL_TEXT_MAX_BYTES`): past this it is
/// a document, and picking the skill keeps the
/// prompt short.
pub const MAX_BYTES: u64 = 64 * 1024;

/// One `skills.list` row (v1 `SkillInfo`, the
/// fields the list paints and picks by).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub path: String,
    pub scope: String,
    pub enabled: bool,
    /// Listed from another agent's folder
    /// (`include_other_agents`): its own group
    /// after the agent's skills on `$`.
    pub other_agent: bool,
    pub plugin: Option<String>,
}

impl Skill {
    /// Row title (v1 `itemTitle` skill arm):
    /// display name, else the title-cased name.
    #[must_use]
    pub fn title(&self) -> String {
        self.display_name
            .clone()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| title_case(&self.name))
    }

    /// Trailing source label (v1
    /// `skillSourceLabel`, 4dcaca7): a plugin
    /// skill (with `plugin` set) reads plain
    /// "Plugin" — the daemon lists one row per
    /// skill, the plugin row, so no combined
    /// "Plugin · Personal" label remains.
    #[must_use]
    pub fn source_label(&self) -> String {
        if self.plugin.is_some() {
            return "Plugin".to_owned();
        }
        match self.scope.as_str() {
            "project" => "Project",
            "repo" => "Repo",
            "user" => "Personal",
            "app" => "App",
            "plugin" => "Plugin",
            "system" | "admin" => "System",
            _ => "Provider",
        }
        .to_owned()
    }
}

/// v1 `titleCase`: `release-notes` reads
/// "Release Notes", `ns:thing` "Ns: Thing".
#[must_use]
pub fn title_case(name: &str) -> String {
    let mut out = String::new();
    let mut word_start = true;
    let mut chars = name.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '-' || ch == '_' {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            word_start = true;
        } else if ch == ':' {
            // `\s*:\s*` collapses to ": ".
            while out.ends_with(' ') {
                out.pop();
            }
            out.push_str(": ");
            while chars.peek().is_some_and(|next| next.is_whitespace()) {
                chars.next();
            }
            word_start = true;
        } else if word_start && ch.is_alphanumeric() {
            out.extend(ch.to_uppercase());
            word_start = false;
        } else {
            if ch.is_whitespace() {
                word_start = true;
            }
            out.push(ch);
        }
    }
    out.trim_end().to_owned()
}

/// Parse a `skills.list` answer, one row per
/// skill (v1 `uniqueSkills`: same scope, home
/// and name keep their first row).
#[must_use]
pub fn parse_skills(value: &Value) -> Vec<Skill> {
    let mut out: Vec<Skill> = Vec::new();
    let Some(rows) = value.get("skills").and_then(Value::as_array) else {
        return out;
    };
    for row in rows {
        let text = |key: &str| {
            row.get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        let (Some(name), Some(path)) = (text("name"), text("path")) else {
            continue;
        };
        let skill = Skill {
            name,
            display_name: text("display_name"),
            description: text("description"),
            path,
            scope: text("scope").unwrap_or_default(),
            enabled: row.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            other_agent: row.get("home").is_some_and(|home| !home.is_null()),
            plugin: text("plugin"),
        };
        let dupe = out.iter().any(|held: &Skill| {
            held.scope == skill.scope
                && held.other_agent == skill.other_agent
                && held.name.eq_ignore_ascii_case(&skill.name)
        });
        if !dupe {
            out.push(skill);
        }
    }
    out
}

/// Which sigil opened the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sigil {
    Dollar,
    Slash,
}

/// The trigger ending at the caret: byte start
/// of the sigil and the query typed after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub sigil: Sigil,
    pub start: usize,
    pub query: String,
}

impl Trigger {
    /// Dismissal identity (v1 `menuKey`).
    #[must_use]
    pub fn menu_key(&self) -> String {
        let sigil = match self.sigil {
            Sigil::Dollar => '$',
            Sigil::Slash => '/',
        };
        format!("{sigil}{}", self.start)
    }
}

/// Full-width/CJK punctuation + opening
/// brackets a `$` may directly follow (v1
/// `COMPOSER_TRIGGER_BEFORE`), so the list
/// opens mid-sentence where no space follows
/// punctuation; a sigil mid-word never opens.
const TRIGGER_BEFORE: &str = "\u{3002}\u{ff0c}\u{ff0e}\u{3001}\u{ff1b}\u{ff1a}\u{ff1f}\u{ff01}\u{ff61}\u{ff64}([{\u{ff08}\u{ff3b}\u{ff5b}\u{3010}\u{300c}\u{300e}\u{300a}\u{3008}\u{3014}\u{3016}\u{3018}\u{301a}\u{ff5f}";

/// The `$` skill trigger ending at the caret
/// (v1 `skillTriggerAt`): empty query (the
/// full list) or a letter-led name; prices
/// never qualify.
fn dollar_trigger(text: &str, caret: usize) -> Option<Trigger> {
    let start = text[..caret].rfind('$')?;
    if start > 0 {
        let before = text[..start].chars().next_back()?;
        if !before.is_whitespace() && !TRIGGER_BEFORE.contains(before) {
            return None;
        }
    }
    let query = &text[start + 1..caret];
    let valid = query.is_empty()
        || (query.starts_with(|ch: char| ch.is_ascii_alphabetic())
            && query
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ':' | '_' | '-')));
    valid.then(|| Trigger {
        sigil: Sigil::Dollar,
        start,
        query: query.to_owned(),
    })
}

/// The `/` trigger ending at the caret (v1
/// slash memo): start or whitespace before,
/// no whitespace in the token; a `skill:`
/// prefix narrows to skills alone.
fn slash_trigger(text: &str, caret: usize) -> Option<Trigger> {
    let start = text[..caret].rfind('/')?;
    if start > 0 && !text[..start].chars().next_back()?.is_whitespace() {
        return None;
    }
    let token = &text[start + 1..caret];
    if token.chars().any(char::is_whitespace) {
        return None;
    }
    let query = if token.len() >= 6 && token[..6].eq_ignore_ascii_case("skill:") {
        &token[6..]
    } else {
        token
    };
    Some(Trigger {
        sigil: Sigil::Slash,
        start,
        query: query.to_owned(),
    })
}

/// The skill-list trigger at the caret, if
/// any; the later sigil wins (the two cannot
/// both stand in practice).
#[must_use]
pub fn trigger_at(text: &str, caret: usize) -> Option<Trigger> {
    let mut caret = caret.min(text.len());
    while caret > 0 && !text.is_char_boundary(caret) {
        caret -= 1;
    }
    match (dollar_trigger(text, caret), slash_trigger(text, caret)) {
        (Some(dollar), Some(slash)) => Some(if dollar.start >= slash.start {
            dollar
        } else {
            slash
        }),
        (dollar, slash) => dollar.or(slash),
    }
}

/// Lower is better; `None` is no match (v1
/// `fuzzyScore`): exact, prefix, word start,
/// substring, then in-order letters.
fn fuzzy_score(value: &str, query: &str) -> Option<f64> {
    let haystack = value.to_lowercase();
    let needle = query.trim().to_lowercase();
    if needle.is_empty() || haystack == needle {
        return Some(0.0);
    }
    if haystack.starts_with(&needle) {
        return Some(1.0);
    }
    let mut search_from = 0;
    let mut first_hit = None;
    while let Some(offset) = haystack[search_from..].find(&needle) {
        let hit = search_from + offset;
        first_hit.get_or_insert(hit);
        if hit > 0
            && haystack[..hit]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_whitespace() || matches!(ch, ':' | '_' | '-'))
        {
            #[expect(
                clippy::cast_precision_loss,
                reason = "hit offset in a skill name, far below f64 integer precision"
            )]
            return Some(2.0 + (hit - 1) as f64 / 100.0);
        }
        search_from = hit + needle.len().max(1);
    }
    if let Some(hit) = first_hit {
        #[expect(
            clippy::cast_precision_loss,
            reason = "hit offset in a skill name, far below f64 integer precision"
        )]
        return Some(4.0 + hit as f64 / 100.0);
    }
    let mut at = 0;
    for ch in needle.chars() {
        let offset = haystack[at..].find(ch)?;
        at += offset + ch.len_utf8();
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "skill name lengths, far below f64 integer precision"
    )]
    Some(10.0 + (haystack.len() - needle.len()) as f64 / 100.0)
}

/// One row's score (v1 `rowScore`): best name
/// match, or a description match a step below
/// the same match on a name (scattered letters
/// through a description never rank a row).
fn row_score(skill: &Skill, query: &str) -> Option<f64> {
    let mut best = fuzzy_score(&skill.name, query);
    if let Some(display) = &skill.display_name {
        best = match (best, fuzzy_score(display, query)) {
            (Some(held), Some(score)) => Some(held.min(score)),
            (held, score) => held.or(score),
        };
    }
    if let Some(description) = &skill.description
        && let Some(score) = fuzzy_score(description, query)
        && score < 10.0
    {
        best = match best {
            Some(held) => Some(held.min(score + 1.0)),
            None => Some(score + 1.0),
        };
    }
    best
}

/// Which folder a ranked group lists from
/// (v1 `origin`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Own,
    OtherAgent,
}

/// Ranked rows for one origin (v1
/// `scoreSkills`, plugin scope excluded — it
/// lists under `@` only).
fn ranked(skills: &[Skill], query: &str, limit: usize, origin: Origin) -> Vec<Skill> {
    let mut scored: Vec<(f64, Skill)> = skills
        .iter()
        .filter(|skill| {
            skill.enabled
                && skill.scope != "plugin"
                && skill.other_agent == (origin == Origin::OtherAgent)
        })
        .filter_map(|skill| row_score(skill, query).map(|score| (score, skill.clone())))
        .collect();
    scored.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()))
    });
    scored.truncate(limit);
    scored.into_iter().map(|(_, skill)| skill).collect()
}

/// The rows a trigger lists (v1 `listed` skill
/// arms): `$` the agent's own skills then
/// other agents' folders, 12 each; `/` its own
/// only, 16 (commands ranked beside them are
/// not ported yet).
#[must_use]
pub fn rows(skills: &[Skill], trigger: &Trigger) -> Vec<Skill> {
    match trigger.sigil {
        Sigil::Dollar => {
            let mut out = ranked(skills, &trigger.query, 12, Origin::Own);
            out.extend(ranked(skills, &trigger.query, 12, Origin::OtherAgent));
            out
        }
        Sigil::Slash => ranked(skills, &trigger.query, 16, Origin::Own),
    }
}

/// A `skills.read` answer (the fields the
/// insertion reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub content: String,
    pub truncated: bool,
    pub binary: bool,
}

/// Parse a `skills.read` answer (`{read: …}`).
#[must_use]
pub fn parse_read(value: &Value) -> Read {
    let read = value.get("read").unwrap_or(value);
    Read {
        content: read
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        truncated: read
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        binary: read.get("binary").and_then(Value::as_bool).unwrap_or(false),
    }
}

/// The draft edit a landed read makes, or why
/// nothing changes (v1 `skillTextInsertion`):
/// the body without front matter replaces the
/// typed trigger; a trigger that moved or grew
/// while the read ran is never overwritten, so
/// kept typing cannot leave a tail behind the
/// inserted body.
pub fn insertion(
    name: &str,
    read: &Read,
    draft: &str,
    start: usize,
    typed: &str,
) -> Result<(usize, usize, String), String> {
    if read.truncated {
        return Err(format!(
            "{name} is too long to insert as text. Pick it as a skill instead."
        ));
    }
    let body = if read.binary {
        String::new()
    } else {
        // v1 `skillDocument`: front matter out,
        // leading blank lines off the body.
        let raw = crate::front_matter::split(&read.content)
            .map_or_else(|| read.content.clone(), |doc| doc.body);
        let mut body = raw.as_str();
        loop {
            let trimmed = body.trim_start_matches([' ', '\t']);
            match trimmed
                .strip_prefix("\r\n")
                .or_else(|| trimmed.strip_prefix('\n'))
            {
                Some(rest) => body = rest,
                None => break,
            }
        }
        body.trim().to_owned()
    };
    if body.is_empty() {
        return Err(format!("{name} has no instructions to insert."));
    }
    let end = start + typed.len();
    let after = draft[end..].chars().next();
    if draft.get(start..end) != Some(typed)
        || after.is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ':' | '_' | '-'))
    {
        return Err(format!(
            "{name} wasn't inserted: the draft changed while it loaded."
        ));
    }
    Ok((start, end, body))
}

/// One daemon call for the list or an insert;
/// `machine` routes over the relay when the
/// chat runs elsewhere (v1 `listClient`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    List {
        key: String,
        machine: Option<String>,
        project_id: String,
        provider: String,
        instance: String,
    },
    Read {
        machine: Option<String>,
        project_id: String,
        provider: String,
        instance: String,
        name: String,
        path: String,
        start: usize,
        typed: String,
    },
}

impl Call {
    #[must_use]
    pub fn machine(&self) -> Option<&str> {
        match self {
            Self::List { machine, .. } | Self::Read { machine, .. } => machine.as_deref(),
        }
    }

    #[must_use]
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::List {
                project_id,
                provider,
                instance,
                ..
            } => (
                "skills.list",
                serde_json::json!({
                    "project_id": project_id,
                    "provider": provider,
                    "instance": instance,
                    // v1 Completion: only `@` needs
                    // connected apps; this `$`/`/`
                    // picker is skills-only, so both
                    // flags ride true (`skillsOnly =
                    // !mention`) and plugin/connected-
                    // app mentions are skipped.
                    "include_other_agents": true,
                    "skills_only": true,
                }),
            ),
            Self::Read {
                project_id,
                provider,
                instance,
                path,
                ..
            } => (
                "skills.read",
                serde_json::json!({
                    "path": path,
                    "project_id": project_id,
                    "provider": provider,
                    "instance": instance,
                    "max_bytes": MAX_BYTES,
                }),
            ),
        }
    }
}

/// Composer-side completion state: the catalog
/// for one chat context, the dismissed trigger,
/// the highlighted row, and the insert read in
/// flight (its row says "Inserting text…" and
/// Send waits for it).
#[derive(Debug, Default)]
pub struct Completion {
    /// Context the held catalog answers for
    /// (`machine:project:provider:instance`).
    pub catalog_key: String,
    pub catalog: Vec<Skill>,
    /// Context a `skills.list` is out for.
    pub loading_key: Option<String>,
    /// Trigger Escape dismissed (v1 `dismissed`).
    pub dismissed: Option<String>,
    /// Highlight signature + row (v1 `sel`): a
    /// new list resets to its first row.
    pub sel_sig: String,
    pub sel_index: usize,
    /// Path of the skill being read to insert.
    pub inserting: Option<String>,
    pub outbox: Vec<Call>,
}

impl Completion {
    /// Highlighted row for a list signature.
    #[must_use]
    pub fn index(&self, sig: &str, len: usize) -> usize {
        if len == 0 {
            0
        } else if self.sel_sig == sig {
            self.sel_index.min(len - 1)
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str) -> Skill {
        Skill {
            name: name.to_owned(),
            display_name: None,
            description: None,
            path: format!("/skills/{name}"),
            scope: "user".to_owned(),
            enabled: true,
            other_agent: false,
            plugin: None,
        }
    }

    const SKILL_MD: &str = "---\nname: release-notes\ndescription: Draft release notes\nallowed-tools: Read\n---\n\n# Release notes\n\nRead the merged pull requests and draft notes.\n";

    fn read(content: &str) -> Read {
        Read {
            content: content.to_owned(),
            truncated: false,
            binary: false,
        }
    }

    #[test]
    fn trigger_rules_match_v1() {
        // $: letter-led query, prefix rules,
        // prices never qualify.
        assert_eq!(
            trigger_at("Please $rel", 11),
            Some(Trigger {
                sigil: Sigil::Dollar,
                start: 7,
                query: "rel".to_owned(),
            })
        );
        assert_eq!(trigger_at("$", 1).map(|t| t.query), Some(String::new()));
        assert_eq!(trigger_at("cost $5", 7), None);
        assert_eq!(trigger_at("a$b", 3), None);
        assert!(trigger_at("(\u{3002}$rel", 8).is_some());
        // /: whitespace before, no space inside,
        // skill: narrows.
        assert_eq!(
            trigger_at("/skill:rel", 10).map(|t| t.query),
            Some("rel".to_owned())
        );
        assert_eq!(trigger_at("src/main", 8), None);
        assert_eq!(trigger_at("/two words", 10), None);
    }

    #[test]
    fn insertion_matches_v1_skill_text_cases() {
        assert_eq!(
            insertion("release-notes", &read(SKILL_MD), "Please $rel", 7, "$rel"),
            Ok((
                7,
                11,
                "# Release notes\n\nRead the merged pull requests and draft notes.".to_owned()
            ))
        );
        assert_eq!(
            insertion("plain", &read("Do the thing.\n"), "/pla", 0, "/pla"),
            Ok((0, 4, "Do the thing.".to_owned()))
        );
        let refusal =
            "release-notes wasn't inserted: the draft changed while it loaded.".to_owned();
        // Kept typing extends the trigger.
        assert_eq!(
            insertion(
                "release-notes",
                &read(SKILL_MD),
                "Please $release",
                7,
                "$rel"
            ),
            Err(refusal.clone())
        );
        assert_eq!(
            insertion("release-notes", &read(SKILL_MD), "Please $rel-2", 7, "$rel"),
            Err(refusal.clone())
        );
        assert_eq!(
            insertion("release-notes", &read(SKILL_MD), "/release", 0, "/rel"),
            Err(refusal.clone())
        );
        assert_eq!(
            insertion(
                "release-notes",
                &read(SKILL_MD),
                "something else",
                7,
                "$rel"
            ),
            Err(refusal)
        );
        // Punctuation after the trigger stays put.
        assert!(
            insertion(
                "release-notes",
                &read(SKILL_MD),
                "Please $rel, thanks",
                7,
                "$rel"
            )
            .is_ok()
        );
        // Cut, binary or empty inserts nothing.
        let mut cut = read(SKILL_MD);
        cut.truncated = true;
        assert_eq!(
            insertion("big", &cut, "$big", 0, "$big"),
            Err("big is too long to insert as text. Pick it as a skill instead.".to_owned())
        );
        let mut binary = read("");
        binary.binary = true;
        assert_eq!(
            insertion("bin", &binary, "$bin", 0, "$bin"),
            Err("bin has no instructions to insert.".to_owned())
        );
        assert_eq!(
            insertion(
                "empty",
                &read("---\nname: empty\n---\n\n"),
                "$empty",
                0,
                "$empty"
            ),
            Err("empty has no instructions to insert.".to_owned())
        );
        assert_eq!(MAX_BYTES, 65536);
    }

    #[test]
    fn ranking_own_then_other_and_plugin_excluded() {
        let mut other = skill("release-notes");
        other.other_agent = true;
        other.path = "/other/release-notes".to_owned();
        let mut plugin = skill("release-plugin");
        plugin.scope = "plugin".to_owned();
        let mut disabled = skill("release-off");
        disabled.enabled = false;
        let catalog = vec![
            other,
            plugin,
            disabled,
            skill("review"),
            skill("release-notes"),
        ];
        let dollar = Trigger {
            sigil: Sigil::Dollar,
            start: 0,
            query: "rel".to_owned(),
        };
        let names: Vec<String> = rows(&catalog, &dollar)
            .iter()
            .map(|row| row.path.clone())
            .collect();
        assert_eq!(names, ["/skills/release-notes", "/other/release-notes"]);
        let slash = Trigger {
            sigil: Sigil::Slash,
            ..dollar
        };
        assert_eq!(rows(&catalog, &slash).len(), 1);
    }

    #[test]
    fn parse_and_labels() {
        let value = serde_json::json!({"skills": [
            {"name": "release-notes", "description": "Draft", "path": "/s/r", "scope": "user", "enabled": true},
            {"name": "Release-Notes", "path": "/s/r2", "scope": "user", "enabled": true},
            {"name": "x", "path": "/s/x", "scope": "app", "plugin": "p", "enabled": true, "home": "claude"},
        ]});
        let skills = parse_skills(&value);
        assert_eq!(skills.len(), 2);
        assert_eq!(skills[0].title(), "Release Notes");
        assert_eq!(skills[0].source_label(), "Personal");
        assert_eq!(skills[1].source_label(), "Plugin");
        assert!(skills[1].other_agent);
    }

    #[test]
    fn plugin_skill_label_has_no_combined_form() {
        // v1 skill-sources.test (4dcaca7): any
        // scope with `plugin` set reads plain
        // "Plugin"; without it scopes keep their
        // own labels, unknown reads "Provider".
        let labelled = |scope: &str, plugin: Option<&str>| {
            let mut row = skill("better-colors");
            row.scope = scope.to_owned();
            row.plugin = plugin.map(str::to_owned);
            row.source_label()
        };
        assert_eq!(labelled("app", Some("interfaces")), "Plugin");
        assert_eq!(labelled("user", Some("interfaces")), "Plugin");
        assert_eq!(labelled("project", Some("interfaces")), "Plugin");
        assert_eq!(labelled("toString", Some("interfaces")), "Plugin");
        let scopes = [
            "project", "repo", "user", "app", "plugin", "system", "admin", "other",
        ];
        let labels: Vec<String> = scopes.iter().map(|scope| labelled(scope, None)).collect();
        assert_eq!(
            labels,
            [
                "Project", "Repo", "Personal", "App", "Plugin", "System", "System", "Provider"
            ]
        );
        assert_eq!(labelled("constructor", None), "Provider");
    }

    #[test]
    fn list_call_is_skills_only() {
        // v1 `skillsOnly = !mention`: the `$`/`/`
        // picker sends both flags true.
        let call = Call::List {
            key: "k".to_owned(),
            machine: None,
            project_id: "p".to_owned(),
            provider: "claude-code".to_owned(),
            instance: "default".to_owned(),
        };
        let (method, params) = call.rpc();
        assert_eq!(method, "skills.list");
        // Exact encode: both flags, nothing else
        // invented beside the chat context.
        assert_eq!(
            params,
            serde_json::json!({
                "project_id": "p",
                "provider": "claude-code",
                "instance": "default",
                "include_other_agents": true,
                "skills_only": true,
            })
        );
    }
}
