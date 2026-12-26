//! OS system notifications + single-instance identity
//! (round4 owed: "OS system notification while unfocused
//! (no Rune substrate)" and "single-instance forwarding").
//! The substrate exists at the Rune pin: `rune-notify`
//! (Windows toasts under an AppUserModelID, Linux
//! org.freedesktop.Notifications, macOS UNUserNotification-
//! Center) and `rune::single_instance`/`App::on_open_url`
//! (a later launch's `koko://` links reach the running
//! process, which comes forward). Recorded from v1
//! `62b5248`: `native/notifications.ts` (identity, body
//! clip/clean, group replaces per thread/PR) and
//! `pulls/follow.ts` `announce` (toast always, system
//! notification only while the window is not focused,
//! same `notifications` master setting; click opens the
//! pull request).
//!
//! Identity is this app's own, never v1's: shipped builds
//! post as `dev.koko.rune` / "Koko Rune" with `koko`
//! activation (a toast click left in the notification
//! center relaunches/forwards as `koko://notification/…`,
//! parsed by `click_from_url`); dev builds take the
//! suffixed `dev.koko.rune.dev` / "Koko Rune (dev)" with
//! no activation scheme, so a dev run never recreates the
//! shipped registration or steals the `koko://` handler
//! (v1 `notificationIdentity`, same reasoning).

use std::sync::Mutex;

/// Shipped identity (AppUserModelID / desktop-entry id).
pub const APP_ID: &str = "dev.koko.rune";
/// Dev identity: side-by-side with the shipped app.
pub const DEV_APP_ID: &str = "dev.koko.rune.dev";

/// One announcement: the in-app notice line always paints;
/// the OS fields post only while unfocused (v1 announce).
/// A plain notice (empty `id`) never posts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announce {
    /// In-app notice-pill text.
    pub notice: String,
    /// Notification id; empty = in-app only.
    pub id: String,
    /// Toast title.
    pub title: String,
    /// Toast body.
    pub body: String,
    /// Replacement group: a newer post for the same group
    /// replaces the older one (v1 group/tag).
    pub group: String,
}

impl Announce {
    /// In-app-only notice (migrate settle etc.).
    pub fn plain(notice: String) -> Self {
        Self {
            notice,
            id: String::new(),
            title: String::new(),
            body: String::new(),
            group: String::new(),
        }
    }

    /// Whether this announcement may post to the OS.
    pub fn posts(&self) -> bool {
        !self.id.is_empty()
    }
}

/// The identity this process runs under: shipped payload
/// builds own `dev.koko.rune`, dev builds the suffixed id.
pub fn app_id() -> &'static str {
    if crate::bundle::shipped() {
        APP_ID
    } else {
        DEV_APP_ID
    }
}

/// Register the notification identity before any window
/// opens (taskbar grouping + toast name). Shipped builds
/// also name the `koko` activation scheme; the scheme key
/// itself is the one `bundle::register_protocol` writes.
/// Registration failure is named on stderr, never fatal:
/// the in-app notice still paints.
pub fn register() {
    let mut identity = if crate::bundle::shipped() {
        rune_notify::Identity::new(APP_ID, "Koko Rune").activation("koko")
    } else {
        rune_notify::Identity::new(DEV_APP_ID, "Koko Rune (dev)")
    };
    if cfg!(target_os = "linux") {
        identity = identity.icon_name(app_id());
    }
    if let Err(reason) = rune_notify::register(&identity) {
        eprintln!("notifications: identity registration failed: {reason}");
    }
    // Clicks queue here; the poll loop drains them into
    // state (the handler may run on a platform thread).
    rune_notify::on_click(|click| {
        if let Ok(mut queue) = CLICKS.lock() {
            queue.push(click.id);
        }
    });
}

static CLICKS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Notification ids clicked since the last drain.
pub fn take_clicks() -> Vec<String> {
    CLICKS
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

/// Queue a click that arrived as an activation link
/// (`koko://notification/…` from a toast left in the
/// notification center). `true` when the link was one.
pub fn click_from_url(url: &str) -> bool {
    match rune_notify::click_from_url(url) {
        Some(click) => {
            if let Ok(mut queue) = CLICKS.lock() {
                queue.push(click.id);
            }
            true
        }
        None => false,
    }
}

/// v1 `clean`: control characters other than newline/tab
/// have no place in a notification.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect()
}

/// v1 `clip`: cut to `limit` chars, ellipsis included.
fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// What the OS is asked to post (v1 `hostPayload`):
/// title whitespace-collapsed + clipped to 120, body
/// clipped to 600. Plain text everywhere; rune-notify's
/// Linux backend escapes markup itself.
pub fn payload(announce: &Announce) -> (String, String) {
    let title = clip(
        &clean(&announce.title)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        120,
    );
    (title, clip(clean(&announce.body).trim(), 600))
}

/// Post while unfocused (caller gates focus + master
/// setting, v1 announce). Permission is asked first when
/// undetermined (macOS); the post then rides the answer
/// only if still wanted — the caller re-checks nothing,
/// matching v1's request-then-post. Returns whether a
/// post was handed to the OS now.
pub fn post(announce: &Announce) -> bool {
    if !announce.posts() || !rune_notify::available() {
        return false;
    }
    let (title, body) = payload(announce);
    let notification = rune_notify::Notification::new(announce.id.clone(), title)
        .body(body)
        .group(announce.group.clone())
        .sound(true);
    // Windows/Linux report Allowed when a backend answers;
    // macOS NotDetermined asks, and posts on grant (the
    // first post would ask anyway, then drop). The answer
    // may land async, so `true` means handed to that flow.
    rune_notify::permission(move |permission| {
        if matches!(
            permission,
            rune_notify::Permission::Allowed | rune_notify::Permission::Provisional
        ) {
            rune_notify::post(&notification);
        } else if permission == rune_notify::Permission::NotDetermined {
            rune_notify::request_permission(move |granted| {
                if granted == rune_notify::Permission::Allowed {
                    rune_notify::post(&notification);
                }
            });
        }
    });
    true
}

/// The Settings test post (v1 Notifications.tsx `test`):
/// permission is asked by `post` when undetermined, then
/// this exact toast; `false` = no backend answered, and
/// the pane names v1's "Check notification access…".
pub fn test_announce(now_ms: u128) -> Announce {
    Announce {
        notice: String::new(),
        id: format!("settings-test-{now_ms}"),
        title: "Koko".to_owned(),
        body: "Notifications are ready. You'll hear when an agent needs you.".to_owned(),
        group: String::new(),
    }
}

/// Post the test notification now (focused or not: the
/// user just asked for it, unlike `announce` posts).
pub fn post_test() -> bool {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    post(&test_announce(now_ms))
}

/// Withdraw a group of posted notifications (v1
/// `notifications.dismiss(threadId)` when an approval is
/// answered or its thread is viewed).
pub fn dismiss_group(group: &str) {
    if !group.is_empty() {
        rune_notify::remove_group(group);
    }
}

/// `--check-notify` CLI: register the identity and report
/// availability (CI verifies the shipped exe can post
/// under its own AppUserModelID; no toast is posted).
pub fn check_cli() -> i32 {
    register();
    println!("app_id={}", app_id());
    println!("available={}", rune_notify::available());
    if rune_notify::available() {
        0
    } else {
        eprintln!("notifications unavailable under {}", app_id());
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn announce(title: &str, body: &str) -> Announce {
        Announce {
            notice: String::new(),
            id: "pull-follow:p:1::Merged".into(),
            title: title.into(),
            body: body.into(),
            group: "pull-follow:p:1".into(),
        }
    }

    #[test]
    fn payload_matches_v1_clip_and_clean() {
        let (title, body) = payload(&announce("  #7   Fix\n login\u{7} ", "Merged · Approved"));
        assert_eq!(title, "#7 Fix login");
        assert_eq!(body, "Merged · Approved");
        let long = "x".repeat(700);
        let (_, body) = payload(&announce("t", &long));
        assert_eq!(body.chars().count(), 600);
        assert!(body.ends_with('…'));
        let (title, _) = payload(&announce(&"y".repeat(200), "b"));
        assert_eq!(title.chars().count(), 120);
    }

    #[test]
    fn plain_notices_never_post() {
        assert!(!Announce::plain("Migrated.".into()).posts());
        assert!(announce("#1 t", "Merged").posts());
        assert!(!post(&Announce::plain("Migrated.".into())));
    }

    #[test]
    fn test_announce_matches_v1_copy() {
        let announce = test_announce(42);
        assert_eq!(announce.id, "settings-test-42");
        assert_eq!(announce.title, "Koko");
        assert_eq!(
            announce.body,
            "Notifications are ready. You'll hear when an agent needs you."
        );
        assert!(announce.posts());
    }

    #[test]
    fn activation_links_queue_clicks() {
        // Not an activation link: untouched.
        assert!(!click_from_url("koko://prompt?text=hi"));
        assert!(take_clicks().is_empty());
    }
}
