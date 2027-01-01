# Round85 sidebar: Local child loads

Lane `feat/r85-sidebar` off origin/main `6a8738a`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/live.ts` `loadChildren`/`applyActivity`/
`handleLiveEvent`/`upsertThread`/`loadSelectedChildren`,
`nav/childLoads.ts`, `packages/koko-client/src/
subagents.ts` `isChildThread`). No parity number vs
`4dcaca7` claimed; seeded rows carry no local
children, so seeded paint is unchanged.

## Gap

- The r83/r84 remainder "runtime-task agent child
  loads (`loadChildren` on `runtime_task_started`
  kind=agent)" and "nav-children removal on archive":
  provider subagents and delegated children are left
  out of `threads.list`, and nothing locally ever
  asked for them per parent, so a local agent's
  child rows never appeared in the sidebar at all
  (child-row painting existed only for delegated
  remote children, r59: `nested_child` required a
  machine tag, and `apply_lists` hid every local
  child). Live child updates and archive removal
  had no held map to fold into either.

## Port

- Held children beside the cursor list
  (`ThreadListState::children`, v1 nav `children`):
  list reads never replace them, they ride
  `lists_from_cache` after the top-level rows (a
  daemon that lists a child itself wins, no id
  twice), and a reconnect starts over with the
  socket, as v1's client swap does.
- Loads (`threads.list {parent_thread_id}`, v1
  `loadChildren`) queue per parent and drain in the
  session loop, so a burst coalesces into one read
  per parent and a trigger mid-read queues one
  trailing read (v1 `ChildLoads`). Triggers, as v1:
  an agent runtime task starting or finishing (not
  an update), an activity summary with
  `active_agents`/`active_children` at work, and
  opening a thread (including the one open at
  connect). A refused read is swallowed (v1's
  catch); a transport loss still ends the session.
- The fold keeps v1's rules: only child rows
  (subagent/delegated) that are not archived land,
  a held row is never wound back past its
  `last_seq`, absence removes nothing, and the
  lists post only when a row changed.
- Live events fold at once (v1 `upsertThread` child
  branch): a `thread_created`/`thread_updated`
  child replaces its held copy, an archived child
  or an inbound record leaves the map, and
  `thread_archived` clears any held child copy
  beside the row/signals fold from r83. A dismissed
  child that works again returns through the
  existing `child_dismissed` rule.
- Painting: a named parent nests, local or remote
  (`is_nested_child` drops the machine-tag
  requirement); `apply_lists` lists a child under
  its root's project (parent chain walked, orphan
  keeps its own project), a parentless child stays
  hidden, and a Pal thread's children stay with the
  desk strip. Projects/Recents/Activity nesting,
  folds, dismissal and the reveal plan then read
  local children exactly as remote ones.

## Remaining

- Remote-machine child loads (v1 `remoteLive.ts`
  `loadChildren` for an open thread on another
  machine; delegated remote children already nest
  through the merge), remote delegations records
  (`delegations.remote_list`), create-coordinator
  draft-purpose plumbing (composer/send surface),
  remote-machine paging, and the r67 remainder list
  (hover prefetch, Reveal fade, card-press split,
  worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `child_loads_match_v1` (`src/daemon.rs`:
triggers, summary parents, fold/stale/archive),
`local_child_lists_under_its_parent` (`src/main.rs`),
`nested_children_attach_to_root_not_sections`
updated (`src/projects.rs`). Verification recorded
in the lane report; full compile/test/clippy on CI.
