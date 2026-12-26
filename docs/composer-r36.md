# Composer delta r36 — `wss://` attachment upload over HTTPS

Lane 5/12, off `origin/main` `176bad9` (round35 merge).
Pin/bundled kokod still `3a8730e` v0.4.6, stale: koko
main re-verified `6b5042c` v0.5.0 this lane, pin bump in
a parallel lane. No parity number claimed here; seeded
scenes untouched by construction (upload is live-only).

## Audit of §3 leftovers (behaviors-left, 2026-12-24)

Most of the named composer slice already landed since
that audit: `queue.add` send path + steer requeue +
client `message_id` idempotency (composer-r27), prompt
stash + quote chips (r31) and stash persistence (r32),
AddSecret sheet (dlg-r34, merged r35). Still open and
disjoint from the other r36 lanes: `wss://` daemon
upload, composer paste secret catcher, message/file
quote chips + quote persistence. Picked `wss://`
upload: against a remote secure daemon every
attachment (picker, drop, paste) failed named
"wss:// upload unsupported", while v1 `uploadAsset`
posts to the daemon origin over HTTPS like any fetch.

## Ported this lane

- `src/daemon.rs` `upload_asset`: a `wss://` endpoint
  now uploads `POST /assets` over HTTPS — rustls +
  webpki roots, the same trust stack tungstenite's
  `wss://` leg already carries (named directly in
  `Cargo.toml`: `rustls` ring/tls12, `rustls-pki-types`,
  `webpki-roots`; all already in `Cargo.lock`
  transitively). ALPN offers `http/1.1` only.
- The TLS handshake is driven to completion
  (certificate verified against the dialled host)
  before any header is written, so the Bearer token
  never reaches an unverified or plain-HTTP peer, and
  a handshake failure settles named
  (`upload: TLS handshake failed for <host>: …`) —
  never a silent downgrade to plain HTTP.
- `upload_target` parse shared by both schemes:
  one trailing `/ws` drops (mount prefix survives),
  query/fragment never ride into the request target,
  userinfo names neither the connect authority nor
  `Host`, IPv6 literals keep brackets for dialling
  and lose them for SNI, a portless authority takes
  the scheme default (443/80; `normalize_ws_url`
  normally adds 4173 first). Plain `ws://` upload
  bytes are unchanged.
- TLS config built once (`OnceLock`), not per upload.

## Tests

- `upload_target_parses_ws_and_wss_origins`: plain,
  mounted+query+userinfo `wss://`, IPv6, bad scheme,
  empty authority.
- `wss_upload_never_downgrades_or_leaks_token`:
  `wss://` upload against a plain-HTTP loopback
  socket fails named TLS; the server sees a TLS
  ClientHello (0x16) and never the token.
- Existing `upload_posts_assets_with_v1_headers`
  plain-HTTP wire test unchanged apart from dropping
  the old "wss names its gap" assertion.

## Leftovers (honest)

- No live `wss://` daemon exercised: certificate
  verification is webpki-roots only, so a daemon
  behind a private/self-signed CA still fails
  (named) where v1's platform fetch might trust the
  OS store. Native roots are owed if that matters.
- Composer paste secret catcher (`secret.rs` still
  only called from the terminal explain/fix hold),
  message/file quote chips, quote persistence across
  restarts, waiting quotes, Paste-from… menu.
- Project-scoped thread create, queued-tray sections
  (subagent/task/helper, merge confirmation,
  thumbnails, Alt+Arrow), declined-question variants,
  first-response stall probe.
- Not release-ready: unsigned, no device test.
