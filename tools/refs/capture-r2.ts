/**
 * Capture the v1 (`a29d4c6`) R2 reference scenes, light + dark:
 * transcript tail, composer draft, model picker.
 *
 * Copied into the v1 checkout at `apps/gpuix/scripts/refs-capture-r2.ts`
 * by `capture-v1-r2.sh` (module resolution) and run there with bun
 * under Xvfb. Not part of the Rune build.
 *
 *   bun scripts/refs-capture-r2.ts <transcript|composer> <out-root>
 *
 * Scenes are the Exact-era seeded states the R2 gates were measured
 * against (transcript 91.9 / composer 95.3 / picker 91.0), re-shot at
 * `a29d4c6`: fakedaemon `full` profile + "Transcript parity fixture"
 * tail for transcript; `composer` profile + Free-chat draft with the
 * stored Codex / GPT-6.1-Sol / Low choices for draft + picker. The
 * shell script starts the matching fakedaemon profile per group.
 *
 * Env in: REFS_SCRATCH, KOKO_URL/KOKO_TOKEN. Everything else pinned.
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const group = process.argv[2]
const out = process.argv[3]
if ((group !== 'transcript' && group !== 'composer') || !out) {
  throw new Error('usage: refs-capture-r2.ts <transcript|composer> <out-root>')
}
mkdirSync(out, { recursive: true })
const scratch = process.env.REFS_SCRATCH ?? path.join(out, 'scratch')
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** fakedaemon tid(13): the seeded transcript fixture thread. */
const TRANSCRIPT_ID = '01a2583e-0000-7000-8000-000000000013'
const TRANSCRIPT_TITLE = 'Transcript parity fixture'

type App = Awaited<ReturnType<typeof launch>>

/** Stored client choices the draft/picker references were captured
 * with (`koko.composer.choices` in `<data>/gpuix-ui.json`, see v1
 * `composer/store.ts` + `shell/persist.ts`): Free chat, Codex,
 * GPT-6.1-Sol, Low. Fresh-install defaults (Claude Code, no model)
 * are a different scene than the gate was measured on. */
function seedComposerChoices(dataDir: string) {
  const choices = {
    'koko.composer.choices': {
      draft: {
        mode: null,
        provider: { kind: 'codex', instance: 'default' },
        models: { codex: { model: 'gpt-6.1-sol', effort: 'low' } },
        projectId: null,
        worktree: null,
        group: null,
      },
      favorites: [],
      recents: {},
    },
  }
  writeFileSync(path.join(dataDir, 'gpuix-ui.json'), JSON.stringify(choices) + '\n')
}

async function launchSeeded(theme: 'light' | 'dark', threadTitle?: string) {
  const dir = path.join(scratch, `${group}-${theme}`)
  for (const sub of ['data', 'client', 'credentials']) {
    mkdirSync(path.join(dir, sub), { recursive: true })
  }
  if (group === 'composer') seedComposerChoices(path.join(dir, 'data'))
  const app = await launch({
    command: 'bun',
    args: [path.join(import.meta.dir, '../src/main.tsx')],
    env: {
      GPUIX_BACKGROUND: '1',
      KOKO_APPEARANCE: theme,
      KOKO_OPAQUE: '1',
      KOKO_WINDOW_MATERIAL: 'solid',
      KOKO_REDUCED_MOTION: '1',
      KOKO_WINDOW_SIZE: '1280x820',
      // Transcript footer times are local clock; pin UTC so the
      // 2026-12-09T09:1xZ seed reads 9:1x AM on any runner.
      TZ: 'UTC',
      ...(threadTitle ? { KOKO_GPUIX_THREAD: threadTitle } : {}),
      KOKO_ENVIRONMENT_NAME: 'This computer',
      KOKO_URL: process.env.KOKO_URL ?? 'http://127.0.0.1:44173',
      KOKO_TOKEN: process.env.KOKO_TOKEN ?? 'parity',
      KOKO_DATA_DIR: path.join(dir, 'data'),
      KOKO_CLIENT_CONFIG_DIR: path.join(dir, 'client'),
      KOKO_GPUIX_CREDENTIALS_DIR: path.join(dir, 'credentials'),
    },
  })
  await app.getByTestId('app-ready').waitFor({ timeoutMs: 90_000 })
  return app
}

/** Wait until `probe` holds; on timeout save a debug shot and fail.
 * A connecting/onboarding/error frame is never filed as a reference. */
async function until(
  app: App,
  theme: string,
  what: string,
  probe: () => Promise<boolean>,
  timeoutMs = 60_000,
) {
  const deadline = Date.now() + timeoutMs
  for (;;) {
    const ok = await probe().catch(() => false)
    console.log(`[refs] ${group} ${theme}: ${what}=${ok}`)
    if (ok) return
    if (Date.now() > deadline) {
      await app
        .screenshot({ path: path.join(out, `debug-${group}-${theme}.png`) })
        .catch(() => {})
      throw new Error(`${group} ${theme}: ${what} never appeared`)
    }
    await sleep(1000)
  }
}

/** Dismiss the fresh-config Machines intro; fail on any error toast. */
async function cleanFrame(app: App, theme: string) {
  // The intro can land a beat after the seeded sidebar; give it
  // that beat, or it covers the scene and text probes behind the
  // scrim never match (first R2 CI run).
  await sleep(1000)
  if ((await app.getByTestId('network-intro').count()) > 0) {
    // The intro can dismiss itself between count and click
    // (refs-r2 run 52992270940 at 4dcaca7 died here; the
    // dock/r4/r5/v052 captures already carry this guard).
    await app.getByTestId('network-intro-later').click().catch(() => {})
    await sleep(1000)
  }
  await until(app, theme, 'clean', async () =>
    (await app.getByTestId('network-intro').count()) === 0 &&
    (await app.getByText('Something went wrong').count()) === 0,
  20_000)
}

/** Select the seeded thread, retrying the row click until
 * `probe` holds. At v1 a29d4c6 the sidebar Pals section
 * loads async and shifts every project row down ~54px; a
 * click dispatched at pre-shift bounds lands on the row
 * above (r5 dark capture 51849331395 selected Approval
 * fixture, transcript-tail never appeared). Bounds
 * re-read per attempt, so a retry after layout settles
 * hits the seeded row. The caller's `until` still owns
 * the final debug shot. */
async function selectThread(
  app: App,
  theme: string,
  threadId: string,
  probe: () => Promise<boolean>,
) {
  for (let attempt = 1; attempt <= 6; attempt++) {
    await app.getByTestId(`thread-${threadId}`).click()
    await cleanFrame(app, theme)
    const deadline = Date.now() + 10_000
    for (;;) {
      if (await probe().catch(() => false)) return
      if (Date.now() > deadline) break
      await sleep(1000)
    }
    console.log(`[refs] ${theme}: seeded click ${attempt} missed, retrying`)
  }
}

async function captureTranscript(theme: 'light' | 'dark') {
  const app = await launchSeeded(theme, TRANSCRIPT_TITLE)
  try {
    await until(app, theme, 'seeded-thread', async () =>
      (await app.getByTestId(`thread-${TRANSCRIPT_ID}`).count()) > 0)
    // Select by row (restore timing must not decide the scene), then
    // wait for the fixture tail to paint before framing it.
    // Testids, not text: prose/inline-code text nodes split, and
    // getByText matched nothing on a correctly painted tail
    // (second R2 CI run, debug shot was the exact scene).
    // turn-row:u4 is the last seeded user turn ("What about
    // metrics?"), so its presence frames the tail.
    const tail = async () => {
      const surface = await app.getByTestId('transcript-surface').count()
      const rows = await app.getByTestId('turn-row:u4').count()
      console.log(`[refs] ${group} ${theme}: surface=${surface} tail=${rows}`)
      return surface > 0 && rows > 0
    }
    await selectThread(app, theme, TRANSCRIPT_ID, tail)
    await until(app, theme, 'transcript-tail', tail)
    await cleanFrame(app, theme)
    // Park on the empty titlebar centre: over transcript content the
    // pointer would paint a turn hover footer into the reference.
    await app.mouse.move({ x: 700, y: 23 })
    await sleep(1500)
    const dir = path.join(out, 'transcript', 'reference-2f5f43a')
    mkdirSync(dir, { recursive: true })
    const file = path.join(dir, `rich-bottom-${theme}-1280x820.png`)
    await app.screenshot({ path: file })
    console.log(`[refs] wrote ${file}`)
  } finally {
    await app.close().catch(() => {})
  }
}

async function captureComposer(theme: 'light' | 'dark') {
  const app = await launchSeeded(theme)
  try {
    await until(app, theme, 'seeded-sidebar', async () =>
      (await app.getByTestId('new-chat').count()) > 0 &&
      (await app.getByText('Alpha Service').count()) > 0)
    await app.getByTestId('new-chat').click()
    await cleanFrame(app, theme)
    // New-chat scope resolves to the current project (Alpha), not
    // the stored Free-chat choice; pick Free chat in the headline
    // picker, which is the draft scene the gate was measured on.
    await until(app, theme, 'draft-headline', async () =>
      (await app.getByTestId('heading-project').count()) > 0)
    await app.getByTestId('heading-project').click()
    await until(app, theme, 'headline-menu', async () =>
      (await app.getByTestId('heading-project-free').count()) > 0)
    await app.getByTestId('heading-project-free').click()
    await sleep(1000)
    // Draft scene: Free-chat headline + seeded Codex model chip.
    await until(app, theme, 'draft', async () => {
      const draft = await app.getByTestId('draft').count()
      const composer = await app.getByTestId('composer').count()
      const label = await app.getByTestId('model-label')
        .textContent().catch(() => '')
      const hero = await app.getByTestId('draft-hero')
        .textContent().catch(() => '')
      console.log(`[refs] ${group} ${theme}: draft=${draft} composer=${composer} hero=${JSON.stringify(hero)} model=${JSON.stringify(label)}`)
      return draft > 0 && composer > 0 && hero.includes('Free chat') &&
        label.includes('GPT-6.1-Sol')
    })
    await cleanFrame(app, theme)
    await app.mouse.move({ x: 1200, y: 700 })
    await sleep(1500)
    const dir = path.join(out, 'composer', 'reference-2f5f43a')
    mkdirSync(dir, { recursive: true })
    const draft = path.join(dir, `draft-${theme}-1280x820.png`)
    await app.screenshot({ path: draft })
    console.log(`[refs] wrote ${draft}`)

    // Model picker over the same draft. Click bounds can lag a
    // screen transition off macOS; wait for stable bounds first
    // (v1 composer/conversation.verify.ts does the same).
    const picker = app.getByTestId('model-picker')
    let last = ''
    await until(app, theme, 'picker-bounds-stable', async () => {
      const bounds = JSON.stringify(await picker.bounds())
      const stable = bounds === last && bounds !== 'null'
      last = bounds
      return stable
    }, 20_000)
    await picker.click()
    await until(app, theme, 'picker-panel', async () =>
      (await app.getByTestId('model-picker-panel').count()) > 0 &&
      (await app.getByTestId('model-search').count()) > 0 &&
      (await app.getByTestId('model-row-gpt-6.1-sol').count()) > 0 &&
      (await app.getByTestId('model-tab-claude-code:default').count()) > 0)
    await cleanFrame(app, theme)
    // Park below the composer, outside the panel: no hover paint on
    // a model row, and a move (not a press) never dismisses it.
    await app.mouse.move({ x: 500, y: 650 })
    await sleep(1500)
    if ((await app.getByTestId('model-picker-panel').count()) === 0) {
      throw new Error(`${theme}: picker panel closed before capture`)
    }
    const file = path.join(dir, `model-picker-${theme}-1280x820.png`)
    await app.screenshot({ path: file })
    console.log(`[refs] wrote ${file}`)
  } finally {
    await app.close().catch(() => {})
  }
}

if (group === 'transcript') {
  await captureTranscript('light')
  await captureTranscript('dark')
} else {
  await captureComposer('light')
  await captureComposer('dark')
}
console.log('[refs] done')
