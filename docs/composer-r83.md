# Composer r83: branch-resume notice

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r82.md` remaining list ("branch
notice") and v1 source at the pin
(`composer/BranchNotice.tsx`,
`packages/koko-client/src/branchNotice.ts` + its
test, `Composer.tsx` `above` stack). Rune has no
branch-mismatch surface at all (r67 noted the
denied-read negative-cache delta had nothing to
attach to), and `ThreadRow` does not even carry
the wire `branch` the notice reads. No seeded
frame carries a branch mismatch, so parity
frames bound the surface, not this slice.

## Gap (v1 behaviour)

- A settled (idle/failed), local, non-free-chat
  thread that last ran on a recorded branch, not
  in a worktree and not a group, shows a quiet
  tray above the composer when the checkout is
  now on another branch: branch glyph + "Last
  ran on X → now on Y. Sending resumes it on
  Y.", the full "This thread last ran on …"
  line as its tip/label. It never blocks
  sending; the send records the current branch
  and the notice clears.
- The checkout branch reads through
  `git.branches {project_id}` (`current`),
  cached 5s per project, refreshed forced when
  the window becomes visible again and on a 15s
  tick while settled and visible — never on a
  keystroke, never during a running turn. One
  read in flight per project.
- A denied/gone checkout (`not_found` /
  `permission`) is remembered in the shared
  negative cache for its window and shows no
  stale branch; a transient failure keeps the
  last known branch; a success forgets the
  miss. Matching, unknown/detached, worktree,
  group, remote, running/archived and
  unrecorded threads show nothing.

## Port

- `src/branch_notice.rs`: `branchNotice.ts`
  1:1 (eligibility, mismatch, text) plus the
  per-project read cache (5s, one in flight,
  force on visibility/15s tick) as pure state
  the poll drives.
- Wire `branch` rides `daemon::ThreadRow` into
  the composer's `Thread`; the read goes out as
  a features call whose daemon arm applies the
  negative-cache rule above and settles the
  current branch (or keeps the stale one on a
  transient failure).
- The tray paints in the composer column above
  the card (v1 `TrayFrame` + `BranchNoticeView`
  metrics), after the aside cards.

## Verification

`cargo fmt --check` clean; `ohmyrust audit`
0 errors. `src/branch_notice.rs` tests are v1's
`branchNotice.test.ts` cases (settled mismatch +
exact text, matching/worktree/remote/running/
group/unrecorded/unknown show nothing) plus the
read-cache clock (mount read, in-flight absorb,
5s cache, 15s forced tick, visibility force,
hidden beats pass, transient keep, eligibility
loss/regain); they pass standalone
(`rustc --test`). `branch_notice_tray_paints_
only_on_a_mismatch` (`src/main.rs`) covers the
painted tray and its matching/running hides.
Local clippy/test builds blocked by disk quota
(os error 122, in `ring`'s cc step) on this VM,
and CI was still queued behind the r83 swarm at
lane end — clippy/test verdict owed from that
run. Parity vs `4dcaca7` refs not measured in
this lane, no parity number claimed.

## Remaining (exact)

- Tray sections beyond queued (subagents,
  tasks, helpers): unchanged from r82.
- `@pastedN` inline token chip, read-only
  `AttachmentTextPreview`: unchanged from r82.
- Shift-paste through the stray-typing
  redirect: unchanged from r82.
