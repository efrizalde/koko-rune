//! Sidebar thread cards (v1 `sidebar/threadRowCue.ts` +
//! `sidebar/ThreadPeek.tsx` + double-click rename in
//! `sidebar/rows.tsx`, at fcd3d08): one quiet micro-token
//! status cue per row, the anchored hover peek, and the
//! double-press rename entry. The cue/peek models are
//! pure ports of v1's; paint follows v1 sizes/inks.
//!
//! Honest gaps: Rune's sidebar is fixed 256px, so the
//! wide (>=320px) side-by-side layout is modelled and
//! tested but never painted until the sidebar resizes;
//! no keyboard row cursor
//! exists yet, so the peek's instant-on-focus path is
//! modelled only; Rune reports no click count, so the
//! double press is timed here (400ms) instead of read
//! from the OS.

use rune::{Color, El, col, el, icon, row};

use crate::protocol::{TurnRecap, TurnRecapOutcome};
use crate::{ALERT, HOURGLASS, MAIL, State, Status, Thread, Tokens, hue, label};

/// Sidebar width at which Activity Line 2 fits project
/// and cue together (v1 `WIDE_SIDEBAR_PX`).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wide-sidebar extras gate wires this next")
)]
pub(crate) const WIDE_SIDEBAR_PX: f32 = 320.0;
/// Titles past this likely truncate at 256px, warranting
/// the peek (v1 `PEEK_TITLE_LENGTH_HINT`).
pub(crate) const PEEK_TITLE_LENGTH_HINT: usize = 22;
/// Hover dwell before the peek opens (v1
/// `PEEK_DELAY_MS`).
pub(crate) const PEEK_DELAY_MS: u64 = 360;
/// Gliding to an adjacent row inside this window after
/// a peek closed skips the dwell (v1 `TOOLTIP_SKIP_MS`).
pub(crate) const PEEK_SKIP_MS: u64 = 300;
/// Peek popover width (v1 `PEEK_WIDTH`).
const PEEK_WIDTH: f32 = 248.0;
/// Second press inside this window begins rename (v1
/// reads the OS `clickCount === 2`; Rune has none).
pub(crate) const DOUBLE_PRESS_MS: u64 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CueTone {
    Done,
    Warning,
    Failed,
    Muted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CueKind {
    Badge,
    Snoozed,
    Recap,
    Compare,
}

/// One row cue (v1 `RowAttentionCue`): concise `text`,
/// shortest `compact` for narrow 28px rows, lossless
/// `full` for the peek/accessible words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RowCue {
    pub(crate) kind: CueKind,
    pub(crate) text: String,
    pub(crate) compact: String,
    pub(crate) full: String,
    pub(crate) tone: CueTone,
}

/// v1 `formatDuration` (koko-client pullRequests):
/// "9s", "2m 05s", "1h 05m"; rounds to whole seconds.
pub(crate) fn format_duration(ms: u64) -> String {
    let total = ms.saturating_add(500) / 1000;
    if total < 60 {
        format!("{total}s")
    } else if total < 3600 {
        format!("{}m {:02}s", total / 60, total % 60)
    } else {
        format!("{}h {:02}m", total / 3600, (total % 3600) / 60)
    }
}

fn file_count_text(files: Option<u32>) -> Option<String> {
    files.map(|files| match files {
        0 => "No edits".to_owned(),
        1 => "1 file".to_owned(),
        n => format!("{n} files"),
    })
}

/// Compact recap (v1 `compactRecap`): completed turns
/// drop the redundant "Done · " when the file count is
/// known; the envelope glyph already states completion.
pub(crate) fn compact_recap(recap: &TurnRecap) -> (String, String, CueTone) {
    let files = file_count_text(recap.files_changed);
    let duration = recap.duration_ms.map(format_duration);
    let join = |head: &str| {
        let mut parts = vec![head.to_owned()];
        parts.extend(files.clone());
        parts.extend(duration.clone());
        parts.join(" \u{b7} ")
    };
    match recap.outcome {
        TurnRecapOutcome::Completed => {
            if let Some(files) = files {
                let text = match duration {
                    Some(duration) => format!("{files} \u{b7} {duration}"),
                    None => files.clone(),
                };
                (text, files, CueTone::Done)
            } else if let Some(duration) = duration {
                (format!("Done \u{b7} {duration}"), duration, CueTone::Done)
            } else {
                ("Done".to_owned(), "Done".to_owned(), CueTone::Done)
            }
        }
        TurnRecapOutcome::Waiting => (join("Waiting on you"), "Waiting".into(), CueTone::Warning),
        TurnRecapOutcome::Failed => (join("Failed"), "Failed".into(), CueTone::Failed),
        TurnRecapOutcome::Stopped => (join("Stopped"), "Stopped".into(), CueTone::Muted),
    }
}

/// Full recap sentence (v1 `turnRecapLine`): "Done · 3
/// files · 2m 05s"; unknown parts left out, never zero.
pub(crate) fn recap_line(recap: &TurnRecap) -> String {
    let head = match recap.outcome {
        TurnRecapOutcome::Completed => "Done",
        TurnRecapOutcome::Waiting => "Waiting on you",
        TurnRecapOutcome::Failed => "Failed",
        TurnRecapOutcome::Stopped => "Stopped",
    };
    let mut parts = vec![head.to_owned()];
    if let Some(files) = recap.files_changed {
        parts.push(match files {
            0 => "No file changes".to_owned(),
            1 => "1 file".to_owned(),
            n => format!("{n} files"),
        });
    }
    if let Some(duration) = recap.duration_ms {
        parts.push(format_duration(duration));
    }
    parts.join(" \u{b7} ")
}

/// The recap a row shows (v1 `visibleTurnRecap`): only
/// while the thread needs attention for that turn, and
/// only when no louder label already names the state.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub(crate) fn visible_recap_line(
    recap: Option<&TurnRecap>,
    needs_attention: bool,
    superseded: bool,
) -> Option<String> {
    recap
        .filter(|_| needs_attention && !superseded)
        .map(recap_line)
}

/// Shortest pending label for narrow rows (v1
/// `compactPendingBadge`).
pub(crate) fn compact_pending_badge(badge: &str) -> &str {
    match badge {
        "Pending approval" => "Approve",
        "Needs input" => "Reply",
        other => other,
    }
}

/// At most one cue, strict urgency (v1
/// `rowAttentionCue`): pending > snoozed > recap >
/// compare.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub(crate) fn row_attention_cue(
    badge: Option<&str>,
    snoozed: bool,
    wake_text: Option<&str>,
    recap: Option<&TurnRecap>,
    recap_full: Option<&str>,
    compare_label: Option<&str>,
) -> Option<RowCue> {
    if let Some(badge) = badge {
        return Some(RowCue {
            kind: CueKind::Badge,
            text: badge.to_owned(),
            compact: compact_pending_badge(badge).to_owned(),
            full: badge.to_owned(),
            tone: CueTone::Warning,
        });
    }
    if snoozed && let Some(wake) = wake_text {
        let label = format!("Snoozed {wake}");
        return Some(RowCue {
            kind: CueKind::Snoozed,
            compact: wake.strip_prefix("until ").unwrap_or(wake).to_owned(),
            text: label.clone(),
            full: label,
            tone: CueTone::Muted,
        });
    }
    if let (Some(recap), Some(full)) = (recap, recap_full) {
        let (text, compact, tone) = compact_recap(recap);
        return Some(RowCue {
            kind: CueKind::Recap,
            text,
            compact,
            full: full.to_owned(),
            tone,
        });
    }
    compare_label.map(|compare| RowCue {
        kind: CueKind::Compare,
        text: compare.to_owned(),
        compact: compare.to_owned(),
        full: compare.to_owned(),
        tone: CueTone::Muted,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SubtitleMode {
    Project,
    Cue,
    Both,
}

/// Activity Line 2 layout (v1 `activitySubtitleMode`):
/// no cue always project; wide shows both; narrow
/// cross-reveals project on hover/focus, cue at rest.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub(crate) fn activity_subtitle_mode(has_cue: bool, revealing: bool, wide: bool) -> SubtitleMode {
    if !has_cue {
        SubtitleMode::Project
    } else if wide {
        SubtitleMode::Both
    } else if revealing {
        SubtitleMode::Project
    } else {
        SubtitleMode::Cue
    }
}

/// Peek eligibility facts (v1 `shouldShowThreadPeek`
/// input).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PeekFacts<'a> {
    pub(crate) title: &'a str,
    pub(crate) swapped: bool,
    pub(crate) has_full_status: bool,
    pub(crate) has_worktree: bool,
    pub(crate) has_machine: bool,
    pub(crate) has_draft: bool,
    pub(crate) tag_count: usize,
    pub(crate) has_compare: bool,
    pub(crate) mention_count: usize,
}

/// Whether hovering this row has hidden or secondary
/// detail worth peeking (v1 `shouldShowThreadPeek`).
pub(crate) fn should_show_peek(facts: PeekFacts<'_>) -> bool {
    facts.swapped
        || facts.has_full_status
        || facts.has_worktree
        || facts.has_machine
        || facts.has_draft
        || facts.tag_count > 0
        || facts.has_compare
        || facts.mention_count > 0
        || facts.title.chars().count() > PEEK_TITLE_LENGTH_HINT
}

/// The cue one thread row paints (v1 rows.tsx cue
/// inputs): pending badge (own wait, or a delegated
/// agent's), snooze wake words, visible recap,
/// compare label. Background working activity
/// suppresses the recap like a running turn (v1
/// `activity === 'working'`).
pub(crate) fn cue_for_thread(
    th: &Thread,
    signals: crate::projects::Signals,
    now_secs: i64,
) -> Option<RowCue> {
    let badge = signals.badge(th);
    let wake = th
        .snoozed
        .then(|| crate::rest::wake_label(crate::rest::WakeUntil::of(th), now_secs))
        .filter(|wake| !wake.is_empty());
    let recap_full = visible_recap_line(
        th.recap.as_ref(),
        th.unread || badge.is_some() || th.status == Status::Failed,
        badge.is_some()
            || th.snoozed
            || th.problem.is_some()
            || th.status == Status::Running
            || signals.activity == Some(crate::projects::ActivityState::Working),
    );
    row_attention_cue(
        badge,
        th.snoozed,
        wake.as_deref(),
        th.recap.as_ref(),
        recap_full.as_deref(),
        th.compare_label.as_deref(),
    )
}

/// Unseen `@you` reminders naming this thread (v1 row
/// `mentionCount`).
pub(crate) fn mention_count(s: &State, th: &Thread) -> usize {
    if th.id.is_empty() {
        return 0;
    }
    s.projects_ui
        .mentions
        .iter()
        .filter(|reminder| reminder.group_id == th.id)
        .count()
}

/// Cue ink on the row (v1 `cueInk`): done link, warning
/// amber, failed red, else the row secondary.
pub(crate) fn cue_ink(tone: CueTone, t: Tokens, secondary: Color) -> Color {
    match tone {
        CueTone::Done => t.accent_fg(),
        CueTone::Warning => {
            if t.dark {
                hue(0x00FF_D230).alpha(0.9)
            } else {
                hue(0x00E1_7100)
            }
        }
        CueTone::Failed => t.red,
        CueTone::Muted => secondary,
    }
}

/// Peek status ink (v1 ThreadPeek `toneColor`): warning
/// is the deeper amber there, not the row amber.
fn peek_ink(tone: Option<CueTone>, t: Tokens) -> Color {
    match tone {
        Some(CueTone::Done) => t.accent_fg(),
        Some(CueTone::Warning) => {
            if t.dark {
                hue(0x00FF_D230).alpha(0.95)
            } else {
                hue(0x0085_6014)
            }
        }
        Some(CueTone::Failed) => t.red,
        _ => t.dim(0.52),
    }
}

/// Narrow Projects-row cue label (v1 rows.tsx): 11px,
/// compact words, max 72px, 500 for loud tones. The
/// compare cue keeps its own label at the call site.
pub(crate) fn cue_label(idx: usize, cue: &RowCue, t: Tokens, secondary: Color) -> El {
    label(
        &cue.compact,
        11.0,
        if cue.tone == CueTone::Muted {
            400.0
        } else {
            500.0
        },
        cue_ink(cue.tone, t, secondary),
    )
    .key(format!("thread-cue-{idx}"))
    .label(cue.full.clone())
    .max_w(72.0)
    .shrink()
    .truncate()
}

/// Mention hint (v1 rows.tsx): `@` / `@n`, link ink,
/// 11px 600.
pub(crate) fn mention_hint(idx: usize, count: usize, t: Tokens) -> El {
    label(
        &if count > 1 {
            format!("@{count}")
        } else {
            "@".to_owned()
        },
        11.0,
        600.0,
        t.accent_fg(),
    )
    .key(format!("mention-hint-{idx}"))
}

/// Hover peek state: the row, when its dwell started,
/// whether it has opened, and the anchor the pointer
/// last reported (row right edge + row top, window
/// points) so the popover sits right of the row with
/// no sidebar layout shift (v1 ThreadPeek placement:
/// x = row right + 8, y = row top - 2).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Peek {
    pub(crate) idx: usize,
    /// Project name for the Activity row's Project meta
    /// row; `None` in Projects view (v1 `showProject`).
    pub(crate) project: Option<String>,
    pub(crate) anchor: (f32, f32),
    pub(crate) since_ms: u64,
    pub(crate) open: bool,
}

/// Row hover edge for the peek (v1 ThreadPeek effect):
/// entering an eligible row starts the dwell, or opens
/// at once when gliding from a just-closed/open peek;
/// leaving records the close for the skip window.
/// Returns true while a dwell is pending (caller asks
/// for poll ticks).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub(crate) fn peek_hover(
    s: &mut State,
    idx: usize,
    project: Option<String>,
    eligible: bool,
    hovered: bool,
    now_ms: u64,
) -> bool {
    let ui = &mut s.projects_ui;
    if !hovered {
        if ui.peek.as_ref().is_some_and(|peek| peek.idx == idx) {
            if ui.peek.as_ref().is_some_and(|peek| peek.open) {
                ui.peek_closed_at_ms = Some(now_ms);
            }
            ui.peek = None;
        }
        return false;
    }
    if !eligible
        || s.rest.rename_thread == Some(idx)
        || s.rest.tag_thread == Some(idx)
        || s.rest.sidebar_menu.is_some()
    {
        return false;
    }
    let gliding = ui.peek.as_ref().is_some_and(|peek| peek.open)
        || ui
            .peek_closed_at_ms
            .is_some_and(|closed| now_ms.saturating_sub(closed) < PEEK_SKIP_MS);
    let anchor = ui
        .peek
        .as_ref()
        .filter(|peek| peek.idx == idx)
        .map_or((0.0, 0.0), |peek| peek.anchor);
    ui.peek = Some(Peek {
        idx,
        project,
        anchor,
        since_ms: now_ms,
        open: gliding,
    });
    !gliding
}

/// Pointer move over the peeked row: refresh the anchor
/// (row right edge, row top) from the local event.
pub(crate) fn peek_anchor(s: &mut State, idx: usize, e: rune::PointerEvent) {
    if let Some(peek) = &mut s.projects_ui.peek
        && peek.idx == idx
    {
        peek.anchor = (e.window_x - e.x + e.w, e.window_y - e.y);
    }
}

/// Dwell tick (from `poll`): open a pending peek whose
/// 360ms elapsed; drop it if its row is no longer
/// hovered or an edit/menu took over. True = repaint.
pub(crate) fn tick_peek(s: &mut State, now_ms: u64) -> bool {
    let Some(peek) = &s.projects_ui.peek else {
        return false;
    };
    let (idx, since, open) = (peek.idx, peek.since_ms, peek.open);
    if s.projects_ui.hover_thread != Some(idx)
        || s.rest.rename_thread == Some(idx)
        || s.rest.tag_thread == Some(idx)
        || s.rest.sidebar_menu.is_some()
    {
        if open {
            s.projects_ui.peek_closed_at_ms = Some(now_ms);
        }
        s.projects_ui.peek = None;
        return open;
    }
    if !open && now_ms.saturating_sub(since) >= PEEK_DELAY_MS {
        if let Some(peek) = &mut s.projects_ui.peek {
            peek.open = true;
        }
        return true;
    }
    false
}

/// Whether a dwell is pending (poll keeps ticking).
pub(crate) fn peek_pending(s: &State) -> bool {
    s.projects_ui.peek.as_ref().is_some_and(|peek| !peek.open)
}

/// Double-press decision (v1 `clickCount === 2` begins
/// rename; the first press already opened the thread).
/// Returns `(rename, next_last)`.
pub(crate) fn press_is_double(
    last: Option<(usize, u64)>,
    idx: usize,
    now_ms: u64,
) -> (bool, Option<(usize, u64)>) {
    match last {
        Some((at, when)) if at == idx && now_ms.saturating_sub(when) <= DOUBLE_PRESS_MS => {
            (true, None)
        }
        _ => (false, Some((idx, now_ms))),
    }
}

/// Wall clock ms for dwell/double-press timing.
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

fn peek_row(label_text: &str, t: Tokens, value: El) -> El {
    row()
        .items_center()
        .gap(6.0)
        .child(label(label_text, 11.0, 400.0, t.dim(0.52)).w(54.0))
        .child(value.grow(1.0).shrink().min_w(0.0))
}

fn peek_value(text: &str, t: Tokens) -> El {
    label(text, 12.0, 400.0, t.text).shrink().truncate()
}

/// The peek popover (v1 `ThreadPeek`): 248 wide, pad
/// 10/8, radius 10, popover fill + border + shadow,
/// full title, full status, then Project/Branch/
/// Machine/Draft/Run/Mentions/Tags meta rows. Paints
/// only while open and still eligible; pointer-events
/// none in v1, and no press handler here either.
pub(crate) fn overlay(s: &State, t: Tokens) -> Option<El> {
    let peek = s.projects_ui.peek.as_ref().filter(|peek| peek.open)?;
    let th = s.thread_at(peek.idx)?;
    if s.projects_ui.hover_thread != Some(peek.idx)
        || s.rest.rename_thread == Some(peek.idx)
        || s.rest.tag_thread == Some(peek.idx)
        || s.rest.sidebar_menu.is_some()
    {
        return None;
    }
    let cue = cue_for_thread(
        th,
        crate::projects::Signals::default(),
        crate::daemon::now_unix(),
    );
    let problem = th.problem.map(crate::daemon::ThreadProblem::label);
    let full_status = cue
        .as_ref()
        .map(|cue| cue.full.clone())
        .or_else(|| problem.map(str::to_owned));
    let tone = cue
        .as_ref()
        .map(|cue| cue.tone)
        .or_else(|| problem.map(|_| CueTone::Failed));
    let machine = crate::remote_machine_name(s, th);
    let mentions = mention_count(s, th);
    let has_draft = th.has_draft(crate::live_draft(s, peek.idx));
    let eligible = should_show_peek(PeekFacts {
        title: if th.title.is_empty() {
            "Untitled"
        } else {
            &th.title
        },
        swapped: peek.project.is_some() && cue.is_some(),
        has_full_status: full_status.is_some(),
        has_worktree: th.worktree_branch.is_some(),
        has_machine: machine.is_some(),
        has_draft,
        tag_count: th.tags.len(),
        has_compare: th.compare_label.is_some(),
        mention_count: mentions,
    });
    if !eligible {
        return None;
    }
    let mut card = col()
        .key(format!("thread-peek-{}", peek.idx))
        .label(if th.title.is_empty() {
            "Untitled".to_owned()
        } else {
            th.title.clone()
        })
        .w(PEEK_WIDTH)
        .gap(6.0)
        .px(10.0)
        .py(8.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.12))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(
            label(
                if th.title.is_empty() {
                    "Untitled"
                } else {
                    &th.title
                },
                13.0,
                600.0,
                t.text,
            )
            .wrap()
            .shrink()
            .min_w(0.0),
        );
    if let Some(status) = &full_status {
        let glyph = match tone {
            Some(CueTone::Done) => Some(icon(&MAIL, 12.0).color(peek_ink(tone, t))),
            Some(CueTone::Warning) => Some(icon(&HOURGLASS, 12.0).color(peek_ink(tone, t))),
            Some(CueTone::Failed) => Some(icon(&ALERT, 12.0).color(peek_ink(tone, t))),
            _ => None,
        };
        let mut line = row().items_center().gap(6.0);
        if let Some(glyph) = glyph {
            line = line.child(el().size(12.0, 12.0).center().child(glyph));
        }
        card = card.child(
            line.child(
                label(
                    status,
                    12.0,
                    if tone == Some(CueTone::Warning) {
                        500.0
                    } else {
                        400.0
                    },
                    peek_ink(tone, t),
                )
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(0.0),
            ),
        );
    }
    let mut meta: Vec<El> = Vec::new();
    if let Some(project) = &peek.project {
        meta.push(peek_row("Project", t, peek_value(project, t)));
    }
    if let Some(branch) = &th.worktree_branch {
        meta.push(peek_row(
            "Branch",
            t,
            row()
                .items_center()
                .gap(5.0)
                .child(crate::worktree_marker(branch, crate::MarkerSide::Right, t))
                .child(peek_value(branch, t)),
        ));
    }
    if let Some(machine) = &machine {
        meta.push(peek_row(
            "Machine",
            t,
            row()
                .items_center()
                .gap(5.0)
                .child(icon(&crate::onboarding::SERVER, 12.0).color(t.dim(0.52)))
                .child(peek_value(machine, t)),
        ));
    }
    if has_draft {
        meta.push(peek_row(
            "Draft",
            t,
            row()
                .items_center()
                .gap(5.0)
                .child(crate::draft_marker(crate::MarkerSide::Right, t))
                .child(peek_value("Unsent reply", t)),
        ));
    }
    if let Some(compare) = &th.compare_label {
        meta.push(peek_row("Run", t, peek_value(compare, t)));
    }
    if mentions > 0 {
        meta.push(peek_row(
            "Mentions",
            t,
            label(
                &if mentions == 1 {
                    "1 unseen mention".to_owned()
                } else {
                    format!("{mentions} unseen mentions")
                },
                12.0,
                600.0,
                t.accent_fg(),
            ),
        ));
    }
    if !th.tags.is_empty() {
        let mut chips = row().items_center().gap(4.0);
        for tag in &th.tags {
            chips = chips.child(
                el().h(16.0)
                    .px(6.0)
                    .center()
                    .radius(999.0)
                    .fill(t.wash(0.08))
                    .child(label(tag, 11.0, 500.0, t.dim(0.78))),
            );
        }
        meta.push(peek_row("Tags", t, chips));
    }
    if !meta.is_empty() {
        card = card.child(el().h(1.0).fill(t.wash(0.10)));
        let mut rows = col().gap(4.0);
        for row_ in meta {
            rows = rows.child(row_);
        }
        card = card.child(rows);
    }
    // v1 placement: right of the row + 8, top - 2. The
    // anchor is (0, 0) until the first pointer move
    // lands; fall back to just right of the sidebar.
    let (x, y) = if peek.anchor == (0.0, 0.0) {
        (316.0, 120.0)
    } else {
        (peek.anchor.0 + 8.0, (peek.anchor.1 - 2.0).max(0.0))
    };
    Some(card.absolute(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recap(
        outcome: TurnRecapOutcome,
        files_changed: Option<u32>,
        duration_ms: Option<u64>,
    ) -> TurnRecap {
        TurnRecap {
            turn_id: "turn-1".into(),
            outcome,
            files_changed,
            duration_ms,
            at: "2026-12-28T03:00:00Z".into(),
        }
    }

    // v1 threadRowCue.test.ts, case for case.
    #[test]
    fn compact_recap_drops_done_prefix_with_file_counts() {
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Completed, Some(0), Some(125_000))),
            (
                "No edits \u{b7} 2m 05s".into(),
                "No edits".into(),
                CueTone::Done
            )
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Completed, Some(1), Some(9_000))),
            ("1 file \u{b7} 9s".into(), "1 file".into(), CueTone::Done)
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Completed, Some(3), None)),
            ("3 files".into(), "3 files".into(), CueTone::Done)
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Completed, None, Some(42_000))),
            ("Done \u{b7} 42s".into(), "42s".into(), CueTone::Done)
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Completed, None, None)),
            ("Done".into(), "Done".into(), CueTone::Done)
        );
    }

    #[test]
    fn compact_recap_keeps_semantic_tones() {
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Failed, Some(2), Some(42_000))),
            (
                "Failed \u{b7} 2 files \u{b7} 42s".into(),
                "Failed".into(),
                CueTone::Failed
            )
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Waiting, Some(1), None)),
            (
                "Waiting on you \u{b7} 1 file".into(),
                "Waiting".into(),
                CueTone::Warning
            )
        );
        assert_eq!(
            compact_recap(&recap(TurnRecapOutcome::Stopped, Some(0), None)),
            (
                "Stopped \u{b7} No edits".into(),
                "Stopped".into(),
                CueTone::Muted
            )
        );
    }

    #[test]
    fn cue_urgency_badge_snoozed_recap_compare() {
        let done = recap(TurnRecapOutcome::Completed, Some(0), Some(125_000));
        let full = "Done \u{b7} No file changes \u{b7} 2m 05s";
        let cue = row_attention_cue(
            Some("Pending approval"),
            true,
            Some("2h"),
            Some(&done),
            Some(full),
            Some("Claude 4.6"),
        )
        .expect("badge cue");
        assert_eq!(
            (cue.kind, cue.text.as_str(), cue.compact.as_str(), cue.tone),
            (
                CueKind::Badge,
                "Pending approval",
                "Approve",
                CueTone::Warning
            )
        );
        let cue = row_attention_cue(None, true, Some("2h"), Some(&done), Some(full), Some("x"))
            .expect("snoozed cue");
        assert_eq!(
            (cue.kind, cue.text.as_str(), cue.compact.as_str(), cue.tone),
            (CueKind::Snoozed, "Snoozed 2h", "2h", CueTone::Muted)
        );
        // "until 3:30 PM" compacts to the clock alone.
        let cue = row_attention_cue(None, true, Some("until 3:30 PM"), None, None, None)
            .expect("snoozed until cue");
        assert_eq!(cue.compact, "3:30 PM");
        let cue = row_attention_cue(None, false, None, Some(&done), Some(full), Some("x"))
            .expect("recap cue");
        assert_eq!(
            (cue.kind, cue.text.as_str(), cue.full.as_str()),
            (CueKind::Recap, "No edits \u{b7} 2m 05s", full)
        );
        let cue = row_attention_cue(None, false, None, None, None, Some("Claude 4.6"))
            .expect("compare cue");
        assert_eq!(
            (cue.kind, cue.text.as_str()),
            (CueKind::Compare, "Claude 4.6")
        );
        assert_eq!(row_attention_cue(None, false, None, None, None, None), None);
        assert_eq!(compact_pending_badge("Needs input"), "Reply");
        assert_eq!(compact_pending_badge("Pending"), "Pending");
    }

    #[test]
    fn subtitle_mode_swaps_narrow_and_shows_both_wide() {
        assert_eq!(WIDE_SIDEBAR_PX, 320.0);
        assert_eq!(
            activity_subtitle_mode(false, false, false),
            SubtitleMode::Project
        );
        assert_eq!(
            activity_subtitle_mode(true, false, false),
            SubtitleMode::Cue
        );
        assert_eq!(
            activity_subtitle_mode(true, true, false),
            SubtitleMode::Project
        );
        assert_eq!(
            activity_subtitle_mode(true, false, true),
            SubtitleMode::Both
        );
        assert_eq!(activity_subtitle_mode(true, true, true), SubtitleMode::Both);
    }

    #[test]
    fn peek_eligibility_matches_v1() {
        let plain = PeekFacts {
            title: "Fix typo",
            ..PeekFacts::default()
        };
        assert!(!should_show_peek(plain));
        assert!(should_show_peek(PeekFacts {
            title: "Revamp order complaint flow for EGP",
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            swapped: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            has_full_status: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            has_worktree: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            has_machine: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            has_draft: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            tag_count: 1,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            has_compare: true,
            ..plain
        }));
        assert!(should_show_peek(PeekFacts {
            mention_count: 1,
            ..plain
        }));
        // Boundary: exactly the hint stays silent.
        assert!(!should_show_peek(PeekFacts {
            title: "1234567890123456789012",
            ..plain
        }));
    }

    #[test]
    fn recap_visibility_needs_attention_and_no_louder_label() {
        let done = recap(TurnRecapOutcome::Completed, Some(0), Some(125_000));
        assert_eq!(
            visible_recap_line(Some(&done), true, false).as_deref(),
            Some("Done \u{b7} No file changes \u{b7} 2m 05s")
        );
        assert_eq!(visible_recap_line(Some(&done), false, false), None);
        assert_eq!(visible_recap_line(Some(&done), true, true), None);
        assert_eq!(visible_recap_line(None, true, false), None);
    }

    #[test]
    fn double_press_renames_only_same_row_inside_window() {
        let (double, last) = press_is_double(None, 3, 1_000);
        assert!(!double);
        assert_eq!(last, Some((3, 1_000)));
        // Second press on the same row inside 400ms.
        assert_eq!(press_is_double(last, 3, 1_300), (true, None));
        // A third press starts a fresh pair, not a rename.
        assert_eq!(press_is_double(None, 3, 1_400), (false, Some((3, 1_400))));
        // Other row, or too slow: plain select.
        assert!(!press_is_double(last, 4, 1_200).0);
        assert!(!press_is_double(last, 3, 1_401).0);
        assert!(press_is_double(last, 3, 1_400).0);
    }

    #[test]
    fn peek_dwell_opens_after_360ms_and_glide_skips() {
        let mut s = State::default();
        s.projects_ui.hover_thread = Some(2);
        // Eligible hover starts the dwell, not open yet.
        assert!(peek_hover(&mut s, 2, None, true, true, 1_000));
        assert!(!tick_peek(&mut s, 1_359));
        assert!(tick_peek(&mut s, 1_360));
        assert!(s.projects_ui.peek.as_ref().is_some_and(|peek| peek.open));
        // Glide to the adjacent row: opens at once.
        s.projects_ui.hover_thread = Some(3);
        assert!(!peek_hover(&mut s, 3, None, true, true, 1_400));
        assert!(s.projects_ui.peek.as_ref().is_some_and(|peek| peek.open));
        // Leave, then re-enter inside the skip window:
        // still instant; after it, the dwell returns.
        assert!(!peek_hover(&mut s, 3, None, true, false, 1_500));
        assert!(!peek_hover(&mut s, 3, None, true, true, 1_700));
        assert!(s.projects_ui.peek.as_ref().is_some_and(|peek| peek.open));
        assert!(!peek_hover(&mut s, 3, None, true, false, 1_800));
        assert!(peek_hover(&mut s, 3, None, true, true, 2_200));
        // Ineligible rows never peek; rename suppresses.
        let mut s = State::default();
        assert!(!peek_hover(&mut s, 0, None, false, true, 0));
        assert!(s.projects_ui.peek.is_none());
        s.rest.rename_thread = Some(0);
        assert!(!peek_hover(&mut s, 0, None, true, true, 0));
        assert!(s.projects_ui.peek.is_none());
    }

    #[test]
    fn format_duration_rounds_like_v1() {
        assert_eq!(format_duration(0), "0s");
        assert_eq!(format_duration(9_499), "9s");
        assert_eq!(format_duration(9_500), "10s");
        assert_eq!(format_duration(125_000), "2m 05s");
        assert_eq!(format_duration(3_900_000), "1h 05m");
    }
}
