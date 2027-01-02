# r90 features: prompt-link repo-origin matching

Gap: the r89 owed item. `open_prompt_link` matched a
prompt link's `repo` by project id/name only and showed
the raw repo value in the not-added notice, so a vendor
URL (`https://github.com/owner/repo/pull/45`,
`git@github.com:owner/repo.git`, `github.com/owner/repo`)
never matched its project, a same-named project from
another owner could match a plain name it should not,
and a credential riding in the link could be shown in
the notice.

Evidence: v1 at pin `4dcaca7` —
`packages/koko-client/src/promptLinks.ts`
(`promptLinkRepoRemote` / `promptLinkRepoLabel` /
`findPromptLinkProject`), its test
`packages/koko-client/tests/prompt-links.test.mjs`
("vendor codebase URLs resolve to their origin
repository", "a vendor URL matches only the project
whose origin it is"), and
`apps/gpuix/src/transcript/promptLinkOpen.ts` (a vendor
pull-request URL names its repository when no `repo`
does; the refusal label is the origin).

Port: `prompt_link_repo_remote`, `prompt_link_repo_label`
and `prompt_link_project_index` in `src/features.rs`,
mirroring the v1 cases in one test. `Project` in
`src/main.rs` now carries `remotes` (wire
`repo.remote` plus group members' `repos[].remote`,
previously dropped), and `open_prompt_link` matches
through the new index, falls back to a vendor PR URL
for the named repo, and labels the refusal by origin.
Plain name/path matching gains v1's path and
path-suffix arms alongside id/name. Optimistic/test
`Project` initializers in `src/projects.rs` gain the
empty `remotes` field mechanically.

Not this lane: fragment handling in `parse_prompt_link`
(v1 "a fragment never injects query parameters") is
still open in the same file for a later round.
