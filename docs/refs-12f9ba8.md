# v1 reference captures at `12f9ba8` (v0.4.1)

Pin bump `8e4c057` (v0.4.0) →
`12f9ba8323f704ee09e38d77efdf53cfebc958cb` (v0.4.1, koko main at
bump time), delta audit `docs/v1-12f9ba8-delta.md` (sibling lane).
Same seeded scenes/profiles as the 8e4c057 captures; the delta has
zero `crates/` changes, so no RPC/protocol/seed-shape change —
only the seed version strings move to 0.4.1. Snap-moving items
expected in the new refs: shared file/language icon registry
(every file row), Activity row markers, markdown Properties
fold, Tools settings rows, live work-row naming. Scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set; capture
record at 8e4c057 is `docs/refs-8e4c057.md`. Old
`reference-8e4c057/` (and `reference-b482d8f/`) dirs stay until
the new gate is accepted, then delete in a separate commit.
Every Δ8 number resets against the new refs; judging bars must
be re-derived by eye, not carried over.

Fork-addon stamp guard (all five capture scripts, landed with
the 8e4c057 bump): rebuild unless
`native/build/.refs-fork-commit` matches the `native/FORK`
commit in the v1 checkout, so a cached renderer from another
pin cannot capture these refs. Cache key
`refs-addon-12f9ba8-v1` forces a fresh addon build for this pin
regardless.

Bundled kokod pin moves in the same commit: `src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`.
