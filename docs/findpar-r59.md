# Find count edit-window r59

Lane `feat/findpar-r59` off main `2d39651`.
Pin/refs `74e7be7`; parity 96.4961/96.2044, find
95.6700 second-worst. V1 judge `find/{store,
FindBar}.ts(x)` + `find.test.ts` read as text at
`74e7be7`.

## Audit

- Find paint geometry/inks measured exact in r46
  and unchanged since; residual is glyph AA +
  shared chrome, no structural lever in find code.
  Already-in-view no-scroll landed r58; local dates
  (range + when label) already match v1.
- Real defect in the count: ours derived it from
  the rows painted for the *current* criteria, so
  editing the query/dates blanked the held results
  and painted "Searching…" for the whole 120 ms
  debounce — and with nothing held, "Searching…"
  before any search was sent. A failure headline
  likewise vanished on the first edit. V1
  `findCount` reads the session: held hits keep
  their count until the new search settles, the
  debounce paints nothing when nothing is held,
  "Searching…" only while status is `searching`,
  and a `failed` headline survives an edit until
  the retry settles. The "Showing …" line is also
  status-gated in v1 (`done` only); ours painted
  it through a re-search that kept the old rows.

## Change

- `search_rpc::find_count(&FindCount)`: v1
  `findCount`/`countLabel` 1:1 — no criteria → "",
  failure headline, stale-criteria held count,
  searching/no-results, rank against the
  whole-history total (`+` when uncounted and
  truncated, jump-window offset included).
- `find_bar` feeds it the held page
  (`find.data()`, which rides through an edit and
  a re-search) instead of the current-criteria
  rows; failure ink no longer requires the failed
  criteria to still be current. The seeded local
  fold (no daemon, edited past its seeded page)
  still counts its own rows, so the seeded scene
  paints "1 of 2" exactly as before.
- "Showing …" hides while a fresh search is in
  flight or failed, as v1's `status === 'done'`
  gate; paging keeps it (status stays done there).

## Tests / parity

- Unit `find_count_matches_v1_find_count`: v1's
  recorded count cases (total, uncounted `1+`,
  no results, searching, jump-window rank) plus
  the edit window (stale count stands, empty
  debounce paints "", failure survives edit,
  cleared criteria clears count).
- Seeded find scene paints the settled page, so
  seeded parity is unchanged by construction;
  find stays 95.6700 vs `74e7be7` unless merge
  re-measure says otherwise. No local build
  (memory-bound lane); fmt on changed files +
  ohmyrust audit --changed 0 errors (7 pre-existing
  warnings) locally, CI is the gate of record.

## Left (named, not hidden)

- Folded code-block expansion rides on v1's code
  fold, which the port does not paint at all;
  reasoning/tool raw-text painting, older-history
  paging (whole-transcript load), result-row
  keyboard focus (v1 tabIndex rows) unchanged.
- In-view test still uses the highlight union
  rect where v1 uses its 24pt slice (r58).
- Not release-ready: unsigned, no device test.
