//! R2 transcript: v1 turns (user bubble, assistant markdown,
//! work/tool fold, diffs, hover footer) over the seeded fixture
//! and daemon `threads.get` entries.
//!
//! Geometry measured off the koko-v2 parity transcript refs
//! (rich-top/mid/bottom, work-expanded, 1280x820): centred
//! 735px column, user bubble h37 r14 right-aligned, assistant
//! prose 14/23, turn pitch 135 for two-line answers, footer
//! (copy/fork/time) under each assistant turn, user footer as
//! a hover overlay at the bubble's lower right, composer box
//! h106 r16. Markdown is parsed here (headings, lists, quote,
//! table, fenced code/diff, inline code/bold/italic/strike/
//! link runs) into Rune rich-text spans; no kit Markdown, so
//! metrics stay v1's.

use rune::{Color, El, Icon, ScrollSpec, Span, TextHighlight, col, el, icon, rich, row, text};

use crate::search_rpc::{FIND_BAR_CLEARANCE, FindTarget, find_ranges};
use crate::{State, Tokens, font, glyph, hue, label};

// Footer glyphs measured off the rich-bottom refs: blue
// retry, slate/blue copy docs, green fork nodes, pink
// bookmark outline, saturated diagonal pin, ~11px ink.
static COPY: Icon = glyph(
    "copy",
    r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1"/><path d="M15.5 8.5v-2a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static PIN_DIAG: Icon = glyph(
    "pin-diag",
    r#"<path d="M15.5 2.5 21.5 8.5l-2.8 1.2-4.6 4.6-3.4.4-.4-3.4 4.6-4.6Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m10.3 14.7-5.8 5.8" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static BRANCH_Y: Icon = glyph(
    "branch-y",
    r#"<circle cx="6" cy="5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="18" cy="5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M6 7.6c0 4 6 3.4 6 7.4v4M18 7.6c0 4-6 3.4-6 7.4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static EDIT_SQ: Icon = glyph(
    "edit-sq",
    r#"<path d="M12 20h9" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#,
);
static FORK: Icon = glyph(
    "fork",
    r#"<circle cx="6" cy="5" r="3" fill="currentColor"/><circle cx="18" cy="5" r="3" fill="currentColor"/><circle cx="12" cy="19" r="3" fill="currentColor"/><path d="M6 7.6v2.9a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.6M12 12.5v3.9" fill="none" stroke="currentColor" stroke-width="2.1"/>"#,
);
static RETRY: Icon = glyph(
    "retry",
    r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3v4.4h-4.4" fill="none" stroke="currentColor" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
// Last-turn-only regenerate (rich-bottom footer 4 carries a
// sixth icon; earlier footers carry five).
static REGEN: Icon = glyph(
    "regen",
    r#"<path d="M20.5 12a8.5 8.5 0 0 1-14.9 5.7M3.5 12a8.5 8.5 0 0 1 14.9-5.7M18.6 2.8v3.9h-3.9M5.4 21.2v-3.9h3.9" fill="none" stroke="currentColor" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static BOOKMARK: Icon = glyph(
    "bookmark",
    r#"<path d="M5 3.5h14V21l-7-4.6L5 21Z" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static WRENCH: Icon = glyph(
    "wrench",
    r#"<path d="M14.7 6.3a4.2 4.2 0 0 0-5.6 5L3 17.4V21h3.6l6.1-6.1a4.2 4.2 0 0 0 5-5.6l-2.9 2.9-2.4-.6-.6-2.4Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static WRAP_ICON: Icon = glyph(
    "wrap",
    r#"<path d="M4 6h13M4 11h16M4 16h10" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><path d="m17 13.5 3 2.5-3 2.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FILE_ICON: Icon = glyph(
    "file",
    r##"<path d="M6 3h8l4 4v14H6Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M14 3v4h4" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"##,
);
static GEAR_ICON: Icon = glyph(
    "gear-file",
    r#"<circle cx="12" cy="12" r="7.5" fill="none" stroke="currentColor" stroke-width="3.4" stroke-dasharray="3.2 2.0"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
);
static EXTERNAL: Icon = glyph(
    "external",
    r#"<path d="M14 4h6v6M20 4l-9 9" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 13.5V19a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 4 19V7A1.5 1.5 0 0 1 5.5 5.5H11" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static DOTS_H: Icon = glyph(
    "dots-h",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
);
static UNDO_ARROW: Icon = glyph(
    "undo-arrow",
    r#"<path d="M9 14 4 9l5-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static TERM: Icon = glyph(
    "term",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="currentColor" fill-opacity="0.3" stroke="currentColor" stroke-width="2.1"/><path d="m7 9 3 3-3 3M12.5 15.5H17" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// One tool/work member inside a Worked fold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// Row label, e.g. "Edited src/orders.rs" / "Ran cargo test".
    pub label: String,
    /// True for command rows (terminal glyph), false for edits.
    pub command: bool,
    /// Unified-diff body for edit rows, when the daemon sent one.
    pub diff: Option<String>,
}

/// One conversation turn: user bubble + assistant body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Turn {
    /// User prompt text (markdown-lite: plain).
    pub user: String,
    /// User footer clock, e.g. "9:15 AM" (hover overlay).
    pub user_at: String,
    /// Assistant markdown body.
    pub assistant: String,
    /// Assistant footer clock.
    pub at: String,
    /// Work fold label ("Worked for 18s"); empty = no fold.
    pub worked: String,
    /// Fold summary ("Edited 1 file · ran 1 command").
    pub work_summary: String,
    /// Tool members shown when the fold is open.
    pub tools: Vec<ToolCall>,
    /// Fold open state (seeded scenes / press toggles).
    pub work_open: bool,
    /// Date separator above the turn ("Yesterday · Tuesday, Dec 8, 2026").
    pub date: String,
    /// User attachment thumbnail label (seeded screenshot tile).
    pub attachment: bool,
    /// Thread-diff edited-files card under the body (dock refs:
    /// v1 attaches the threads.diff card to the last turns).
    pub edited_card: bool,
    /// Daemon event seq of the user row (find jump target
    /// identity); 0 when unknown (seeded scenes).
    pub user_seq: i64,
    /// Daemon event seq of the assistant row; 0 unknown.
    pub assistant_seq: i64,
    /// Daemon message id of the user entry (steer matching).
    pub id: String,
    /// Agent accepted this user message into the running
    /// turn (#1587): "Steered" label above the bubble.
    pub steered: bool,
    /// Latest plan/todo list this turn touched (#1590).
    pub plan: Vec<PlanStep>,
}

/// One running-turn checklist step (#1590).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    /// Step text (active form while running, when given).
    pub label: String,
    /// completed / in_progress / pending (v1 todo words).
    pub status: PlanStatus,
}

/// Checklist step state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    /// Done.
    Done,
    /// The current step.
    Active,
    /// Not started.
    Pending,
}

/// Which seeded slice a scene paints (scroll framing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Slice {
    /// Rich tail (8e4c057 rich-bottom refs): previous
    /// edited-files card rows 1..4 + its footer, then the
    /// last turn whole with its edited-files card.
    #[default]
    Tail,
    /// Rich head (rich-top refs): date, worked fold, markdown.
    Top,
    /// Work-expanded refs: quote, attachment, open fold, code.
    Work,
    /// Live daemon thread: every turn, no seed framing.
    Live,
    /// Dock-open framing (dock refs): bottom-anchored in the
    /// narrowed column — previous card tail, then the last turn
    /// whole with its edited-files card.
    Dock,
    /// Palette-ref framing: same bottom-anchored tail at
    /// full column width behind the command palette —
    /// previous card rows 1..4, then the last turn whole.
    Palette,
}

fn turn(user: &str, assistant: &str, user_at: &str, at: &str) -> Turn {
    Turn {
        user: user.to_owned(),
        assistant: assistant.to_owned(),
        user_at: user_at.to_owned(),
        at: at.to_owned(),
        ..Turn::default()
    }
}

/// The koko-v2 transcript seed (fakedaemon `transcript()`):
/// five turns; the tail scene frames the last four plus the
/// first turn's footer, exactly like rich-bottom.
#[must_use]
pub fn seed_tail() -> Vec<Turn> {
    vec![
        turn(
            "What about the rollout order?",
            "Start with the nullable column, then the compare-and-swap, and only then the backfill, so every step can be rolled back on its own if the numbers move.",
            "9:11 AM",
            "9:12 AM",
        ),
        turn(
            "Can we ship the column without the code change?",
            "Yes. The column is nullable and unused until the compare-and-swap lands, so the migration can go out first and bake for a day. That also gives the backfill time to finish on the large tenant tables.",
            "9:12 AM",
            "9:13 AM",
        ),
        turn(
            "How long does the backfill take?",
            "About 11 minutes for 2.1M rows at 500 rows per batch with the 50 ms pause. Without the pause it finishes in 3 minutes but holds row locks long enough to spike checkout latency, so keep the pause.",
            "9:13 AM",
            "9:14 AM",
        ),
        turn(
            "Should the webhook return 200 on a lost CAS?",
            "Yes — a lost compare-and-swap means the order is already in a terminal state, which is a successful delivery from the provider's perspective. Returning 5xx would trigger retries that can never succeed.",
            "9:15 AM",
            "9:15 AM",
        ),
        turn(
            "What about metrics?",
            "Added a counter `orders_cas_conflict_total` labelled by writer. If it stays near zero after rollout, the race is gone; a spike would mean a writer we missed.",
            "9:15 AM",
            "9:16 AM",
        ),
    ]
}

/// Rich head turn (rich-top refs): heading, inline runs, list,
/// table, fenced code — the markdown surface in one turn.
#[must_use]
pub fn seed_top() -> Vec<Turn> {
    let mut t = turn(
        "Fix the flaky checkout test and explain the root cause.",
        "## Root cause\n\nThe checkout test is **flaky** because `reserveStock` races the *payment webhook*: both write `order.status`, and the last writer wins. When the webhook lands first, the reservation overwrites `paid` with `reserved`, so the assertion on `paid` fails roughly one run in five.\n\nKey observations:\n\n- The race needs the webhook to arrive within ~40 ms of the reservation\n- `order.status` has no version column, so neither write can detect the conflict\n- Retries mask it in CI, which is why it only shows up locally\n\n| Writer | Field | Guard |\n| --- | --- | --- |\n| `reserveStock` | `status = reserved` | none |\n| webhook | `status = paid` | signature check |\n\nThe fix is a compare-and-swap on a new `version` column:\n\n```typescript\nexport async function reserveStock(orderId: string): Promise<boolean> {\n  const order = await orders.findById(orderId)\n  const updated = await orders.update(\n    { id: orderId, version: order.version },\n    { status: 'reserved', version: order.version + 1 },\n  )\n  return updated === 1\n}\n```",
        "9:58 AM",
        "10:00 AM",
    );
    t.date = "Yesterday · Tuesday, Dec 8, 2026".to_owned();
    t.worked = "Worked for 18s".to_owned();
    t.work_summary = "Edited 1 file · ran 1 command".to_owned();
    t.tools = seed_tools();
    vec![t]
}

fn seed_tools() -> Vec<ToolCall> {
    vec![
        ToolCall {
            label: "Edited src/orders.ts".to_owned(),
            command: false,
            diff: Some(
                "-  await orders.update({ id: orderId }, { status: 'reserved' })\n+  await orders.update(\n+    { id: orderId, version: order.version },\n+    { status: 'reserved', version: order.version + 1 },\n+  )"
                    .to_owned(),
            ),
        },
        ToolCall {
            label: "Ran cargo test checkout".to_owned(),
            command: true,
            diff: None,
        },
    ]
}

/// Work-expanded slice (work-expanded / rich-mid refs): quote
/// with link, user attachment tile, open work fold, code block.
#[must_use]
pub fn seed_work() -> Vec<Turn> {
    let mut first = turn(
        "",
        "> Note: the webhook handler needs the same treatment, otherwise it can still clobber a reservation that landed first. See [the migration notes](https://example.invalid/migration) for the backfill plan.\n\nI also added a regression test that forces the interleaving with a barrier, so this stays fixed.",
        "",
        "10:00 AM",
    );
    first.user.clear();
    let mut second = turn(
        "Here is the failing screenshot from CI. Can you apply the fix?",
        "Here is the longer version of the migration, with the backfill batched so it does not lock the table:\n\n```rust\npub async fn backfill_versions(pool: &PgPool) -> Result<u64, sqlx::Error> {\n    let mut total = 0u64;\n    loop {\n        let updated = sqlx::query(\n            \"UPDATE orders SET version = 1 WHERE id IN (SELECT id FROM orders WHERE version IS NULL LIMIT 500)\",\n        )\n        .execute(pool)\n        .await?;\n        total += updated.rows_affected();\n        if updated.rows_affected() == 0 {\n            break;\n        }\n    }\n    Ok(total)\n}\n```",
        "10:01 AM",
        "10:02 AM",
    );
    second.attachment = true;
    second.worked = "Worked for 26s".to_owned();
    second.work_summary = "Edited 1 file · ran 1 command".to_owned();
    second.tools = seed_tools();
    second.work_open = true;
    vec![first, second]
}

/// Seeded steered turn (#1587): a regular prompt, then a
/// steered follow-up the agent took into the running turn.
#[must_use]
pub fn seed_steered() -> Vec<Turn> {
    let mut turns = vec![
        turn(
            "Fix the flaky checkout test.",
            "On it — tracing the race between `reserveStock` and the payment webhook first.",
            "9:58 AM",
            "9:58 AM",
        ),
        turn(
            "Also cover the retry path while you are in there.",
            "Added: the retry path gets the same compare-and-swap guard and a barrier test.",
            "9:59 AM",
            "10:00 AM",
        ),
    ];
    turns[1].steered = true;
    turns
}

/// Seeded running turn with a 5-step plan, 2 done (#1590).
#[must_use]
pub fn seed_checklist() -> Vec<Turn> {
    let mut t = turn(
        "Fix the flaky checkout test and explain the root cause.",
        "Found it: `reserveStock` races the payment webhook on `order.status`. Writing the compare-and-swap fix now.",
        "9:58 AM",
        "9:59 AM",
    );
    t.plan = [
        ("Reproduce the flaky checkout test", PlanStatus::Done),
        ("Trace the reservation / webhook race", PlanStatus::Done),
        (
            "Add the version column compare-and-swap",
            PlanStatus::Active,
        ),
        ("Cover the retry path", PlanStatus::Pending),
        ("Run the checkout suite", PlanStatus::Pending),
    ]
    .into_iter()
    .map(|(label, status)| PlanStep {
        label: label.to_owned(),
        status,
    })
    .collect();
    vec![t]
}

/// The checklist to paint above the composer (#1590): the
/// latest turn's plan, only when it has 2+ steps and the
/// turn has touched it (a done or active step exists).
#[must_use]
pub fn active_plan(turns: &[Turn]) -> Option<&[PlanStep]> {
    let plan = &turns.last()?.plan;
    (plan.len() >= 2 && plan.iter().any(|step| step.status != PlanStatus::Pending))
        .then_some(plan.as_slice())
}

/// Shared plan parser (#1590, thread details reuse it):
/// a tool call's input as a step list. Claude `TodoWrite`
/// (`todos: [{content, status, activeForm}]`), Codex
/// `update_plan` (`plan: [{step, status}]`), and markdown
/// checklists in assistant text (`- [x] …`). Anything else
/// is no plan, never a guessed one.
#[must_use]
pub fn parse_plan(name: &str, input: &serde_json::Value) -> Option<Vec<PlanStep>> {
    let rows = match name {
        "TodoWrite" | "todo_write" => input.get("todos")?.as_array()?,
        "update_plan" => input.get("plan")?.as_array()?,
        _ => return None,
    };
    let steps: Vec<PlanStep> = rows
        .iter()
        .filter_map(|row| {
            let status = match row.get("status").and_then(serde_json::Value::as_str) {
                Some("completed" | "done") => PlanStatus::Done,
                Some("in_progress" | "active") => PlanStatus::Active,
                _ => PlanStatus::Pending,
            };
            let label = if status == PlanStatus::Active {
                row.get("activeForm")
                    .or_else(|| row.get("content"))
                    .or_else(|| row.get("step"))
            } else {
                row.get("content").or_else(|| row.get("step"))
            }
            .and_then(serde_json::Value::as_str)?
            .trim();
            (!label.is_empty()).then(|| PlanStep {
                label: label.to_owned(),
                status,
            })
        })
        .collect();
    (steps.len() >= 2).then_some(steps)
}

/// Markdown checklist fallback: `- [x]` / `- [ ]` lines,
/// first open step is the current one.
fn parse_checklist_text(text: &str) -> Option<Vec<PlanStep>> {
    let mut steps = Vec::new();
    let mut active_taken = false;
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line
            .strip_prefix("- [")
            .or_else(|| line.strip_prefix("* ["))
        else {
            continue;
        };
        let Some((mark, label)) = rest.split_once("] ") else {
            continue;
        };
        let label = label.trim();
        if label.is_empty() {
            continue;
        }
        let status = if mark.eq_ignore_ascii_case("x") {
            PlanStatus::Done
        } else if active_taken {
            PlanStatus::Pending
        } else {
            active_taken = true;
            PlanStatus::Active
        };
        steps.push(PlanStep {
            label: label.to_owned(),
            status,
        });
    }
    (steps.len() >= 2).then_some(steps)
}

// ------------------------------------------------------------ markdown

#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Para(String),
    Heading(String),
    List(Vec<String>),
    Quote(String),
    Code { lang: String, body: String },
    Table(Vec<Vec<String>>),
    Rule,
}

/// Block-level markdown subset v1 transcripts use. Unknown
/// lines stay prose; nothing is dropped.
fn parse_blocks(md: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let flush = |para: &mut Vec<&str>, blocks: &mut Vec<Block>| {
        if !para.is_empty() {
            blocks.push(Block::Para(para.join(" ")));
            para.clear();
        }
    };
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if let Some(lang) = trimmed.strip_prefix("```") {
            flush(&mut para, &mut blocks);
            let mut body = Vec::new();
            for next in lines.by_ref() {
                if next.trim_start().starts_with("```") {
                    break;
                }
                body.push(next);
            }
            blocks.push(Block::Code {
                lang: lang.trim().to_owned(),
                body: body.join("\n"),
            });
        } else if trimmed.is_empty() {
            flush(&mut para, &mut blocks);
        } else if let Some(head) = trimmed.strip_prefix("## ").or(trimmed.strip_prefix("# ")) {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Heading(head.trim().to_owned()));
        } else if trimmed == "---" || trimmed == "***" {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Rule);
        } else if let Some(quote) = trimmed.strip_prefix("> ") {
            flush(&mut para, &mut blocks);
            let mut text = quote.to_owned();
            while let Some(next) = lines.peek() {
                match next.trim().strip_prefix("> ") {
                    Some(more) => {
                        text.push(' ');
                        text.push_str(more);
                        lines.next();
                    }
                    None => break,
                }
            }
            blocks.push(Block::Quote(text));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            flush(&mut para, &mut blocks);
            let mut items = vec![trimmed[2..].trim().to_owned()];
            while let Some(next) = lines.peek() {
                let next = next.trim();
                if next.starts_with("- ") || next.starts_with("* ") {
                    items.push(next[2..].trim().to_owned());
                    lines.next();
                } else {
                    break;
                }
            }
            blocks.push(Block::List(items));
        } else if trimmed.starts_with('|') {
            flush(&mut para, &mut blocks);
            let mut rows = vec![table_row(trimmed)];
            while let Some(next) = lines.peek() {
                let next = next.trim();
                if next.starts_with('|') {
                    if !next.contains("---") {
                        rows.push(table_row(next));
                    }
                    lines.next();
                } else {
                    break;
                }
            }
            blocks.push(Block::Table(rows));
        } else {
            para.push(trimmed);
        }
    }
    flush(&mut para, &mut blocks);
    blocks
}

fn table_row(line: &str) -> Vec<String> {
    line.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// Inline runs: `code`, **bold**, *italic*, ~~strike~~,
/// [label](url). Returns plain text + spans + strike ranges.
fn parse_inline(src: &str, t: Tokens) -> (String, Vec<Span>, Vec<(usize, usize)>) {
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut strikes = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < src.len() {
        let rest = &src[i..];
        let (marker, kind) = if rest.starts_with("**") {
            ("**", 0)
        } else if rest.starts_with("~~") {
            ("~~", 1)
        } else if rest.starts_with('`') {
            ("`", 2)
        } else if rest.starts_with('*') || rest.starts_with('_') {
            (&rest[..1], 3)
        } else if rest.starts_with('[') {
            ("[", 4)
        } else {
            ("", 9)
        };
        if kind == 9 {
            let ch_len = rest.chars().next().map_or(1, char::len_utf8);
            out.push_str(&rest[..ch_len]);
            i += ch_len;
            continue;
        }
        if kind == 4 {
            if let Some(close) = rest.find("](")
                && let Some(end) = rest[close..].find(')')
            {
                let label_text = &rest[1..close];
                let start = out.len();
                out.push_str(label_text);
                spans.push(
                    Span::new(start, out.len())
                        .weight(600.0)
                        .underline(t.dim(0.45)),
                );
                i += close + end + 1;
                continue;
            }
            out.push('[');
            i += 1;
            continue;
        }
        let after = i + marker.len();
        if let Some(rel) = src[after..].find(marker) {
            let inner = &src[after..after + rel];
            if inner.is_empty() || (kind == 3 && (inner.starts_with(' ') || inner.ends_with(' '))) {
                out.push_str(marker);
                i = after;
                continue;
            }
            let start = out.len();
            out.push_str(inner);
            let end = out.len();
            match kind {
                0 => spans.push(Span::new(start, end).weight(700.0)),
                1 => strikes.push((start, end)),
                2 => spans.push(Span::new(start, end).mono().size(13.5).bg(t.code_bg, 5.0)),
                _ => spans.push(Span::new(start, end).italic()),
            }
            i = after + rel + marker.len();
        } else {
            out.push_str(marker);
            i = after;
            let _ = bytes;
        }
    }
    (out, spans, strikes)
}

/// Key of the active find match's highlight, the scroll
/// target a jump reveals (v1 registers the marked element
/// for the same job, `find/mark.ts`).
pub const FIND_ACTIVE_KEY: &str = "find-active";

/// What the transcript paints for an open find session
/// (v1 `find/mark.ts`): the searched query washes every
/// match quietly, and the one active match — the
/// `active`-th rendered occurrence in this turn, when the
/// jump target lands here — paints stronger and keyed
/// [`FIND_ACTIVE_KEY`] for scroll reveal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindMark {
    /// The searched query (v1 `session.searched`).
    pub query: String,
    /// The active match, when a jump target is known.
    pub target: Option<FindTarget>,
    /// Local fold fallback when no target is known: the
    /// `find_index`-th rendered occurrence in transcript
    /// order paints active ([`view`] sets this from the
    /// find bar's index; exact once every daemon hit is a
    /// loaded message match, approximate with tool/
    /// reasoning/unloaded hits — the target seam is exact).
    pub local_index: Option<usize>,
}

/// Per-turn find painting state: counts rendered matches
/// in tree order so the active occurrence is exact within
/// the turn's prose/code/table/diff/user text. Chrome
/// (footers, fold labels, edited card) never counts.
#[derive(Debug, Clone)]
struct FindPaint {
    query: String,
    active: Option<usize>,
    seen: usize,
}

impl FindPaint {
    fn new(query: &str, active: Option<usize>) -> Option<Self> {
        (!query.is_empty()).then(|| Self {
            query: query.to_owned(),
            active,
            seen: 0,
        })
    }

    /// Wash + active highlights for one rendered text.
    fn highlights(&mut self, text: &str) -> Vec<TextHighlight> {
        find_ranges(text, &self.query)
            .into_iter()
            .map(|(start, end)| {
                let at = self.seen;
                self.seen += 1;
                if self.active == Some(at) {
                    // Active match: stronger amber + ring so
                    // it reads at a glance over the wash.
                    TextHighlight::new(start..end, hue(0x00FF_9800).alpha(0.55))
                        .ring(hue(0x00E6_5100).alpha(0.9), 1.0)
                        .key(FIND_ACTIVE_KEY)
                } else {
                    TextHighlight::new(start..end, hue(0x00FF_D54F).alpha(0.38))
                }
            })
            .collect()
    }
}

/// Apply `find`'s highlights for `text` to `el`.
fn paint_find(el: El, text: &str, find: &mut Option<FindPaint>) -> El {
    match find {
        Some(paint) => el.text_highlights(paint.highlights(text)),
        None => el,
    }
}

/// Rich prose element at v1 metrics (14/23, selectable).
fn prose(src: &str, t: Tokens, size: f32, color: Color, find: &mut Option<FindPaint>) -> El {
    let (plain, spans, strikes) = parse_inline(src, t);
    let mut el = paint_find(rich(plain.clone(), spans), &plain, find)
        .font(font(size, 400.0).lh(23.0))
        .color(color)
        .wrap()
        .selectable(true);
    for (start, end) in strikes {
        el = el.strike(start, end, None);
    }
    el
}

fn code_block(lang: &str, body: &str, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let header = row()
        .key("code-header")
        .h(30.0)
        .items_center()
        .pl(12.0)
        .pr(8.0)
        .child(label(lang, 12.5, 400.0, t.dim(0.58)).font(font(12.5, 400.0).mono()))
        .child(el().grow(1.0))
        .child(icon(&WRAP_ICON, 14.0).color(t.dim(0.58)))
        .child(el().w(10.0))
        .child(icon(&COPY, 14.0).color(t.dim(0.58)));
    let mut lines: Vec<El> = Vec::new();
    for line in body.lines() {
        let (plain, spans) = highlight(line, t);
        lines.push(paint_find(
            rich(plain.clone(), spans)
                .font(font(13.0, 400.0).mono().lh(20.0))
                .color(t.text)
                .truncate(),
            &plain,
            find,
        ));
    }
    let mut body_el = col().key("code-body").px(12.0).pb(12.0);
    for line in lines {
        body_el = body_el.child(line);
    }
    col()
        .key("code-block")
        .w_full()
        .radius(12.0)
        .fill(t.code_bg)
        .child(header)
        .child(body_el)
}

/// Tiny syntax tint (keyword/string/number/fn-name), v1 hues.
fn highlight(line: &str, t: Tokens) -> (String, Vec<Span>) {
    const KEYWORDS: &[&str] = &[
        "export", "async", "function", "const", "let", "mut", "return", "await", "pub", "fn",
        "loop", "if", "break", "struct", "impl", "for", "in", "match", "new", "true", "false",
    ];
    let mut spans = Vec::new();
    let mut i = 0;
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    while i < chars.len() {
        let (pos, ch) = chars[i];
        if ch == '\'' || ch == '"' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].1 != ch {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0 + 1
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(hue(0x0003_26A5)));
            i = j + 1;
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let mut j = i;
            while j < chars.len() && (chars[j].1.is_ascii_alphanumeric() || chars[j].1 == '_') {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            let word = &line[pos..end];
            let next = line[end..].trim_start();
            if KEYWORDS.contains(&word) {
                spans.push(Span::new(pos, end).color(hue(0x00D7_3A49)));
            } else if next.starts_with('(') {
                spans.push(Span::new(pos, end).color(hue(0x006F_42C1)));
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                spans.push(Span::new(pos, end).color(hue(0x0000_5CC5)));
            }
            i = j;
        } else if ch.is_ascii_digit() {
            let mut j = i;
            while j < chars.len() && (chars[j].1.is_ascii_alphanumeric() || chars[j].1 == '.') {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(hue(0x0000_5CC5)));
            i = j;
        } else {
            i += 1;
        }
    }
    let _ = t;
    (line.to_owned(), spans)
}

/// Unified diff rows: + green wash, - red wash, mono 12.5/19.
fn diff_block(diff: &str, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let mut block = col()
        .key("diff")
        .w_full()
        .radius(8.0)
        .fill(t.code_bg)
        .py(6.0);
    for line in diff.lines() {
        let (fill, color) = if line.starts_with('+') {
            (hue(0x0000_BC7D).alpha(0.13), t.text)
        } else if line.starts_with('-') {
            (t.red.alpha(0.11), t.text)
        } else {
            (Color::TRANSPARENT, t.dim(0.78))
        };
        block = block.child(
            row()
                .h(19.0)
                .items_center()
                .px(10.0)
                .fill(fill)
                .child(paint_find(
                    text(line.to_owned())
                        .font(font(12.5, 400.0).mono().lh(19.0))
                        .color(color)
                        .truncate(),
                    line,
                    find,
                )),
        );
    }
    block
}

fn table(rows: &[Vec<String>], t: Tokens, find: &mut Option<FindPaint>) -> El {
    let mut block = col().key("table").w_full().border(1.0, t.wash(0.10));
    for (ri, cells) in rows.iter().enumerate() {
        let mut row_el = row().h(37.0).items_center();
        if ri == 0 {
            row_el = row_el.fill(t.code_bg);
        }
        for (ci, cell) in cells.iter().enumerate() {
            let (plain, spans, _) = parse_inline(cell, t);
            let mut cell_el = paint_find(rich(plain.clone(), spans), &plain, find)
                .font(font(14.0, if ri == 0 { 600.0 } else { 400.0 }).lh(23.0))
                .color(t.text)
                .truncate();
            if ci + 1 < cells.len() {
                cell_el = cell_el.grow(1.0).shrink();
            }
            row_el = row_el.child(
                col()
                    .grow(1.0)
                    .h_full()
                    .justify_center()
                    .pl(12.0)
                    .border_sides(
                        [0.0, 0.0, 0.0, if ci == 0 { 0.0 } else { 1.0 }],
                        t.wash(0.10),
                    )
                    .child(cell_el),
            );
        }
        if ri > 0 {
            row_el = row_el.border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.10));
        }
        block = block.child(row_el);
    }
    block
}

fn block_el(block: &Block, t: Tokens, find: &mut Option<FindPaint>) -> El {
    match block {
        Block::Para(src) => prose(src, t, 14.0, t.text, find),
        Block::Heading(src) => {
            let (plain, spans, _) = parse_inline(src, t);
            paint_find(
                rich(plain.clone(), spans)
                    .font(font(22.0, 700.0).lh(28.0))
                    .color(t.text)
                    .wrap(),
                &plain,
                find,
            )
        }
        Block::List(items) => {
            let mut list = col().gap(4.0);
            for item in items {
                list = list.child(
                    row()
                        .items_start()
                        .child(label("•", 14.0, 400.0, t.text).w(18.0).pl(4.0))
                        .child(prose(item, t, 14.0, t.text, find).grow(1.0).shrink()),
                );
            }
            list
        }
        Block::Quote(src) => row()
            .items_stretch()
            .child(el().w(2.0).fill(t.wash(0.18)))
            .child(el().w(14.0))
            .child(prose(src, t, 14.0, t.dim(0.78), find).grow(1.0).shrink()),
        Block::Code { lang, body } => {
            if lang == "diff" {
                diff_block(body, t, find)
            } else {
                code_block(lang, body, t, find)
            }
        }
        Block::Table(rows) => table(rows, t, find),
        Block::Rule => el().h(1.0).w_full().fill(t.wash(0.10)),
    }
}

// ------------------------------------------------------------ turns

/// Whether a footer is the last turn's (extra regenerate
/// icon in v1) or an earlier turn's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FooterKind {
    Earlier,
    Last,
}

fn footer(at: &str, t: Tokens, key: &str, kind: FooterKind) -> El {
    // 8e4c057 refs: footer glyphs are muted ink, 32px pitch.
    let mut row = row()
        .key(key.to_owned())
        .h(20.0)
        .pt(2.0)
        .items_center()
        .gap(19.0)
        .child(icon(&BRANCH_Y, 13.0).color(t.dim(0.58)));
    if kind == FooterKind::Last {
        row = row.child(icon(&REGEN, 13.0).color(t.dim(0.58)));
    }
    row.child(icon(&COPY, 13.0).color(t.dim(0.58)))
        .child(icon(&FORK, 13.0).color(t.dim(0.58)))
        .child(icon(&EDIT_SQ, 13.0).color(t.dim(0.58)))
        .child(icon(&PIN_DIAG, 13.0).color(t.dim(0.58)))
        .child(label(at, 12.5, 400.0, t.dim(0.58)))
}

/// User hover footer: time + copy/fork, absolute overlay so
/// it never shifts the turn pitch (v1 behaviour).
fn user_footer(at: &str, t: Tokens) -> El {
    row()
        .key("user-footer")
        .h(20.0)
        .items_center()
        .gap(10.0)
        .child(label(at, 12.5, 400.0, t.dim(0.58)))
        .child(icon(&COPY, 13.0).color(t.dim(0.58)))
        .child(icon(&FORK, 13.0).color(t.dim(0.58)))
}

fn attachment_tile(t: Tokens) -> El {
    // Seeded CI screenshot tile (64x64 cover in v1; the seed
    // image is striped bars, drawn as bands, no asset needed).
    let bands: [(u32, f32); 5] = [
        (0x002B_2B3A, 10.0),
        (0x00C8_E6A0, 8.0),
        (0x003B_82F6, 8.0),
        (0x00E5_3B3B, 8.0),
        (0x002B_2B3A, 30.0),
    ];
    let mut tile = col()
        .key("attachment")
        .size(64.0, 64.0)
        .radius(10.0)
        .clip_rounded(10.0)
        .border(1.0, t.wash(0.10));
    for (color, h) in bands {
        tile = tile.child(el().h(h).w_full().fill(hue(color)));
    }
    tile.child(
        el().absolute(10.0, 42.0)
            .size(30.0, 6.0)
            .radius(3.0)
            .fill(Color::WHITE),
    )
}

fn work_fold(turn: &Turn, idx: usize, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let chevron: &'static Icon = if turn.work_open {
        &crate::CHEV_D
    } else {
        &crate::CHEV_R
    };
    let mut fold = col().key(format!("work-{idx}")).w_full().child(
        row()
            .key(format!("work-head-{idx}"))
            .role("button")
            .label(turn.worked.clone())
            .h(28.0)
            .items_center()
            .gap(8.0)
            .hover(t.wash(0.037))
            .radius(6.0)
            .on_press(move |s: &mut State| {
                if let Some(turn) = s.transcript.get_mut(idx) {
                    turn.work_open = !turn.work_open;
                }
            })
            .child(icon(&WRENCH, 13.0).color(t.dim(0.58)))
            .child(label(
                &turn.worked,
                14.0,
                if turn.work_open { 600.0 } else { 400.0 },
                if turn.work_open { t.text } else { t.dim(0.68) },
            ))
            .child(el().grow(1.0))
            .child(icon(chevron, 12.0).color(t.dim(0.45))),
    );
    if turn.work_open {
        let mut members = col().pl(6.0).gap(2.0).child(
            row()
                .h(24.0)
                .items_center()
                .gap(8.0)
                .child(icon(&crate::CHEV_R, 11.0).color(t.dim(0.45)))
                .child(label(&turn.work_summary, 13.5, 400.0, t.dim(0.68))),
        );
        for tool in &turn.tools {
            members = members.child(
                row()
                    .h(24.0)
                    .items_center()
                    .gap(8.0)
                    .pl(19.0)
                    .child(
                        icon(if tool.command { &TERM } else { &FILE_ICON }, 13.0)
                            .color(t.dim(0.58)),
                    )
                    .child(label(&tool.label, 13.5, 400.0, t.dim(0.78))),
            );
            if let Some(diff) = &tool.diff {
                members = members.child(col().pl(19.0).pb(4.0).child(diff_block(diff, t, find)));
            }
        }
        fold = fold.child(members);
    }
    fold.child(el().h(1.0).w_full().fill(t.wash(0.08)).mt(6.0))
}

/// Edited-files card (v1 turn diff card): header + one row per
/// file in the seeded thread diff. `rows` selects a slice for
/// the scrolled-off previous card in the dock framing.
/// The full column (rich-bottom/palette refs) paints full
/// file names with the diff stats trailing; the dock column
/// truncates. Glyphs are muted ink (8e4c057 refs).
fn edited_card(t: Tokens, rows: std::ops::Range<usize>, slice: Slice) -> El {
    let header = rows.start == 0;
    let wide = matches!(slice, Slice::Palette | Slice::Tail);
    // (wide name, dock-truncated name, adds, dels, generated)
    const FILES: [(&str, &str, &str, &str, bool); 4] = [
        ("src/payments/webhook.rs", "src/pa…", "+42", "-18", false),
        ("src/payments/retry.rs", "src/pay…", "+87", "-0", false),
        ("tests/webhook_retry.rs", "tests/w…", "+64", "-6", false),
        ("Cargo.lock", "", "+12", "-12", true),
    ];
    let divider = |t: Tokens| el().h(1.0).w_full().fill(t.wash(0.05));
    let mut card = col()
        .key(if header {
            "edited-card"
        } else {
            "edited-card-prev"
        })
        .w_full()
        .radius(12.0)
        // Ref card interior is the content surface; only
        // the hairline border/divider paint.
        .fill(Color::TRANSPARENT)
        .border(
            1.0,
            if slice == Slice::Dock {
                Color::TRANSPARENT
            } else {
                t.wash(0.05)
            },
        );
    if header {
        card = card
            .child(
                row()
                    .h(58.0)
                    .items_center()
                    .gap(8.0)
                    .pl(16.0)
                    .pr(16.0)
                    .child(icon(&FILE_ICON, 14.0).color(t.dim(0.55)))
                    .child(
                        col()
                            .grow(1.0)
                            .gap(1.0)
                            .child(label("Edited 4 files", 13.5, 500.0, t.text))
                            .child(
                                row()
                                    .gap(6.0)
                                    .child(label("+205", 12.5, 500.0, t.green))
                                    .child(label("-36", 12.5, 500.0, t.red)),
                            ),
                    )
                    .child(label("Undo", 13.0, 400.0, t.dim(0.68)))
                    .child(icon(&UNDO_ARROW, 13.0).color(t.dim(0.55)))
                    .child(
                        row()
                            .h(26.0)
                            .items_center()
                            .px(10.0)
                            .radius(8.0)
                            .fill(t.wash(0.06))
                            .child(label("Review", 13.0, 500.0, t.text)),
                    )
                    .child(icon(&crate::CHEV_D, 11.0).color(t.dim(0.55))),
            )
            .child(divider(t));
    }
    for (i, (wide_name, narrow_name, adds, dels, generated)) in FILES[rows].iter().enumerate() {
        if i > 0 {
            card = card.child(divider(t));
        }
        let mut row_ = row()
            .h(44.0)
            .items_center()
            .gap(10.0)
            .pl(16.0)
            .pr(12.0)
            .child(icon(&crate::CHEV_R, 11.0).color(t.dim(0.45)))
            .child(icon(&GEAR_ICON, 16.0).color(t.dim(0.78)));
        if wide {
            // v1 dims the directory, filename stays ink.
            let (dir, base) = match wide_name.rfind('/') {
                Some(i) => (&wide_name[..=i], &wide_name[i + 1..]),
                None => ("", *wide_name),
            };
            row_ = row_.child(
                row()
                    .shrink()
                    .child(label(dir, 13.5, 400.0, t.dim(0.55)).truncate())
                    .child(label(base, 13.5, 400.0, t.text).truncate()),
            );
            if *generated {
                row_ = row_.child(
                    row()
                        .h(18.0)
                        .items_center()
                        .px(7.0)
                        .radius(9.0)
                        .fill(t.wash(0.06))
                        .child(label("generated", 11.0, 400.0, t.dim(0.55))),
                );
            }
            row_ = row_.child(el().grow(1.0));
        } else if narrow_name.is_empty() {
            row_ = row_
                .child(
                    row()
                        .h(18.0)
                        .items_center()
                        .px(7.0)
                        .radius(9.0)
                        .fill(t.wash(0.06))
                        .child(label("generated", 11.0, 400.0, t.dim(0.55))),
                )
                .child(el().grow(1.0));
        } else {
            row_ = row_
                .child(label(narrow_name, 13.5, 400.0, t.text).w(62.0).truncate())
                .child(el().grow(1.0));
        }
        row_ = row_
            .child(label(adds, 12.5, 500.0, t.green))
            .child(label(dels, 12.5, 500.0, t.red))
            .child(icon(&EXTERNAL, 13.0).color(t.dim(0.55)))
            .child(icon(&DOTS_H, 13.0).color(t.dim(0.55)));
        card = card.child(row_);
    }
    card
}

fn turn_el(turn: &Turn, idx: usize, s: &State, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let mut col_el = col().key(format!("turn-{idx}")).w_full();
    if !turn.date.is_empty() {
        col_el = col_el.child(
            row()
                .key("date-sep")
                .h(28.0)
                .items_center()
                .gap(16.0)
                .child(el().grow(1.0).h(1.0).fill(t.wash(0.08)))
                .child(label(&turn.date, 12.5, 400.0, t.dim(0.45)))
                .child(el().grow(1.0).h(1.0).fill(t.wash(0.08))),
        );
    }
    if turn.attachment {
        col_el = col_el.child(row().justify_end().pb(8.0).child(attachment_tile(t)));
    }
    if turn.steered && !turn.user.is_empty() {
        col_el = col_el.child(
            row()
                .key(format!("steered-{idx}"))
                .justify_end()
                .pb(4.0)
                .pr(2.0)
                .child(label("Steered", 12.0, 500.0, t.dim(0.52))),
        );
    }
    if !turn.user.is_empty() {
        let hovered = s.hover_turn == Some(idx);
        let mut bubble_row = row()
            .key(format!("user-{idx}"))
            .justify_end()
            .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                s.hover_turn = if hovered { Some(idx) } else { None };
            })
            .child(
                row()
                    .max_w(560.0)
                    .min_h(37.0)
                    .items_center()
                    .px(13.0)
                    .py(8.0)
                    .radius(14.0)
                    .fill(t.bubble)
                    .child(paint_find(
                        text(turn.user.clone())
                            .font(font(14.0, 400.0).lh(21.0))
                            .color(t.text)
                            .wrap(),
                        &turn.user.clone(),
                        find,
                    )),
            );
        if hovered && !turn.user_at.is_empty() {
            // Overlay below-right of the bubble, over the next
            // turn's first line, like the rich-bottom ref.
            bubble_row = bubble_row.child(user_footer(&turn.user_at, t).absolute(548.0, 40.0));
        }
        col_el = col_el.child(bubble_row);
    }
    if !turn.worked.is_empty() {
        col_el = col_el
            .child(el().h(14.0))
            .child(work_fold(turn, idx, t, find));
    }
    let blocks = parse_blocks(&turn.assistant);
    // Slice framing: palette/find/projects refs sit the last
    // turn 3 lower, dock column 4 lower, than rich-bottom.
    // Rich-bottom geometry (b482d8f): bubble top 162/325/488,
    // assistant ink aligned — inter-turn gap 14 + body pt 44
    // (was 20 + 38, bubbles 6 low at the same 163 pitch).
    // Dock/palette framing was tuned separately (bubble only
    // 2 low in dock refs), so their pt/spacers stay.
    let body_pt = if turn.user.is_empty() {
        16.0
    } else if s.slice == Slice::Tail {
        43.0
    } else if s.slice == Slice::Palette {
        41.0
    } else if s.slice == Slice::Dock {
        42.0
    } else {
        44.0
    };
    let mut body = col().key(format!("assistant-{idx}")).gap(14.0).pt(body_pt);
    for block in &blocks {
        body = body.child(block_el(block, t, find));
    }
    col_el = col_el.child(body);
    if turn.edited_card {
        col_el = col_el
            .child(el().h(if s.slice == Slice::Tail { 12.0 } else { 14.0 }))
            .child(edited_card(t, 0..4, s.slice));
    }
    if !turn.at.is_empty() {
        col_el = col_el
            .child(el().h(match s.slice {
                Slice::Palette => 6.0,
                Slice::Tail => 10.0,
                _ => 2.0,
            }))
            .child(footer(
                &turn.at,
                t,
                &format!("footer-{idx}"),
                if idx + 1 == s.transcript.len() {
                    FooterKind::Last
                } else {
                    FooterKind::Earlier
                },
            ));
    }
    col_el
}

/// Prompt-rail ticks left of the column (v1 minimap dashes:
/// 1px tall, widths 7/11/16/11/7, active full ink, rest 0.6).
fn prompt_rail(t: Tokens) -> El {
    let mut rail = col().key("prompt-rail").gap(13.0);
    for (i, w) in [7.0, 11.0, 16.0, 11.0, 7.0].into_iter().enumerate() {
        rail = rail.child(
            el().size(w, 1.0)
                .fill(t.dim(if i == 2 { 1.0 } else { 0.6 })),
        );
    }
    rail.absolute(21.0, 300.0)
}

/// Which turn holds `target`'s row (v1 `turnHolds` over
/// this app's turn model: user/assistant seq; work and
/// visuals fold into the assistant row here).
pub fn turn_index_for_target(turns: &[Turn], target: &FindTarget) -> Option<usize> {
    if target.seq == 0 {
        return None;
    }
    turns
        .iter()
        .position(|turn| turn.user_seq == target.seq || turn.assistant_seq == target.seq)
}

/// Whether older history remains to page in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "older-history paging is daemon/main work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub enum EarlierHistory {
    /// An older page can still be loaded.
    Available,
    /// Everything is already loaded.
    Exhausted,
}

/// Whether `target`'s block is not loaded yet but an
/// older page can still bring it (v1 `needsOlderPage`):
/// everything from the oldest loaded row on is here, so a
/// missing row past it is one the transcript does not show.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "older-history paging is daemon/main work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn needs_older_page(turns: &[Turn], target: &FindTarget, earlier: EarlierHistory) -> bool {
    if earlier == EarlierHistory::Exhausted || turn_index_for_target(turns, target).is_some() {
        return false;
    }
    let oldest = turns
        .iter()
        .flat_map(|turn| [turn.user_seq, turn.assistant_seq])
        .filter(|seq| *seq > 0)
        .min();
    oldest.is_none_or(|oldest| oldest > target.seq)
}

/// Reveal the active find match in the transcript scroll
/// viewport (v1 `useFindJump` placement): already in view
/// (clear of the find bar, via the viewport's
/// `scroll_margin`) nothing scrolls; otherwise it centres
/// — v1 places it a third down below the bar, Rune's
/// centre-unless-visible is the nearest primitive.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "find-bar hookup is rest.rs work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn scroll_to_active(tx: &mut rune::Tx) {
    tx.scroll_center_unless_visible_in("transcript-scroll", FIND_ACTIVE_KEY);
}

/// Jump to `target` (v1 `selectFind`/`stepFind` landing):
/// a fold holding it opens at once, only that fold
/// (`find/mark.ts`), then the active match reveals.
/// Returns false when the target's turn is not loaded —
/// the caller pages older history in first
/// ([`needs_older_page`], bounded by `MAX_FIND_PAGES`)
/// and retries, as v1 `pageInTarget` does.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "find-bar hookup is rest.rs work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn jump_to_target(tx: &mut rune::Tx, turns: &mut [Turn], target: &FindTarget) -> bool {
    let Some(idx) = turn_index_for_target(turns, target) else {
        return false;
    };
    if target.part != "message"
        && let Some(turn) = turns.get_mut(idx)
    {
        turn.work_open = true;
    }
    scroll_to_active(tx);
    true
}

/// Active occurrence per turn index for `mark`, in
/// transcript order (see [`FindMark`]).
fn active_by_turn(s: &State, mark: Option<&FindMark>) -> Vec<Option<usize>> {
    let mut active = vec![None; s.transcript.len()];
    let Some(mark) = mark else {
        return active;
    };
    if let Some(target) = &mark.target {
        if let Some(idx) = turn_index_for_target(&s.transcript, target) {
            let turn = &s.transcript[idx];
            // Rendered order is user bubble, work, answer:
            // a target past the user row counts its matches
            // first.
            let base = if target.seq == turn.user_seq && target.part == "message" {
                0
            } else {
                find_ranges(&turn.user, &mark.query).len()
            };
            active[idx] = Some(base + target.occurrence);
        }
        return active;
    }
    if let Some(local) = mark.local_index {
        let mut seen = 0;
        for (idx, turn) in s.transcript.iter().enumerate() {
            let count = find_ranges(&turn.user, &mark.query).len()
                + find_ranges(&turn.assistant, &mark.query).len();
            if local < seen + count {
                active[idx] = Some(local - seen);
                break;
            }
            seen += count;
        }
    }
    active
}

/// Running-turn checklist strip directly above the composer
/// (#1590): closed = progress ring + current step + done
/// count; open = every step (scrolls past ~7 rows). Press
/// toggles. An approval/question card takes its place, and
/// it leaves when the turn ends (plan only folds live).
fn checklist_strip(s: &State, t: Tokens) -> Option<El> {
    if s.settings.requests_open && !s.settings.requests.is_empty() {
        return None;
    }
    let plan = active_plan(&s.transcript)?;
    let done = plan.iter().filter(|x| x.status == PlanStatus::Done).count();
    let current = plan
        .iter()
        .find(|x| x.status == PlanStatus::Active)
        .or_else(|| plan.iter().find(|x| x.status == PlanStatus::Pending))
        .map_or("", |x| x.label.as_str());
    // Progress ring: dim track circle, filled disc scaled by
    // the done fraction inside it.
    let frac = f32::from(u16::try_from(done).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(plan.len()).unwrap_or(u16::MAX));
    let disc = 4.0 + 8.0 * frac;
    let ring = el()
        .size(18.0, 18.0)
        .radius(9.0)
        .border(2.0, t.dim(0.25))
        .center()
        .child(
            el().size(disc, disc)
                .radius(disc / 2.0)
                .fill(hue(0x000E_9F8A)),
        );
    let head = row()
        .key("checklist-head")
        .role("button")
        .label(format!("Checklist {done}/{}", plan.len()))
        .h(36.0)
        .w_full()
        .items_center()
        .gap(9.0)
        .px(14.0)
        .hover(t.wash(0.037))
        .on_press(|s: &mut State| s.checklist_open = !s.checklist_open)
        .child(ring)
        .child(
            label(current, 13.5, 500.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(label(
            &format!("{done}/{}", plan.len()),
            13.0,
            500.0,
            t.dim(0.58),
        ))
        .child(
            icon(
                if s.checklist_open {
                    &crate::CHEV_D
                } else {
                    &crate::CHEV_R
                },
                12.0,
            )
            .color(t.dim(0.45)),
        );
    let mut strip = col()
        .key("checklist")
        .w_full()
        .mb(8.0)
        .radius(14.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
        .child(head);
    if s.checklist_open {
        let mut rows = col().key("checklist-rows").pb(6.0);
        for (i, step) in plan.iter().enumerate() {
            let (glyph, color) = match step.status {
                PlanStatus::Done => ("\u{2713}", hue(0x000E_9F8A)),
                PlanStatus::Active => ("\u{25cf}", hue(0x000E_9F8A)),
                PlanStatus::Pending => ("\u{25cb}", t.dim(0.4)),
            };
            rows = rows.child(
                row()
                    .key(format!("checklist-step-{i}"))
                    .h(28.0)
                    .items_center()
                    .gap(9.0)
                    .px(14.0)
                    .child(
                        el().size(18.0, 18.0)
                            .center()
                            .child(label(glyph, 12.0, 600.0, color)),
                    )
                    .child(
                        label(
                            &step.label,
                            13.5,
                            if step.status == PlanStatus::Active {
                                600.0
                            } else {
                                400.0
                            },
                            match step.status {
                                PlanStatus::Done => t.dim(0.52),
                                PlanStatus::Active => t.text,
                                PlanStatus::Pending => t.dim(0.72),
                            },
                        )
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                    ),
            );
        }
        strip = strip.child(rows.scroll(ScrollSpec::default()).max_h(202.0));
    }
    Some(strip)
}

/// Transcript scroll column + composer, replacing the empty
/// placeholder once a thread is open / seeded. An open
/// find bar paints its wash + active match from the bar's
/// own query/index (the local fold); [`view_with_find`]
/// is the exact-target seam for the rest hookup.
pub fn view(s: &State, t: Tokens) -> El {
    let mark = (s.rest.find_open && !s.rest.find_query.text.is_empty()).then(|| FindMark {
        query: s.rest.find_query.text.clone(),
        target: None,
        local_index: Some(s.rest.find_index),
    });
    view_with_find(s, t, mark.as_ref())
}

/// [`view`] with an explicit find mark (v1 session
/// `searched` + `target`): the wash and the exact active
/// match paint; pair with [`jump_to_target`] on
/// select/step for the scroll reveal.
pub fn view_with_find(s: &State, t: Tokens, mark: Option<&FindMark>) -> El {
    let active = active_by_turn(s, mark);
    let paint = |idx: usize| {
        mark.and_then(|mark| FindPaint::new(&mark.query, active.get(idx).copied().flatten()))
    };
    // With the dock open the content card narrows to 426 at
    // 1280 wide and v1's column narrows to 312 centred in it
    // (dock refs: text/composer edges at 364/676).
    let column_w = if s.dock.open || s.rest.terminal_open || s.rest.panes.len() == 2 {
        312.0
    } else {
        735.0
    };
    let mut column = col().key("transcript-column").w(column_w);
    match s.slice {
        Slice::Tail => {
            // 8e4c057 rich-bottom framing: previous turn's
            // edited-files card rows 1..4 + its footer, then
            // the last turn whole with its card.
            column = column
                .child(el().h(13.0))
                .child(edited_card(t, 1..4, Slice::Tail))
                .child(el().h(8.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-tail-prev",
                    FooterKind::Earlier,
                ))
                .child(el().h(14.0));
            if let Some(turn) = s.transcript.last() {
                let last = s.transcript.len() - 1;
                let framed = Turn {
                    edited_card: true,
                    ..turn.clone()
                };
                column = column.child(turn_el(&framed, last, s, t, &mut paint(last)));
            }
        }
        Slice::Dock => {
            // Bottom-anchored: previous turn's card tail +
            // footer, then the last turn whole.
            column = column
                .child(el().h(16.0))
                .child(edited_card(t, 2..4, Slice::Dock))
                .child(el().h(3.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-dock-prev",
                    FooterKind::Earlier,
                ))
                .child(el().h(20.0));
            if let Some(turn) = s.transcript.last() {
                let last = s.transcript.len() - 1;
                column = column.child(turn_el(turn, 4, s, t, &mut paint(last)));
            }
        }
        Slice::Palette => {
            // Palette ref: previous card rows 1..4 at the
            // top, its footer, then the last turn whole.
            column = column
                .child(el().h(15.0))
                .child(edited_card(t, 1..4, Slice::Palette))
                .child(el().h(8.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-palette-prev",
                    FooterKind::Earlier,
                ))
                .child(el().h(14.0));
            if let Some(turn) = s.transcript.last() {
                let last = s.transcript.len() - 1;
                column = column.child(turn_el(turn, 4, s, t, &mut paint(last)));
            }
        }
        Slice::Top | Slice::Work | Slice::Live => {
            if s.slice == Slice::Top {
                column = column.child(el().h(24.0));
            }
            for (i, turn) in s.transcript.iter().enumerate() {
                if i > 0 {
                    column = column.child(el().h(14.0));
                }
                column = column.child(turn_el(turn, i, s, t, &mut paint(i)));
            }
        }
    }
    column = column.child(el().h(24.0));
    let scroll = row()
        .key("transcript-scroll")
        .grow(1.0)
        .min_h(0.0)
        .justify_center()
        .child(column)
        .scroll(ScrollSpec::default())
        .scroll_margin(FIND_BAR_CLEARANCE);
    col()
        .key("transcript")
        .grow(1.0)
        .min_h(0.0)
        .child(scroll)
        .child(
            row()
                .key("thread-composer-row")
                .justify_center()
                .pb(18.0)
                .child({
                    let mut stack = col().w(column_w);
                    if let Some(strip) = checklist_strip(s, t) {
                        stack = stack.child(strip);
                    }
                    stack.child(crate::composer(s, t))
                }),
        )
        .child(prompt_rail(t))
}

// ------------------------------------------------------------ daemon fold

/// Folds `threads.get` transcript entries (fakedaemon/v1
/// shapes: user message parts, assistant text/parts,
/// turn_summary) into turns. Unknown roles/parts are skipped,
/// never fatal; tool parts become work members.
#[must_use]
pub fn fold_entries(entries: &[serde_json::Value]) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    for entry in entries {
        let role = entry.get("role").and_then(serde_json::Value::as_str);
        let at = clock(entry.get("at").and_then(serde_json::Value::as_str));
        // Find jump identity (v1 `FindTarget.seq`).
        let seq = entry
            .get("seq")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        match role {
            Some("user") => {
                let mut text = String::new();
                let mut attachment = false;
                if let Some(parts) = entry
                    .get("message")
                    .and_then(|m| m.get("parts"))
                    .and_then(serde_json::Value::as_array)
                {
                    for part in parts {
                        match part.get("type").and_then(serde_json::Value::as_str) {
                            Some("text") => {
                                if let Some(s) =
                                    part.get("text").and_then(serde_json::Value::as_str)
                                {
                                    if !text.is_empty() {
                                        text.push('\n');
                                    }
                                    text.push_str(s);
                                }
                            }
                            Some("image") => attachment = true,
                            _ => {}
                        }
                    }
                }
                turns.push(Turn {
                    user: text,
                    user_at: at,
                    attachment,
                    user_seq: seq,
                    id: entry
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    // Projection flag when the daemon carries
                    // one; the live `message_steered` event is
                    // the other source (State::steered_ids).
                    steered: entry
                        .get("steered")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    ..Turn::default()
                });
            }
            Some("assistant") => {
                if turns.last().is_none_or(|t| !t.assistant.is_empty()) {
                    turns.push(Turn::default());
                }
                let Some(turn) = turns.last_mut() else {
                    continue;
                };
                if turn.assistant_seq == 0 {
                    turn.assistant_seq = seq;
                }
                if let Some(text) = entry.get("text").and_then(serde_json::Value::as_str) {
                    turn.assistant = text.to_owned();
                    if let Some(plan) = parse_checklist_text(text) {
                        turn.plan = plan;
                    }
                }
                if let Some(parts) = entry.get("parts").and_then(serde_json::Value::as_array) {
                    for part in parts {
                        match part.get("type").and_then(serde_json::Value::as_str) {
                            Some("text") => {
                                if let Some(s) =
                                    part.get("text").and_then(serde_json::Value::as_str)
                                {
                                    if !turn.assistant.is_empty() {
                                        turn.assistant.push_str("\n\n");
                                    }
                                    turn.assistant.push_str(s);
                                }
                            }
                            Some("tool_call" | "tool") => {
                                if let (Some(name), Some(input)) = (
                                    part.get("name").and_then(serde_json::Value::as_str),
                                    part.get("input"),
                                ) && let Some(plan) = parse_plan(name, input)
                                {
                                    turn.plan = plan;
                                }
                                let name = part
                                    .get("title")
                                    .or_else(|| part.get("name"))
                                    .and_then(serde_json::Value::as_str)
                                    .unwrap_or("Tool call");
                                turn.tools.push(ToolCall {
                                    label: name.to_owned(),
                                    command: part.get("kind").and_then(serde_json::Value::as_str)
                                        == Some("command"),
                                    diff: part
                                        .get("diff")
                                        .and_then(serde_json::Value::as_str)
                                        .map(str::to_owned),
                                });
                            }
                            _ => {}
                        }
                    }
                }
                turn.at = at;
            }
            Some("tool_call") => {
                // Real v1 projection: {role:"tool_call",
                // call:{id,name,input}} as its own entry.
                if turns.is_empty() {
                    turns.push(Turn::default());
                }
                let Some(turn) = turns.last_mut() else {
                    continue;
                };
                let call = entry.get("call").unwrap_or(&serde_json::Value::Null);
                let name = call
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("Tool call");
                if let Some(input) = call.get("input")
                    && let Some(plan) = parse_plan(name, input)
                {
                    turn.plan = plan;
                }
                turn.tools.push(ToolCall {
                    label: name.to_owned(),
                    command: matches!(name, "Bash" | "bash" | "exec" | "shell"),
                    diff: None,
                });
            }
            Some("turn_summary") => {
                if let Some(turn) = turns.last_mut()
                    && !turn.tools.is_empty()
                {
                    let secs = entry
                        .get("duration_ms")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0)
                        / 1000;
                    turn.worked = format!("Worked for {secs}s");
                    turn.work_summary = work_summary(&turn.tools);
                }
            }
            _ => {}
        }
    }
    turns
}

fn work_summary(tools: &[ToolCall]) -> String {
    let edits = tools.iter().filter(|t| !t.command).count();
    let commands = tools.iter().filter(|t| t.command).count();
    let mut parts = Vec::new();
    if edits > 0 {
        parts.push(format!(
            "Edited {edits} file{}",
            if edits == 1 { "" } else { "s" }
        ));
    }
    if commands > 0 {
        parts.push(format!(
            "ran {commands} command{}",
            if commands == 1 { "" } else { "s" }
        ));
    }
    parts.join(" · ")
}

/// ISO timestamp -> footer clock. Seed stamps are UTC and the
/// refs paint them as-is; live local offset is a later slice.
fn clock(at: Option<&str>) -> String {
    let Some(at) = at else {
        return String::new();
    };
    let Some(time) = at.split('T').nth(1) else {
        return String::new();
    };
    let mut parts = time.split(':');
    let (Some(h), Some(m)) = (parts.next(), parts.next()) else {
        return String::new();
    };
    let Ok(hour) = h.parse::<u32>() else {
        return String::new();
    };
    let suffix = if hour < 12 { "AM" } else { "PM" };
    let hour12 = match hour % 12 {
        0 => 12,
        h => h,
    };
    format!("{hour12}:{m} {suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inline_runs_parse_code_bold_italic_link_strike() {
        let t = Tokens::of(crate::Mode::Light);
        let (plain, spans, strikes) =
            parse_inline("a `code` **bold** *it* ~~gone~~ [notes](https://x)", t);
        assert_eq!(plain, "a code bold it gone notes");
        assert_eq!(spans.len(), 4);
        assert!(spans[0].mono);
        assert_eq!(spans[1].weight, Some(700.0));
        assert!(spans[2].italic);
        assert!(spans[3].underline.is_some());
        assert_eq!(strikes.len(), 1);
    }

    #[test]
    fn blocks_parse_heading_list_table_code_quote() {
        let blocks = parse_blocks(
            "## Head\n\npara\n\n- one\n- two\n\n> quoted\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```",
        );
        assert_eq!(blocks.len(), 6);
        assert!(matches!(blocks[0], Block::Heading(_)));
        assert!(matches!(blocks[2], Block::List(ref items) if items.len() == 2));
        assert!(matches!(blocks[4], Block::Table(ref rows) if rows.len() == 2));
        assert!(matches!(blocks[5], Block::Code { ref lang, .. } if lang == "rust"));
    }

    #[test]
    fn fold_entries_builds_turns_with_tools() {
        let entries = vec![
            json!({"role":"user","at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"hi"}]}}),
            json!({"role":"assistant","at":"2026-12-09T09:16:00Z",
                   "parts":[{"type":"tool_call","title":"Edited a.rs","diff":"-x\n+y"},
                            {"type":"text","text":"done `x`"}]}),
            json!({"role":"turn_summary","duration_ms":18000}),
            json!({"role":"mystery"}),
        ];
        let turns = fold_entries(&entries);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user, "hi");
        assert_eq!(turns[0].user_at, "9:15 AM");
        assert_eq!(turns[0].at, "9:16 AM");
        assert_eq!(turns[0].worked, "Worked for 18s");
        assert_eq!(turns[0].work_summary, "Edited 1 file");
        assert_eq!(turns[0].tools.len(), 1);
    }

    #[test]
    fn fold_entries_records_find_seqs() {
        let entries = vec![
            json!({"role":"user","seq":41,"at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"swap?"}]}}),
            json!({"role":"assistant","seq":42,"at":"2026-12-09T09:16:00Z",
                   "text":"the swap"}),
        ];
        let turns = fold_entries(&entries);
        assert_eq!((turns[0].user_seq, turns[0].assistant_seq), (41, 42));
    }

    fn target(seq: i64, part: &str, occurrence: usize) -> FindTarget {
        FindTarget {
            seq,
            part: part.to_owned(),
            occurrence,
            generation: 1,
        }
    }

    #[test]
    fn jump_opens_fold_and_needs_older_page_like_v1() {
        let mut turns = vec![
            Turn {
                user_seq: 10,
                assistant_seq: 11,
                ..Turn::default()
            },
            Turn {
                user_seq: 20,
                assistant_seq: 21,
                ..Turn::default()
            },
        ];
        assert_eq!(
            turn_index_for_target(&turns, &target(21, "message", 0)),
            Some(1)
        );
        assert_eq!(
            turn_index_for_target(&turns, &target(0, "message", 0)),
            None
        );
        let mut tx = rune::Tx::default();
        assert!(jump_to_target(
            &mut tx,
            &mut turns,
            &target(21, "tool_output", 0)
        ));
        assert!(turns[1].work_open, "fold holding the match opens");
        assert!(!turns[0].work_open, "only that fold");
        assert!(!jump_to_target(
            &mut tx,
            &mut turns,
            &target(5, "message", 0)
        ));
        // Older page only when the row is missing and older
        // than everything loaded.
        assert!(needs_older_page(
            &turns,
            &target(5, "message", 0),
            EarlierHistory::Available
        ));
        assert!(!needs_older_page(
            &turns,
            &target(5, "message", 0),
            EarlierHistory::Exhausted
        ));
        assert!(!needs_older_page(
            &turns,
            &target(15, "message", 0),
            EarlierHistory::Available
        ));
        assert!(!needs_older_page(
            &turns,
            &target(21, "message", 0),
            EarlierHistory::Available
        ));
    }

    #[test]
    fn find_paint_washes_all_and_keys_active() {
        let mut paint = FindPaint::new("swap", Some(1)).unwrap();
        let first = paint.highlights("swap here");
        let second = paint.highlights("and swap swap");
        assert_eq!(first.len(), 1);
        assert!(first[0].key.is_none(), "wash is unkeyed");
        assert_eq!(second.len(), 2);
        assert!(second[0].key.is_some(), "active match keyed for reveal");
        assert!(second[1].key.is_none());
        assert_ne!(first[0].bg, second[0].bg, "active paints stronger");
        assert!(FindPaint::new("", Some(0)).is_none());
    }

    #[test]
    fn active_by_turn_target_and_local_fold() {
        let s = State {
            transcript: vec![
                Turn {
                    user: "swap?".into(),
                    assistant: "swap swap".into(),
                    user_seq: 10,
                    assistant_seq: 11,
                    ..Turn::default()
                },
                Turn {
                    user: "again".into(),
                    assistant: "swap".into(),
                    user_seq: 20,
                    assistant_seq: 21,
                    ..Turn::default()
                },
            ],
            ..State::default()
        };
        // Target: second match in turn 0's answer counts the
        // user bubble's match first (rendered order).
        let mark = FindMark {
            query: "swap".into(),
            target: Some(target(11, "message", 1)),
            local_index: None,
        };
        assert_eq!(active_by_turn(&s, Some(&mark)), [Some(2), None]);
        // Local fold: 4th occurrence overall is turn 1's.
        let mark = FindMark {
            query: "swap".into(),
            target: None,
            local_index: Some(3),
        };
        assert_eq!(active_by_turn(&s, Some(&mark)), [None, Some(0)]);
        assert_eq!(active_by_turn(&s, None), [None, None]);
    }

    #[test]
    fn plan_parser_todos_update_plan_and_checklist() {
        let todos = json!({"todos":[
            {"content":"Reproduce","status":"completed"},
            {"content":"Fix it","status":"in_progress","activeForm":"Fixing it"},
            {"content":"Verify","status":"pending"}]});
        let plan = parse_plan("TodoWrite", &todos).expect("todos parse");
        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].status, PlanStatus::Done);
        assert_eq!(plan[1].label, "Fixing it");
        let codex = json!({"plan":[
            {"step":"One","status":"completed"},
            {"step":"Two","status":"in_progress"}]});
        assert_eq!(parse_plan("update_plan", &codex).map(|p| p.len()), Some(2));
        assert!(parse_plan("Bash", &todos).is_none());
        assert!(parse_plan("TodoWrite", &json!({"todos":[]})).is_none());
        // Fold: tool_call entry + steered user entry.
        let turns = fold_entries(&[
            json!({"role":"user","id":"m1","steered":true,
                   "message":{"parts":[{"type":"text","text":"also this"}]}}),
            json!({"role":"tool_call","call":{"name":"TodoWrite","input":todos}}),
        ]);
        assert!(turns[0].steered);
        assert_eq!(turns[0].id, "m1");
        assert_eq!(active_plan(&turns).map(<[PlanStep]>::len), Some(3));
        // Untouched / single-step plans never paint.
        let mut seed = seed_checklist();
        assert_eq!(active_plan(&seed).map(<[PlanStep]>::len), Some(5));
        seed[0]
            .plan
            .iter_mut()
            .for_each(|x| x.status = PlanStatus::Pending);
        assert!(active_plan(&seed).is_none());
    }

    #[test]
    fn seed_tail_matches_fakedaemon_fixture() {
        let seed = seed_tail();
        assert_eq!(seed.len(), 5);
        assert_eq!(seed[4].at, "9:16 AM");
        assert!(seed[4].assistant.contains("`orders_cas_conflict_total`"));
    }
}
