# Settings r45: Muse Code section (vs koko `7d6028d`)

Base `cf8b560`, branch `feat/set-r45`.

## Audit

`9f61367..7d6028d` settings/theme delta is the Muse
Code provider restore: new `settings/Muse.tsx` +
`ApiKeyRow.tsx`, `sections.ts` muse entry, Accounts
terminal commands, gateway harness list, provider mark.
Rune had zero `muse` references. Older owed settings
(popover selects, icon packs, factory reset, full search
index) remain owed; this slice takes the new delta.

## Became real

- Agent providers gains the Muse Code section after
  More agents (v1 ProviderList order), shown only while
  the catalog reports `muse` available (v1 gate).
- Row is v1 `ApiKeyRow` for `META_API_KEY`, copy
  verbatim: "Use a Meta API key", saved/empty
  descriptions, secure 200px field + Save key (disabled
  look while blank, Enter saves, draft cleared on save)
  or Remove key while one is saved.
- Persist real: writes `providers.muse.env.META_API_KEY`
  in the held daemon document via `edit_provider`
  (siblings/unknown keys survive, whole-document
  `settings.update` queued; daemon keeps it in its
  secret store). Blank save never writes and never reads
  as remove; removing an absent key writes nothing. The
  patch record names the variable only, never the value.
- `provider_display_name("muse")` = "Muse Code";
  `GATEWAY_HARNESSES` gains `muse` before `omp` (v1
  toolsModel order); provider mark drawn approximation
  of the v1 colour raster (Meta blue loop, no gradient).
- Settings search: entries now carry their tab; the v1
  `muse`/`agents`/"Muse Code" entry
  ("muse meta api key billing") matches and deep-links
  to Agent providers page 0 instead of Appearance.

## Left

- Accounts pane Muse group + `muse login`/`muse logout`
  terminal commands: rune Accounts is still the seeded
  4-group master-detail; adding a group moves the parity
  snap and needs the live accounts model.
- Cursor/Antigravity setup sections still absent (their
  ApiKeyRow legs land with them); save/remove toast +
  busy state (rune settings.update is fire-and-forget
  outbox, no settle seam here); colour-raster mark exact.
- Seeded scenes have no muse catalog row, so parity
  snaps do not move; no Δ8 claim.
