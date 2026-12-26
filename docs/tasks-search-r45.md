# R45 tasks search — key/title/body ranked

Lane feat/misc-r45 (base origin/main cf8b560; v1 judge
koko 7d6028d, behaviour recorded in docs/r5-tasks.md:
"search is title-substring (v1: key/title/body ranked)").

Audit of the palette/find/tasks/spaces/schedules/usage/
toasts owed list at cf8b560: palette newest-first +
spoken count, spaces palette switch rows, tasks batch
send, tasks counts/recently-done, usage activity chart
all already landed. Tasks page search was still
title-substring only — a task whose key or body held
the query never showed. Picked as the highest owed
behaviour that lands complete in one lane.

Landed: `visible_tasks` ranks a non-empty query
exact key > key prefix > key substring > title prefix
> title substring > body substring, case-insensitive,
stable inside a tier, filter/show-done gates unchanged.
No query keeps list order, so seeded scenes (empty
query) are byte-identical; keyboard sequence and board
columns read the same ranked order they paint.

Owed, named: structured `data.problem` parsing,
quick-add scope chip, drag reorder, title/body in-place
editing, toast hover-pause/close, usage hover card,
schedules duplicate/share, spaces Ctrl+1..9/reorder/
attention dots, MoveToSpace "New space…" row.
