# v1 delta audit: d80a6a2 (0.4.3) -> 4f45f35 (0.4.3)

Audit 2026-12-24. Koko main moved again during the
d80a6a2 chase (refs capture in flight), so the pin chases
the newer sha per standing instruction. Pin target
`4f45f35b6b44cab0ce3e64782cbf95632a47c874` (merge PR #1696
project-folder pull request; verified main at re-check).
Compare `d80a6a2...4f45f35`: 5 commits, 9 files —
`environment/Panel.tsx`, daemon rpc/remote_tests, cli
folders, protocol methods/network, client types, GUIDE.
Version stays 0.4.3, FORK unchanged (no native/ change).

Wire additive only: `github.pr.create` gains `root_id`
(defaulted, feature `projects.roots.pull_request.v1`).
Desktop: environment panel can open a PR from a project
folder (scoped `root_id`, feature-gated, folder rows hide
Show PRs and issues) and hides the PR separator when no
rows show (032056a). Daemon/cli halves arrive via bundled
pin. Desktop folder-PR action is **owed** with the rest of
the project-folder git actions (`docs/v1-d80a6a2-delta.md`);
seeded frames snap-neutral (environment menu interaction
only). Seed shapes unchanged.

The d80a6a2 refs capture was superseded before filing:
sidebar/r2/dock/r5 workflows had succeeded at d80a6a2,
r4 still running; none of those artifacts are filed.
Capture re-runs at 4f45f35 (`docs/refs-4f45f35.md`).
Until it lands and parity is re-measured, numbers stay
labelled vs `reference-49fe014/`, never as vs latest main.
