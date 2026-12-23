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
// Last-turn-only regenerate (rich-bottom footer 4 carries a
// sixth icon; earlier footers carry five).
static REGEN: Icon = glyph(
    "regen",
    r#"<path d="M20.5 12a8.5 8.5 0 0 1-14.9 5.7M3.5 12a8.5 8.5 0 0 1 14.9-5.7M18.6 2.8v3.9h-3.9M5.4 21.2v-3.9h3.9" fill="none" stroke="currentColor" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolCall {
    /// Row label, e.g. "Edited src/orders.rs" / "Ran cargo test".
    pub label: String,
    /// True for command rows (terminal glyph), false for edits.
    pub command: bool,
    /// Unified-diff body for edit rows, when the daemon sent one.
    pub diff: Option<String>,
    /// Raw tool name as the daemon projected it ("Bash", "Grep").
    pub name: String,
    /// Raw tool input as JSON text (live-work naming reads it).
    pub input: String,
    /// Settled (v1 `complete`); false = still in flight.
    pub complete: bool,
    /// Settled in error (v1 `is_error`).
    pub is_error: bool,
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
    /// A segment is still streaming (assistant `complete:
    /// false`); only the latest turn may paint it live
    /// (v1 cf90a56).
    pub running: bool,
    /// Turn summary seen (v1 `end`); a resumed older segment
    /// can lack it after a newer turn takes over.
    pub end: bool,
    /// Turn ended in error; never paints working indicators.
    pub failed: bool,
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
    /// Rich tail (8e4c057 rich-bottom refs): previous card
    /// tail + footer, then the last turn with its card.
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
            name: "Edit".to_owned(),
            input: r#"{"file_path":"src/orders.ts"}"#.to_owned(),
            complete: true,
            ..ToolCall::default()
        },
        ToolCall {
            label: "Ran cargo test checkout".to_owned(),
            command: true,
            diff: None,
            name: "Bash".to_owned(),
            input: r#"{"command":"cargo test checkout"}"#.to_owned(),
            complete: true,
            ..ToolCall::default()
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
    t.running = true;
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

/// v1 `transcriptMarkdownStyle` (62b5248, 3f2a802):
/// `listIndent: 2.5 * textSize` = 35 at 14px text,
/// `listMarkerGap: 5` — the marker wraps inside the
/// 30px indent-minus-gap box, item text starts at 35.
/// Shared by ordered and unordered lists.
const LIST_INDENT: f32 = 2.5 * 14.0;
const LIST_MARKER_GAP: f32 = 5.0;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Para(String),
    Heading(String),
    /// Items; `start` is the first ordered number, `None`
    /// for a bullet list. Later source numbers are dropped:
    /// v1's native renderer renumbers from the start.
    List {
        start: Option<u32>,
        items: Vec<String>,
    },
    Quote(String),
    Code {
        lang: String,
        body: String,
    },
    Table(Vec<Vec<String>>),
    Rule,
}

/// One list item line: `- `/`* ` bullet (`None` start) or
/// `N. `/`N) ` ordered (1-9 digits, CommonMark), returning
/// the start number and the item text.
fn list_item(line: &str) -> Option<(Option<u32>, &str)> {
    if let Some(item) = line.strip_prefix("- ").or(line.strip_prefix("* ")) {
        return Some((None, item.trim()));
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) {
        let rest = &line[digits..];
        if let Some(item) = rest.strip_prefix(". ").or(rest.strip_prefix(") ")) {
            // 1-9 digits always fit a u32.
            return Some((line[..digits].parse().ok(), item.trim()));
        }
    }
    None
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
        } else if let Some((start, first)) = list_item(trimmed)
            // CommonMark: an ordered list only interrupts a
            // paragraph when it starts at 1 ("…in 2026. Next"
            // style lines stay prose).
            && (para.is_empty() || start.is_none_or(|n| n == 1))
        {
            flush(&mut para, &mut blocks);
            let mut items = vec![first.to_owned()];
            while let Some(next) = lines.peek() {
                match list_item(next.trim()) {
                    // Same kind continues the list; a bullet
                    // after numbers (or vice versa) is a new
                    // block, parsed on the next pass.
                    Some((next_start, item)) if next_start.is_some() == start.is_some() => {
                        items.push(item.to_owned());
                        lines.next();
                    }
                    _ => break,
                }
            }
            blocks.push(Block::List { start, items });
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

/// Markdown document body for the dock file preview
/// (v1 `MarkdownPreview` rows, GAP 10): same block subset
/// as transcript prose, no find painting.
pub(crate) fn markdown_el(src: &str, t: Tokens) -> El {
    let mut body = col().key("dock-md-body").gap(10.0).w_full();
    let mut find = None;
    for block in parse_blocks(src) {
        body = body.child(block_el(&block, t, &mut find));
    }
    body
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
        Block::List { start, items } => {
            // v1 listItemGap 4; marker right-aligned in the
            // indent-minus-gap box so 9./10./100. share one
            // right edge 5px from the text (3f2a802), and
            // bullets sit in the same column.
            let mut list = col().gap(4.0);
            let mut number = *start;
            for item in items {
                let marker = match number {
                    Some(n) => {
                        number = Some(n.saturating_add(1));
                        format!("{n}.")
                    }
                    None => "•".to_owned(),
                };
                list = list.child(
                    row()
                        .items_start()
                        .child(
                            row()
                                .w(LIST_INDENT)
                                .pr(LIST_MARKER_GAP)
                                .justify_end()
                                .child(label(&marker, 14.0, 400.0, t.text)),
                        )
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

/// Work-fold row glyph: terminal for commands, the
/// registry mark when the label names a known file
/// ("Edited src/orders.ts", v1 WorkRun file chip
/// identity), else the generic file glyph.
fn tool_icon(tool: &ToolCall, t: Tokens) -> El {
    if tool.command {
        return icon(&TERM, 13.0).color(t.dim(0.58));
    }
    if let Some(path) = tool.label.rsplit(' ').next()
        && crate::file_icons::path_looks_like_known_file(path)
    {
        let (glyph, color) = crate::file_icons::paint_for_path(path, t);
        return icon(glyph, 13.0).color(color);
    }
    icon(&FILE_ICON, 13.0).color(t.dim(0.58))
}

fn work_fold(turn: &Turn, idx: usize, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let chevron: &'static Icon = if turn.work_open {
        &crate::CHEV_D
    } else {
        &crate::CHEV_R
    };
    // Settled without a summary (older segment, end marker
    // missing): the summary names the fold, not "Working".
    let head = if turn.worked.is_empty() {
        work_summary(&turn.tools)
    } else {
        turn.worked.clone()
    };
    let mut fold = col().key(format!("work-{idx}")).w_full().child(
        row()
            .key(format!("work-head-{idx}"))
            .role("button")
            .label(head.clone())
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
                &head,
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
                    .child(tool_icon(tool, t))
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
    // Narrow (dock column) name: v1 truncates the
    // directory, keeps the basename whole (62b5248 refs).
    const FILES: [(&str, &str, &str, &str, &str, bool); 4] = [
        (
            "src/payments/webhook.rs",
            "src/p… ",
            "webhook.rs",
            "+42",
            "-18",
            false,
        ),
        (
            "src/payments/retry.rs",
            "src/payme… ",
            "retry.rs",
            "+87",
            "-0",
            false,
        ),
        (
            "tests/webhook_retry.rs",
            "t…",
            "webhook_retry.rs",
            "+64",
            "-6",
            false,
        ),
        ("Cargo.lock", "Cargo.l… ", "generated", "+12", "-12", true),
    ];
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
        .border(1.0, t.wash(0.05));
    if header {
        card = card.child(
            row()
                .h(59.0)
                .items_center()
                .gap(8.0)
                .pl(14.0)
                .pr(10.0)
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
                                .child(label("−36", 12.5, 500.0, t.red)),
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
                .child(icon(&crate::CHEV_D, 12.0).color(t.dim(0.55))),
        );
        card = card.child(el().h(1.0).w_full().fill(t.wash(0.07)));
    }
    let last = rows.end - 1;
    for (at, (wide_name, narrow_dir, narrow_base, adds, dels, generated)) in
        FILES.iter().enumerate().take(rows.end).skip(rows.start)
    {
        if at > rows.start {
            card = card.child(el().h(1.0).w_full().fill(t.wash(0.07)));
        }
        let mut row_ = row()
            .h(
                if at == last || (at == rows.start && !header && slice == Slice::Tail) {
                    45.0
                } else {
                    44.0
                },
            )
            .items_center()
            .gap(10.0)
            .pl(16.0)
            .pr(12.0)
            .child(icon(&crate::CHEV_R, 11.0).color(t.dim(0.45)))
            .child({
                // Registry mark + colour at 16px
                // (00aa03d EditedFiles row).
                let (glyph, color) = crate::file_icons::paint_for_path(wide_name, t);
                icon(glyph, 16.0).color(color)
            });
        if wide {
            // v1 dims the directory, filename stays ink;
            // generated pill sits with the name.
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
        } else {
            row_ = row_.child(
                row()
                    .child(label(narrow_dir, 13.5, 400.0, t.dim(0.55)).truncate())
                    .child(
                        label(
                            narrow_base,
                            13.5,
                            400.0,
                            if *generated { t.dim(0.55) } else { t.text },
                        )
                        .truncate(),
                    ),
            );
        }
        row_ = row_
            .child(el().grow(1.0))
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
    // Working indicators only on the latest turn (cf90a56):
    // older segments settle into the fold even when their
    // end marker is missing, never as live work.
    let thread = if s
        .thread_at(s.selected)
        .is_some_and(|th| th.status == crate::Status::Running)
    {
        ThreadRun::Running
    } else {
        ThreadRun::Settled
    };
    if turn_is_live(&s.transcript, idx, thread) {
        let live = live_work_label(turn).unwrap_or_else(|| "Thinking".to_owned());
        col_el = col_el.child(el().h(14.0)).child(
            row()
                .key(format!("work-live-{idx}"))
                .role("status")
                .label(live.clone())
                .h(28.0)
                .items_center()
                .gap(8.0)
                .child(icon(&WRENCH, 13.0).color(t.dim(0.58)))
                .child(
                    label(&live, 14.0, 400.0, t.dim(0.68))
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                ),
        );
    } else if !turn.worked.is_empty() || !turn.tools.is_empty() {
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
        45.0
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
        // Rich-bottom card top 371 (body ink 323, box ends
        // 363); dock dividers sit at the ref 430/475/520/565
        // with gap 5, palette keeps gap 9 behind its overlay.
        let gap = match s.slice {
            Slice::Tail => 8.0,
            Slice::Dock => 5.0,
            _ => 9.0,
        };
        col_el = col_el
            .child(el().h(gap))
            .child(edited_card(t, 0..4, s.slice));
    }
    if !turn.at.is_empty() {
        col_el = col_el
            .child(el().h(match s.slice {
                Slice::Palette | Slice::Tail => 6.0,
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
/// find bar paints its wash + active match from
/// `Rest::find_mark` (settled searched query + exact
/// target live; typed query + index in the seeded local
/// fold); [`view_with_find`] takes an explicit mark.
pub fn view(s: &State, t: Tokens) -> El {
    let mark = s.rest.find_mark();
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
            // 8e4c057 rich-bottom framing (docs/refs-8e4c057.md):
            // bottom-anchored tail — the previous turn's
            // edited-files card rows 1..4 (top 59, rows 45,
            // bottom 194), its 9:15 footer (ink 207), then the
            // last turn whole (bubble 235, card 371..610,
            // footer ink 623) with empty space to the composer.
            // At b482d8f the same scene framed four plain turns;
            // v1 now attaches the thread-diff card to the last
            // turns, so the tail sits much lower.
            column = column
                .child(el().h(13.0))
                .child(edited_card(t, 1..4, Slice::Tail))
                .child(el().h(4.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-tail-prev",
                    FooterKind::Earlier,
                ))
                .child(el().h(16.0));
            if let Some(turn) = s.transcript.last() {
                let idx = s.transcript.len() - 1;
                column = column.child(turn_el(turn, idx, s, t, &mut paint(idx)));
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

// ------------------------------------------------------------ live work
//
// v1 12f9ba8 transcript items, ported from the shared client
// (`packages/koko-client/src/toolActivity.ts` + `workRun.ts`,
// eb888ba) and the desktop turn rule (cf90a56). Only the
// naming/selection slice the live row needs: kinds, verbs,
// time/nice wrapper stripping, search glob/scope, and the
// queued read/search yield. Settled summary phrases stay the
// existing work fold's.

/// Whether turn `idx` paints working indicators (cf90a56):
/// only the latest turn, even when an older segment's end
/// marker is missing after a newer turn took over. A long
/// live turn can start before the loaded page, so its user
/// message (and with it `running`) may be missing; the
/// thread's status still says it is live.
/// Thread-level run state feeding `turn_is_live`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadRun {
    /// Thread status says a turn is running.
    Running,
    /// Thread is idle/settled.
    Settled,
}

#[must_use]
pub fn turn_is_live(turns: &[Turn], idx: usize, thread: ThreadRun) -> bool {
    let Some(turn) = turns.get(idx) else {
        return false;
    };
    !turn.failed
        && idx + 1 == turns.len()
        && (turn.running || (thread == ThreadRun::Running && !turn.end))
}

/// What kind of work a tool call is, for live naming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivityKind {
    Read,
    Search,
    Command,
    Edit,
    Write,
    Other,
}

/// One live-work line: present-tense verb + detail.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Activity {
    kind: ActivityKind,
    verb: &'static str,
    detail: String,
}

impl Activity {
    fn text(&self) -> String {
        if self.detail.is_empty() {
            self.verb.to_owned()
        } else {
            format!("{} {}", self.verb, self.detail)
        }
    }
}

fn normalized(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Tool name leaf: `mcp__fs__read_file` / `fs.read` -> normalized leaf.
fn tool_leaf(name: &str) -> String {
    let leaf = name
        .rsplit(['_', '.', ':', '/'])
        .find(|part| !part.is_empty())
        .unwrap_or(name);
    // `read_file` splits to `file`; keep the joined form when
    // the separator is a single underscore inside the name.
    if name.contains("__") || name.contains(['.', ':', '/']) {
        normalized(leaf)
    } else {
        normalized(name)
    }
}

fn compact_text(value: &str) -> String {
    let one_line = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > 120 {
        let cut: String = one_line.chars().take(119).collect();
        format!("{}…", cut.trim_end())
    } else {
        one_line
    }
}

fn compact_path(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    if value == "." {
        return "current directory".to_owned();
    }
    if value == ".." {
        return "parent directory".to_owned();
    }
    let clean = value
        .strip_prefix("file://")
        .unwrap_or(value)
        .trim_end_matches(['\\', '/']);
    let parts: Vec<&str> = clean.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    match parts.len() {
        0 => clean.to_owned(),
        1 | 2 => parts.join("/"),
        _ => format!("…/{}", parts[parts.len() - 2..].join("/")),
    }
}

fn basename(path: &str) -> &str {
    let clean = path.trim_end_matches(['\\', '/']);
    clean.rsplit(['\\', '/']).next().unwrap_or(clean)
}

/// A file's row name; every skill's file is `SKILL.md`, which
/// names nothing, so it keeps its folder (workRun fileLabel).
fn file_label(path: &str) -> String {
    let name = basename(path);
    if !name.eq_ignore_ascii_case("skill.md") {
        return name.to_owned();
    }
    let parent = path
        .trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .nth(1)
        .unwrap_or("");
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

fn input_string(input: &serde_json::Value, keys: &[&str]) -> Option<String> {
    // v1 inputRecords also unwraps nested record carriers;
    // the daemon projection carries the input object itself.
    let record = match input {
        serde_json::Value::Object(_) => Some(input),
        serde_json::Value::String(text) => {
            // Parsed by caller into a Value when possible.
            let _ = text;
            None
        }
        _ => None,
    }?;
    keys.iter().find_map(|key| {
        record
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn parse_input(input: &str) -> serde_json::Value {
    serde_json::from_str(input).unwrap_or(serde_json::Value::Null)
}

// --- shell spans (quote-aware tokens with offsets) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpanKind {
    Bare,
    Single,
    Double,
    Ansi,
}

#[derive(Debug, Clone)]
struct SpanPart {
    kind: SpanKind,
    raw: String,
}

#[derive(Debug, Clone)]
struct ShellSpan {
    start: usize,
    end: usize,
    parts: Vec<SpanPart>,
    value: String,
}

fn unquote_part(part: &SpanPart) -> String {
    match part.kind {
        SpanKind::Single => part.raw.clone(),
        SpanKind::Double => {
            let mut out = String::new();
            let mut chars = part.raw.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some(next @ ('$' | '"' | '\\' | '`')) => out.push(next),
                        Some('\n') => {}
                        Some(next) => {
                            out.push('\\');
                            out.push(next);
                        }
                        None => out.push('\\'),
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
        SpanKind::Ansi => part
            .raw
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\'", "'")
            .replace("\\\\", "\\"),
        SpanKind::Bare => {
            let mut out = String::new();
            let mut chars = part.raw.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        out.push(next);
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
    }
}

/// Quote-aware tokens with byte offsets; `None` when a quote
/// never closes (v1 shellSpans).
fn shell_spans(value: &str) -> Option<Vec<ShellSpan>> {
    let bytes = value.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let mut parts = Vec::new();
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            if bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'\'') {
                let close = scan_quoted(value, i + 2, b'\'')?;
                parts.push(SpanPart {
                    kind: SpanKind::Ansi,
                    raw: value[i + 2..close].to_owned(),
                });
                i = close + 1;
            } else if bytes[i] == b'\'' {
                let close = value[i + 1..].find('\'').map(|at| i + 1 + at)?;
                parts.push(SpanPart {
                    kind: SpanKind::Single,
                    raw: value[i + 1..close].to_owned(),
                });
                i = close + 1;
            } else if bytes[i] == b'"' {
                let close = scan_quoted(value, i + 1, b'"')?;
                parts.push(SpanPart {
                    kind: SpanKind::Double,
                    raw: value[i + 1..close].to_owned(),
                });
                i = close + 1;
            } else {
                let bare_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    if bytes[i] == b'\\' {
                        i = (i + 2).min(bytes.len());
                        continue;
                    }
                    if bytes[i] == b'\''
                        || bytes[i] == b'"'
                        || (bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'\''))
                    {
                        break;
                    }
                    i += 1;
                }
                parts.push(SpanPart {
                    kind: SpanKind::Bare,
                    raw: value[bare_start..i].to_owned(),
                });
            }
        }
        let text = parts.iter().map(unquote_part).collect();
        spans.push(ShellSpan {
            start,
            end: i.min(bytes.len()),
            parts,
            value: text,
        });
    }
    Some(spans)
}

fn scan_quoted(value: &str, from: usize, quote: u8) -> Option<usize> {
    let bytes = value.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == quote {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn shell_tokens(value: &str) -> Vec<String> {
    shell_spans(value).map_or_else(
        || value.split_whitespace().map(str::to_owned).collect(),
        |spans| spans.into_iter().map(|span| span.value).collect(),
    )
}

fn executable(value: &str) -> String {
    basename(value).to_ascii_lowercase()
}

/// Short-option cluster of a `-abc` token, or `None`.
fn span_cluster(span: &ShellSpan) -> Option<String> {
    let first = span.parts.first()?;
    if first.kind != SpanKind::Bare || first.raw.starts_with("--") || !first.raw.starts_with('-') {
        return None;
    }
    Some(first.raw[1..].to_owned())
}

/// What follows `bare_chars_used` chars of a token's bare head, unquoted.
fn attached_after(span: &ShellSpan, bare_chars_used: usize) -> String {
    let Some(first) = span.parts.first() else {
        return String::new();
    };
    let rest = if first.raw.len() > bare_chars_used {
        unquote_part(&SpanPart {
            kind: SpanKind::Bare,
            raw: first.raw[bare_chars_used..].to_owned(),
        })
    } else {
        String::new()
    };
    rest + &span.parts[1..].iter().map(unquote_part).collect::<String>()
}

fn is_redirect_operator(raw: &str) -> bool {
    let rest = raw.trim_start_matches(|c: char| c.is_ascii_digit());
    matches!(rest, ">" | ">>" | "<" | "<<" | "<<-" | "&>" | "&>>")
}

fn is_redirect_attached(raw: &str) -> bool {
    let rest = raw.trim_start_matches(|c: char| c.is_ascii_digit());
    [">>", ">", "<<-", "<<", "<", "&>>", "&>", ">&", "<&"]
        .iter()
        .any(|op| rest.starts_with(op))
}

fn is_env_assignment(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    for c in chars {
        if c == '=' {
            return true;
        }
        if !c.is_ascii_alphanumeric() && c != '_' {
            return false;
        }
    }
    false
}

fn is_signed_int(value: &str) -> bool {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Offset where the program after a `time`/`nice` prefix
/// starts, or `None` to keep today's label. Conservative:
/// only the option shapes below are recognized, anything
/// else bails whole (eb888ba wrapperProgramOffset).
fn wrapper_program_offset(segment: &str) -> Option<usize> {
    let spans = shell_spans(segment)?;
    if spans.is_empty() {
        return None;
    }
    let mut i = 0;
    let mut saw_wrapper = false;
    while i < spans.len() {
        let tool = executable(&spans[i].value);
        if tool != "time" && tool != "nice" {
            break;
        }
        saw_wrapper = true;
        let mut j = i + 1;
        let mut options_ended = false;
        let mut program: Option<usize> = None;
        while j < spans.len() {
            let span = &spans[j];
            let raw = &segment[span.start..span.end];
            let value = &span.value;
            if !options_ended && is_redirect_operator(raw) {
                j += 2;
                continue;
            }
            if !options_ended && is_redirect_attached(raw) && raw.len() > 1 {
                j += 1;
                continue;
            }
            if options_ended {
                program = Some(j);
                break;
            }
            if is_env_assignment(value) {
                return None;
            }
            let quoted = raw.starts_with('\'') || raw.starts_with('"') || raw.starts_with("$'");
            if quoted {
                if value.starts_with(['-', '+']) {
                    return None;
                }
                program = Some(j);
                break;
            }
            if raw == "--" {
                options_ended = true;
                j += 1;
                continue;
            }
            if tool == "nice" && is_signed_int(raw) && raw.starts_with(['+', '-']) {
                j += 1;
                continue;
            }
            if let Some(long) = raw.strip_prefix("--") {
                let (name, attached) = match long.split_once('=') {
                    Some((name, attached)) => (name, Some(attached)),
                    None => (long, None),
                };
                let boolean_longs: &[&str] = if tool == "time" {
                    &["portability", "verbose", "append"]
                } else {
                    &[]
                };
                let value_longs: &[&str] = if tool == "time" {
                    &["format", "output"]
                } else {
                    &["adjustment"]
                };
                if boolean_longs.contains(&name) && attached.is_none() {
                    j += 1;
                    continue;
                }
                if value_longs.contains(&name) {
                    let val = attached
                        .map(str::to_owned)
                        .or_else(|| spans.get(j + 1).map(|next| next.value.clone()))?;
                    if val.is_empty() {
                        return None;
                    }
                    if tool == "nice" && !is_signed_int(&val) {
                        return None;
                    }
                    j += if attached.is_none() { 2 } else { 1 };
                    continue;
                }
                return None;
            }
            if let Some(cluster) = span_cluster(span).filter(|cluster| !cluster.is_empty()) {
                if tool == "nice" {
                    if !cluster.starts_with('n') {
                        return None;
                    }
                    let attached = attached_after(span, 2);
                    let val = if attached.is_empty() {
                        spans.get(j + 1).map(|next| next.value.clone())?
                    } else {
                        attached.clone()
                    };
                    if !is_signed_int(&val) {
                        return None;
                    }
                    j += if attached.is_empty() { 2 } else { 1 };
                    continue;
                }
                let mut consumed_next = false;
                let mut ok = true;
                for (k, letter) in cluster.char_indices() {
                    if "pval".contains(letter) {
                        continue;
                    }
                    if letter == 'f' || letter == 'o' {
                        let attached = attached_after(span, k + 2);
                        let val = if attached.is_empty() {
                            spans.get(j + 1).map(|next| next.value.clone())
                        } else {
                            Some(attached.clone())
                        };
                        match val {
                            Some(val) if !val.is_empty() => {
                                consumed_next = attached.is_empty();
                            }
                            _ => ok = false,
                        }
                        break;
                    }
                    ok = false;
                    break;
                }
                if !ok {
                    return None;
                }
                j += if consumed_next { 2 } else { 1 };
                continue;
            }
            if raw.starts_with(['-', '+']) {
                return None;
            }
            program = Some(j);
            break;
        }
        let program = program.filter(|at| *at < spans.len())?;
        i = program;
    }
    saw_wrapper.then(|| spans[i].start)
}

/// A segment with its `time`/`nice` prefix removed, or itself.
fn strip_wrapper(segment: &str) -> String {
    let trimmed = segment.trim_start();
    wrapper_program_offset(trimmed)
        .map_or_else(|| segment.to_owned(), |offset| trimmed[offset..].to_owned())
}

/// Tokens naming the work: wrappers interleaved so either
/// order works (`time sudo x`, `sudo time x`).
fn meaningful_command_tokens(segment: &str) -> Vec<String> {
    let mut rest = segment.trim().to_owned();
    for _ in 0..8 {
        if let Some(offset) = wrapper_program_offset(&rest) {
            rest = rest[offset..].to_owned();
            continue;
        }
        let Some(spans) = shell_spans(&rest) else {
            break;
        };
        let tokens: Vec<String> = spans.iter().map(|span| span.value.clone()).collect();
        let tool = executable(tokens.first().map_or("", String::as_str));
        let drop = |rest: &str, spans: &[ShellSpan], count: usize| -> Option<String> {
            if count >= spans.len() {
                Some(String::new())
            } else {
                Some(rest[spans[count].start..].to_owned())
            }
        };
        let next = if tool == "rtk" || tool == "sudo" {
            drop(&rest, &spans, 1)
        } else if tool == "command" {
            // A `-v`/`-V` lookup names itself.
            let lookup = tokens.get(1).is_some_and(|arg| {
                arg.starts_with('-')
                    && arg.len() > 1
                    && arg[1..].chars().all(|c| "pvV".contains(c))
                    && arg.contains(['v', 'V'])
            });
            if lookup {
                break;
            }
            drop(&rest, &spans, 1)
        } else if tool == "timeout" {
            let duration = tokens.get(1).is_some_and(|arg| {
                let digits = arg.trim_end_matches(['s', 'm', 'h', 'd']);
                !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
            });
            drop(&rest, &spans, if duration { 2 } else { 1 })
        } else if tool == "env" {
            let mut count = 1;
            while tokens
                .get(count)
                .is_some_and(|arg| arg.starts_with('-') || is_env_assignment(arg))
            {
                count += 1;
            }
            drop(&rest, &spans, count)
        } else {
            break;
        };
        match next {
            Some(next) if !next.is_empty() => rest = next,
            _ => break,
        }
    }
    shell_tokens(&rest)
}

fn positional_args(args: &[String]) -> Vec<String> {
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if is_redirect_operator(arg) {
            i += 2;
            continue;
        }
        if is_redirect_attached(arg) && arg.len() > 1 {
            i += 1;
            continue;
        }
        if !arg.is_empty() && !arg.starts_with('-') {
            positional.push(arg.clone());
        }
        i += 1;
    }
    positional
}

/// First `-g`/`--glob` pattern in search args, with glob
/// flags removed so their values are not operands.
fn search_glob(args: &[String]) -> (Option<String>, Vec<String>) {
    let mut rest = Vec::new();
    let mut glob = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let value = if arg == "-g" || arg == "--glob" {
            i += 1;
            args.get(i).cloned()
        } else if let Some(value) = arg.strip_prefix("--glob=") {
            Some(value.to_owned())
        } else if arg.starts_with("-g") && arg.len() > 2 {
            Some(arg[2..].to_owned())
        } else {
            rest.push(arg.clone());
            i += 1;
            continue;
        };
        if glob.is_none()
            && let Some(value) = value
        {
            let clean = value
                .strip_prefix('\'')
                .and_then(|v| v.strip_suffix('\''))
                .or_else(|| value.strip_prefix('"').and_then(|v| v.strip_suffix('"')))
                .unwrap_or(&value);
            if !clean.is_empty() && !clean.starts_with('!') {
                glob = Some(clean.to_owned());
            }
        }
        i += 1;
    }
    (glob, rest)
}

/// Shell segments split on `;`, `|`, `&&`, `||`, newline,
/// outside quotes (heredoc bodies stay with their command).
fn shell_segments(value: &str) -> Vec<String> {
    let bytes = value.as_bytes();
    let mut segments = Vec::new();
    let mut start = 0;
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        match quote {
            Some(b'\'') => {
                if bytes[i] == b'\'' {
                    quote = None;
                }
            }
            Some(q) => {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == q {
                    quote = None;
                }
            }
            None => {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == b'\'' || bytes[i] == b'"' {
                    quote = Some(bytes[i]);
                } else if bytes[i] == b';' || bytes[i] == b'\n' || bytes[i] == b'|' {
                    let segment = value[start..i].trim();
                    if !segment.is_empty() {
                        segments.push(segment.to_owned());
                    }
                    if bytes[i] == b'|' && bytes.get(i + 1) == Some(&b'|') {
                        i += 1;
                    }
                    start = i + 1;
                } else if bytes[i] == b'&' && bytes.get(i + 1) == Some(&b'&') {
                    let segment = value[start..i].trim();
                    if !segment.is_empty() {
                        segments.push(segment.to_owned());
                    }
                    i += 1;
                    start = i + 1;
                }
            }
        }
        i += 1;
    }
    let segment = value[start..].trim();
    if !segment.is_empty() {
        segments.push(segment.to_owned());
    }
    segments
}

fn search_detail(query: Option<&str>, path: &str) -> String {
    match (query, path.is_empty()) {
        (Some(query), false) => format!("for {query} in {path}"),
        (Some(query), true) => format!("for {query}"),
        (None, false) => format!("in {path}"),
        (None, true) => String::new(),
    }
}

/// Live line for a shell command (v1 commandLine, present tense).
fn command_activity(raw_command: &str) -> Activity {
    let segments = shell_segments(raw_command);
    let segment = segments
        .iter()
        .find(|candidate| {
            let tool = executable(
                meaningful_command_tokens(candidate)
                    .first()
                    .map_or("", String::as_str),
            );
            tool != "cd" && tool != "pushd"
        })
        .cloned()
        .unwrap_or_else(|| raw_command.to_owned());
    let tokens = meaningful_command_tokens(&segment);
    let tool = executable(tokens.first().map_or("", String::as_str));
    let args: Vec<String> = tokens.iter().skip(1).cloned().collect();
    let positional = positional_args(&args);
    if ["cat", "nl", "head", "tail", "sed", "less", "more"].contains(&tool.as_str()) {
        let detail = positional
            .last()
            .map(|path| compact_path(path))
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| "a file".to_owned());
        return Activity {
            kind: ActivityKind::Read,
            verb: "Reading",
            detail,
        };
    }
    if ["rg", "grep", "ag", "ack"].contains(&tool.as_str()) {
        let (glob, rest) = search_glob(&args);
        let operands = positional_args(&rest);
        let query = operands.first().map(String::as_str);
        let path = if operands.len() > 1 {
            compact_path(operands.last().map_or("", String::as_str))
        } else {
            glob.unwrap_or_default()
        };
        return Activity {
            kind: ActivityKind::Search,
            verb: "Searching",
            detail: search_detail(query, &path),
        };
    }
    if tool == "find" || tool == "fd" {
        let name_at = args
            .iter()
            .position(|arg| arg == "-name" || arg == "-iname");
        let query = name_at
            .and_then(|at| args.get(at + 1))
            .map(String::as_str)
            .or_else(|| {
                if tool == "fd" {
                    positional.first().map(String::as_str)
                } else {
                    None
                }
            });
        let path = compact_path(if tool == "find" {
            positional.first().map_or("", String::as_str)
        } else {
            positional.get(1).map_or("", String::as_str)
        });
        return Activity {
            kind: ActivityKind::Search,
            verb: "Searching",
            detail: search_detail(query, &path),
        };
    }
    if tool == "ls" {
        let detail = positional
            .last()
            .map(|path| compact_path(path))
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| "current directory".to_owned());
        return Activity {
            kind: ActivityKind::Other,
            verb: "Listing",
            detail,
        };
    }
    if tool == "git" {
        let (verb, detail) = match args.first().map(String::as_str) {
            Some("status") => ("Checking", "repository status"),
            Some("diff") => ("Reviewing", "changes"),
            Some("log" | "show") => ("Reading", "Git history"),
            _ => ("", ""),
        };
        if !verb.is_empty() {
            return Activity {
                kind: ActivityKind::Read,
                verb,
                detail: detail.to_owned(),
            };
        }
    }
    Activity {
        kind: ActivityKind::Command,
        verb: "Running",
        detail: compact_text(&strip_wrapper(&segment)),
    }
}

/// Live line for one tool call (v1 toolLine, present tense,
/// the kinds the live row names; the rest keep their label).
fn tool_activity(call: &ToolCall) -> Activity {
    let input = parse_input(&call.input);
    let tool = normalized(&call.name);
    let leaf = tool_leaf(&call.name);
    let matches = |set: &[&str]| set.contains(&tool.as_str()) || set.contains(&leaf.as_str());
    if (matches(&[
        "bash",
        "shell",
        "execute",
        "exec",
        "run",
        "command",
        "commandexecution",
    ]) || leaf == "execcommand")
        && let Some(command) = input_string(&input, &["command", "cmd"])
    {
        return command_activity(&command);
    }
    if matches(&["read", "readfile", "viewfile", "openfile"])
        || leaf.starts_with("read")
        || leaf.starts_with("getfile")
        || leaf.starts_with("viewfile")
    {
        let path = input_string(&input, &["file_path", "filePath", "path"]).unwrap_or_default();
        return Activity {
            kind: ActivityKind::Read,
            verb: "Reading",
            detail: if path.is_empty() {
                call.label.clone()
            } else {
                file_label(&path)
            },
        };
    }
    if matches(&["grep", "glob", "search", "ripgrep", "find", "findfiles"])
        || leaf.starts_with("search")
        || leaf.starts_with("find")
    {
        let query = input_string(&input, &["pattern", "query"]);
        // A folder wins over the file pattern; with no folder
        // the pattern names the scope (eb888ba).
        let path = input_string(&input, &["path", "directory", "cwd"])
            .map(|path| compact_path(&path))
            .filter(|path| !path.is_empty())
            .or_else(|| input_string(&input, &["glob", "include"]))
            .unwrap_or_default();
        let scope = if path.contains('*') {
            path
        } else {
            basename(&path).to_owned()
        };
        return Activity {
            kind: ActivityKind::Search,
            verb: "Searching",
            detail: search_detail(query.as_deref(), &scope),
        };
    }
    if matches(&["websearch", "searchweb", "webrun"]) {
        let query = input_string(&input, &["query", "pattern"]);
        return Activity {
            kind: ActivityKind::Search,
            verb: "Searching",
            detail: query.map_or_else(
                || "the web".to_owned(),
                |query| format!("the web for {query}"),
            ),
        };
    }
    if matches(&["write", "writefile", "createfile"]) || leaf.starts_with("write") {
        let path = input_string(&input, &["file_path", "filePath", "path"]).unwrap_or_default();
        return Activity {
            kind: ActivityKind::Write,
            verb: "Writing",
            detail: if path.is_empty() {
                call.label.clone()
            } else {
                file_label(&path)
            },
        };
    }
    if matches(&[
        "edit",
        "editfile",
        "multiedit",
        "applypatch",
        "strreplaceeditor",
        "patch",
        "filechange",
    ]) || leaf.starts_with("edit")
        || leaf.starts_with("applypatch")
    {
        let path = input_string(&input, &["file_path", "filePath", "path"]).unwrap_or_default();
        return Activity {
            kind: ActivityKind::Edit,
            verb: "Editing",
            detail: if path.is_empty() {
                call.label.clone()
            } else {
                file_label(&path)
            },
        };
    }
    if matches(&[
        "todowrite",
        "todo",
        "plan",
        "updateplan",
        "taskcreate",
        "taskupdate",
    ]) {
        return Activity {
            kind: ActivityKind::Other,
            verb: "Updating the plan",
            detail: String::new(),
        };
    }
    Activity {
        kind: ActivityKind::Other,
        verb: "Using",
        detail: if call.name.is_empty() {
            call.label.clone()
        } else {
            call.name.clone()
        },
    }
}

/// The live tail naming the running work (eb888ba): the
/// newest call in flight, except a queued read/search gives
/// way to other work in flight so a slow command is named
/// while it runs. `None` when nothing is in flight.
#[must_use]
pub fn live_work_label(turn: &Turn) -> Option<String> {
    let newest = turn.tools.iter().rev().find(|call| !call.complete)?;
    let mut call = newest;
    let kind = tool_activity(call).kind;
    if matches!(kind, ActivityKind::Read | ActivityKind::Search) {
        for other in turn.tools.iter().rev() {
            if other.complete || std::ptr::eq(other, newest) {
                continue;
            }
            let other_kind = tool_activity(other).kind;
            if !matches!(other_kind, ActivityKind::Read | ActivityKind::Search) {
                call = other;
                break;
            }
        }
    }
    Some(tool_activity(call).text())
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
                                    name: part
                                        .get("name")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    input: part
                                        .get("input")
                                        .map(serde_json::Value::to_string)
                                        .unwrap_or_default(),
                                    complete: part
                                        .get("complete")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(true),
                                    is_error: part
                                        .get("is_error")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(false),
                                });
                            }
                            _ => {}
                        }
                    }
                }
                // Segment still streaming = running; only the
                // latest turn paints it live (cf90a56).
                turn.running = entry
                    .get("complete")
                    .and_then(serde_json::Value::as_bool)
                    .is_some_and(|complete| !complete);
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
                    name: name.to_owned(),
                    input: call
                        .get("input")
                        .map(serde_json::Value::to_string)
                        .unwrap_or_default(),
                    complete: entry
                        .get("complete")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(true),
                    is_error: entry
                        .get("is_error")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                });
            }
            Some("turn_summary") => {
                if let Some(turn) = turns.last_mut() {
                    turn.end = true;
                    turn.running = false;
                    turn.failed = entry.get("stop_reason").and_then(serde_json::Value::as_str)
                        == Some("error");
                    if !turn.tools.is_empty() {
                        let secs = entry
                            .get("duration_ms")
                            .and_then(serde_json::Value::as_u64)
                            .unwrap_or(0)
                            / 1000;
                        turn.worked = format!("Worked for {secs}s");
                        turn.work_summary = work_summary(&turn.tools);
                    }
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
        assert!(matches!(blocks[2], Block::List { start: None, ref items } if items.len() == 2));
        assert!(matches!(blocks[4], Block::Table(ref rows) if rows.len() == 2));
        assert!(matches!(blocks[5], Block::Code { ref lang, .. } if lang == "rust"));
    }

    #[test]
    fn ordered_lists_parse_numbers_and_wide_indent() {
        // 9/10/100 keep their numbers (v1 3f2a802: three
        // digits + period fit the marker box on one line).
        let blocks = parse_blocks("9. nine\n10. ten\n100. hundred");
        assert!(matches!(
            blocks[..],
            [Block::List {
                start: Some(9),
                ref items
            }] if items == &["nine", "ten", "hundred"]
        ));
        // Start is honoured, `)` delimiter works, and a
        // bullet after numbers starts its own block.
        let blocks = parse_blocks("3) three\n4) four\n\n- bullet");
        assert!(matches!(
            blocks[..],
            [
                Block::List { start: Some(3), .. },
                Block::List { start: None, .. }
            ]
        ));
        // Non-1 ordered lines do not interrupt a paragraph;
        // 1. does. Ten digits is not a marker.
        let blocks = parse_blocks("shipped in 2026\n2. not a list");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        let blocks = parse_blocks("steps:\n1. first\n2. second");
        assert!(matches!(
            blocks[..],
            [Block::Para(_), Block::List { start: Some(1), .. }]
        ));
        let blocks = parse_blocks("1234567890. too many digits");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        // Marker column pinned to v1: indent 2.5*14, gap 5.
        assert_eq!(LIST_INDENT, 35.0);
        assert_eq!(LIST_MARKER_GAP, 5.0);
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

    fn live_call(name: &str, input: serde_json::Value) -> ToolCall {
        ToolCall {
            label: name.to_owned(),
            name: name.to_owned(),
            input: input.to_string(),
            complete: false,
            ..ToolCall::default()
        }
    }

    fn live_label(calls: Vec<ToolCall>) -> Option<String> {
        live_work_label(&Turn {
            tools: calls,
            ..Turn::default()
        })
    }

    #[test]
    fn wrapped_commands_name_the_wrapped_program() {
        // v1 eb888ba cases.
        for command in [
            "time bun test",
            "time -p bun test",
            "time --verbose bun test",
            "time -f '%e seconds' bun test",
            "time --format=%e bun test",
            "time -o timing.txt bun test",
            "time >timing.txt bun test",
            "time 2> timing.txt bun test",
            "/usr/bin/time bun test",
            "nice bun test",
            "nice -n 5 bun test",
            "nice -n5 bun test",
            "nice --adjustment=-5 bun test",
            "nice -5 bun test",
            "time nice -n 5 bun test",
            "nice time -p bun test",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some("Running bun test".to_owned()),
                "{command}"
            );
        }
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time sudo bun test"})
            )]),
            Some("Running sudo bun test".to_owned())
        );
        // Kind follows the program: a timed read/search is one.
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time cat src/a.ts"})
            )]),
            Some("Reading src/a.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "sudo time cat src/a.ts"})
            )]),
            Some("Reading src/a.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time git status"})
            )]),
            Some("Checking repository status".to_owned())
        );
    }

    #[test]
    fn unrecognized_wrapper_keeps_todays_label() {
        for command in [
            "time",
            "time -p",
            "time --bogus bun test",
            "time -f",
            "time FOO=bar bun test",
            "nice",
            "nice -n soon bun test",
            "nice --bogus bun test",
            "time nice --bogus bun test",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some(format!("Running {command}")),
                "{command}"
            );
        }
    }

    #[test]
    fn search_pattern_names_scope_without_folder() {
        assert_eq!(
            live_label(vec![live_call(
                "Grep",
                json!({"pattern": "useFresh", "glob": "**/*.ts"})
            )]),
            Some("Searching for useFresh in **/*.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "grep",
                json!({"pattern": "useFresh", "include": "*.ts"})
            )]),
            Some("Searching for useFresh in *.ts".to_owned())
        );
        // A folder wins over the pattern.
        assert_eq!(
            live_label(vec![live_call(
                "Grep",
                json!({"pattern": "useFresh", "path": "src", "glob": "*.ts"})
            )]),
            Some("Searching for useFresh in src".to_owned())
        );
        for command in [
            "rg -g '*.ts' useFresh",
            "rg -g'*.ts' useFresh",
            "rg --glob '*.ts' useFresh",
            "rg --glob=*.ts useFresh",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some("Searching for useFresh in *.ts".to_owned()),
                "{command}"
            );
        }
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "rg -g '*.ts' useFresh src"})
            )]),
            Some("Searching for useFresh in src".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call("Bash", json!({"command": "rg useFresh"}))]),
            Some("Searching for useFresh".to_owned())
        );
    }

    #[test]
    fn queued_read_or_search_gives_way_to_other_work() {
        let bash = || live_call("Bash", json!({"command": "bun test"}));
        let read = || live_call("Read", json!({"file_path": "/w/a.ts"}));
        let grep = || live_call("Grep", json!({"pattern": "x"}));
        assert_eq!(
            live_label(vec![bash(), read()]),
            Some("Running bun test".to_owned())
        );
        assert_eq!(
            live_label(vec![bash(), grep()]),
            Some("Running bun test".to_owned())
        );
        assert_eq!(live_label(vec![read()]), Some("Reading a.ts".to_owned()));
        assert_eq!(live_label(vec![grep()]), Some("Searching for x".to_owned()));
        assert_eq!(
            live_label(vec![read(), grep()]),
            Some("Searching for x".to_owned())
        );
        assert_eq!(
            live_label(vec![
                live_call("Edit", json!({"file_path": "/w/a.ts"})),
                live_call("Read", json!({"file_path": "/w/b.ts"})),
                grep(),
            ]),
            Some("Editing a.ts".to_owned())
        );
        // Settled work is not in flight.
        let mut settled = bash();
        settled.complete = true;
        assert_eq!(
            live_label(vec![settled, read()]),
            Some("Reading a.ts".to_owned())
        );
        assert_eq!(live_label(vec![]), None);
    }

    #[test]
    fn working_indicators_only_on_latest_turn() {
        // Older segment missing its end marker settles (cf90a56).
        let turns = fold_entries(&[
            json!({"role":"user","message":{"parts":[{"type":"text","text":"one"}]}}),
            json!({"role":"assistant","text":"working","complete":false}),
            json!({"role":"tool_call","complete":false,
                   "call":{"name":"Bash","input":{"command":"bun test"}}}),
            json!({"role":"user","message":{"parts":[{"type":"text","text":"two"}]}}),
            json!({"role":"assistant","text":"done","complete":true}),
            json!({"role":"turn_summary","stop_reason":"completed","duration_ms":1000}),
        ]);
        assert_eq!(turns.len(), 2);
        assert!(turns[0].running && !turns[0].end);
        assert!(
            !turn_is_live(&turns, 0, ThreadRun::Running),
            "older turn settles"
        );
        assert!(
            !turn_is_live(&turns, 1, ThreadRun::Running),
            "ended latest turn"
        );
        // Latest turn live via segment or thread status.
        let mut live = turns;
        live[1].end = false;
        live[1].running = true;
        assert!(turn_is_live(&live, 1, ThreadRun::Settled));
        live[1].running = false;
        assert!(
            turn_is_live(&live, 1, ThreadRun::Running),
            "thread status names it"
        );
        assert!(!turn_is_live(&live, 1, ThreadRun::Settled));
        live[1].failed = true;
        assert!(
            !turn_is_live(&live, 1, ThreadRun::Running),
            "failed never works"
        );
    }

    #[test]
    fn seed_tail_matches_fakedaemon_fixture() {
        let seed = seed_tail();
        assert_eq!(seed.len(), 5);
        assert_eq!(seed[4].at, "9:16 AM");
        assert!(seed[4].assistant.contains("`orders_cas_conflict_total`"));
    }
}
