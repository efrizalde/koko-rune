//! Rebindable shortcuts (v1 `fcd3d08`
//! `nav/keybindings.ts` + `settings/Keyboard.tsx`):
//! one table drives the Keyboard
//! settings rows, the recorder, persistence
//! (`koko.keybindings` in `device-prefs.json`, v1's
//! UI-state key) and root dispatch in `rest::key`.
//! A chord reads `mod+shift+q` / `alt+left` /
//! `mod+shift+enter`; `mod` is ⌘ on macOS and Ctrl
//! elsewhere, `ctrl` is literal Control. A custom
//! binding (or explicit unbind, stored `null`)
//! replaces the shipped default and is the explicit
//! override that reaches the app from a focused
//! terminal, where shipped Ctrl/Alt chords stay the
//! shell's off macOS (v1 `terminalOwns`).

use std::collections::BTreeMap;

use rune::{Key, KeyEvent, KeyPlatform};

/// One bindable command (v1 `BindableCommand`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Stable id, the persisted binding key.
    pub id: &'static str,
    /// Row label in Settings › Keyboard.
    pub label: &'static str,
    /// Where the command acts, beside the label.
    pub context: &'static str,
    /// Shipped chord (macOS spelling).
    pub default_chord: &'static str,
    /// Shipped chord off macOS, when it differs.
    pub default_off_mac: Option<&'static str>,
}

const fn cmd(
    id: &'static str,
    label: &'static str,
    context: &'static str,
    default_chord: &'static str,
) -> Command {
    Command {
        id,
        label,
        context,
        default_chord,
        default_off_mac: None,
    }
}

/// The long-tail table (delta P2#7), v1 order by
/// surface: nav, thread, tabs, composer, history.
pub const COMMANDS: &[Command] = &[
    cmd("new-chat", "New chat", "Everywhere", "mod+n"),
    cmd("snooze-thread", "Snooze thread", "Thread", "mod+shift+z"),
    cmd("open-search", "Search", "Everywhere", "mod+k"),
    // r95: the thread switcher chord (v1
    // keybindings.ts `recent-thread-switcher`, mod+o);
    // a press bounces to the previous thread, the
    // palette row's caps read it.
    cmd(
        "recent-thread-switcher",
        "Switch to recent thread",
        "Everywhere",
        "mod+o",
    ),
    // r86: the dock toggle and thread rename join
    // the table (v1 keybindings.ts:90,218), so the
    // palette caps and dispatch read the chord in
    // force instead of fixed Ctrl+J / F2.
    cmd("toggle-dock", "Toggle dock", "Thread", "mod+j"),
    cmd("find-in-thread", "Find in thread", "Thread", "mod+f"),
    cmd("rename-thread", "Rename", "Thread list", "f2"),
    cmd(
        "mark-thread-unread",
        "Mark thread unread",
        "Thread",
        "mod+shift+u",
    ),
    cmd(
        "next-attention",
        "Next thread needing attention",
        "Everywhere",
        "mod+shift+a",
    ),
    // Tab cycle (v1 `TAB_COMMANDS`): Control+Tab and
    // Control+Shift+Tab on every platform; in the
    // notes view they cycle note tabs instead
    // (`nav/keys.ts` `tabShortcut`).
    cmd("next-tab", "Next tab", "Thread tabs", "ctrl+tab"),
    cmd(
        "previous-tab",
        "Previous tab",
        "Thread tabs",
        "ctrl+shift+tab",
    ),
    cmd("reopen-tab", "Reopen tab", "Thread tabs", "mod+shift+t"),
    cmd("close-pane", "Close pane", "Thread tabs", "mod+shift+w"),
    cmd(
        "copy-surface",
        "Copy link or path",
        "Everywhere",
        "mod+shift+c",
    ),
    cmd("stash-draft", "Stash draft", "Composer", "mod+shift+s"),
    Command {
        id: "open-parent-thread",
        label: "Open parent thread",
        context: "Thread",
        default_chord: "mod+up",
        default_off_mac: Some("alt+up"),
    },
    cmd(
        "edit-newest-queued",
        "Edit newest queued follow-up",
        "Composer",
        "mod+shift+e",
    ),
    cmd("split-right", "Split right", "Thread tabs", "mod+\\"),
    cmd("split-down", "Split down", "Thread tabs", "mod+shift+\\"),
    cmd(
        "send-oldest-queued",
        "Send oldest queued follow-up",
        "Composer",
        "mod+shift+enter",
    ),
    Command {
        id: "go-back",
        label: "Go back",
        context: "Everywhere",
        default_chord: "mod+[",
        default_off_mac: Some("alt+left"),
    },
    Command {
        id: "go-forward",
        label: "Go forward",
        context: "Everywhere",
        default_chord: "mod+]",
        default_off_mac: Some("alt+right"),
    },
    // r61 (52d4680 delta slice 4 + slice 8): the last
    // fixed chords join the table; defaults/contexts
    // are v1 `nav/keybindings.ts` at fcd3d08 verbatim.
    cmd("close-tab", "Close tab", "Thread tabs", "mod+w"),
    cmd("tab-1", "Tab 1", "Thread tabs", "mod+1"),
    cmd("tab-2", "Tab 2", "Thread tabs", "mod+2"),
    cmd("tab-3", "Tab 3", "Thread tabs", "mod+3"),
    cmd("tab-4", "Tab 4", "Thread tabs", "mod+4"),
    cmd("tab-5", "Tab 5", "Thread tabs", "mod+5"),
    cmd("tab-6", "Tab 6", "Thread tabs", "mod+6"),
    cmd("tab-7", "Tab 7", "Thread tabs", "mod+7"),
    cmd("tab-8", "Tab 8", "Thread tabs", "mod+8"),
    cmd("tab-9", "Tab 9", "Thread tabs", "mod+9"),
    Command {
        id: "space-1",
        label: "Space 1",
        context: "Spaces",
        default_chord: "ctrl+1",
        default_off_mac: Some("alt+1"),
    },
    Command {
        id: "space-2",
        label: "Space 2",
        context: "Spaces",
        default_chord: "ctrl+2",
        default_off_mac: Some("alt+2"),
    },
    Command {
        id: "space-3",
        label: "Space 3",
        context: "Spaces",
        default_chord: "ctrl+3",
        default_off_mac: Some("alt+3"),
    },
    Command {
        id: "space-4",
        label: "Space 4",
        context: "Spaces",
        default_chord: "ctrl+4",
        default_off_mac: Some("alt+4"),
    },
    Command {
        id: "space-5",
        label: "Space 5",
        context: "Spaces",
        default_chord: "ctrl+5",
        default_off_mac: Some("alt+5"),
    },
    Command {
        id: "space-6",
        label: "Space 6",
        context: "Spaces",
        default_chord: "ctrl+6",
        default_off_mac: Some("alt+6"),
    },
    Command {
        id: "space-7",
        label: "Space 7",
        context: "Spaces",
        default_chord: "ctrl+7",
        default_off_mac: Some("alt+7"),
    },
    Command {
        id: "space-8",
        label: "Space 8",
        context: "Spaces",
        default_chord: "ctrl+8",
        default_off_mac: Some("alt+8"),
    },
    Command {
        id: "space-9",
        label: "Space 9",
        context: "Spaces",
        default_chord: "ctrl+9",
        default_off_mac: Some("alt+9"),
    },
    cmd("zoom-in", "Zoom in", "Everywhere", "mod+="),
    cmd("zoom-out", "Zoom out", "Everywhere", "mod+-"),
    cmd("actual-size", "Actual size", "Everywhere", "mod+0"),
    cmd(
        "steer-or-send-and-advance",
        "Steer or send and advance",
        "Composer",
        "mod+enter",
    ),
    cmd(
        "reset-color-theme",
        "Reset color theme",
        "Everywhere",
        "mod+alt+shift+0",
    ),
    // Reasoning effort (v1 `EFFORT_COMMANDS`,
    // #494): Control+Shift+comma / period on every
    // platform, listed last like v1; the composer
    // handler owns the surface guards.
    cmd(
        "lower-reasoning-effort",
        "Lower reasoning effort",
        "Composer",
        "ctrl+shift+,",
    ),
    cmd(
        "raise-reasoning-effort",
        "Raise reasoning effort",
        "Composer",
        "ctrl+shift+.",
    ),
];

/// Built-in chords a custom binding can shadow (v1
/// `BUILTIN_CHORDS`): the recorder warns first.
/// v1 `BUILTIN_CHORDS` is empty at fcd3d08: every
/// chord the recorder could shadow is bindable now,
/// so no built-in warning ever holds a save.
pub const BUILTINS: &[(&str, &str)] = &[];

/// Whether this build uses macOS key conventions.
pub fn is_mac() -> bool {
    KeyPlatform::current() == KeyPlatform::Mac
}

/// This build's key platform.
fn platform() -> KeyPlatform {
    KeyPlatform::current()
}

/// One chord: a key plus exact modifiers (v1
/// `Chord`). `primary` is `mod` (⌘/Ctrl), `ctrl`
/// literal Control (the same key off macOS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chord {
    /// Key name: `q`, `enter`, `left`, `f6`, `\`, …
    pub key: String,
    /// Platform primary held.
    pub primary: bool,
    /// Literal Control held.
    pub ctrl: bool,
    /// Alt/Option held.
    pub alt: bool,
    /// Shift held.
    pub shift: bool,
}

/// Shifted `<`/`>` name the comma/period key (v1
/// `chordKeyName`, the effort-pair spelling rule).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the shift flag is the v1 chordKeyName input"
)]
fn chord_key_name(key: &str, shift: bool) -> String {
    let name = key.to_lowercase();
    if !shift {
        return name;
    }
    match name.as_str() {
        "<" => ",".to_owned(),
        ">" => ".".to_owned(),
        _ => name,
    }
}

/// Parse `mod+shift+q` / `ctrl+shift+,` / `alt+q`;
/// `None` when the string names no chord (v1
/// `parseChord`).
pub fn parse_chord(text: &str) -> Option<Chord> {
    let parts: Vec<&str> = text
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let (raw_key, mods) = parts.split_last()?;
    let is_mod = |part: &str| {
        matches!(
            part.to_lowercase().as_str(),
            "mod" | "cmd" | "ctrl" | "alt" | "shift"
        )
    };
    if mods.iter().any(|part| !is_mod(part)) || is_mod(raw_key) {
        return None;
    }
    let has = |name: &str| mods.iter().any(|part| part.eq_ignore_ascii_case(name));
    let shift = has("shift");
    Some(Chord {
        key: chord_key_name(raw_key, shift),
        primary: has("mod") || has("cmd"),
        ctrl: has("ctrl"),
        alt: has("alt"),
        shift,
    })
}

impl Chord {
    /// Stored spelling (v1 `formatChord`).
    pub fn format(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.primary {
            parts.push("mod");
        }
        if self.ctrl {
            parts.push("ctrl");
        }
        if self.alt {
            parts.push("alt");
        }
        if self.shift {
            parts.push("shift");
        }
        let mut out = parts.join("+");
        if !out.is_empty() {
            out.push('+');
        }
        out.push_str(&self.key);
        out
    }

    /// Same press on this platform: off macOS `mod`
    /// and `ctrl` are both Control (v1 `sameChord`).
    pub fn same(&self, other: &Self) -> bool {
        self.same_on(other, platform())
    }

    fn same_on(&self, other: &Self, platform: KeyPlatform) -> bool {
        if self.key != other.key || self.alt != other.alt || self.shift != other.shift {
            return false;
        }
        if platform == KeyPlatform::Mac {
            self.primary == other.primary && self.ctrl == other.ctrl
        } else {
            (self.primary || self.ctrl) == (other.primary || other.ctrl)
        }
    }

    /// Whether a key event is exactly this chord:
    /// modifiers exact, AltGr text off macOS never
    /// matches (v1 `chordMatches`).
    pub fn matches(&self, ev: &KeyEvent) -> bool {
        self.matches_on(ev, platform())
    }

    fn matches_on(&self, ev: &KeyEvent, platform: KeyPlatform) -> bool {
        // Windows AltGr arrives as Ctrl+Alt with the
        // composed character as Text; it types, and
        // never fires a binding (v1 `isAltGrText`).
        if platform != KeyPlatform::Mac
            && ev.mods.ctrl
            && ev.mods.alt
            && matches!(ev.key, Key::Text(_))
        {
            return false;
        }
        if ev.mods.alt != self.alt || ev.mods.shift != self.shift {
            return false;
        }
        if platform == KeyPlatform::Mac {
            // ⌘ reports as cmd+logo, Control as ctrl.
            if ev.mods.cmd != self.primary || ev.mods.ctrl != self.ctrl {
                return false;
            }
        } else if ev.mods.ctrl != (self.primary || self.ctrl) || ev.mods.logo {
            return false;
        }
        event_key_name(ev).is_some_and(|name| chord_key_name(&name, self.shift) == self.key)
    }

    /// Row chip text: `Ctrl Shift Z` off macOS,
    /// `⌘⇧Z` on it (the pane's existing spelling).
    pub fn label(&self) -> String {
        self.label_on(platform())
    }

    fn label_on(&self, platform: KeyPlatform) -> String {
        let key = match self.key.as_str() {
            "enter" => "Enter".to_owned(),
            "escape" => "Esc".to_owned(),
            "tab" => "Tab".to_owned(),
            "backspace" => "Backspace".to_owned(),
            "delete" => "Delete".to_owned(),
            "up" => "↑".to_owned(),
            "down" => "↓".to_owned(),
            "left" => "←".to_owned(),
            "right" => "→".to_owned(),
            other if other.chars().count() == 1 => other.to_uppercase(),
            other => other.to_uppercase(),
        };
        if platform == KeyPlatform::Mac {
            let mut out = String::new();
            if self.primary {
                out.push('⌘');
            }
            if self.ctrl {
                out.push('⌃');
            }
            if self.alt {
                out.push('⌥');
            }
            if self.shift {
                out.push('⇧');
            }
            out.push_str(&key);
            out
        } else {
            let mut parts: Vec<&str> = Vec::new();
            if self.primary || self.ctrl {
                parts.push("Ctrl");
            }
            if self.alt {
                parts.push("Alt");
            }
            if self.shift {
                parts.push("Shift");
            }
            parts.push(&key);
            parts.join(" ")
        }
    }

    /// Separate caps in the palette's word spelling
    /// (v1 `chordCaps(commandChord(..))`, one cap per
    /// modifier): `Ctrl` for the primary (the palette
    /// swaps it to \u{2318} on macOS), literal Control
    /// as \u{2303} there so the two stay distinct,
    /// merged into `Ctrl` off macOS as in `label`.
    pub fn cap_parts(&self) -> Vec<String> {
        let mut parts: Vec<String> = Vec::new();
        if self.primary {
            parts.push("Ctrl".to_owned());
        }
        if self.ctrl && is_mac() {
            parts.push("\u{2303}".to_owned());
        } else if self.ctrl && !self.primary {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        parts.push(match self.key.as_str() {
            "enter" => "Enter".to_owned(),
            "escape" => "Esc".to_owned(),
            "tab" => "Tab".to_owned(),
            "backspace" => "Backspace".to_owned(),
            "delete" => "Delete".to_owned(),
            "up" => "\u{2191}".to_owned(),
            "down" => "\u{2193}".to_owned(),
            "left" => "\u{2190}".to_owned(),
            "right" => "\u{2192}".to_owned(),
            other => other.to_uppercase(),
        });
        parts
    }

    /// Key caps for hints (v1 `chordCaps`): macOS
    /// glyphs, as the seeded caps paint everywhere.
    pub fn caps(&self) -> String {
        let mut out = String::new();
        if self.primary {
            out.push('\u{2318}');
        }
        if self.ctrl {
            out.push('\u{2303}');
        }
        if self.alt {
            out.push('\u{2325}');
        }
        if self.shift {
            out.push('\u{21e7}');
        }
        out.push_str(match self.key.as_str() {
            "enter" => "\u{21b5}",
            "escape" => "\u{238b}",
            "tab" => "\u{21e5}",
            "backspace" => "\u{232b}",
            "delete" => "\u{2326}",
            "up" => "\u{2191}",
            "down" => "\u{2193}",
            "left" => "\u{2190}",
            "right" => "\u{2192}",
            other => return format!("{out}{}", other.to_uppercase()),
        });
        out
    }

    /// A bare printable chord would steal typing;
    /// dispatch yields it in editable surfaces and
    /// the recorder refuses it (v1 `validateChord`).
    pub fn bare_printable(&self) -> bool {
        !self.primary && !self.ctrl && !self.alt && self.key.chars().count() == 1
    }
}

/// The key name a Rune event carries, v1 spelling.
fn event_key_name(ev: &KeyEvent) -> Option<String> {
    Some(match &ev.key {
        Key::Text(text) => text.to_lowercase(),
        Key::Command(c) => c.to_string(),
        Key::Enter => "enter".to_owned(),
        Key::Escape => "escape".to_owned(),
        Key::Tab => "tab".to_owned(),
        Key::Backspace => "backspace".to_owned(),
        Key::Delete => "delete".to_owned(),
        Key::Left => "left".to_owned(),
        Key::Right => "right".to_owned(),
        Key::Up => "up".to_owned(),
        Key::Down => "down".to_owned(),
        Key::Home => "home".to_owned(),
        Key::End => "end".to_owned(),
        Key::PageUp => "pageup".to_owned(),
        Key::PageDown => "pagedown".to_owned(),
        Key::Function(n) => format!("f{n}"),
        _ => return None,
    })
}

/// Whether the press is a modifier alone (the
/// recorder keeps waiting, v1 `MODIFIER_KEYS`).
pub fn is_modifier_press(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Modifier { .. })
}

/// The chord a press records, or `None` for a
/// modifier press / a press the matcher could never
/// match (AltGr, the logo key off macOS), so
/// recording never saves a dead binding (v1
/// `chordFromEvent`).
pub fn chord_from_event(ev: &KeyEvent) -> Option<Chord> {
    chord_from_event_on(ev, platform())
}

fn chord_from_event_on(ev: &KeyEvent, platform: KeyPlatform) -> Option<Chord> {
    if is_modifier_press(ev) {
        return None;
    }
    let name = event_key_name(ev)?;
    if name.is_empty() {
        return None;
    }
    let chord = Chord {
        key: chord_key_name(&name, ev.mods.shift),
        primary: if platform == KeyPlatform::Mac {
            ev.mods.cmd
        } else {
            ev.mods.ctrl
        },
        ctrl: platform == KeyPlatform::Mac && ev.mods.ctrl,
        alt: ev.mods.alt,
        shift: ev.mods.shift,
    };
    chord.matches_on(ev, platform).then_some(chord)
}

/// Recorder verdict (v1 `validateChord`): a modifier
/// is required except for function keys; Alt alone
/// over a printable key warns (layout typing).
pub enum Verdict {
    /// Saveable as-is.
    Ok,
    /// Saveable after the warning is confirmed.
    Warn(String),
    /// Refused, with the row's error copy.
    Refuse(String),
}

/// Validate a recorded chord.
pub fn validate(chord: &Chord) -> Verdict {
    let function = chord
        .key
        .strip_prefix('f')
        .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)));
    if !chord.primary && !chord.ctrl && !chord.alt && !function {
        return Verdict::Refuse(if chord.key.chars().count() == 1 {
            format!(
                "That would stop “{}” from typing. Add a modifier, or use a function key.",
                chord.key.to_uppercase()
            )
        } else {
            "Add a modifier, or use a function key.".to_owned()
        });
    }
    if !chord.primary && !chord.ctrl && chord.alt && chord.key.chars().count() == 1 {
        return Verdict::Warn(format!(
            "Alt+{} types a character on some keyboard layouts. This binding would take that keystroke instead.",
            chord.key.to_uppercase()
        ));
    }
    Verdict::Ok
}

/// The built-in a chord collides with, if any (v1
/// `builtinCollision`).
pub fn builtin_collision(chord: &Chord) -> Option<&'static str> {
    BUILTINS
        .iter()
        .find(|(text, _)| parse_chord(text).is_some_and(|builtin| builtin.same(chord)))
        .map(|(_, label)| *label)
}

/// The person's bindings over the table: command id
/// to chord, or `None` for explicitly unbound.
/// Absent = shipped default (v1 `koko.keybindings`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings {
    custom: BTreeMap<&'static str, Option<Chord>>,
    /// Saved entries this table cannot act on, kept
    /// for the next save: usable bindings for
    /// commands this build does not know yet (v1
    /// `sanitizeBindings` keeps them so a newer
    /// default never overwrites a customization)
    /// and unusable entries verbatim (v1
    /// `droppedRaw`, so the typo the warning names
    /// is still in the file to fix). Binding or
    /// resetting that command, or resetting all, is
    /// what removes one.
    kept: BTreeMap<String, serde_json::Value>,
    /// Saved entries that did not parse, by id; the
    /// pane names them, defaults stay in use (v1
    /// `droppedBindings`). Dismissed per session;
    /// dismissing hides the warning, the entry
    /// itself stays in `kept`.
    pub dropped: Vec<String>,
}

impl Bindings {
    /// Fold the persisted `koko.keybindings` value:
    /// usable entries for this table keep, typos
    /// drop by name, and everything else is held in
    /// `kept` so saving another binding never
    /// erases it (v1 `sanitizeBindings` +
    /// `droppedRaw`).
    pub fn from_json(value: Option<&serde_json::Value>) -> Self {
        let mut out = Self::default();
        let Some(value) = value else { return out };
        let Some(obj) = value.as_object() else {
            out.dropped.push("koko.keybindings".to_owned());
            return out;
        };
        for (id, entry) in obj {
            let command = COMMANDS.iter().find(|c| c.id == id);
            match entry {
                serde_json::Value::Null => match command {
                    Some(command) => {
                        out.custom.insert(command.id, None);
                    }
                    None => {
                        out.kept.insert(id.clone(), serde_json::Value::Null);
                    }
                },
                serde_json::Value::String(text) => match parse_chord(text) {
                    Some(chord) => match command {
                        Some(command) => {
                            out.custom.insert(command.id, Some(chord));
                        }
                        // Kept in stored spelling, as v1
                        // `sanitizeBindings` formats it.
                        None => {
                            out.kept
                                .insert(id.clone(), serde_json::Value::String(chord.format()));
                        }
                    },
                    None => {
                        out.dropped.push(id.clone());
                        out.kept.insert(id.clone(), entry.clone());
                    }
                },
                _ => {
                    out.dropped.push(id.clone());
                    out.kept.insert(id.clone(), entry.clone());
                }
            }
        }
        out
    }

    /// The persisted shape: id to chord string/null.
    pub fn to_json(&self) -> serde_json::Value {
        let mut obj = serde_json::Map::new();
        // Kept entries first, this table's bindings
        // over them (v1 `persistBindings` spreads
        // `droppedRaw` under `bindings`).
        for (id, entry) in &self.kept {
            obj.insert(id.clone(), entry.clone());
        }
        for (id, chord) in &self.custom {
            obj.insert(
                (*id).to_owned(),
                chord.as_ref().map_or(serde_json::Value::Null, |chord| {
                    serde_json::Value::String(chord.format())
                }),
            );
        }
        serde_json::Value::Object(obj)
    }

    /// The chord in force for a command (v1
    /// `commandChord`): custom, else the shipped
    /// default for this platform.
    pub fn chord(&self, command: &Command) -> Option<Chord> {
        if let Some(custom) = self.custom.get(command.id) {
            return custom.clone();
        }
        let text = if is_mac() {
            Some(command.default_chord)
        } else {
            command.default_off_mac.or(Some(command.default_chord))
        };
        text.and_then(parse_chord)
    }

    /// Whether the person changed this command from
    /// its shipped default (v1 `isCustomized`).
    pub fn customized(&self, id: &str) -> bool {
        self.custom.contains_key(id)
    }

    /// Any customization (or dropped entry) at all:
    /// the Reset-all gate (v1 `anyCustom`).
    pub fn any_custom(&self) -> bool {
        !self.custom.is_empty() || !self.kept.is_empty()
    }

    /// Bind, or with `None` explicitly unbind (v1
    /// `setCommandBinding`).
    pub fn set(&mut self, id: &'static str, chord: Option<Chord>) {
        self.custom.insert(id, chord);
        self.kept.remove(id);
        self.dropped.retain(|dropped| dropped != id);
    }

    /// Forget one customization; the default returns
    /// (v1 `resetCommandBinding`).
    pub fn reset(&mut self, id: &str) {
        self.custom.remove(id);
        self.kept.remove(id);
        self.dropped.retain(|dropped| dropped != id);
    }

    /// Forget every customization (v1
    /// `resetAllBindings`).
    pub fn reset_all(&mut self) {
        self.custom.clear();
        self.kept.clear();
        self.dropped.clear();
    }

    /// Another command already holding this chord
    /// (v1 `conflictingCommand`).
    pub fn conflict(&self, id: &str, chord: &Chord) -> Option<&'static Command> {
        COMMANDS.iter().find(|command| {
            command.id != id && self.chord(command).is_some_and(|held| held.same(chord))
        })
    }

    /// Move a chord to `id`: the holder becomes
    /// unassigned (v1 `moveBinding`).
    pub fn move_to(&mut self, id: &'static str, chord: Chord) {
        if let Some(other) = self.conflict(id, &chord) {
            self.set(other.id, None);
        }
        self.set(id, Some(chord));
    }

    /// The command this press fires, if any. Custom
    /// bindings win over shipped defaults on the
    /// same chord (v1 `customChordClaim`): a binding
    /// made before a default existed keeps its chord.
    pub fn command_for(&self, ev: &KeyEvent) -> Option<&'static Command> {
        let hit = |command: &&Command| self.chord(command).is_some_and(|chord| chord.matches(ev));
        COMMANDS
            .iter()
            .find(|command| self.customized(command.id) && hit(command))
            .or_else(|| COMMANDS.iter().find(hit))
    }
}

#[cfg(test)]
mod tests {
    use rune::Mods;

    use super::*;

    fn ev(key: Key, mods: Mods) -> KeyEvent {
        KeyEvent { key, mods }
    }

    fn primary_shift() -> Mods {
        Mods {
            cmd: true,
            ctrl: !is_mac(),
            shift: true,
            ..Mods::NONE
        }
    }

    #[test]
    fn table_defaults_parse_and_are_unique() {
        let bindings = Bindings::default();
        for command in COMMANDS {
            let chord = bindings.chord(command).expect(command.id);
            assert_eq!(parse_chord(&chord.format()), Some(chord.clone()));
            assert_eq!(
                bindings.conflict(command.id, &chord),
                None,
                "{}",
                command.id
            );
        }
        assert_eq!(COMMANDS.len(), 48);
    }

    #[test]
    fn off_mac_defaults_differ_where_v1_says() {
        let parent = COMMANDS.iter().find(|c| c.id == "open-parent-thread");
        let parent = parent.expect("parent row");
        assert_eq!(parent.default_chord, "mod+up");
        assert_eq!(parent.default_off_mac, Some("alt+up"));
        let back = COMMANDS.iter().find(|c| c.id == "go-back").expect("back");
        assert_eq!(back.default_off_mac, Some("alt+left"));
    }

    #[test]
    fn match_is_exact_and_altgr_never_fires() {
        let chord = parse_chord("mod+shift+z").expect("chord");
        assert!(chord.matches(&ev(Key::Command('z'), primary_shift())));
        // Extra Alt is a different press.
        let mut mods = primary_shift();
        mods.alt = true;
        assert!(!chord.matches(&ev(Key::Command('z'), mods)));
        // AltGr text (Ctrl+Alt+@) types off macOS.
        let alt_q = parse_chord("mod+alt+q").expect("chord");
        let altgr = ev(
            Key::Text("@".to_owned()),
            Mods {
                cmd: true,
                ctrl: true,
                alt: true,
                ..Mods::NONE
            },
        );
        assert!(!alt_q.matches_on(&altgr, KeyPlatform::Windows));
    }

    #[test]
    fn custom_binding_replaces_default_and_unbinds() {
        let mut bindings = Bindings::default();
        let press = ev(Key::Command('z'), primary_shift());
        assert_eq!(
            bindings.command_for(&press).map(|c| c.id),
            Some("snooze-thread")
        );
        bindings.set("snooze-thread", None);
        assert_eq!(bindings.command_for(&press), None);
        bindings.set("snooze-thread", parse_chord("alt+s"));
        assert_eq!(bindings.command_for(&press), None);
        let alt_s = ev(
            Key::Text("s".to_owned()),
            Mods {
                alt: true,
                ..Mods::NONE
            },
        );
        assert_eq!(
            bindings.command_for(&alt_s).map(|c| c.id),
            Some("snooze-thread")
        );
        bindings.reset("snooze-thread");
        assert_eq!(
            bindings.command_for(&press).map(|c| c.id),
            Some("snooze-thread")
        );
    }

    #[test]
    fn custom_claim_beats_a_shipped_default() {
        // Bind new-chat onto search's shipped chord:
        // the custom claim wins the press.
        let mut bindings = Bindings::default();
        bindings.set("new-chat", parse_chord("mod+k"));
        let press = ev(
            Key::Command('k'),
            Mods {
                cmd: true,
                ctrl: !is_mac(),
                ..Mods::NONE
            },
        );
        assert_eq!(bindings.command_for(&press).map(|c| c.id), Some("new-chat"));
        // Move semantics: search becomes unassigned.
        bindings.move_to("new-chat", parse_chord("mod+k").expect("chord"));
        assert_eq!(
            bindings.chord(
                COMMANDS
                    .iter()
                    .find(|c| c.id == "open-search")
                    .expect("row")
            ),
            None
        );
    }

    #[test]
    fn recorder_validation_and_capture() {
        assert!(matches!(
            validate(&parse_chord("q").expect("chord")),
            Verdict::Refuse(_)
        ));
        assert!(matches!(
            validate(&parse_chord("f6").expect("chord")),
            Verdict::Ok
        ));
        assert!(matches!(
            validate(&parse_chord("alt+q").expect("chord")),
            Verdict::Warn(_)
        ));
        // r61: close tab is bindable, no built-in
        // shadow warning remains (v1 empty list).
        assert_eq!(
            builtin_collision(&parse_chord("mod+w").expect("chord")),
            None
        );
        // Capture: Ctrl+Shift+T off macOS records mod.
        let press = ev(
            Key::Command('t'),
            Mods {
                cmd: true,
                ctrl: true,
                shift: true,
                ..Mods::NONE
            },
        );
        assert_eq!(
            chord_from_event_on(&press, KeyPlatform::Windows).map(|c| c.format()),
            Some("mod+shift+t".to_owned())
        );
        // The logo key off macOS cannot be captured.
        let logo = ev(
            Key::Text("t".to_owned()),
            Mods {
                logo: true,
                ..Mods::NONE
            },
        );
        assert_eq!(chord_from_event_on(&logo, KeyPlatform::Windows), None);
    }

    #[test]
    fn persisted_shape_round_trips_and_drops_typos() {
        let saved = serde_json::json!({
            "new-chat": "alt+n",
            "open-search": null,
            "snooze-thread": "mod++",
            "future-command": "shift+mod+q",
        });
        let bindings = Bindings::from_json(Some(&saved));
        assert_eq!(bindings.dropped, vec!["snooze-thread".to_owned()]);
        assert!(bindings.customized("new-chat"));
        assert_eq!(
            bindings.chord(
                COMMANDS
                    .iter()
                    .find(|c| c.id == "open-search")
                    .expect("row")
            ),
            None
        );
        // r91: saving keeps what this table cannot
        // act on (v1 `sanitizeBindings` +
        // `droppedRaw`): the future command's binding
        // in stored spelling and the typo verbatim,
        // so neither a newer customization nor the
        // entry the warning names is erased.
        let saved_json = bindings.to_json();
        assert_eq!(saved_json["future-command"], "mod+shift+q");
        assert_eq!(saved_json["snooze-thread"], "mod++");
        let again = Bindings::from_json(Some(&saved_json));
        assert_eq!(again.custom, bindings.custom);
        assert_eq!(again.dropped, vec!["snooze-thread".to_owned()]);
        // Binding the typo's command removes its kept
        // entry; resetting all removes the rest.
        let mut fixed = again;
        fixed.set("snooze-thread", parse_chord("alt+z"));
        assert_eq!(fixed.to_json()["snooze-thread"], "alt+z");
        assert!(fixed.dropped.is_empty());
        fixed.reset_all();
        assert_eq!(fixed.to_json(), serde_json::json!({}));
        assert!(!fixed.any_custom());
    }
}
