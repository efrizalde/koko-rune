# r92 pals onboarding refusal copy (judge koko 4dcaca7 v0.5.8)

Base `8d5cb0b`. v1 read via `gh api` at `4dcaca7`:
`apps/gpuix/src/pals/Onboarding.tsx` finish catch —
`setError(problemSentence(err, { action: 'save your
Pal setup' }))`, rendered as the red error line; and
`apps/gpuix/src/problems/sentence.ts`
(`problemSentence`: describeProblem headline + body,
copy-details clause dropped).

## Gap

The port's onboarding settle (`src/pals_ui.rs`
`onboarding_settled`) put the raw daemon refusal
straight into the error line ("version moved",
wire jargon included). This was the audit's
onboarding "refusal copy" remainder, verified still
open at base; the shared `problemSentence` port
(`crate::rest::TaskFailure::sentence`) already
served chat-apps refusals (r55) but onboarding
never used it.

## Fixed

- Finish refusal now goes through
  `TaskFailure::from(reason).sentence("save your
  Pal setup")`, v1's exact action words. Dialog and
  fields still kept for another press, as v1.
- The malformed-reply line ("The daemon did not
  save your Pal setup.") is unchanged: it is
  already a sentence, not a daemon refusal.
- Test `onboarding_finish_updates_opens_and_lands_chat_apps`
  now pins the sentence shape instead of the raw
  words.

## Verification

- `cargo fmt` clean; ohmyrust audit 0 errors.
  CI run 53238986665 linux: fmt + clippy
  `-D warnings` green, targeted test
  `onboarding_finish_updates_opens_and_lands_chat_apps`
  ok; workspace suite 1256 passed / 4 failed, the
  failures unrelated to this lane
  (`attached::one_file_spelled_differently_is_attached_once`,
  `pull_follow::unknown_mergeability_keeps_last_known_and_rechecks_once`,
  `composer_paste_attaches_image_files_and_large_text`,
  `section_header_summary_keys_and_space_swap`).
  Local targeted run was stopped under lane
  contention once CI had the verdict.
- No parity number claimed; no seeded scene covers
  an onboarding refusal. Not release-ready:
  unsigned, no device test.

## Owed

- Onboarding glass paint, inline catalog anchoring,
  busy spinner, Skip/Back/custom wait mid-save
  (audit §2), untouched here.
