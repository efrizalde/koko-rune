# Dock history/editor structural (round 6, vs 49fe014)

Base `e87f038` (history 91.54/91.20, editor 91.29/91.00
whole-frame Δ8 light/dark vs `reference-49fe014/`, dock
mean 92.40 at the `bb9b596` report). Two structural
mismatches, both measured off the refs, not AA:

- **Editor code column 1px left.** Ref code ink starts
  x786; ours x785 on every line (indent x808 vs x807).
  Gutter 43 -> 44 in `code_line` (seeded/read-only) and
  the live editable gutter. Editor 92.19/91.88
  (+0.90/+0.88), dock region 93.76/93.48. Shift tests
  after: every ±1px move of code/gutter/breadcrumb
  loses, so the column is on the ref stem now.
- **History card stretched 7px.** Files header (h38,
  ink y794-805) plus Commit history overflowed the card:
  card bottom y818, frame strip missing (bottom band
  Δ8 27-29). v1 clips header+list at card bottom y811.
  Header+list now sit in a grow/shrink/min_h(0)/mb(-7)
  wrapper (seeded and live paths) so the pane clips
  instead of stretching the card row. History
  92.81/92.47 (+1.27/+1.27 over base, +3.01/+3.69 over
  the report's 89.80/88.78), bottom band 100.00.
  Commit ref chips pl7/pr6 (ref HEAD rect x1082-1119,
  ink x1088) for the last +0.01.

Dock 7-tab mean 93.05 (report 92.40; changes
93.27/92.85 includes the base history-stack lane,
files/pulls/previews/notes unchanged from report).
Eye-checked history/editor light vs refs: rows, chips,
graph lane, code column and frame strip read v1-like.
Residual on both tabs is text AA/fringe (shift tests
all lose); no layout mismatch left measured. Not
release-ready: unsigned, no device test.
