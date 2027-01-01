# Composer r89: attachment byte sizes round half-up like v1

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
`packages/koko-client/src/textPreview.ts`
`formatBytes` at the pin — promote at 1023.5 of a
unit, `Math.round` from 100 up, otherwise
`toFixed(1)` with a trailing `.0` stripped — and
its test (`512 B`, `1.5 KB`, `256 KB`, `3 MB`,
`1023 KB`, `1 MB` just under a MiB). Re-verified
on current main (`9a15932`): Rune's
`pasted_text::format_bytes` formatted the f64
value with Rust `{:.1}`, which rounds half-even,
where JS `toFixed(1)` rounds half-up. An exact
quarter-unit size therefore read one tenth low:
1280 B as "1.2 KB" (v1 "1.3 KB"), a 4352 B paste
chip as "4.2 KB" (v1 "4.3 KB"). The same helper
feeds the paste-notice meta, the preview's
truncated note, and the spoken attached line, so
all three carried the wrong tenth. No seeded
frame carries a tie size, so parity frames bound
the surface, not this slice. (Other Rune
`format_bytes` copies already round half-up in
integer tenths; this one was missed.)

## Port

- `src/pasted_text.rs`: `format_bytes` is v1
  `formatBytes` in integer math (u128, so the
  scaling cannot overflow): promote while
  `size >= 1023.5 * unit`, whole half-up from 100
  up, integer tenths half-up below with `.0`
  stripped. The f64 path and its clippy
  expectation go.

## Verification

Recorded in the lane report; no parity number
claimed in this lane. The meta test gains the
tie cases (`1280 -> 1.3 KB`, `4352 -> 4.3 KB`)
plus v1's `256 KB` / `3 MB` cases; the existing
promotion cases (`1023 KB`, `1 MB` under a MiB)
stay.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers), `@pastedN` inline token chip,
  sent-message preview "Edit as draft", the
  remote-machine relay leg, rapid-press
  `effortPending`, picker refusals, and the
  new-chat background start: unchanged from r88.
- Duplicate picked/dropped files are not deduped
  by path identity (v1 `attached.ts`
  `fileKey`/`newFiles` + `alreadyAttachedText`):
  attaching the same file twice makes two chips.
  Wiring needs a path on the chip in `main.rs`,
  outside this lane's ownership.
