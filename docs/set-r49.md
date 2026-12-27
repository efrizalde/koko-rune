# Settings r49 — muse tail: model-name fallback + onboarding rank

Lane `feat/set-r49`, base `origin/main` `53e4a79`
(r48 merge). Judge: koko `7d6028d`, read as text via
`gh api`. Audit source: `docs/behaviors-r48.md` §3
muse tail (onboarding tile order, account sheet
`OFFER_KINDS`/`TERMINAL_SIGN_IN_KINDS`, install-problem
alias, model-name fallback `muse-spark-1.3`, provider
mark raster), re-verified against code at `53e4a79`:

- Provider mark already landed: `MARK_MUSE` +
  `mark_inner("muse")` in `src/settings.rs` (Meta blue
  loop approximation of v1 `muse-colour.png`).
- Account sheet sign-in kinds already carry muse:
  `SIGN_IN_KINDS`, `supports_browser_login`,
  `initial_login_mode` -> browser (`src/features.rs`),
  orbital `has_sign_in`. The offers engine
  (`OFFER_KINDS`/`TERMINAL_SIGN_IN_KINDS` consumers,
  v1 `accounts/offers.ts`) does not exist client-side
  yet — federation lane, constants alone would be
  dead code.
- Still real: model ids painted raw when the catalog
  had not listed them, and onboarding default ranking
  was a pre-muse index table.

Picked that slice: smallest complete, no seeded-scene
shape change.

## v1 record (7d6028d)

- `composer/modelName.ts` `uncataloguedName`:
  `claude-fable-5-1` -> "Claude Fable 5.1",
  `grok-4.7[fast=true]` -> "Grok 4.7",
  `muse-spark-1.3` -> "Muse Spark 1.3"; other ids
  show as they are. Regexes:
  `^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{6,})?$`,
  `^(grok|composer)-(\d+(?:\.\d+)?)(?:\[[^\]]*=[^\]]*\])?$`,
  `^muse(-[a-z]+)+-\d+(\.\d+)?$` (title-case each
  hyphen word). Test cases in `modelName.test.ts`.
- `onboarding/model.ts` `AGENT_ORDER` =
  claude-code, codex, opencode, grok-build, muse,
  omp, pi, antigravity; `pickDefault` keeps a ready
  user pick, else first ready in that order.

## Ported

- `features::uncatalogued_name` — exact regex
  semantics hand-rolled (no regex crate), same check
  order (grok/composer, muse, claude). Wired at the
  three raw-id paint sites: `adopt_target` model
  fallback (`src/main.rs`), prompt-link model
  (`src/main.rs`), Pal create model label
  (`src/pals_create.rs`). Catalog display names
  still win where listed.
- `orbital::AGENT_ORDER` (v1 order + cursor last,
  cursor is not a v1 tile but keeps its rail slot)
  and kind-based `pick_default`; `effective_default`
  now ranks by kind instead of the pre-muse index
  table `[1, 0, 2, 7, 4, 3, 6, 5]`. Seeded rail
  order/ranking unchanged in effect (same relative
  order for the eight seeded kinds), so seeded
  scenes do not move; a muse slot ranks after
  grok-build the day the tile lands.
- Tests: `features::tests::uncatalogued_model_names_read_like_v1`
  (v1 test cases + date-suffix and `muse-1.3`
  negatives), `orbital::tests::pick_default_ranks_muse_after_grok`.

## Left (named, not hidden)

- Onboarding muse tile itself: seeded rail
  `AGENTS`/`AGENT_KINDS` still eight kinds with
  cursor and no muse; adding the tile moves seeded
  onboarding/picker scenes and needs refs judged
  against 7d6028d frames. Live rail already carries
  muse from `providers.list`.
- Offers engine (`OFFER_KINDS` /
  `TERMINAL_SIGN_IN_KINDS`, terminal
  `muse login`/`muse logout`, install-problem alias
  `muse`): no client consumer yet, federation lane.
- Onboarding `agentCommand` muse install/login
  commands (`irm https://dev.meta.ai/install.ps1 |
  iex`, `curl -fsSL https://dev.meta.ai/install.sh |
  bash`, `muse login`): no install/login terminal
  sheet consumer in orbital yet.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean.
- `ohmyrust audit --changed`: 0 errors (16
  pre-existing warnings in touched files).
- `cargo clippy --workspace --all-targets --
  -D warnings` clean; targeted tests pass
  (`uncatalogued_model_names_read_like_v1`,
  `pick_default_ranks_muse_after_grok`,
  `default_crowned_inner_others_outer`). First CI
  run caught a duplicated `#[test]` from the test
  insertion; fixed in the follow-up commit. Shared
  target dir served a stale test binary once —
  touched sources and re-ran to get the real 3.
