# Pulls r80: GitLab "merge request" timeline noun

Base `16f9f75`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx`
(`requestName`, `describe`, `emptyText`),
`timeline/model.ts`. Prior slice: docs/pulls-r79.md.

## Audit

v1 derives `requestName` from the detail URL
(`isGitLabMergeRequest`): GitLab reads "merge
request", everything else "pull request". It rides
every state headline (opened / ready / draft /
merged / closed / reopened) and the timeline empty
text. Rune hardcoded "pull request" in
`TimelineEvent::headline` and the empty text, so a
GitLab merge request's history read "opened this
pull request", "merged this pull request", and
"Nothing has happened on this pull request yet."

## Landed

- `src/dock_rpc.rs`: `headline(request_name)` ports
  v1 `describe` with the noun threaded through the
  six state arms; other arms unchanged.
- `src/dock.rs`: `pr_request_name(url)` over the r79
  `is_gitlab_merge_request` port; opened row, event
  headlines, and the per-filter empty text read it
  from the detail URL already in scope.
- Test extended in
  `timeline_body_clamp_and_cap_host_follow_v1`
  (GitLab/GitHub/empty noun, all six state headlines
  in merge-request form).

## Verification

`rustfmt --edition 2024` applied to both files.
Targeted check after the first push; results in the
lane report. Branch CI gates clippy/test. Parity vs
`4dcaca7` refs not measured in this lane (seeded
timeline is a GitHub pull request; GitLab wording
paints only for merge-request URLs, and the GitHub
strings are byte-identical to before).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox and avatars, Address feedback
  and the comment box (Timeline.tsx, same audit);
  check Fix-with-agent / open-in-Koko / Actions link
  (r74); viewState section/scroll restore with the
  surfaces that paint them.

Not release-ready: unsigned, no device test.
