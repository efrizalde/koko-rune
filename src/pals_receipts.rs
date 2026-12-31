//! Pal reply receipts (v1 `6b5042c` `pals/Receipts.tsx`,
//! client `pals.ts` memory receipts and `palLearning.ts`
//! skill receipts): under a Pal's settled
//! reply, each entry the turn saved reads
//! "Remembered: <title>" and opens the entry in a 520
//! sheet (v1 `MemoryEntrySheet` + `MemoryEntryEditor`,
//! back label "Close"); each skill written under the
//! Pal's `skills/` folder reads "Learned skill: <name>";
//! every read/search/list collapses into one
//! "Read N memories" pill opening Pal settings on its
//! Memory page. They derive from the turn's tool calls;
//! the raw calls stay folded under "Worked for". Failed
//! and running calls count for nothing, and nothing
//! paints before the turn ends or outside a Pal thread.
//!
//! Owed: omitted tool outputs (`outputOmitted`) are not
//! carried by the transcript fold, so v1's
//! `hydrateToolOutput` re-read has no trigger here yet;
//! receipts fall back to the call input (name/title/
//! scope) until that lands, and a read count can
//! undercount when its output was left out of the page.

use rune::{Color, El, Icon, ScrollSpec, col, el, icon, row};
use serde_json::Value;

use crate::pals_memory::{self, Scope};
use crate::transcript::{ToolCall, Turn};
use crate::{State, Tokens, font, glyph, label};

static BOOK: Icon = glyph(
    "book-open-01",
    r#"<path d="M12 6.5C10.5 5 8.4 4.4 5.5 4.6c-.6 0-1 .5-1 1.1v12.4c0 .6.5 1 1.1 1C8.4 19 10.5 19.5 12 21c1.5-1.5 3.6-2 6.4-1.9.6 0 1.1-.4 1.1-1V5.7c0-.6-.4-1.1-1-1.1C15.6 4.4 13.5 5 12 6.5Zm0 0V21" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static MAGIC: Icon = glyph(
    "ai-magic",
    r#"<path d="M6 15.5 15.8 5.7a2.1 2.1 0 0 1 3 3L9 18.5l-3.6 1.1L6 15.5Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M17.5 3.5v2M19.8 4.2l-1.4 1.4M20.5 7h-2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
);

/// v1 `PAL_MEMORY_TOOL`.
const MEMORY_TOOL: &str = "koko_memory";

/// A `koko_memory` call under any harness's spelling
/// (`mcp__koko__koko_memory`, `koko_memory`): v1
/// `isPalMemoryTool`.
pub fn is_pal_memory_tool(name: &str) -> bool {
    let lower = name.to_lowercase();
    if lower == MEMORY_TOOL {
        return true;
    }
    lower
        .strip_suffix(MEMORY_TOOL)
        .and_then(|head| head.chars().last())
        .is_some_and(|last| !last.is_ascii_alphanumeric())
}

/// One saved entry (v1 `MemoryReceipt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryReceipt {
    /// Where the entry lives; `None` when the call did
    /// not say and the scope could not be told (the pill
    /// then paints unpressable, like v1).
    pub scope: Option<Scope>,
    pub name: String,
    pub title: String,
    /// v1 `action`: created, else updated.
    pub created: bool,
}

/// What a turn's memory calls amount to (v1
/// `MemoryReceipts`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MemoryReceipts {
    /// Entries a write/consolidate saved, in call
    /// order, one per entry (a re-save moves last).
    pub remembered: Vec<MemoryReceipt>,
    /// Distinct entries read, searched or listed.
    pub read: usize,
}

/// One learned skill (v1 `SkillReceipt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillReceipt {
    pub name: String,
    pub created: bool,
}

fn text(value: Option<&Value>) -> &str {
    value.and_then(Value::as_str).unwrap_or("")
}

/// The call input/output as JSON: the fold holds JSON
/// text; a bare string input stays a string value for
/// `find_tool_json` to decode, like v1's unknown.
fn json_of(raw: &str) -> Value {
    if raw.is_empty() {
        return Value::Null;
    }
    serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_owned()))
}

/// v1 `findToolJson`: the first object `read` accepts,
/// looking through MCP/Codex content arrays, a nested
/// `result`, or the bare JSON text (depth 6, 512KB cap).
fn find_tool_json(
    value: &Value,
    read: &dyn Fn(&serde_json::Map<String, Value>) -> bool,
) -> Option<serde_json::Map<String, Value>> {
    fn visit(
        value: &Value,
        read: &dyn Fn(&serde_json::Map<String, Value>) -> bool,
        depth: usize,
    ) -> Option<serde_json::Map<String, Value>> {
        if depth > 6 {
            return None;
        }
        match value {
            Value::String(raw) => {
                let trimmed = raw.trim();
                if !trimmed.starts_with('{') || trimmed.len() > 512 * 1024 {
                    return None;
                }
                let decoded: Value = serde_json::from_str(trimmed).ok()?;
                visit(&decoded, read, depth + 1)
            }
            Value::Array(items) => items.iter().find_map(|item| visit(item, read, depth + 1)),
            Value::Object(object) => {
                if read(object) {
                    return Some(object.clone());
                }
                [
                    "structuredContent",
                    "structured",
                    "result",
                    "content",
                    "contentItems",
                    "_koko_content",
                    "output",
                    "text",
                ]
                .iter()
                .filter_map(|key| object.get(*key))
                .find_map(|nested| visit(nested, read, depth + 1))
            }
            _ => None,
        }
    }
    visit(value, read, 0)
}

fn scope_of(label: Option<&Value>, pal_id: &str) -> Option<Scope> {
    match text(label) {
        "user" => Some(Scope::User),
        "pal" if !pal_id.is_empty() => Some(Scope::Pal(pal_id.to_owned())),
        _ => None,
    }
}

/// v1 `palMemoryReceipts`: entries saved and how many
/// entries were read, from one turn's tool calls.
pub fn pal_memory_receipts(calls: &[ToolCall], pal_id: &str) -> MemoryReceipts {
    let mut remembered: Vec<MemoryReceipt> = Vec::new();
    let mut read: Vec<String> = Vec::new();
    let mut anonymous = 0usize;
    for call in calls {
        if !call.complete || call.is_error || !is_pal_memory_tool(&call.name) {
            continue;
        }
        let input = find_tool_json(&json_of(&call.input), &|value| {
            value.get("action").is_some_and(Value::is_string)
        })
        .unwrap_or_default();
        let action = text(input.get("action")).to_owned();
        let output = json_of(&call.output);
        match action.as_str() {
            "write" | "consolidate" => {
                let out = find_tool_json(&output, &|value| {
                    value.get("title").is_some_and(Value::is_string)
                        && value.get("name").is_some_and(Value::is_string)
                });
                let field = |key: &str| {
                    out.as_ref()
                        .map(|out| text(out.get(key)))
                        .filter(|value| !value.is_empty())
                        .unwrap_or_else(|| text(input.get(key)))
                        .to_owned()
                };
                let name = field("name");
                let mut title = field("title");
                if title.is_empty() {
                    title.clone_from(&name);
                }
                if name.is_empty() && title.is_empty() {
                    continue;
                }
                let scope_label = out
                    .as_ref()
                    .and_then(|out| out.get("scope"))
                    .or_else(|| input.get("scope"));
                let scope = scope_of(scope_label, pal_id);
                let created = out
                    .as_ref()
                    .is_some_and(|out| text(out.get("action")) == "created");
                let key = format!(
                    "{}:{}",
                    scope.as_ref().map_or("?".to_owned(), Scope::key),
                    if name.is_empty() { &title } else { &name }
                );
                let before = remembered.iter().position(|receipt| {
                    format!(
                        "{}:{}",
                        receipt.scope.as_ref().map_or("?".to_owned(), Scope::key),
                        if receipt.name.is_empty() {
                            &receipt.title
                        } else {
                            &receipt.name
                        }
                    ) == key
                });
                let created = match before {
                    Some(at) => {
                        let was_created = remembered.remove(at).created;
                        // v1: an entry first updated stays
                        // "updated" even if a later call
                        // says created.
                        was_created && created
                    }
                    None => created,
                };
                remembered.push(MemoryReceipt {
                    scope,
                    name,
                    title,
                    created,
                });
            }
            "read" => {
                let out = find_tool_json(&output, &|value| {
                    value.get("name").is_some_and(Value::is_string)
                });
                let name = out
                    .as_ref()
                    .map(|out| text(out.get("name")))
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| text(input.get("name")));
                if name.is_empty() {
                    anonymous += 1;
                } else {
                    let scope = out
                        .as_ref()
                        .and_then(|out| out.get("scope"))
                        .or_else(|| input.get("scope"));
                    let key = format!("{}:{name}", text(scope));
                    if !read.contains(&key) {
                        read.push(key);
                    }
                }
            }
            "search" | "list" => {
                let key = if action == "search" {
                    "hits"
                } else {
                    "entries"
                };
                let out = find_tool_json(&output, &|value| {
                    value.get(key).is_some_and(Value::is_array)
                        || value.get("count").is_some_and(Value::is_number)
                });
                let items = out
                    .as_ref()
                    .and_then(|out| out.get(key))
                    .and_then(Value::as_array);
                if let Some(items) = items {
                    for item in items {
                        let name = text(item.get("name"));
                        if name.is_empty() {
                            anonymous += 1;
                        } else {
                            let key = format!("{}:{name}", text(item.get("scope")));
                            if !read.contains(&key) {
                                read.push(key);
                            }
                        }
                    }
                } else if let Some(count) = out.as_ref().and_then(|out| out.get("count")) {
                    // v1 floors a numeric count at 0.
                    anonymous += count
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .unwrap_or_else(|| {
                            count
                                .as_f64()
                                .filter(|f| f.is_finite() && *f > 0.0)
                                .and_then(|f| format!("{:.0}", f.floor()).parse().ok())
                                .unwrap_or(0)
                        });
                }
            }
            _ => {}
        }
    }
    MemoryReceipts {
        remembered,
        read: read.len() + anonymous,
    }
}

/// "Read 1 memory" / "Read 3 memories" (v1
/// `readMemoriesLabel`).
pub fn read_memories_label(count: usize) -> String {
    format!(
        "Read {count} {}",
        if count == 1 { "memory" } else { "memories" }
    )
}

fn fields_of(input: &Value) -> serde_json::Map<String, Value> {
    match input {
        Value::Object(object) => object.clone(),
        Value::String(raw) if raw.trim_start().starts_with('{') => {
            match serde_json::from_str::<Value>(raw) {
                Ok(Value::Object(object)) => object,
                _ => serde_json::Map::new(),
            }
        }
        _ => serde_json::Map::new(),
    }
}

/// The files a call writes and whether each is new
/// (v1 `writes` in `palLearning.ts`).
fn writes(call: &ToolCall) -> Vec<(String, bool)> {
    let lower = call.name.to_lowercase();
    let name = lower.rsplit("__").next().unwrap_or("");
    let input_value = json_of(&call.input);
    let input = fields_of(&input_value);
    match name {
        "write" | "edit" | "multiedit" | "notebookedit" => {
            let path = ["file_path", "path", "filepath", "target_file", "filename"]
                .iter()
                .filter_map(|key| input.get(*key).and_then(Value::as_str))
                .find(|value| !value.trim().is_empty());
            path.map(|path| vec![(path.to_owned(), name == "write")])
                .unwrap_or_default()
        }
        "file_change" => input
            .get("changes")
            .and_then(Value::as_array)
            .map(|changes| {
                changes
                    .iter()
                    .filter_map(|change| {
                        let fields = fields_of(change);
                        let kind = fields_of(fields.get("kind").unwrap_or(&Value::Null));
                        let kind_type = text(kind.get("type"));
                        let path = text(fields.get("path"));
                        if path.is_empty() || (kind_type != "add" && kind_type != "update") {
                            return None;
                        }
                        let moved = text(kind.get("move_path"));
                        Some((
                            if moved.is_empty() {
                                path.to_owned()
                            } else {
                                moved.to_owned()
                            },
                            kind_type == "add",
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        "apply_patch" => {
            let patch = match &input_value {
                Value::String(raw) => raw.clone(),
                _ => {
                    let nested = text(input.get("input"));
                    if nested.is_empty() {
                        text(input.get("patch")).to_owned()
                    } else {
                        nested.to_owned()
                    }
                }
            };
            let mut found = Vec::new();
            for line in patch.lines() {
                let line = line.trim();
                if let Some(path) = line.strip_prefix("*** Add File: ") {
                    found.push((path.trim().to_owned(), true));
                } else if let Some(path) = line
                    .strip_prefix("*** Update File: ")
                    .or_else(|| line.strip_prefix("*** Move to: "))
                {
                    found.push((path.trim().to_owned(), false));
                }
            }
            found
        }
        _ => Vec::new(),
    }
}

fn normalize(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut slash = false;
    for ch in path.chars() {
        let ch = if ch == '\\' { '/' } else { ch };
        if ch == '/' {
            if slash {
                continue;
            }
            slash = true;
        } else {
            slash = false;
        }
        out.push(ch);
    }
    out.strip_suffix('/').map_or(out.clone(), str::to_owned)
}

/// The skill folder a path writes into, when it is
/// inside `<home>/skills/` (v1 `skillOfPath`).
pub fn skill_of_path(path: &str, home_dir: &str) -> Option<String> {
    let prefix = format!("{}/skills/", normalize(home_dir));
    let file = normalize(path);
    let relative = file.strip_prefix(&prefix)?;
    let mut parts = relative.split('/');
    let folder = parts.next()?;
    let rest: Vec<&str> = parts.collect();
    if folder.is_empty()
        || rest.is_empty()
        || folder.starts_with('.')
        || folder == ".."
        || rest.contains(&"..")
    {
        return None;
    }
    Some(folder.to_owned())
}

/// Skills a turn created/changed, one receipt each in
/// call order (v1 `palSkillReceipts`): a skill the
/// turn made counts as created even when edited again.
pub fn pal_skill_receipts(calls: &[ToolCall], home_dir: &str) -> Vec<SkillReceipt> {
    if home_dir.is_empty() {
        return Vec::new();
    }
    let mut receipts: Vec<SkillReceipt> = Vec::new();
    for call in calls {
        if !call.complete || call.is_error {
            continue;
        }
        for (path, created) in writes(call) {
            let Some(name) = skill_of_path(&path, home_dir) else {
                continue;
            };
            match receipts.iter_mut().find(|receipt| receipt.name == name) {
                Some(before) => before.created = before.created || created,
                None => receipts.push(SkillReceipt { name, created }),
            }
        }
    }
    receipts
}

/// "Learned skill: <name>" (v1 `learnedSkillLabel`).
pub fn learned_skill_label(receipt: &SkillReceipt) -> String {
    format!("Learned skill: {}", receipt.name)
}

/// One pill press action.
type Press = Box<dyn Fn(&mut State)>;

fn pill(
    key: String,
    glyph: &'static Icon,
    words: &str,
    icon_alpha: f32,
    text_alpha: f32,
    press: Option<Press>,
    t: Tokens,
) -> El {
    let mut pill = row()
        .key(key)
        .h(24.0)
        .items_center()
        .gap(5.0)
        .pl(8.0)
        .pr(10.0)
        .radius(999.0)
        .border(1.0, t.wash(0.08))
        .fill(t.wash(0.035))
        .child(icon(glyph, 12.0).color(t.dim(icon_alpha)))
        .child(
            label(words, 11.5, 500.0, t.dim(text_alpha))
                .font(font(11.5, 500.0).lh(16.0))
                .truncate(),
        );
    if let Some(press) = press {
        pill = pill
            .role("button")
            .label(words.to_owned())
            .hover(t.wash(0.07))
            .on_press(move |s: &mut State| press(s));
    }
    pill
}

/// Receipt pills under one settled Pal reply (v1
/// `PalMemoryReceipts`); `None` outside a Pal thread,
/// before the turn ends, or when nothing was
/// remembered/read/learned.
pub fn view(s: &State, t: Tokens, turn: &Turn, idx: usize) -> Option<El> {
    if !turn.end {
        return None;
    }
    let pal = s.pals_ui.pal_for_thread(&s.open_thread)?;
    let receipts = pal_memory_receipts(&turn.tools, &pal.id);
    let home_dir = s
        .pals_ui
        .details
        .iter()
        .find(|detail| detail.id == pal.id)
        .map_or("", |detail| detail.home_dir.as_str());
    let skills = pal_skill_receipts(&turn.tools, home_dir);
    if receipts.remembered.is_empty() && receipts.read == 0 && skills.is_empty() {
        return None;
    }
    let mut row_el = row()
        .key(format!("pal-memory-receipts-{idx}"))
        .flex_wrap()
        .items_center()
        .gap(6.0)
        .mt(6.0)
        .mb(4.0);
    for receipt in &receipts.remembered {
        let words = format!("Remembered: {}", receipt.title);
        let press = receipt.scope.clone().map(|scope| {
            let name = receipt.name.clone();
            Box::new(move |s: &mut State| {
                let calls = s.settings.memory.open_receipt(scope.clone(), &name);
                for call in calls {
                    s.settings.queue_call(crate::settings::Call::Memory(call));
                }
            }) as Press
        });
        row_el = row_el.child(pill(
            format!(
                "pal-receipt-{idx}-{}:{}",
                receipt.scope.as_ref().map_or("?", |scope| match scope {
                    Scope::User => "user",
                    Scope::Pal(_) => "pal",
                    Scope::Project(_) => "project",
                }),
                receipt.name
            ),
            &pals_memory::BRAIN,
            &words,
            0.72,
            0.85,
            press,
            t,
        ));
    }
    for skill in &skills {
        row_el = row_el.child(pill(
            format!("pal-receipt-skill-{idx}-{}", skill.name),
            &MAGIC,
            &learned_skill_label(skill),
            0.72,
            0.85,
            None,
            t,
        ));
    }
    if receipts.read > 0 {
        let pal_id = pal.id.clone();
        row_el = row_el.child(pill(
            format!("pal-receipt-read-{idx}"),
            &BOOK,
            &read_memories_label(receipts.read),
            0.65,
            0.78,
            Some(Box::new(move |s: &mut State| {
                open_pal_settings_memory(s, &pal_id);
            })),
            t,
        ));
    }
    Some(row_el)
}

/// v1 `openPalSettings(palId, 'memory')`: the settings
/// drawer on its Memory page (same open path as the
/// shell's OpenSettings effect, page preset).
fn open_pal_settings_memory(s: &mut State, pal_id: &str) {
    let Some(pal) = s
        .pals_ui
        .details
        .iter()
        .find(|pal| pal.id == pal_id)
        .cloned()
    else {
        s.rest.notice = Some("Pal settings are not available yet.".to_owned());
        return;
    };
    let mut drawer = crate::pals_settings::Drawer::open(&pal);
    drawer.page = crate::pals_settings::Page::Memory;
    if let Some(kind) = pal
        .profile
        .capabilities
        .model
        .provider
        .as_ref()
        .map(|provider| provider.kind.clone())
        && let Some(agent) =
            (0..crate::agent_count(s)).find(|agent| crate::agent_kind(s, *agent) == kind)
    {
        drawer.set_model_agent(agent);
    }
    s.pals_settings = Some(Box::new(drawer));
    for call in s.settings.memory.open_pal(pal_id) {
        s.settings.queue_call(crate::settings::Call::Memory(call));
    }
}

/// Receipt-opened entry sheet (v1 `MemoryEntrySheet`):
/// a 520 right sheet holding the entry editor with a
/// "Close" back label; scrim press and Escape close.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if !s.settings.memory.receipt_open {
        return None;
    }
    let panel = col()
        .key("memory-entry-sheet")
        .w(520.0)
        .h_full()
        .fill(t.popover)
        .border(1.0, t.wash(0.1))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .child(
            col()
                .px(24.0)
                .pt(16.0)
                .pb(24.0)
                .child(pals_memory::receipt_editor_view(s, t))
                .scroll(ScrollSpec::default())
                .grow(1.0)
                .min_h(0.0),
        );
    Some(
        row()
            .key("memory-entry-scrim")
            .w_full()
            .h_full()
            .justify_end()
            .fill(Color::BLACK.alpha(0.6))
            .child(
                el().grow(1.0)
                    .h_full()
                    .key("memory-entry-scrim-close")
                    .role("button")
                    .label("Close".to_owned())
                    .on_press(|s: &mut State| s.settings.memory.close_receipt()),
            )
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

/// Seeded receipts turn (pal-receipts scene): a settled
/// Pal reply that remembered two entries, learned a
/// skill and read three memories.
pub fn seed_turn() -> Turn {
    let memory = |input: &str, output: &str| ToolCall {
        label: "koko_memory".to_owned(),
        name: "mcp__koko__koko_memory".to_owned(),
        input: input.to_owned(),
        output: output.to_owned(),
        complete: true,
        ..ToolCall::default()
    };
    Turn {
        user: "Remember I like short replies, and keep a note on the release.".to_owned(),
        user_at: "9:15 AM".to_owned(),
        assistant: "Done — short replies from here, and the release note is saved. I also wrote down how to cite sources for you.".to_owned(),
        at: "9:16 AM".to_owned(),
        worked: "Worked for 9s".to_owned(),
        end: true,
        tools: vec![
            memory(
                r#"{"action":"write","type":"feedback","name":"short","title":"Prefers short replies"}"#,
                r#"[{"type":"text","text":"{\"ok\":true,\"scope\":\"pal\",\"name\":\"feedback_short\",\"title\":\"Prefers short replies\",\"action\":\"created\"}"}]"#,
            ),
            memory(
                r#"{"action":"write","type":"project","name":"release","title":"0.5.0 release"}"#,
                r#"{"ok":true,"scope":"user","name":"project_release","title":"0.5.0 release","action":"created"}"#,
            ),
            ToolCall {
                label: "Write".to_owned(),
                name: "Write".to_owned(),
                input: r#"{"file_path":"~/.koko/pals/riri/skills/cite-sources/SKILL.md"}"#
                    .to_owned(),
                complete: true,
                ..ToolCall::default()
            },
            memory(
                r#"{"action":"search","query":"release"}"#,
                r#"{"count":3,"hits":[{"scope":"pal","name":"project_release"},{"scope":"user","name":"user_lang"},{"scope":"pal","name":"reference_tea"}]}"#,
            ),
        ],
        ..Turn::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(name: &str, input: &str, output: &str) -> ToolCall {
        ToolCall {
            name: name.to_owned(),
            input: input.to_owned(),
            output: output.to_owned(),
            complete: true,
            ..ToolCall::default()
        }
    }

    #[test]
    fn memory_tool_names_match_any_harness_spelling() {
        // v1 pals.test.ts cases.
        assert!(is_pal_memory_tool("koko_memory"));
        assert!(is_pal_memory_tool("mcp__koko__koko_memory"));
        assert!(!is_pal_memory_tool("koko_memory_extra"));
        assert!(!is_pal_memory_tool("notkoko_memory"));
    }

    #[test]
    fn receipts_writes_once_reads_collapse() {
        // v1 pals.test.ts receipts case, verbatim shapes.
        let done = "mcp__koko__koko_memory";
        let mut failed = call(
            done,
            r#"{"action":"write","name":"nope","title":"Nope"}"#,
            r#""refused""#,
        );
        failed.is_error = true;
        let mut running = call(done, r#"{"action":"read","name":"pending"}"#, "null");
        running.complete = false;
        let receipts = pal_memory_receipts(
            &[
                call(
                    done,
                    r#"{"action":"write","type":"feedback","name":"short","title":"Short answers"}"#,
                    r#"[{"type":"text","text":"{\"ok\":true,\"scope\":\"pal\",\"name\":\"feedback_short\",\"title\":\"Short answers\",\"action\":\"created\"}"}]"#,
                ),
                call(
                    done,
                    r#"{"action":"write","type":"feedback","name":"short","mode":"update"}"#,
                    r#"{"ok":true,"scope":"pal","name":"feedback_short","title":"Short answers","action":"updated"}"#,
                ),
                call(
                    done,
                    r#"{"action":"write","type":"user","name":"lang"}"#,
                    r#"{"ok":true,"scope":"user","name":"user_lang","title":"Speaks Indonesian","action":"created"}"#,
                ),
                call(
                    done,
                    r#""{\"action\":\"read\",\"name\":\"user_lang\"}""#,
                    r#"{"scope":"user","name":"user_lang","title":"Speaks Indonesian","body":"..."}"#,
                ),
                call(
                    done,
                    r#"{"action":"search","query":"tea"}"#,
                    r#"{"count":2,"hits":[{"scope":"user","name":"user_lang"},{"scope":"pal","name":"reference_tea"}]}"#,
                ),
                call(
                    done,
                    r#"{"action":"list"}"#,
                    r#"{"count":3,"entries":[{"scope":"pal","name":"reference_tea"},{"scope":"pal","name":"project_x"},{"scope":"user","name":"user_lang"}]}"#,
                ),
                failed,
                running,
                call("koko_note_read", r#"{"action":"read","name":"x"}"#, "{}"),
            ],
            "pal-1",
        );
        assert_eq!(
            receipts.remembered,
            vec![
                MemoryReceipt {
                    scope: Some(Scope::Pal("pal-1".to_owned())),
                    name: "feedback_short".to_owned(),
                    title: "Short answers".to_owned(),
                    created: false,
                },
                MemoryReceipt {
                    scope: Some(Scope::User),
                    name: "user_lang".to_owned(),
                    title: "Speaks Indonesian".to_owned(),
                    created: true,
                },
            ]
        );
        assert_eq!(receipts.read, 3);
        assert_eq!(read_memories_label(1), "Read 1 memory");
        assert_eq!(read_memories_label(3), "Read 3 memories");
    }

    #[test]
    fn receipts_fall_back_to_input_and_count_only() {
        // Omitted output: name/title/scope from the call
        // input; a count-only search still counts.
        let receipts = pal_memory_receipts(
            &[
                call(
                    "koko_memory",
                    r#"{"action":"consolidate","scope":"pal","name":"tea","title":"Tea notes"}"#,
                    "",
                ),
                call(
                    "koko_memory",
                    r#"{"action":"write","name":"anon","title":"No scope"}"#,
                    "",
                ),
                call(
                    "koko_memory",
                    r#"{"action":"search","query":"x"}"#,
                    r#"{"count":2}"#,
                ),
                call("koko_memory", r#"{"action":"read"}"#, ""),
            ],
            "pal-1",
        );
        assert_eq!(receipts.remembered.len(), 2);
        assert_eq!(
            receipts.remembered[0].scope,
            Some(Scope::Pal("pal-1".to_owned()))
        );
        assert_eq!(receipts.remembered[1].scope, None);
        assert_eq!(receipts.read, 3);
    }

    #[test]
    fn skill_paths_are_folders_under_skills() {
        // v1 palLearning.test.ts cases.
        let home = "/data/pals/abc";
        assert_eq!(
            skill_of_path("/data/pals/abc/skills/cite/SKILL.md", home).as_deref(),
            Some("cite")
        );
        assert_eq!(
            skill_of_path("/data/pals/abc/skills/cite/refs/a.md", home).as_deref(),
            Some("cite")
        );
        assert_eq!(
            skill_of_path(
                r"C:\data\pals\abc\skills\cite\SKILL.md",
                r"C:\data\pals\abc"
            )
            .as_deref(),
            Some("cite")
        );
        assert_eq!(skill_of_path("/data/pals/abc/skills/SKILL.md", home), None);
        assert_eq!(skill_of_path("/data/pals/abc/memories/x.md", home), None);
        assert_eq!(
            skill_of_path("/data/pals/other/skills/cite/SKILL.md", home),
            None
        );
        assert_eq!(
            skill_of_path("/data/pals/abc/skills/.tmp/SKILL.md", home),
            None
        );
    }

    #[test]
    fn file_writes_become_learned_skill_receipts() {
        // v1 palLearning.test.ts receipts case.
        let mut failed = call(
            "Write",
            r#"{"file_path":"/data/pals/abc/skills/failed/SKILL.md"}"#,
            "",
        );
        failed.is_error = true;
        let mut running = call(
            "Write",
            r#"{"file_path":"/data/pals/abc/skills/running/SKILL.md"}"#,
            "",
        );
        running.complete = false;
        let receipts = pal_skill_receipts(
            &[
                call(
                    "Write",
                    r#"{"file_path":"/data/pals/abc/skills/cite/SKILL.md","content":"---"}"#,
                    "",
                ),
                call(
                    "Edit",
                    r#"{"file_path":"/data/pals/abc/skills/cite/SKILL.md"}"#,
                    "",
                ),
                call(
                    "mcp__acp__Edit",
                    r#""{\"file_path\":\"/data/pals/abc/skills/plan/SKILL.md\"}""#,
                    "",
                ),
                call(
                    "edit",
                    r#"{"path":"/data/pals/abc/skills/review/SKILL.md"}"#,
                    "",
                ),
                call(
                    "file_change",
                    r#"{"changes":[{"path":"/data/pals/abc/skills/new/SKILL.md","kind":{"type":"add"}},{"path":"/data/pals/abc/skills/gone/SKILL.md","kind":{"type":"delete"}}]}"#,
                    "",
                ),
                call(
                    "apply_patch",
                    r#"{"input":"*** Begin Patch\n*** Update File: /data/pals/abc/skills/tidy/SKILL.md\n@@\n*** End Patch"}"#,
                    "",
                ),
                failed,
                running,
                call("Write", r#"{"file_path":"/tmp/notes.md"}"#, ""),
                call("koko_memory", r#"{"action":"write"}"#, ""),
            ],
            "/data/pals/abc",
        );
        assert_eq!(
            receipts,
            vec![
                SkillReceipt {
                    name: "cite".to_owned(),
                    created: true
                },
                SkillReceipt {
                    name: "plan".to_owned(),
                    created: false
                },
                SkillReceipt {
                    name: "review".to_owned(),
                    created: false
                },
                SkillReceipt {
                    name: "new".to_owned(),
                    created: true
                },
                SkillReceipt {
                    name: "tidy".to_owned(),
                    created: false
                },
            ]
        );
        assert_eq!(learned_skill_label(&receipts[0]), "Learned skill: cite");
        assert!(
            pal_skill_receipts(
                &[call(
                    "Write",
                    r#"{"file_path":"/data/pals/abc/skills/cite/SKILL.md"}"#,
                    ""
                )],
                ""
            )
            .is_empty()
        );
    }

    #[test]
    fn seed_turn_derives_all_three_pill_kinds() {
        let turn = seed_turn();
        let receipts = pal_memory_receipts(&turn.tools, "riri");
        assert_eq!(receipts.remembered.len(), 2);
        assert_eq!(receipts.read, 3);
        let skills = pal_skill_receipts(&turn.tools, "~/.koko/pals/riri");
        assert_eq!(
            skills,
            vec![SkillReceipt {
                name: "cite-sources".to_owned(),
                created: true
            }]
        );
    }
}
