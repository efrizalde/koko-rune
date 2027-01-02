# Pin chase: koko `2f5f43a` (v0.5.9) — 2027-01-02

Pin moved in this stage: `src/bundle.rs` `KOKOD_PIN`, CI
bundled-kokod checkout ref, the six refs workflows (header,
cache key `refs-addon-2f5f43a-v1`, artifact
`*-refs-2f5f43a`), `tools/refs/capture-v1-*.sh` `V1_REV`,
`capture-*.ts` output dirs (`reference-2f5f43a`),
`tools/refs/README.md`, `docs/bundled-kokod.md`,
`.gitignore` whitelist (added; `reference-4dcaca7`
whitelist and frames stay, labelled old-pin evidence until
new refs land), `APP_VERSION` 0.5.8 -> 0.5.9 and
`assets/release-history.json` copied verbatim from v1
`apps/gpuix/src/platform/releaseHistory.json` at the new
pin (+840 lines, the 0.5.9 entry dated 2027-01-02 with
208 links; the remaining 54 entries are byte-identical to
the 0.5.8 copy). Bundled-kokod identity unchanged: own
`KokoRune` root/data/bin, OS-chosen port, own token, v1
`~/.koko` never read. v1 code was not run or built
locally; refs capture and bundled kokod build in GitHub
Actions only.

Audited range: `efrizalde/koko`
`4dcaca7d27cb1a14bde82e59d8db4e7be95eefda` (v0.5.8) ..
`2f5f43af026a686b237b88588921f6031112b4f2` (merge PR
#2738, 0.5.9 release notes), via `gh api compare`:
456 commits ahead. The first 450 (to `11d3987`, still
v0.5.8) are audited in `docs/v1-11d3987-delta.md` — P1
surfaces, zero `crates/koko-protocol` files, no wire
change; its findings stand and are not repeated here.

Incremental `11d3987`..`2f5f43a`: 6 commits, 8 files —
the 0.5.9 release bump (`3500598`, merge PR #2736:
workspace version 0.5.9, CHANGELOG, release history,
mobile version files), a desktop kit test fix
(`e609e71`, radio/segmented checked-state registration in
tests only, merge PR #2737), and the 0.5.9 notes train
fixer (`fec55ea`, merge PR #2738: CHANGELOG +
releaseHistory only). No protocol, daemon, or desktop
runtime change in the incremental range; the version
bump is why `APP_VERSION` and the release history move
with this pin.

Parity on record (r93: 95.9612 mean) stays labelled vs
`reference-4dcaca7`; it is stale against this pin until
`reference-2f5f43a` frames land and parity is re-measured
(separate stages, owed). Expected frame movers per the
delta audit: new-chat headline/picker, PR detail tab row
(Guide), model-selector rail.

Owed after this stage, in order: refs recapture landing
(frames under `parity/*/reference-2f5f43a/`), parity
re-measure against the new refs, r95 port lanes for the
P1 delta surfaces in `docs/v1-11d3987-delta.md`, zip
refresh from green CI naming build + bundled kokod.

Refs workflows green on main `bf1b5e1`: dock
53300327496, r2 53300327490, r4 53300327454, r5
53300327422, sidebar 53300327527, v052 53300327533.
60 frames + 7 manifests landed under
`parity/*/reference-2f5f43a/`; 10/60 byte-identical to
`reference-4dcaca7`, 50 changed.
