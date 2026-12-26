# Round38 composer paste secret catcher

Lane `feat/behav-r38` off `origin/main` `28ce2f9`; v1 judge
`6b5042c` v0.5.0 (`packages/koko-client/src/secretCatcher.ts`,
`apps/gpuix/src/composer/SecretCatch.tsx`, Composer hold wiring,
`SecretsStoreParams` in `packages/koko-client/src/types.ts`, read
via `gh api`). Audit source: behaviors-left §4 — "Composer paste
secret catcher not ported (`secret.rs` only terminal explain/fix
hold) + held-key stash refusal; secret request / prompt /
form-secret surfaces … not ported (AddSecret sheet landed)".
Picked over read-image viewer / declined-question / queue-tray
sections: detector and AddSecret daemon plumbing already existed,
the missing leg was the composer hold itself.

## Landed

- `src/secret.rs`: matches now carry `value` + suggested env
  `name` (provider defaults, assignment name wins, generic LHS
  falls back, `DATABASE_URL`/`SERVICE_URL`, `PRIVATE_KEY`/`JWT`),
  value never Debug-printed. Ported v1 `toEnvName`,
  `insertedRange`, `scanInsertedSecrets` (`MIN_INSERT` 16),
  `newHeldSecrets` (kept values not re-flagged, held runs not
  doubled, `_2` name suffixes), `relocateHeldSecrets`
  (nearest-occurrence pairing, edited-away drops alone).
- Composer hold (`src/main.rs`): draft inserts scanned from
  `poll` (insert diff vs last-seen text); every recognized key
  queues and resolves one at a time from the head. While held:
  `can_send` false, `send` refuses named ("Choose what to do
  with the key(s) first."), stash refuses (never written to the
  stash file), thread switch drops queue + text instead of
  keeping it as a per-thread draft. Large paste carrying a key
  stays inline — catcher wins over the `pasted-text.txt`
  attachment, so the value is never uploaded as a file.
- Tray (v1 copy): "Looks like an API key." / "Looks like N API
  keys.", "{Provider}, pasted just now" or "Open a project to
  store it privately" (Store disabled with no workspace), Keep
  as text / Store privately. Keys: Enter opens the form (never
  sends), primary+Enter keeps + sends once the last key
  resolves, Escape keeps / cancels the form.
- Name form (v1 `SecretNameForm`): "Store the key privately",
  "The agent gets the name, never the value", `$` mono name
  field (uppercased as typed, NAME_RULE line verbatim), env
  file `.env.local`/`.env`, first look checks both files under
  the guessed name and picks an existing git-ignored one
  (`.env` first), name/file edits re-check `secrets.target`
  after 200 ms debounce, guidance lines verbatim (tracked /
  replaces / gitignore / saved), Store blocked until a settled
  unblocked check, busy refuses cancel.
- Daemon wiring: new `PaletteCall::SecretCatchTarget`
  (`secrets.target`, no value) and `SecretStore`
  (`secrets.store {…, value, file, add_to_gitignore}` — the
  gitignore offer `secrets.add` lacks); settles intercepted in
  main (draft owner), offline store settles named inline,
  offline target check drops silent like the sheet's. Store
  settle rewrites the held run to `$NAME` with v1 spacing,
  remaining keys relocate, notice "Stored NAME in file[ and
  added it to .gitignore]". Value rides only the store call,
  redacted in Debug, never logged/stashed/drafted.

Seeded scenes hold no held keys, tray paints nothing: no parity
number claimed.

## Owed

- Secret wash highlight over held runs in the editor (v1
  `secretWash`); `$NAME` is plain text, not a mention chip
  (v1 `secretMentionPart` chip + file reference).
- Draft-project workspace on new chat (no draft-project state
  yet — same null as AddSecret), secret request / prompt /
  form-secret surfaces, Paste-from… machines clipboard.
- File picker is a two-file cycle chip, not v1's PickerMenu
  (repo-wide select-cycle deviation).
- Live-daemon `secrets.store` exercise + device test; unsigned,
  not release-ready.
