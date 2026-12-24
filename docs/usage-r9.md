# Round9 owed: pricing/quota dialogs, tracked providers, forecast, VT grid

Lane `feat/pricing-quota-vt-grid-r9`, 2026-12-24. v1 pin
re-verified at lane start: koko main still
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3), so no
refs/kokod bump owed. Behaviour ported from v1 source at
that pin (`UsagePage.tsx`, `PooledDialogs.tsx`,
`Forecast.tsx`, `quotaForecast.ts`, `terminal/vt.ts`).

## Pricing dialog (`usage-pricing`, 560)

- Prices button on the Usage tab; "Set price" on unpriced
  model-group rows opens it focused on that model
  (`UsageRow.unpriced` now parsed).
- Fresh `settings.get` on open; price rows with Remove,
  unpriced candidate chips (first 6), add-price form
  (model/input/output/cache read/cache write, numeric
  filter, v1 validation line verbatim), model mappings
  (from → count-as, replace same-from), save =
  whole-doc `settings.update {settings, base}` keeping
  sibling `usage` keys, then usage refresh + settings
  adoption. Busy refuses scrim/X close; footer Cancel
  closes directly, as v1.

## Quota sources dialog (`usage-quota-sources`, 560)

- Manage button + always-painted quota section on the
  Limits tab (empty copy, source health rows filtered by
  untracked providers).
- `usage.quota_sources.get/set`: source rows with
  provider/instance/url subline and reading/error health,
  edit form (name/url/provider/instance/bearer), add,
  remove, edited source saved last, bearer absent on the
  wire when untouched (keeps stored), empty clears.
  Bearer is redacted in Debug and never logged.
- Deviation: provider is a chip row of the 8 kinds, not
  v1's Select dropdown (no select primitive in the pane
  yet); all options visible, same value set/order.

## Tracked providers

- "Tracked providers" menu on the Limits tab: 9 trackable
  kinds in v1 display order, checkbox rows, disabled
  without a settings doc. Toggle writes
  `usage.untracked_providers` through the settings doc
  outbox (sibling keys kept) and re-asks `usage.limits`
  with `untracked_providers`; groups, quota sources,
  forecast and newest-updated fold excluded providers
  out; all-untracked empty copy matches v1.

## Cross-account forecast

- `usage.limits` `forecast` parsed (pools/headlines/
  use-before-reset/split views). Section behind the
  Show/Hide toggle (closed by default), hint line,
  per-provider headline + next wave, All models/By model
  segmented when split, pool cards (label, level, bar,
  basis, unlock warning, first 4 waves, exhausted note).
  Words ported from `quotaForecast.ts` (duration/percent/
  wave/unlock/basis/hint labels).
- Deviation: by-model pool sort approximates v1
  `compareLimits` as scope → window_minutes → window name.

## Terminal VT grid

- Line fold replaced by a cell grid: history + normal/
  alternate screens, cursor addressing, scroll regions,
  SGR pens (indexed/RGB/colon colours, attributes, OSC 8
  links), insert/delete/erase, tab stops, DEC charsets,
  save/restore cursor, alternate screen 47/1047/1049,
  mouse modes 9/1000/1002/1003 + SGR/legacy report
  encoding, focus/bracketed/synchronized modes, OSC
  0/2/4/8/10/11/12/104/110/111/112/133, DA/DSR/DECRQM
  replies, soft/full reset, reflow by row identity so
  OSC 133 marks survive scroll/resize. Paint reads
  styled runs + cursor (shape-aware); seeded scene is
  plain runs, unchanged by construction.
- `lines`/`partial` remain a synced legacy view for the
  existing tests/marks.
- Selection/copy/find + mouse click/wheel wiring
  landed round10 (docs/owed-term-signin-r10.md; the
  pane handlers do carry pointer coordinates in this
  Rune pin). Owed honestly: synchronized-output frame
  hold (mode tracked only), blink/overline paint, pane
  resize on window resize, dialog body scroll for very
  long price/source lists.

## Verification

Unit tests (pricing/quota/forecast/tracked fold, VT grid
cursor/SGR/scroll-region/alt/mouse/DA/OSC), paint/click
tests (forecast toggle, tracking menu toggle re-asks
limits, quota Manage, Prices), fake-daemon wire shapes
(settings.update base, quota get/set with bearer absent,
limits untracked_providers). No v1 ref PNG exists for
these dialogs/forecast, so no Δ8 is claimed. Not
release-ready: unsigned build, no device test.
