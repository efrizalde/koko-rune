# Composer r84: stray typing and paste redirect

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r83.md` remaining list ("Shift-paste
through the stray-typing redirect") and v1 source at
the pin (`composer/strayTyping.ts` + its test,
`Composer.tsx` stray handler, `platform/keys.ts`
`isAltGrText`). Rune had no redirect at all: typing
or pasting with focus on the transcript/sidebar went
nowhere, so the Shift half of the paste chord could
not reach the composer either. No seeded frame
carries stray input, so parity frames bound the
surface, not this slice.

## Gap (v1 behaviour)

- With focus on a non-editable surface, printable
  typing inserts into the composer draft at its
  selection and the paste chord (Shift included)
  runs the composer's own intake: files/images
  attach, a large paste chips, Shift stays inline,
  the secret scan reads the draft edit.
- Space never redirects (it scrolls/activates);
  shortcut chords are never text, except AltGr
  compositions off macOS and Option compositions on
  it; a bare Alt+letter is a chord.
- Every keyboard owner stands the redirect down:
  editable field, dialog, menu, picker, card,
  terminal, file editor, fullscreen layer, secret
  catcher, completion, palette, settings, nav
  overlay, read-only/frozen/unfocused pane. An
  active transcript selection blocks typing, not
  paste.

## Port

- `src/stray_typing.rs`: `strayTyping.ts` 1:1
  (`stray_char`, `Env`, `stray_allowed`) adapted to
  Rune's key report — the composed character rides
  `Key::Text`, the unmodified key `Tx::key_base`,
  and off macOS `cmd` repeats Ctrl so Super is
  `logo`. The paste chord itself is the existing
  `paste_chord_inline` (v1 `isStrayPaste`).
- Wiring (`stray_key`, root key preview after
  `rest::key`): surfaces that already claim a key
  (menu type-ahead, secret catcher, chords) keep
  it, then the guard snapshot reads live state —
  `Tx::text_focused` is the editable-field tracker
  (composer and file editor included),
  `composer_mounted` the page/settings gate,
  palette/dialog/menus/pickers/terminal/fullscreen/
  secret/completion from state. Typing inserts at
  the draft selection and leaves focus where it is
  (v1); paste focuses the editor first, remembers
  Shift, and reads the clipboard into
  `paste_into_composer`, landing a plain small
  paste in the draft directly (the focused
  editor's own insert has no stray counterpart).
- Rune has one composer and no panes, no read-only
  composer, and no transcript-selection or
  request-card focus state, so those v1 guards read
  clear; the pure rules for them are ported and
  tested, the snapshot wiring is owed with those
  surfaces.

## Verification

`src/stray_typing.rs` tests are v1's
`strayTyping.test.ts` cases adapted to Rune's key
report (plain/composed typing, navigation/space
never stray, chords never text, Option/AltGr
compositions travel, control/multi-char reports
rejected, every guard stands the redirect down,
selection blocks typing not paste);
`stray_typing_and_shift_paste_land_in_the_composer`
(`src/main.rs`) covers the wiring (insert, space
and palette/terminal/settings guards, Shift-paste
claimed with inline remembered, plain paste clears
it). `ohmyrust audit` 0 errors;
`rustfmt --check src/stray_typing.rs` clean, and
the two `main.rs` fmt diffs CI run 53149043866
named are fixed in the follow-up commit. Local
`cargo test --bin koko-rune stray`
(CARGO_BUILD_JOBS=2) was still compiling
dependencies under the r84 swarm at lane end, and
the rerun CI was queued — clippy/test verdict owed
from that run. Parity vs `4dcaca7` refs not
measured in this lane, no parity number claimed.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers): unchanged from r83.
- `@pastedN` inline token chip, read-only
  `AttachmentTextPreview`: unchanged from r83.
- Stray guards with no Rune surface yet
  (read-only composer, transcript selection,
  request-card focus): snapshot reads clear until
  those states exist.
