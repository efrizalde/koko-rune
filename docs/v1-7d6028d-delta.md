# v1 delta audit: 9f61367 -> 7d6028d (both v0.5.1)

Lane r45 pin chase, 2026-12-27. Method: GitHub compare
API + per-commit patches read as text; v1 code not run
or built locally (CI only). Koko main re-verified
`7d6028db3a54f758dffb2b936c56197fc121367b` (merge PR
#2058) at lane start; 12 commits past
`9f613670ab8d872d1f98acd89bb55fa647772dac`, 150 files,
+4,571 / -201.

## The 12 commits

- `e8479c8` + `cabe69a` (PR #1944): Blood WASM RGB/RGBA
  avatar PNG crop/decode, desktop perf.
- `8efcaf3` (PR #1946): transcript/find perf — stale
  pane snapshots released, ASCII fast path in
  `findRanges`, fuzzy-score regex removed, WorkRun memo.
- `6df6b4a` + `f01f594` (PR #1945): daemon file-search
  key reuse in `crates/koko-daemon/src/files.rs`, perf
  only, same ranking.
- `846cd6a` (PR #2056, restoring #1949 after the #2052
  revert noted in `docs/v1-9f61367-delta.md`): Muse
  Code restored as a native provider — daemon driver
  (`crates/koko-drivers/src/muse/*`, ~3,000 lines),
  protocol `ProviderKind::Muse`, desktop surfaces.
- `7fccf12` (PR #2058): 0.5.1 release accounting —
  summary 169 -> 173 updates, links #1944/#1945/#1946/
  #1949 added to CHANGELOG + `releaseHistory.json`.
- Five merge commits (`6fbde97`, `0980a66`, `1aa62ad`,
  `7f864bb`, `7d6028d`). The first five commits were
  already audited in r43 (`docs/proto-r44.md`:
  9f61367 -> 0980a66 perf only, nothing to port).

## Protocol verdict: additive

`PROTOCOL_VERSION` still 1. `ProviderKind` gains `Muse`
(wire `"muse"`, display "Muse Code"); `ALL` 8 -> 9,
`EVERY` 9 -> 10, new `older_peers_read()` excludes
`muse`/`acp` from network broadcasts to older daemons.
No method removed or renamed. Existing koko-rune RPC
keeps working against a 7d6028d kokod; an unknown
provider kind now arrives as data, so the client must
name/colour/steer it instead of falling back.

## Ported in this lane (small desktop delta)

- `muse` kind recognition: display name "Muse Code"
  (`features::provider_name`, sessions/settings
  `provider_display_name`), chart colour
  `#4C93FF`/`#0B5FD9` (v1 ActivityChart), card-copy
  agent name "Muse" (`transcript::agent_name`).
- Lists: `TRACKABLE` (10), `QUOTA_PROVIDERS` (9),
  `SESSION_PROVIDERS` (9, before `acp`),
  `GATEWAY_HARNESSES` (8, before `omp`) — v1 order.
- Steering/sign-in: `can_steer("muse")` (v1
  `STEERABLE`), `SIGN_IN_KINDS` + `has_sign_in` +
  `supports_browser_login` gain `muse` (browser login
  polls, `initial_login_mode` -> browser), orbital
  onboarding `has_sign_in` likewise.
- What's new: `assets/release-history.json` 0.5.1
  summary 173 updates + the four added links verbatim.
- Pin: `KOKOD_PIN`, ci.yml checkout ref,
  `docs/bundled-kokod.md`, five refs workflows +
  `tools/refs/` harness retarget to 7d6028d (trigger
  branch `feat/pin-r45`, cache `refs-addon-7d6028d-v1`,
  `reference-7d6028d/` dirs, `.gitignore` whitelist).
  Seed/`APP_VERSION` stay 0.5.1 (unchanged release).

## Owed (documented, not faked)

- Settings › Agents "Muse Code" section (v1
  `settings/Muse.tsx` + `ApiKeyRow.tsx` refactor):
  `META_API_KEY` row, shown only when a muse provider
  is available; settings search section entry.
- Onboarding tile: v1 `AGENT_ORDER` inserts `muse`
  after `grok-build` (install via
  `irm https://dev.meta.ai/install.ps1 | iex` /
  `curl -fsSL https://dev.meta.ai/install.sh | bash`,
  login `muse login`); rune `AGENTS`/`AGENT_KINDS`
  rail + `effective_default` ranking unchanged here —
  seeded onboarding shape moves, needs refs recapture.
- Provider mark raster (v1 `muse-colour.png` in
  `PROVIDER_IMAGES`); rune `provider_mark` still falls
  back to the bot glyph for `muse`.
- Account sheet/offers: `OFFER_KINDS` +
  `TERMINAL_SIGN_IN_KINDS` gain `muse`, terminal
  commands `muse login`/`muse logout`, install-problem
  alias `muse`, model-name fallback `muse-spark-1.3`
  -> "Muse Spark 1.3", approval session label for
  muse (pi noun). Daemon driver itself ships inside
  the bundled kokod; no client driver work owed.
- Refs recapture at 7d6028d + re-measure before any
  parity number is quoted vs this pin
  (`docs/refs-7d6028d.md`). Current numbers
  (96.3242 mean / 96.0135 per-image) are vs 9f61367
  refs, stale vs latest from this lane on.
