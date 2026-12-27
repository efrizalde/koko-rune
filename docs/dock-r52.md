# Round 52 dock/editor: autosave delay (vs 7d6028d)

Lane `feat/dock-r52`, base origin/main `30853b7`.
Judge: v1 `7d6028d` (koko main re-verified at lane
start = pin/refs/bundled kokod, no chase owed)
`dock/autosave.ts` + `dock/autosave.test.ts` +
`settings/Appearance.tsx` EditorSection, read as text.

Basics audit: dock parity is at the text-AA floor
(r49-r51: dock 95.1386 worst surface, editor-dark
94.28), file+hunk verbs landed r51, hide-whitespace
r50. Editor autosave existed but wrong: hardcoded 1s
idle, no delay pref, no Delay row — v1 defaults 2s
and lets the device choose 0.5-10s. That is the
named owed slice (behaviors-r49 §5).

Landed:

- `dock::normalize_autosave_delay`: v1
  `normalizeAutosaveDelay` — finite numbers clamp to
  500..=10000 and round to 500ms steps, anything else
  defaults 2000. Constants `AUTOSAVE_{DEFAULT,MIN,
  MAX}_MS` mirror v1.
- `Dock::autosave_delay_ms` (default 2000) gates
  `tick_editor` instead of the hardcoded 1.0s;
  conflict/gone/convert guards unchanged.
- Settings: `editor.autosaveDelayMs` loaded through
  the normalizer, persisted via `device_pref`
  (`autosave_delay`, normalized on write, sibling keys
  preserved), mirrored to the dock by the main poll
  beside `autosave`.
- Editor section gains v1's Delay row verbatim copy
  ("How long typing must pause before autosave
  writes."), kit slider 500..10000 offset onto the
  0-based `theme_slider`, value label `2 s`/`0.5 s`/
  `10 s`, inert while autosave is off (v1 disabled +
  dimmed; handler refuses, paint dimming owed with a
  general disabled-slider state).

Proof: dock test mirrors v1 `autosave.test.ts` delay
cases (2000/100/99000/1300/non-number) plus NaN, and
proves a 5s delay holds the save past 4.9s and fires
at 5.1s; existing autosave test retimed to the v1 2s
default. Gate: fmt clean; local test/clippy under
the 12-lane swarm, CI on push is the record.

Seeded scenes paint the appearance theme page, not
the workspace Editor section, and autosave is
live-only, so seeded paint is unchanged by
construction; no Δ8 movement claimed, dock 95.1386 /
editor-dark 94.28 stands.

Owed still (behaviors-r49 §5): rich-markdown/binary
diff previews, find-match row lighting in split,
commit-history picker, preview-tab semantics,
multi-buffer tabs / dock resize, notes page,
settings-search entry for autosave/delay (the switch
itself is also absent from SEARCH_ENTRIES).

Not release-ready: unsigned, no device test.
