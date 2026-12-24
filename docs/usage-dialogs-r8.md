# Round8: usage dialogs + terminal VT modes

Highest-value live pieces from the two owed lists
(`docs/usage-limits.md`, `docs/terminal-r5.md`), recorded
from v1 `49fe014` (still latest koko main at lane start):
`apps/gpuix/src/usage/{PooledDialogs,UsagePage}.tsx`,
`apps/gpuix/src/terminal/{vt,keys,title}.ts(x)`,
`Terminal.tsx` focus/paste handlers. Nothing cloned;
shapes in `src/features.rs` / `src/terminal.rs`, paint in
`src/main.rs`, wire through the existing feature leg.

## Usage dialogs landed

- Pooled dialog: the card's "Pooled · N machines" line is
  now the v1 button. 512 dialog, account-name header,
  contributor machines with Live / "Last seen … · stale",
  freshest-reading line, banked-credit count, Done.
- Redeem dialog: "Use reset" paints when the entry is
  redeemable (was count-only, no dead button). Confirm
  names account + window, window segmented when >1
  (wire name, label fallback when unnamed, first window
  default), live `usage.reset_credit.redeem
  {provider:{kind,instance}, window, confirm:true}`,
  provider answer verbatim (failure red + retry, success
  Done), close refused while busy, success re-reads
  limits (v1 onDone = refreshAll). Transport loss settles
  through `feature_in_flight` like every feature call.
- Pricing + quota-source dialogs, tracked-providers menu
  and forecast landed round9 (docs/usage-r9.md). Still
  owed: provider marks (sign-in action + fill/tab
  persistence landed round10,
  docs/owed-term-signin-r10.md).

## Terminal VT landed

- Bracketed paste (`CSI ?2004h/l`): tracked in the fold;
  paste wraps `ESC[200~…ESC[201~` and strips ESC from the
  pasted text (v1 `terminalPaste`); newlines to CR first.
- Focus reporting (`CSI ?1004h/l`): focus in/out sends
  `ESC[I`/`ESC[O` through the ordered input stream;
  enabling answers immediately with the current focus
  (v1 vt `privateMode`), drained from the fold into the
  same stream.
- Escape sequences split across output chunks are carried
  whole (CSI, OSC, DCS/SOS/PM/APC strings, charset
  intermediates) instead of leaking params as text;
  unterminated past 64 KiB is dropped, never wedging.
  String-sequence payloads (DCS etc.) no longer print.
- OSC 0/2 titles: stored (200-char cap, v1), tab label
  shortened as v1 `shortTitle` (shell-executable paths →
  shell name, `user@host:path` → path); daemon titles get
  the same shortening.
- Soft reset `CSI !p` (v1 `softReset`): application
  cursor + bracketed paste off, wrap on, focus reporting
  kept. RIS also clears the new modes + title.
- Full VT grid landed round9 (docs/usage-r9.md);
  selection/copy/find + mouse wiring round10
  (docs/owed-term-signin-r10.md). Still owed:
  visibility/activity votes. Seeded terminal scene
  unchanged by construction (no modes set, title `zsh`).

No v1 reference PNG for these dialogs, so no Δ8 is
claimed; judged against the recorded v1 layout. Not
release-ready: unsigned, no device test.
