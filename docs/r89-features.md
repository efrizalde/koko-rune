# r89 features: prompt-link cap in code units

Gap: `src/features.rs` capped prompt-link text and named
fields (`repo`/`provider`/`model`/`pr`) by character count.
v1 caps by UTF-16 code units (`cap` in
`packages/koko-client/src/promptLinks.ts` at pin `4dcaca7`):
an astral character straddling the 8000-unit
`PROMPT_LINK_MAX` is dropped whole so the draft never
carries a lone surrogate half, and a character ending
exactly at the cap is kept. The port kept the straddling
character (8000th char), so a shared link near the cap
prefilled different text than v1, and `prompt_link_href`
shared text v1 would have trimmed.

Evidence: v1 `promptLinks.ts` `cap`/`cleanLinkPrompt`/`clean`
at `4dcaca7`, and its own test
`packages/koko-client/tests/prompt-links.test.mjs`
("the length cap never splits a character in half":
7999 `a` + emoji -> 7999 `a`; 7998 `a` + emoji kept;
model 127 `m` + emoji -> 127 `m`).

Port: `cap_code_units` in `src/features.rs`, used by
`clean_link_prompt` (parse + href) and the named-field
cleaner in `parse_prompt_link`. One test mirrors the v1
cases. Wiring unchanged (`main.rs` already calls both).

Not this lane (verified still open, needs `main.rs`):
repo-origin matching (`promptLinkRepoRemote` /
`findPromptLinkProject` / `promptLinkRepoLabel`) — the
port still matches `repo` by project id/name only and
shows the raw repo value in the not-added notice.
