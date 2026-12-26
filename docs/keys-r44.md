# Shortcuts r44: rebindable long tail (vs koko `9f61367` delta P2#7)

Base `b5e628e`, branch `feat/keys-r44`.

## Became real

- `src/keybindings.rs`: one table drives rows,
  recorder, persistence and dispatch. 17 commands:
  new chat `mod+n`, snooze `mod+shift+z`, search
  `mod+k`, find `mod+f`, mark unread
  `mod+shift+u`, next attention `mod+shift+a`,
  reopen tab `mod+shift+t`, close pane
  `mod+shift+w`, copy link/path `mod+shift+c`,
  stash draft `mod+shift+s`, open parent thread
  `mod+up`/`alt+up` off macOS, edit newest queued
  `mod+shift+e`, split right `mod+\`, split down
  `mod+shift+\`, send oldest queued
  `mod+shift+enter`, back `mod+[`/`alt+left`,
  forward `mod+]`/`alt+right`. Defaults, labels
  and contexts are v1 `nav/keybindings.ts` at
  `9f61367` verbatim.
- Chord engine ported from v1: parse/format,
  exact-modifier match, AltGr text never fires,
  shifted `<`/`>` name comma/period, off-macOS
  `mod`==`ctrl` sameness, recorder validation
  (modifier required except function keys, Alt
  layout warning), built-in collision list,
  conflict detection, custom claim beats a shipped
  default on the same chord.
- Settings › Keyboard rows for the table: context
  · Default/Custom, chord chip or Unassigned,
  Record/Listening, Unassign, Reset, Reset all,
  dropped-entries warning with Dismiss, conflict /
  built-in / layout warnings held for
  Replace/Use anyway/Cancel. Recorder capture in
  `rest::key`: Escape cancels, Backspace/Delete
  unassigns, modifier alone waits, uncapturable
  and refused chords name themselves in the row.
- Persistence: `koko.keybindings` in
  `device-prefs.json` (v1 UI-state key/shape,
  id → chord string or `null`), loaded live in
  `load_device_prefs`, saved on every change,
  siblings preserved; seeded scenes stay in
  memory. Unparseable entries drop by name with
  defaults in use.
- Dispatch through the table in `rest::key`
  (fixed chords for search/find/stash/split/back/
  unread/next/copy/snooze deleted), v1 surface
  guards per command, terminal ownership: shipped
  Ctrl-without-Shift and Alt chords stay the
  shell's off macOS, copy yields to the terminal,
  a custom binding is the override that reaches
  the app. Bare hand-edited chords never steal
  home-composer typing.
- New behaviour behind the chords: forward stack
  (fresh navigation clears it, Back closes
  Settings, Forward stands down there), split
  down (stacked pane layout), close pane
  (split → terminal → active dock tab, dirty
  editor confirm still gates) + reopen tab
  restoring the last closed pane/tab/orientation,
  open parent thread (`parent_thread_id` +
  `subagent` now folded into `Thread` from the
  wire), edit newest queued into the composer,
  send oldest queued as a steer, new chat on
  `mod+n` (was palette-only).

## Still owed

- The rest of v1's bindable table (selection,
  settings/sidebar/dock toggles, tab cycle, focus
  areas, turns, undo, rename, toggle-read/settle,
  effort pair, recent-thread switcher): rows
  outside this lane stay listed fixed in the pane.
- Press-to-find + shortcut search in the pane,
  open-config action on the dropped warning,
  spoken results for the pane.
- Palette Suggested caps still paint shipped
  chords, not the chord in force.
- Split model is still two panes; v1 pane groups
  (nested splits, tab groups) remain owed, so
  close/reopen cover split/terminal/dock-tab only.
