//! Unified chat cards + output viewer (v1 `feac857`
//! "unify chat cards and output viewers", desktop half,
//! at `4dcaca7`): one card shell across transcript card
//! types — radius 12 (`CODE.radius`, was 10.4), a 1px
//! `borderLight` edge (was `border` / alpha-dimmed
//! hairlines / ink washes), `codeSurface` wells (was
//! `buttonSecondary` / ink fills), and one code header
//! bar (`codeBar`: min-height 38, gap 6, padding
//! 5/12/5/8, bottom hairline) for code, diff, math,
//! mermaid, svg and tool-output headers. Small chips
//! drop the pill radius (999/10 -> 6/7) and meta labels
//! read 12px secondary (was 11px at 45% muted); an open
//! disclosure's label steps up to full text ink.
//!
//! The viewer itself is v1 `transcript/OutputView.tsx`:
//! tool output and changed-file lists open out of the
//! transcript row into a searchable, numbered dialog —
//! header (title 15/600, "N lines · bytes"), find /
//! wrap / copy-all / expand / close, an optional find
//! bar (case-insensitive, count, prev/next, Enter steps
//! forward, Escape closes find only), and a bounded
//! 100-line window over the whole text so a line number
//! always stays with its wrapped text. While it is
//! open it owns the thread's Find shortcut (v1
//! `registerOutputFind`, `95c64dd`); closing hands the
//! shortcut back to the thread.
//!
//! Card types with no distinct Rune renderer yet, and
//! the markdown/bubble-owned surfaces, are listed in
//! `docs/chat-cards-r67.md` exactly.

use rune::{
    Align, Color, El, Icon, Key, KeyEvent, ScrollSpec, TextEdit, TextHighlight, col, el, icon,
    rich, row, text, text_input,
};

use crate::{State, Tokens, font, glyph, hue, label};

/// v1 `CODE.radius` at `4dcaca7`: every transcript card
/// shell (edited files, PR, pal consultation, page row,
/// media, details, dialogs) rounds at 12.
pub(crate) const CARD_RADIUS: f32 = 12.0;

/// v1 `CODE` text metrics: 13px mono at 21.125 leading.
pub(crate) const CODE_SIZE: f32 = 13.0;
pub(crate) const CODE_LINE: f32 = 21.125;

/// Lines mounted at once (v1 initial window + overscan
/// clamp): the rest of a long output is spacer height.
const WINDOW_LINES: usize = 100;
/// Overscan above the first visible line (v1
/// `onVisibleRange` pads the range by 16 each side).
const OVERSCAN: usize = 16;
/// Match cap (v1 `findMatches` default cap): the count
/// label reads "10000+" at the cap.
const HIT_CAP: usize = 10_000;

static SEARCH: Icon = glyph(
    "output-search",
    r##"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"##,
);
static WRAP: Icon = glyph(
    "output-wrap",
    r#"<path d="M4 6h13M4 11h16M4 16h10" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><path d="m17 13.5 3 2.5-3 2.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub(crate) static COPY_GLYPH: Icon = glyph(
    "output-copy",
    r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1"/><path d="M15.5 8.5v-2a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
pub(crate) static EXPAND_GLYPH: Icon = glyph(
    "output-expand",
    r#"<path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static X: Icon = glyph(
    "output-x",
    r#"<path d="m6 6 12 12M18 6 6 18" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static CHEV_U: Icon = glyph(
    "output-chev-u",
    r#"<path d="m5.5 14.5 6.5-6.5 6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CHEV_D: Icon = glyph(
    "output-chev-d",
    r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// v1 `codeBar(t)`: the one header bar over code, diff,
/// math, mermaid, svg and tool-output bodies.
pub(crate) fn code_bar(t: Tokens) -> El {
    row()
        .key("code-header")
        .items_center()
        .gap(6.0)
        .min_h(38.0)
        .pl(12.0)
        .pr(8.0)
        .py(5.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_light())
}

/// Line starts (byte offsets into the original text)
/// and the widest line in columns, tabs counting 4
/// (v1 `outputLines`). Offsets stay in the original
/// string: removing CRs first would move every search
/// result after the first Windows line ending. Empty
/// lines count once; a final line ending adds no line.
pub(crate) fn output_lines(text: &str) -> (Vec<usize>, usize) {
    let mut starts = vec![0];
    let mut columns = 0usize;
    let mut start = 0usize;
    while start < text.len() {
        let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
        let width: usize = text[start..end]
            .chars()
            .map(|ch| if ch == '\t' { 4 } else { 1 })
            .sum();
        columns = columns.max(width);
        start = end + 1;
        if start < text.len() {
            starts.push(start);
        }
    }
    (starts, columns)
}

/// One find match: its line, its occurrence index
/// within that line, and its byte range in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Hit {
    pub line: usize,
    pub occurrence: usize,
    pub start: usize,
    pub end: usize,
}

/// Case-insensitive plain matches (v1 `findMatches`
/// with regex/whole-word off), capped at [`HIT_CAP`],
/// each mapped to its line + in-line occurrence (v1
/// `outputHits`). Case folding is per-char lowercase;
/// a fold that changes byte length still maps back to
/// the original char's range.
pub(crate) fn output_hits(text: &str, starts: &[usize], query: &str) -> Vec<Hit> {
    if query.is_empty() {
        return Vec::new();
    }
    // Folded haystack + per-folded-byte original range.
    let mut folded = String::with_capacity(text.len());
    let mut origin: Vec<(usize, usize)> = Vec::with_capacity(text.len());
    for (at, ch) in text.char_indices() {
        for low in ch.to_lowercase() {
            folded.push(low);
            for _ in 0..low.len_utf8() {
                origin.push((at, at + ch.len_utf8()));
            }
        }
    }
    let needle: String = query.chars().flat_map(char::to_lowercase).collect();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut from = 0usize;
    let mut line = 0usize;
    let mut occurrence = 0usize;
    while hits.len() < HIT_CAP {
        let Some(rel) = folded[from..].find(&needle) else {
            break;
        };
        let at = from + rel;
        let (start, _) = origin[at];
        let (_, end) = origin[at + needle.len() - 1];
        while line + 1 < starts.len() && starts[line + 1] <= start {
            line += 1;
            occurrence = 0;
        }
        hits.push(Hit {
            line,
            occurrence,
            start,
            end,
        });
        occurrence += 1;
        from = at + needle.len();
    }
    hits
}

/// A byte count as people read it (v1 `formatBytes`:
/// `12 KB`, `1.4 MB`).
pub(crate) fn format_bytes(size: usize) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let units = ["KB", "MB", "GB", "TB"];
    #[expect(
        clippy::cast_precision_loss,
        reason = "byte counts format at one decimal; f64 is exact far past any output"
    )]
    let mut value = size as f64 / 1024.0;
    let mut unit = units[0];
    for next in &units[1..] {
        if value < 1023.5 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    let shown = if value >= 100.0 {
        format!("{value:.0}")
    } else {
        let one = format!("{value:.1}");
        one.strip_suffix(".0").map_or(one.clone(), str::to_owned)
    };
    format!("{shown} {unit}")
}

/// The mounted line window: [`WINDOW_LINES`] lines
/// anchored [`OVERSCAN`] above the scrolled-to line,
/// re-anchored so the active find line is inside it
/// (v1 range state + `scrollToItem` on the active hit).
pub(crate) fn line_window(
    total: usize,
    scroll_top: f32,
    active_line: Option<usize>,
) -> std::ops::Range<usize> {
    if total <= WINDOW_LINES {
        return 0..total;
    }
    let last_start = total - WINDOW_LINES;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scroll offset over line height, clamped to the line count below"
    )]
    let scrolled = (scroll_top.max(0.0) / CODE_LINE) as usize;
    let mut start = scrolled.saturating_sub(OVERSCAN).min(last_start);
    if let Some(active) = active_line
        && !(start..start + WINDOW_LINES).contains(&active)
    {
        start = active.saturating_sub(OVERSCAN).min(last_start);
    }
    start..start + WINDOW_LINES
}

/// The open output viewer (v1 `OutputView` state).
pub(crate) struct Viewer {
    title: String,
    text: String,
    starts: Vec<usize>,
    columns: usize,
    full: bool,
    wrap: bool,
    find_open: bool,
    find_query: TextEdit,
    find_focused: bool,
    selected: usize,
    scroll_top: f32,
    copied: bool,
}

impl Viewer {
    pub(crate) fn new(title: &str, text: String) -> Self {
        let (starts, columns) = output_lines(&text);
        Self {
            title: title.to_owned(),
            text,
            starts,
            columns,
            full: false,
            wrap: true,
            find_open: false,
            find_query: TextEdit::default(),
            find_focused: false,
            selected: 0,
            scroll_top: 0.0,
            copied: false,
        }
    }

    /// Claim Find (v1 `registerOutputFind` handler):
    /// open the find bar, or refocus it when already
    /// open. The thread's find bar never opens under it.
    pub(crate) fn claim_find(&mut self) {
        if !self.find_open {
            self.find_open = true;
            self.find_query = TextEdit::default();
            self.find_focused = false;
            self.selected = 0;
        }
    }

    pub(crate) fn find_open(&self) -> bool {
        self.find_open
    }

    pub(crate) fn close_find(&mut self) {
        self.find_open = false;
        self.find_focused = false;
    }

    fn hits(&self) -> Vec<Hit> {
        if self.find_open {
            output_hits(&self.text, &self.starts, &self.find_query.text)
        } else {
            Vec::new()
        }
    }

    /// Step the selected match (wrapping, v1 `step`);
    /// returns the line to reveal, if any.
    fn step(&mut self, by: isize) -> Option<usize> {
        let hits = self.hits();
        if hits.is_empty() {
            return None;
        }
        let index = self.selected.min(hits.len() - 1);
        #[expect(
            clippy::cast_possible_wrap,
            reason = "hit count is capped at 10000; the wrapped index lands in range"
        )]
        let next = (index as isize + by).rem_euclid(hits.len() as isize) as usize;
        self.selected = next;
        Some(hits[next].line)
    }

    /// The active match's line, if any (v1 `active`).
    fn active_line(&self) -> Option<usize> {
        let hits = self.hits();
        hits.get(self.selected.min(hits.len().saturating_sub(1)))
            .map(|hit| hit.line)
    }
}

/// Reveal a find line: scroll the list so the line sits
/// at the top (v1 `scrollToItem(line, 0)`); the window
/// re-anchors around it on the next paint.
fn reveal(viewer: &mut Viewer, line: usize, tx: &mut rune::Tx) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "line index over a capped output; f32 paint precision is enough"
    )]
    let top = line as f32 * CODE_LINE;
    viewer.scroll_top = top;
    tx.scroll_to_y("output-lines", top);
}

/// One header icon button (v1 `IconButton size=sm`):
/// 28px, radius 7; a lit toggle takes the accent
/// tint (`iconButton.activeBg`) and accent glyph
/// (`activeFg`), hover/press keeping the tint, as
/// the editor find option toggles paint. An unlit
/// button hovers/presses on the ghost washes
/// (ink 0.06 / 0.09).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool fields mirror v1"
)]
fn icon_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    active: bool,
    toggle: bool,
    disabled: bool,
    t: Tokens,
) -> El {
    let mut btn = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .disabled(disabled);
    // v1 IconButton `aria-pressed={active || undefined}`
    // on its toggles (find/wrap/expand); the copy
    // button's copied fill is not a pressed state.
    if toggle && active {
        btn = btn.checked(true);
    }
    // v1 `active` is the toggle state: accent tint
    // behind an accent glyph, and hover/press keep
    // that tint (`activeBg` in every state). The
    // copy button's copied fill is not `active` in
    // v1, so it keeps its plain wash.
    let lit_toggle = toggle && active;
    let tint = t.accent().alpha(if t.dark { 0.16 } else { 0.11 });
    let mut btn = btn.size(28.0, 28.0).radius(7.0).center();
    if !disabled {
        // v1 ghost hover/press ink 0.06 / 0.09; a lit
        // toggle holds its tint under both.
        let (hover, press) = if lit_toggle {
            (tint, tint)
        } else {
            (t.wash(0.06), t.wash(0.09))
        };
        btn = btn.hover(hover).press_fill(press);
    }
    // v1 IconButton lit glyph: hover or keyboard
    // focus lifts it to `text`, unless active or
    // disabled.
    let lights = crate::kit_glyph_lights(disabled, active, false);
    if lights {
        btn = btn.hover_group();
    }
    if lit_toggle {
        btn = btn.fill(tint);
    } else if active {
        btn = btn.fill(t.wash(0.08));
    }
    // v1 IconButton disabled fg is textTertiary, the
    // same dim the thread find bar's dead chevrons use.
    let ink = if disabled {
        t.dim(0.34)
    } else if lit_toggle {
        t.accent_fg()
    } else if active {
        t.text
    } else {
        t.dim(0.68)
    };
    let mut glyph = icon(glyph, 15.0).color(ink);
    if lights {
        glyph = glyph.group_color(t.text);
    }
    // v1 IconButton keyboard stop, dropped while
    // disabled (tabIndex -1, no ring).
    crate::kit_keyboard_stop(btn.child(glyph), t, !disabled, false)
}

/// The viewer overlay: scrim, panel (radius 12,
/// borderLight edge), header, optional find bar, and
/// the numbered line window on the code surface.
/// Backdrop press and Close dismiss; Escape is the
/// root key preview's nearer claim (find first).
pub(crate) fn overlay(s: &State, t: Tokens) -> Option<El> {
    let viewer = s.output_view.as_ref()?;
    let hits = viewer.hits();
    let index = viewer.selected.min(hits.len().saturating_sub(1));
    let active = hits.get(index).copied();
    let query = if viewer.find_open {
        viewer.find_query.text.clone()
    } else {
        String::new()
    };
    let gutter = 26.0 + {
        #[expect(
            clippy::cast_precision_loss,
            reason = "digit count of the line total, a handful at most"
        )]
        let digits = viewer.starts.len().to_string().len() as f32;
        digits * 8.0
    };
    let window = line_window(
        viewer.starts.len(),
        viewer.scroll_top,
        active.map(|hit| hit.line),
    );

    // Header: title, line/byte meta, the five actions.
    let mut header = row()
        .key("output-header")
        .h(48.0)
        .items_center()
        .gap(6.0)
        .pl(16.0)
        .pr(10.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_light())
        .child(
            label(&viewer.title, 15.0, 600.0, t.text)
                .font(font(15.0, 600.0).lh(20.0))
                .shrink()
                .truncate(),
        );
    // v1 hides the meta under a 460px panel; the
    // resting panel is 860 wide, the full one wider,
    // so it paints in both — the narrow-window case
    // truncates with the title instead.
    header = header.child(label(
        &format!(
            "  {} {} · {}",
            viewer.starts.len(),
            if viewer.starts.len() == 1 {
                "line"
            } else {
                "lines"
            },
            format_bytes(viewer.text.len())
        ),
        12.0,
        400.0,
        t.dim(0.68),
    ));
    header = header
        .child(el().grow(1.0))
        .child(
            icon_btn(
                "output-find",
                &SEARCH,
                "Find in text",
                viewer.find_open,
                true,
                false,
                t,
            )
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                if let Some(viewer) = &mut s.output_view {
                    if viewer.find_open {
                        viewer.close_find();
                    } else {
                        viewer.claim_find();
                        tx.focus("output-query", false);
                    }
                }
            }),
        )
        .child(
            icon_btn(
                "output-wrap",
                &WRAP,
                if viewer.wrap {
                    "Disable line wrap"
                } else {
                    "Wrap lines"
                },
                viewer.wrap,
                true,
                false,
                t,
            )
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                if let Some(viewer) = &mut s.output_view {
                    viewer.wrap = !viewer.wrap;
                    // v1 re-scrolls to the active match
                    // when wrap flips (its reveal effect
                    // depends on `wrap`): wrapped heights
                    // move the line, so place it again.
                    if let Some(line) = viewer.active_line() {
                        reveal(viewer, line, tx);
                    }
                }
            }),
        )
        .child(
            icon_btn(
                "output-copy",
                &COPY_GLYPH,
                if viewer.copied { "Copied" } else { "Copy all" },
                viewer.copied,
                false,
                false,
                t,
            )
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                if let Some(viewer) = &mut s.output_view {
                    tx.copy(viewer.text.clone());
                    viewer.copied = true;
                }
            }),
        )
        .child(
            icon_btn(
                "output-expand",
                &EXPAND_GLYPH,
                if viewer.full {
                    "Restore size"
                } else {
                    "Expand viewer"
                },
                viewer.full,
                true,
                false,
                t,
            )
            .on_press(|s: &mut State| {
                if let Some(viewer) = &mut s.output_view {
                    viewer.full = !viewer.full;
                }
            }),
        )
        .child(
            icon_btn("output-close", &X, "Close", false, false, false, t)
                .on_press(|s: &mut State| s.output_view = None),
        );

    let mut panel = col()
        .key("text-detail")
        .role("dialog")
        .label(viewer.title.clone())
        .w_full()
        .radius(CARD_RADIUS)
        .fill(t.content)
        .border(1.0, t.border_light())
        .shadow(8.0, 32.0, Color::BLACK.alpha(0.28))
        .clip_rounded(CARD_RADIUS)
        .on_background_press(|_: &mut State| {})
        .child(header);
    if !viewer.full {
        panel = panel.max_w(860.0);
    }

    // Find bar: query field, count, prev/next. Escape
    // in the field closes find only (v1 interceptKeys).
    if viewer.find_open {
        let edit = &viewer.find_query;
        let count = if query.is_empty() {
            String::new()
        } else if active.is_some() {
            format!(
                "{} of {}{}",
                index + 1,
                hits.len(),
                if hits.len() == HIT_CAP { "+" } else { "" }
            )
        } else {
            "No matches".to_owned()
        };
        // v1 TextField md: 28 high, radius 9, kit
        // field fill (light .04 / dark .06) at rest,
        // shell focus/hover states over it.
        let shell = crate::field_shell(
            t,
            t.wash(if t.dark { 0.06 } else { 0.04 }),
            viewer.find_focused,
            false,
        );
        let field = row()
            .grow(1.0)
            .shrink()
            .min_w(64.0)
            .h(28.0)
            .items_center()
            .px(10.0)
            .radius(9.0)
            .fill(shell.fill)
            .border(shell.edge_width, shell.edge)
            .hover_border(shell.hover_edge)
            .child(
                text_input(edit, font(13.0, 400.0).lh(16.0))
                    .single_line()
                    .key("output-query")
                    .label("Find in text")
                    .color(t.text)
                    .placeholder("Find in text", t.dim(0.42))
                    .on_edit(|s: &mut State| {
                        let viewer = s
                            .output_view
                            .get_or_insert_with(|| Viewer::new("", String::new()));
                        viewer.selected = 0;
                        &mut viewer.find_query
                    })
                    .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                        if let Some(viewer) = &mut s.output_view {
                            viewer.find_focused = focused;
                        }
                    })
                    .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                        if let Some(viewer) = &mut s.output_view
                            && let Some(line) = viewer.step(1)
                        {
                            reveal(viewer, line, tx);
                        }
                    })
                    .on_key_preview(|s: &mut State, ev: &KeyEvent, _tx: &mut rune::Tx| {
                        if ev.key == Key::Escape {
                            if let Some(viewer) = &mut s.output_view {
                                viewer.close_find();
                            }
                            true
                        } else {
                            false
                        }
                    })
                    .grow(1.0)
                    .shrink(),
            );
        panel = panel.child(
            row()
                .key("output-find-bar")
                .h(44.0)
                .items_center()
                .gap(8.0)
                .px(12.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], t.border_light())
                .child(field)
                .child(label(&count, 12.0, 400.0, t.dim(0.68)))
                .child(
                    icon_btn(
                        "output-find-prev",
                        &CHEV_U,
                        "Previous match",
                        false,
                        false,
                        active.is_none(),
                        t,
                    )
                    .on_press(|s: &mut State, tx: &mut rune::Tx| {
                        if let Some(viewer) = &mut s.output_view
                            && let Some(line) = viewer.step(-1)
                        {
                            reveal(viewer, line, tx);
                        }
                    }),
                )
                .child(
                    icon_btn(
                        "output-find-next",
                        &CHEV_D,
                        "Next match",
                        false,
                        false,
                        active.is_none(),
                        t,
                    )
                    .on_press(|s: &mut State, tx: &mut rune::Tx| {
                        if let Some(viewer) = &mut s.output_view
                            && let Some(line) = viewer.step(1)
                        {
                            reveal(viewer, line, tx);
                        }
                    }),
                ),
        );
    }

    // Body: the mounted window between two spacers, so
    // the scroll range is the whole output while at
    // most WINDOW_LINES rows exist. Wrapped lines can
    // outgrow the estimate; the spacer math is v1's
    // estimatedItemHeight, named in the lane doc.
    let mut lines = col().key("output-lines").w_full().py(10.0);
    if !viewer.wrap {
        // No-wrap width (v1): gutter + padding + the
        // widest line at the mono advance (0.6em), so
        // the list scrolls sideways instead of clipping.
        #[expect(
            clippy::cast_precision_loss,
            reason = "column count of one output line; f32 paint precision is enough"
        )]
        let wide = gutter + 32.0 + viewer.columns as f32 * CODE_SIZE * 0.6;
        lines = lines.min_w(wide);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "line counts over a capped output; f32 paint precision is enough"
    )]
    let (top_spacer, bottom_spacer) = (
        window.start as f32 * CODE_LINE,
        (viewer.starts.len() - window.end) as f32 * CODE_LINE,
    );
    if top_spacer > 0.0 {
        lines = lines.child(el().h(top_spacer));
    }
    for line in window {
        let offset = viewer.starts[line];
        let end = viewer
            .starts
            .get(line + 1)
            .copied()
            .unwrap_or(viewer.text.len());
        let content = viewer.text[offset..end]
            .strip_suffix('\n')
            .unwrap_or(&viewer.text[offset..end]);
        let content = content.strip_suffix('\r').unwrap_or(content);
        let on_active = active.is_some_and(|hit| hit.line == line);
        let mut body = rich(content.to_owned(), Vec::new())
            .font(font(CODE_SIZE, 400.0).mono().lh(CODE_LINE))
            .color(t.text)
            .selectable(true)
            .grow(1.0)
            .shrink();
        body = if viewer.wrap {
            body.wrap()
        } else {
            body.truncate()
        };
        if !query.is_empty() {
            // Wash every match on the line; the active
            // occurrence paints stronger (v1 highlight
            // query + activeIndex).
            let marks: Vec<TextHighlight> = hits
                .iter()
                .filter(|hit| hit.line == line)
                .map(|hit| {
                    let range = (hit.start - offset)..(hit.end - offset);
                    if on_active && active.is_some_and(|a| a.occurrence == hit.occurrence) {
                        TextHighlight::new(range, hue(0x00FF_9800).alpha(0.55))
                            .ring(hue(0x00E6_5100).alpha(0.9), 1.0)
                    } else {
                        TextHighlight::new(range, hue(0x00FF_D54F).alpha(0.38))
                    }
                })
                .collect();
            if !marks.is_empty() {
                body = body.text_highlights(marks);
            }
        }
        lines = lines.child(
            row()
                .key(format!("output-line-{line}"))
                .items_start()
                .gap(12.0)
                .pr(16.0)
                .min_h(CODE_LINE)
                .child(
                    text((line + 1).to_string())
                        .font(font(12.0, 400.0).mono().lh(CODE_LINE))
                        .color(if on_active { t.text } else { t.dim(0.45) })
                        .w(gutter)
                        .align(Align::End),
                )
                .child(body),
        );
    }
    if bottom_spacer > 0.0 {
        lines = lines.child(el().h(bottom_spacer));
    }
    let mut body = lines
        .scroll(ScrollSpec::default())
        .fill(t.code_bg)
        .on_scroll_offset_state(|s: &mut State, pos: rune::ScrollPos, _tx: &mut rune::Tx| {
            if let Some(viewer) = &mut s.output_view {
                viewer.scroll_top = pos.offset[1];
            }
        });
    body = if viewer.full {
        body.grow(1.0).min_h(80.0)
    } else {
        body.h(540.0).shrink().min_h(80.0)
    };
    panel = panel.child(body);

    Some(
        col()
            .key("output-view")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .padding(16.0)
            .fill(Color::BLACK.alpha(0.32))
            .on_background_press(|s: &mut State| s.output_view = None)
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gutter_counts_empty_lines_once_and_ignores_a_final_ending() {
        assert_eq!(output_lines("").0, vec![0]);
        assert_eq!(output_lines("ab\n\nc\n").0, vec![0, 3, 4]);
        let text = "a\n".repeat(32) + "b";
        assert_eq!(output_lines(&text).0[32], 64);
        assert_eq!(output_lines("\tfoo").1, 7);
    }

    #[test]
    fn search_jumps_to_the_right_line_and_occurrence() {
        let text = format!(
            "\u{1f603}\r\nneedle NEEDLE\r\n\r\n{}needle",
            "line\n".repeat(1000)
        );
        let (starts, _) = output_lines(&text);
        let hits = output_hits(&text, &starts, "needle");
        let placed: Vec<(usize, usize)> =
            hits.iter().map(|hit| (hit.line, hit.occurrence)).collect();
        assert_eq!(placed, vec![(1, 0), (1, 1), (1003, 0)]);
        assert!(output_hits(&text, &starts, "").is_empty());
        // Ranges slice the original text, CRs included.
        assert_eq!(&text[hits[0].start..hits[0].end], "needle");
        assert_eq!(&text[hits[1].start..hits[1].end], "NEEDLE");
    }

    #[test]
    fn long_output_mounts_a_bounded_window() {
        assert_eq!(line_window(10_000, 0.0, None), 0..100);
        // Scrolled to the tail: the last window, still 100.
        let tail = line_window(10_000, 9_999.0 * CODE_LINE, None);
        assert_eq!(tail, 9_900..10_000);
        // An active hit outside the window re-anchors it.
        let jumped = line_window(10_000, 0.0, Some(5_000));
        assert!(jumped.contains(&5_000));
        assert_eq!(jumped.len(), 100);
        assert_eq!(line_window(3, 0.0, None), 0..3);
    }

    #[test]
    fn find_steps_wrap_and_claim_opens_once() {
        let mut viewer = Viewer::new("Tool output", "first\nsecond\nthird\nsecond".into());
        assert!(!viewer.find_open);
        viewer.claim_find();
        viewer.claim_find();
        viewer.find_query = TextEdit::new("second");
        assert_eq!(viewer.step(1), Some(3));
        assert_eq!(viewer.step(1), Some(1));
        assert_eq!(viewer.step(-1), Some(3));
        // The wrap toggle re-reveals this line.
        assert_eq!(viewer.active_line(), Some(3));
        viewer.find_query = TextEdit::new("absent");
        assert_eq!(viewer.active_line(), None);
        // Closing drops the shell focus paint with the
        // bar; reopening starts unfocused until the
        // field takes focus again.
        viewer.find_focused = true;
        viewer.close_find();
        assert!(!viewer.find_open && !viewer.find_focused);
        viewer.claim_find();
        assert!(viewer.find_open && !viewer.find_focused);
    }

    #[test]
    fn byte_counts_read_like_v1() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(12 * 1024), "12 KB");
        assert_eq!(format_bytes(1_468_006), "1.4 MB");
        assert_eq!(format_bytes(200 * 1024 * 1024), "200 MB");
    }
}
