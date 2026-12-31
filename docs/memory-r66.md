# Memory settings + saved memories (r66, pin 44e1640)

Port of the desktop half of koko #2357 (experimental
shared project memory) on top of the existing
Settings > Memory / SavedMemories surface. Audit:
`docs/refs-44e1640.md`. Judge files at `44e1640`:
`apps/gpuix/src/settings/Memory.tsx`,
`apps/gpuix/src/pals/SavedMemories.tsx`,
`apps/gpuix/src/pals/memory.ts`,
`packages/koko-client/src/{types,pals}.ts`.

## Landed

- Project scope everywhere the wire carries one:
  `Scope::Project` (`project:<id>` key,
  `{kind:"project",project_id}`), `memory.scopes`
  order user < pal < project then label, and
  `pals_rpc::MemoryScope::Project` so
  `memory.changed` for a project re-reads its list.
- Settings > Memory: "Project memory" section with
  Experimental badge and the "Remember what agents
  learn" switch, shown only when the daemon settings
  document carries `project_memory` (absent hides
  it, as in v1); flipping it queues the
  whole-document `settings.update` with
  `project_memory.enabled` patched. The section
  shows while scopes load and when nothing is saved,
  and the scope row reads the switch value for a
  project scope ("Project memory is off, so agents
  don't read them.").
- Default scope is v1 `current`: chosen, else last
  shown holding something, else first holding
  something, else first — an empty "About you" no
  longer hides a project's memories.
- Delete all (project scope only): ghost danger
  button beside the scope Select, 420 AlertDialog
  verbatim, `memory.clear {scope, confirm:true}`,
  notice "Deleted the memory of <label>", list +
  scopes re-read. Escape closes the confirm.
- Saved memories: project entries group by
  Preferences / Decisions / Fixes / Finished work
  (`project.kind`), entry editor shows the
  provenance line (`projectMemorySource`) with
  "Open chat" while that thread still exists, and
  the delete dialog names every agent in the
  project plus the replaced-versions clause.
- "Saved memories" heading carries the Experimental
  badge on a project scope; settings search gains
  the `memory-project` section entry verbatim.

## Honesty / gaps

- Daemon protocol is known and used as-is
  (`memory.scopes/list/search/read/update/delete/
  clear`, `settings.project_memory.enabled`);
  capture/distill ships in the bundled kokod, no
  Rune code. Nothing is faked: no switch without
  the daemon section, no project rows without
  `memory.scopes` naming them.
- Loading skeletons, the screen-reader announcer,
  and toast paint remain the pre-existing gaps of
  this surface (plain "Reading memories…" / inline
  notice), unchanged by this lane.
- `pals_rpc::MemoryEntrySummary` still does not
  carry `project` details; nothing consumes it —
  the painted surface parses entries in
  `pals_memory`.
- No refs re-captured and no parity number vs
  44e1640; the seeded memory scene is unchanged.
  Not release-ready: unsigned, device retest
  pending.
