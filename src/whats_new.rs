//! What's new banner/dialog (v1 `a29d4c6` v0.5.2,
//! `platform/WhatsNew.tsx` + `platform/whatsNew.ts` +
//! `platform/releaseHistory.ts`): the one-time dialog
//! after an update — for 0.5.2, clone into a project,
//! Storage worktrees, sidebar worktree groups and
//! spoken dialog/card/action results (0.5.1 was Pals
//! taking a message at any time)
//! announcement — over the Gargantua banner artwork
//! (`platform/UpdateSurface.tsx` `ReleaseArtwork` /
//! `ArtworkClose`), plus Settings > About release
//! history. Notes are the bundled release history
//! (`assets/release-history.json`, v1's
//! `releaseHistory.json` verbatim, newest first), so
//! the dialog never touches the network.
//!
//! Decision (v1 `decideWhatsNew`): exactly one dialog
//! per version upgrade, none on first install ("no
//! prefs at all": recorded silently), an install
//! predating the feature counts as an upgrade, a
//! downgrade shows nothing and never lowers the
//! marker, a dev build shows the newest bundled notes
//! not newer than itself claimed against the dev
//! version. The seen version (`koko.whatsNew.
//! seenVersion`) is claimed when the dialog opens,
//! not when it closes; prefs are re-read from disk
//! before the claim, and unreadable/unwritable prefs
//! suppress the dialog. `KOKO_WHATS_NEW=force` shows
//! the newest bundled notes without claiming.
//! `recordFirstInstall` runs in setup, before
//! connecting; the launch decision runs 1200ms after
//! the shell is up, never over onboarding (v1
//! `WhatsNewSurface`).
//!
//! Owed, named: the update surface proper (rail badge,
//! announcement card, details dialog —
//! `platform/update.ts` state has no rune seam yet)
//! and the artwork scrim/logo radial
//! (banner + logo paint; the radial scrim SVG does
//! not). Settings > About's Koko row paints
//! `APP_VERSION` (r42), not the crate version.

use std::cmp::Ordering;
use std::sync::OnceLock;

use rune::{Color, El, Icon, ScrollSpec, col, el, icon, row};

use crate::gargantua::BannerKind;
use crate::gargantua_paint::banner_el;
use crate::settings::On;
use crate::{LOGO, State, Tokens, glyph, label};

static CLOSE: Icon = glyph(
    "whats-new-close-glyph",
    r#"<path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static ARROW_UP_RIGHT: Icon = glyph(
    "whats-new-arrow-up-right",
    r#"<path d="M7 17L17 7M9 7h8v8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static CHEVRON: Icon = glyph(
    "whats-new-chevron",
    r#"<path d="M6 9l6 6 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// v1 `SEEN_KEY`.
pub(crate) const SEEN_KEY: &str = "koko.whatsNew.seenVersion";
/// The running release (v1 `desktopVersion`): rune
/// tracks the v1 release it ports; bump with the pin.
pub(crate) const APP_VERSION: &str = "0.5.9";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReleaseLink {
    pub(crate) label: String,
    pub(crate) url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReleaseEntry {
    pub(crate) version: String,
    pub(crate) channel: String,
    pub(crate) date: Option<String>,
    pub(crate) summary: String,
    pub(crate) links: Vec<ReleaseLink>,
}

/// Every bundled release, newest first (v1
/// `RELEASE_HISTORY`).
pub(crate) fn history() -> &'static [ReleaseEntry] {
    static HISTORY: OnceLock<Vec<ReleaseEntry>> = OnceLock::new();
    HISTORY.get_or_init(|| parse_history(include_str!("../assets/release-history.json")))
}

/// Parse the bundled history document (no serde
/// derive in this crate; tolerant field reads).
fn parse_history(text: &str) -> Vec<ReleaseEntry> {
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let text_of = |value: Option<&serde_json::Value>| {
        value
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    doc.as_array()
        .map(|entries| {
            entries
                .iter()
                .map(|entry| ReleaseEntry {
                    version: text_of(entry.get("version")),
                    channel: text_of(entry.get("channel")),
                    date: entry
                        .get("date")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned),
                    summary: text_of(entry.get("summary")),
                    links: entry
                        .get("links")
                        .and_then(serde_json::Value::as_array)
                        .map(|links| {
                            links
                                .iter()
                                .map(|link| ReleaseLink {
                                    label: text_of(link.get("label")),
                                    url: text_of(link.get("url")),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Semver precedence (v1 `shell/platform.ts`
/// `compareVersions`): `0.21.0-dev.2` sorts after
/// `0.20.x` and before `0.21.0`; numeric prerelease
/// identifiers compare as numbers and sort before
/// alphanumeric; build metadata is ignored. `None`
/// when either side is unparseable (v1 throws).
pub(crate) fn compare_versions(a: &str, b: &str) -> Option<Ordering> {
    fn parts(value: &str) -> Option<([u64; 3], Vec<&str>)> {
        let value = value.trim().strip_prefix('v').unwrap_or(value.trim());
        let (core, rest) = match value.split_once('-') {
            Some((core, rest)) => (core, Some(rest)),
            None => (value, None),
        };
        let core = core.split('+').next()?;
        let mut nums = [0_u64; 3];
        let mut split = core.split('.');
        for slot in &mut nums {
            *slot = split.next()?.parse().ok()?;
        }
        if split.next().is_some() {
            return None;
        }
        let pre = rest.map_or_else(Vec::new, |rest| {
            rest.split('+')
                .next()
                .unwrap_or_default()
                .split('.')
                .collect()
        });
        if pre.iter().any(|id| id.is_empty()) {
            return None;
        }
        Some((nums, pre))
    }
    let (left_core, left_pre) = parts(a)?;
    let (right_core, right_pre) = parts(b)?;
    if left_core != right_core {
        return Some(left_core.cmp(&right_core));
    }
    // A release is newer than any of its prereleases.
    if left_pre.is_empty() || right_pre.is_empty() {
        return Some(right_pre.len().cmp(&left_pre.len()));
    }
    for (x, y) in left_pre.iter().zip(&right_pre) {
        if x == y {
            continue;
        }
        let (x_num, y_num) = (x.parse::<u64>(), y.parse::<u64>());
        return Some(match (x_num, y_num) {
            (Ok(xn), Ok(yn)) => xn.cmp(&yn),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.cmp(y),
        });
    }
    Some(left_pre.len().cmp(&right_pre.len()))
}

/// The notes to show for a running version (v1
/// `releaseEntryFor`): its own entry, or for a dev
/// build the newest entry not newer than it.
pub(crate) fn entry_for<'a>(
    version: &str,
    history: &'a [ReleaseEntry],
) -> Option<&'a ReleaseEntry> {
    let mut best: Option<&ReleaseEntry> = None;
    for entry in history {
        match compare_versions(&entry.version, version) {
            Some(Ordering::Greater) | None => continue,
            _ => {}
        }
        let better = best.is_none_or(|held| {
            compare_versions(&entry.version, &held.version) == Some(Ordering::Greater)
        });
        if better {
            best = Some(entry);
        }
    }
    best
}

/// `2026-12-26` -> `Dec 26, 2026` (v1
/// `formatReleaseDate`, UTC so the date never shifts).
pub(crate) fn format_release_date(date: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut split = date.split('-');
    let (Some(year), Some(month), Some(day)) = (split.next(), split.next(), split.next()) else {
        return date.to_owned();
    };
    let (Ok(month), Ok(day)) = (month.parse::<usize>(), day.parse::<u32>()) else {
        return date.to_owned();
    };
    match MONTHS.get(month.wrapping_sub(1)) {
        Some(name) if (1..=31).contains(&day) => format!("{name} {day}, {year}"),
        _ => date.to_owned(),
    }
}

/// Eyebrow copy (v1 `whatsNewEyebrow`).
pub(crate) fn eyebrow(entry: &ReleaseEntry) -> String {
    match &entry.date {
        Some(date) => format!(
            "What\u{2019}s new \u{b7} v{} \u{b7} {}",
            entry.version,
            format_release_date(date)
        ),
        None => format!("What\u{2019}s new \u{b7} v{}", entry.version),
    }
}

/// One launch decision (v1 `WhatsNewDecision`):
/// `Show` claims the running version as the dialog
/// opens; `Record` stores silently; `Quiet` stores
/// nothing.
#[derive(Debug, PartialEq)]
pub(crate) enum Decision<'a> {
    Show(&'a ReleaseEntry),
    Record(String),
    Quiet,
}

/// Decide for one launch (v1 `decideWhatsNew`). Pure
/// apart from the injected prefs document: `None`
/// prefs = unreadable (never show).
pub(crate) fn decide<'a>(
    current: &str,
    prefs: Option<&serde_json::Value>,
    history: &'a [ReleaseEntry],
) -> Decision<'a> {
    if compare_versions(current, current).is_none() {
        return Decision::Quiet;
    }
    let Some(prefs) = prefs.filter(|doc| doc.is_object()) else {
        return Decision::Quiet;
    };
    let seen = prefs.get(SEEN_KEY).and_then(serde_json::Value::as_str);
    if let Some(seen) = seen {
        match compare_versions(current, seen) {
            Some(Ordering::Greater) => {}
            _ => return Decision::Quiet,
        }
    } else if prefs.as_object().is_some_and(serde_json::Map::is_empty) {
        // First install: no dialog, this version is
        // the baseline.
        return Decision::Record(current.to_owned());
    }
    let Some(entry) = entry_for(current, history) else {
        return Decision::Record(current.to_owned());
    };
    // Notes no newer than what was already shown (a
    // dev build between releases): record, stay quiet.
    if let Some(seen) = seen
        && compare_versions(&entry.version, seen) != Some(Ordering::Greater)
    {
        return Decision::Record(current.to_owned());
    }
    Decision::Show(entry)
}

/// Dialog state: the open entry's version, whether
/// the launch decision has run, and when it is due
/// (poll clock seconds; v1's 1200ms beat).
#[derive(Debug, Default)]
pub(crate) struct WhatsNew {
    pub(crate) open: Option<String>,
    settled: bool,
    due: Option<f64>,
    /// Banner breathing clock while open.
    elapsed: f32,
}

impl WhatsNew {
    /// Seeded scene: newest bundled notes open, no
    /// claim (v1 `KOKO_WHATS_NEW=force` paint).
    pub(crate) fn seeded() -> Self {
        Self {
            open: history().first().map(|entry| entry.version.clone()),
            settled: true,
            due: None,
            elapsed: 0.0,
        }
    }

    pub(crate) fn dismiss(&mut self) {
        self.open = None;
    }

    /// Arm the launch decision (live setup): due
    /// 1200ms after the first poll clock, held while
    /// onboarding is up.
    pub(crate) fn arm(&mut self) {
        if !self.settled {
            self.due = Some(f64::NAN);
        }
    }

    /// Poll tick: run the decision once due and the
    /// shell is up (never over onboarding). Returns
    /// whether paint changed / polling must continue.
    pub(crate) fn tick(&mut self, now: f64, onboarding: On, dt: f32) -> bool {
        if self.open.is_some() {
            self.elapsed += dt;
            return true;
        }
        let Some(due) = self.due else {
            return false;
        };
        if due.is_nan() {
            self.due = Some(now + 1.2);
            return true;
        }
        if now < due || onboarding == On::Yes {
            return true;
        }
        self.due = None;
        self.maybe_show();
        true
    }

    fn maybe_show(&mut self) {
        if self.settled {
            return;
        }
        self.settled = true;
        if forced() {
            self.open = history().first().map(|entry| entry.version.clone());
            return;
        }
        let prefs = read_prefs();
        match decide(APP_VERSION, prefs.as_ref(), history()) {
            Decision::Show(entry) => {
                // Claim on open; a claim that cannot be
                // kept suppresses the dialog (v1).
                if write_seen(APP_VERSION).is_ok() {
                    self.open = Some(entry.version.clone());
                }
            }
            Decision::Record(version) => {
                let _ = write_seen(&version);
            }
            Decision::Quiet => {}
        }
    }
}

fn forced() -> bool {
    std::env::var_os("KOKO_WHATS_NEW").is_some_and(|value| value == "force")
}

/// Prefs file: rune's device prefs beside the data
/// dir (v1 `platform/prefs.ts` app.json equivalent).
fn prefs_path() -> Option<std::path::PathBuf> {
    crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("device-prefs.json"))
}

/// Re-read prefs from disk (v1 `reloadPrefs`):
/// missing file = empty prefs; existing but
/// unreadable/unparseable = `None` (never show).
fn read_prefs() -> Option<serde_json::Value> {
    let path = prefs_path()?;
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .ok()
            .filter(serde_json::Value::is_object),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(serde_json::json!({})),
        Err(_) => None,
    }
}

/// Write the seen marker, preserving sibling keys;
/// temp file + rename (v1 `writePref`).
fn write_seen(version: &str) -> Result<(), String> {
    let path = prefs_path().ok_or("no app data directory")?;
    let mut doc = read_prefs().ok_or("prefs unreadable")?;
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(
            SEEN_KEY.to_owned(),
            serde_json::Value::String(version.to_owned()),
        );
    }
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// Run before connecting (v1 `recordFirstInstall`):
/// a brand-new profile records the version silently,
/// so a device ID created during startup cannot make
/// it look like a pre-existing install. Existing
/// profiles still claim only when the dialog opens.
pub(crate) fn record_first_install(state: &mut WhatsNew) {
    if forced() {
        return;
    }
    if let Some(prefs) = read_prefs()
        && prefs.as_object().is_some_and(serde_json::Map::is_empty)
        && compare_versions(APP_VERSION, APP_VERSION).is_some()
    {
        let _ = write_seen(APP_VERSION);
    }
    state.settled = false;
}

/// Release notes body (v1 `ReleaseNotes`): summary
/// paragraphs + link rows opening in the browser.
fn notes_el(entry: &ReleaseEntry, prefix: &str, t: Tokens) -> El {
    let mut body = col().gap(10.0);
    for paragraph in entry.summary.split("\n\n") {
        body = body.child(label(paragraph, 14.0, 400.0, t.text).wrap());
    }
    if !entry.links.is_empty() {
        let mut links = col().mt(4.0);
        for (index, link) in entry.links.iter().enumerate() {
            let url = link.url.clone();
            links = links.child(
                row()
                    .key(format!("{prefix}-link-{index}"))
                    .role("button")
                    .label(link.label.clone())
                    .items_center()
                    .gap(6.0)
                    .py(5.0)
                    .radius(6.0)
                    .hover(t.wash(0.05))
                    .child(
                        label(&link.label, 13.0, 400.0, t.text)
                            .wrap()
                            .grow(1.0)
                            .min_w(0.0),
                    )
                    .child(icon(&ARROW_UP_RIGHT, 13.0).color(t.dim(0.45)))
                    .on_press(move |s: &mut State| {
                        s.features.open_url_pending = Some(url.clone());
                    }),
            );
        }
        body = body.child(links);
    }
    body
}

/// Artwork banner (v1 `ReleaseArtwork`, dialog size):
/// Gargantua banner in a rimmed void card, logo over.
fn artwork_el(elapsed: f32, t: Tokens) -> El {
    // Dialog 576 wide; artwork inset 12 each side,
    // height clamp(80, 20vh, 176) at the 820 seeded
    // window = 164.
    let (width, height) = (576.0 - 24.0, 164.0);
    let logo_color = if t.dark {
        Color::WHITE
    } else {
        Color::srgb(0x0014_1414)
    };
    col()
        .key("release-artwork")
        .mx(12.0)
        .mt(12.0)
        .size(width, height)
        .radius(16.0)
        .clip_rounded(16.0)
        .child(banner_el(
            "whats-new-banner",
            t,
            width,
            height,
            BannerKind::Regular,
            elapsed,
            0.0,
        ))
        .child(
            col()
                .center()
                .items_center()
                .size(width, height)
                .child(icon(&LOGO, 68.0).color(logo_color))
                .absolute(0.0, 0.0),
        )
}

/// Round close over the artwork (v1 `ArtworkClose`).
fn artwork_close(t: Tokens) -> El {
    let (ink, fill) = if t.dark {
        (Color::WHITE, Color::WHITE.alpha(0.12))
    } else {
        (Color::srgb(0x0014_1414), Color::BLACK.alpha(0.08))
    };
    el().key("whats-new-close")
        .role("button")
        .label("Close what\u{2019}s new")
        .size(32.0, 32.0)
        .radius(16.0)
        .center()
        .fill(fill)
        .hover(fill.alpha(0.2))
        .child(icon(&CLOSE, 16.0).color(ink))
        .on_press(|s: &mut State| s.whats_new.dismiss())
        .absolute(576.0 - 20.0 - 32.0, 20.0)
}

fn dialog_button(key: &str, text: &str, primary: On, t: Tokens, press: fn(&mut State)) -> El {
    let primary = primary == On::Yes;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(36.0)
        .items_center()
        .px(16.0)
        .radius(10.0)
        .fill(if primary { t.text } else { Color::TRANSPARENT })
        .hover(t.wash(0.07))
        .child(label(
            text,
            14.0,
            500.0,
            if primary { t.content } else { t.text },
        ))
        .on_press(press)
}

/// The dialog (v1 `WhatsNewDialog`): 576 wide, radius
/// 24, artwork, eyebrow + title, scrolling notes,
/// Release history / Done footer. Escape and scrim
/// press dismiss (v1 shared Dialog).
pub(crate) fn overlay(s: &State, t: Tokens) -> Option<El> {
    let version = s.whats_new.open.as_ref()?;
    if s.rest.onboard.is_some() {
        return None;
    }
    let entry = history().iter().find(|entry| &entry.version == version)?;
    let dialog = col()
        .key("whats-new")
        .w(576.0)
        .radius(24.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .clip_rounded(24.0)
        .child(artwork_el(s.whats_new.elapsed, t))
        .child(artwork_close(t))
        .child(
            col()
                .gap(8.0)
                .px(24.0)
                .pt(20.0)
                .pb(12.0)
                .child(label(&eyebrow(entry), 12.0, 500.0, t.muted(1.0)))
                .child(label(
                    &format!("Koko {} is here", entry.version),
                    20.0,
                    500.0,
                    t.text,
                )),
        )
        .child(
            col()
                .key("whats-new-notes")
                .px(24.0)
                .pb(16.0)
                .max_h(380.0)
                .child(notes_el(entry, "whats-new", t))
                .scroll(ScrollSpec::default()),
        )
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(24.0)
                .pt(8.0)
                .pb(20.0)
                .child(dialog_button(
                    "whats-new-history",
                    "Release history",
                    On::No,
                    t,
                    |s: &mut State| {
                        s.whats_new.dismiss();
                        s.settings.open = true;
                        s.settings.tab = crate::settings::ABOUT_TAB;
                    },
                ))
                .child(el().grow(1.0))
                .child(dialog_button("whats-new-done", "Done", On::Yes, t, |s| {
                    s.whats_new.dismiss();
                })),
        );
    Some(
        col()
            .key("whats-new-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .on_background_press(|s: &mut State| s.whats_new.dismiss())
            .child(dialog.on_background_press(|_: &mut State| {}))
            .absolute(0.0, 0.0),
    )
}

/// Settings > About release history rows (v1
/// `ReleaseHistorySection`): every bundled release,
/// newest first, notes on demand; the running
/// version is marked Current, not expanded.
pub(crate) fn history_rows(open: Option<&str>, t: Tokens) -> Vec<El> {
    history()
        .iter()
        .map(|entry| {
            let is_open = open == Some(entry.version.as_str());
            let version = entry.version.clone();
            let mut head = row()
                .key(format!("release-history-{}", entry.version))
                .role("button")
                .label(format!("Koko {}", entry.version))
                .items_center()
                .gap(10.0)
                .px(18.0)
                .py(14.0)
                .hover(t.wash(0.04))
                .child(label(
                    &format!("Koko {}", entry.version),
                    14.0,
                    500.0,
                    t.text,
                ));
            if entry.version == APP_VERSION {
                head = head.child(label("Current", 12.0, 500.0, t.muted(1.0)));
            }
            head = head.child(el().grow(1.0));
            if let Some(date) = &entry.date {
                head = head.child(label(&format_release_date(date), 13.0, 400.0, t.dim(0.65)));
            }
            head = head
                .child(icon(&CHEVRON, 14.0).color(t.dim(0.65)))
                .on_press(move |s: &mut State| {
                    s.settings.release_open =
                        if s.settings.release_open.as_deref() == Some(version.as_str()) {
                            None
                        } else {
                            Some(version.clone())
                        };
                });
            let mut card = col().child(head);
            if is_open {
                card = card.child(col().px(18.0).pb(18.0).child(notes_el(
                    entry,
                    &format!("release-history-{}", entry.version),
                    t,
                )));
            }
            card
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(version: &str) -> ReleaseEntry {
        ReleaseEntry {
            version: version.to_owned(),
            channel: "Stable".to_owned(),
            date: None,
            summary: format!("Notes for {version}"),
            links: Vec::new(),
        }
    }

    fn hist() -> Vec<ReleaseEntry> {
        vec![entry("0.3.0"), entry("0.2.0"), entry("0.1.0")]
    }

    fn prefs(doc: serde_json::Value) -> Option<serde_json::Value> {
        Some(doc)
    }

    #[test]
    fn decide_matches_v1_cases() {
        let h = hist();
        // First install records, shows nothing.
        assert_eq!(
            decide("0.2.0", prefs(serde_json::json!({})).as_ref(), &h),
            Decision::Record("0.2.0".to_owned())
        );
        // Predating the feature counts as an upgrade.
        assert!(matches!(
            decide(
                "0.2.0",
                prefs(serde_json::json!({"koko.update.dismissed-version": "0.1.0"})).as_ref(),
                &h
            ),
            Decision::Show(e) if e.version == "0.2.0"
        ));
        // Upgrade shows once; same/downgrade quiet.
        assert!(matches!(
            decide(
                "0.2.0",
                prefs(serde_json::json!({SEEN_KEY: "0.1.0"})).as_ref(),
                &h
            ),
            Decision::Show(e) if e.version == "0.2.0"
        ));
        for (current, seen) in [("0.2.0", "0.2.0"), ("0.1.0", "0.2.0")] {
            assert_eq!(
                decide(
                    current,
                    prefs(serde_json::json!({SEEN_KEY: seen})).as_ref(),
                    &h
                ),
                Decision::Quiet
            );
        }
        // Dev build: last stable notes; later dev does
        // not repeat; stable after dev still shows.
        assert!(matches!(
            decide(
                "0.3.0-dev.2",
                prefs(serde_json::json!({SEEN_KEY: "0.1.0"})).as_ref(),
                &h
            ),
            Decision::Show(e) if e.version == "0.2.0"
        ));
        assert_eq!(
            decide(
                "0.3.0-dev.5",
                prefs(serde_json::json!({SEEN_KEY: "0.3.0-dev.2"})).as_ref(),
                &h
            ),
            Decision::Record("0.3.0-dev.5".to_owned())
        );
        assert!(matches!(
            decide(
                "0.3.0",
                prefs(serde_json::json!({SEEN_KEY: "0.3.0-dev.5"})).as_ref(),
                &h
            ),
            Decision::Show(e) if e.version == "0.3.0"
        ));
        // No bundled notes: record silently.
        assert_eq!(
            decide(
                "0.0.1",
                prefs(serde_json::json!({"koko.starPrompt.dismissed": true})).as_ref(),
                &h
            ),
            Decision::Record("0.0.1".to_owned())
        );
        // Unreadable prefs / unparseable version: quiet.
        assert_eq!(decide("0.2.0", None, &h), Decision::Quiet);
        assert_eq!(
            decide(
                "dev",
                prefs(serde_json::json!({SEEN_KEY: "0.1.0"})).as_ref(),
                &h
            ),
            Decision::Quiet
        );
    }

    #[test]
    fn compare_versions_semver_precedence() {
        assert_eq!(
            compare_versions("0.21.0-dev.2", "0.20.9"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions("0.21.0-dev.2", "0.21.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions("0.21.0-dev.10", "0.21.0-dev.9"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions("v0.5.0+build", "0.5.0"),
            Some(Ordering::Equal)
        );
        assert_eq!(compare_versions("dev", "0.5.0"), None);
    }

    #[test]
    fn bundled_history_is_latest_release_first() {
        let h = history();
        assert_eq!(h.first().map(|e| e.version.as_str()), Some(APP_VERSION));
        let first = &h[0];
        assert!(
            first
                .summary
                .starts_with("Drop files anywhere on a thread or new chat")
        );
        assert_eq!(
            eyebrow(first),
            "What\u{2019}s new \u{b7} v0.5.9 \u{b7} Jan 2, 2027"
        );
        // 0.5.8 stays in history, second; an upgrade
        // from it shows the 0.5.9 notes exactly once.
        assert_eq!(h.get(1).map(|e| e.version.as_str()), Some("0.5.8"));
        assert!(
            h[1].summary
                .starts_with("Projects settings and chat cards get a fresh pass")
        );
        let prefs = serde_json::json!({ SEEN_KEY: "0.5.8" });
        assert!(matches!(
            decide(APP_VERSION, Some(&prefs), h),
            Decision::Show(entry) if entry.version == "0.5.9"
        ));
        assert_eq!(format_release_date("2026-01-05"), "Jan 5, 2026");
        assert_eq!(format_release_date("junk"), "junk");
    }
}
