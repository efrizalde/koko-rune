# Terminal r85 (tab titles as v1 shortTitle/label)

Lane `feat/r85-terminal` off `6a8738a` (judge
koko `4dcaca7` v0.5.8 = pin). r84 left no named
terminal gap, so this picks the next real
divergence found auditing the surface against
v1. Evidence: v1 `apps/gpuix/src/terminal/
Terminal.tsx` (`shortTitle`, TerminalPane
`label`, `titleChanged` wiring), `title.ts`
(`shellExecutableLabel`, `terminalTabLabel`),
and `notify.ts` (`nameOf`) read as text at
`4dcaca7`. Seeded scenes set no OSC title and
the seeded tab still reads `zsh`, so no parity
snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

Rune ran one shortening over both title sources
and kept the whole path: `grope@host:~/koko`
painted `~/koko`, a daemon title `zsh` painted
`zsh` instead of the cwd segment, and an empty
OSC title dropped the tab back to the daemon
title. V1 keeps the sources apart:

- `short_title` ports v1 `shortTitle` exactly:
  shell executables shorten, `user@host:path`
  keeps the path, and either way only the last
  `/` segment stands (`~/projects/koko` is
  `koko`, `/` stays `/`), cut at 32 UTF-16
  units with `…`. JS trim/`\s` whitespace
  (U+FEFF in, U+0085 out) throughout.
- `shell_executable_label` ports the v1 regex
  with its backtracking (drive, last slash,
  longest name): `a.exe.exe` is the program
  `a.exe`, `CC:cmd.exe` keeps its colon, a
  suffix must start with space and hold no
  line terminator. The old first-`.exe` scan
  also sliced a lowercased copy's offsets into
  the original, which misaligns on titles whose
  lowercase changes byte length.
- The tab label is v1 TerminalPane `label`:
  the shortened OSC title when one stands
  (new `tab_title`, recorded only when
  `shortTitle` yields text, so an empty OSC
  title or an empty title-stack pop keeps the
  standing label, as v1 `titles[id]` does);
  else a daemon title that is just
  `zsh|bash|sh|fish` reads as the cwd's last
  `/` segment, a shell executable path as its
  friendly name, any other daemon title whole
  and untrimmed, and an empty one as `Terminal`
  with later tabs numbered (`Terminal 2`).
- A notice names the terminal as v1 notify
  `nameOf` does: agent-CLI tabs keep the daemon
  title, shells read through
  `terminalTabLabel` (trimmed daemon title,
  shell executables shortened, empty is
  `Terminal`). The OSC title and cwd no longer
  name notices.

Test: `terminal_tab_titles_match_v1`
(shortTitle segments/truncation, the
shell-executable regex cases, daemon fallback
including `Terminal 2`, notice naming, empty
OSC title keeping the label). Two standing
expectations updated from `~/koko` to `koko`.

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (results recorded
  in the lane report; CI is the heavy gate).

## Left (named, not hidden)

- Notice naming has no machine name to append:
  Rune sessions carry none, so v1's
  `shell · machine` form and the friendly-name
  branch of `terminalTabLabel` cannot paint
  yet. Activity reports likewise carry no
  title, so v1 notify's late title upgrade
  (`known.name === 'Terminal'`) has no input.
- Dark glyph-weight AA (shared text); header
  icon fringe (dock paint). SGR blink/overline
  unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
