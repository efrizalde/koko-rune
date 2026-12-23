# OS notifications + single-instance (round4 owed)

Substrate check first: both owed items claimed missing
Rune support ("no Rune substrate", owed-round3). At the
pin (82a3204) the substrate exists — `rune-notify`
(Windows toasts under an AppUserModelID, Linux
org.freedesktop.Notifications, macOS
UNUserNotificationCenter) and `rune::single_instance` +
`App::on_open_url` (a later launch's links reach the
running process, which comes forward). Recorded from v1
`62b5248`: `native/notifications.ts`,
`pulls/follow.ts` `announce`, `shell/agentToasts.ts`
(scope below).

## Landed

- `src/notify.rs`: identity `dev.koko.rune` / "Koko
  Rune" for shipped payload builds with `koko`
  activation (toast clicks left in the notification
  center return as `koko://notification/…` via
  `click_from_url`); dev builds take
  `dev.koko.rune.dev` / "Koko Rune (dev)" with no
  activation, so they never recreate the shipped
  registration or steal the `koko://` handler (v1
  `notificationIdentity` reasoning; identity is this
  app's own, never v1's `dev.koko.gpuix`).
- Pull-follow announcements carry v1 id/group
  (`pull-follow:<key>:<head>:<body>`, group replaces per
  PR), title `#N <title>` / `Can't check #N`, body the
  event line; payload clean/clip is v1's (title 120
  whitespace-collapsed, body 600). The notice pill always
  paints; the OS post fires only while the window is
  unfocused (`on_window_focus` into state) and under the
  same master `notifications` gate (v1 announce).
  Permission: asked when undetermined, post on grant.
- Click (in-process or activation link) opens the dock
  PRs & issues pane (v1 `openFollowed` goes to its pulls
  page; this shell's pulls surface is dock Links).
- Single-instance: `url_schemes(["koko"])` +
  `single_instance(app_id)` before daemon spawn/window
  (snap runs exempt). A second launch — link click,
  toast activation, double-click — forwards to the
  running process and exits; `on_open_url` handles the
  launch link and forwarded links alike (prompt links
  prefill, never send; the argv `PENDING_PROMPT_LINK`
  path is deleted). Dev and shipped run side by side
  under their own ids.
- `--check-notify`: registers identity, prints
  `app_id=`/`available=`; Windows CI asserts shipped
  identity, availability, and the AppUserModelId
  display name. No toast is posted in CI.

## Owed, named

- Agent toasts (v1 `agentToasts.ts`: turn
  finished/failed, needs approval/input, done-quote,
  needs-you-only) — the daemon client does not surface
  those events with thread/title yet; that plumbing is
  its own lane. Terminal notifications likewise.
- Window-visibility pause for the follow poller (focus
  now known; visibility still no signal).
- No device test: CI proves identity registration on a
  Windows runner, not a toast on Grope's machine, and
  single-instance forwarding is substrate-tested
  upstream, not exercised here end-to-end.
