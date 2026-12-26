/**
 * Capture the v1 (`6b5042c`) R5 reference scenes, light +
 * dark: projects (add-project menu), palette, find in
 * thread, terminal dock pane, tasks page, machines
 * (settings tab), onboarding hero.
 *
 * Copied into the v1 checkout at `apps/gpuix/scripts/
 * refs-capture-r5.ts` by `capture-v1-r5.sh` and run there
 * with bun under Xvfb. Not part of the Rune build.
 *
 *   bun scripts/refs-capture-r5.ts <out-root>
 *
 * One launch per theme on the transcript fixture thread
 * (fakedaemon `r5` profile, xtask/src/seed_r5.rs), plus a
 * second launch per theme with `KOKO_ONBOARDING=1` for the
 * hero (the gate the app itself uses to reopen it). Scenes
 * run through the real user route. Probes are testids from
 * the v1 source, never text.
 *
 * Env in: REFS_SCRATCH, KOKO_URL/KOKO_TOKEN. Everything else
 * pinned (appearance, opaque, Solid, reduced motion,
 * 1280x820, `This computer`, TZ=UTC, fresh scratch dirs).
 */
import { mkdirSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const out = process.argv[2]
if (!out) throw new Error('usage: refs-capture-r5.ts <out-root>')
mkdirSync(out, { recursive: true })
const scratch = process.env.REFS_SCRATCH ?? path.join(out, 'scratch')
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** fakedaemon tid(13): the seeded transcript fixture thread. */
const THREAD_ID = '01a2583e-0000-7000-8000-000000000013'
const THREAD_TITLE = 'Transcript parity fixture'

type App = Awaited<ReturnType<typeof launch>>

async function launchSeeded(
  theme: 'light' | 'dark',
  extra: Record<string, string> = {},
) {
  const dir = path.join(
    scratch,
    `r5-${theme}${extra.KOKO_ONBOARDING ? '-onboarding' : ''}`,
  )
  for (const sub of ['data', 'client', 'credentials']) {
    mkdirSync(path.join(dir, sub), { recursive: true })
  }
  const app = await launch({
    command: 'bun',
    args: [path.join(import.meta.dir, '../src/main.tsx')],
    env: {
      GPUIX_BACKGROUND: '1',
      KOKO_APPEARANCE: theme,
      KOKO_OPAQUE: '1',
      KOKO_WINDOW_MATERIAL: 'solid',
      KOKO_REDUCED_MOTION: '1',
      // Group projects gate on daemon >= 0.15.0; the seed
      // reports the v1 app version, so force the menu on.
      KOKO_GROUPS: '1',
      KOKO_WINDOW_SIZE: '1280x820',
      TZ: 'UTC',
      KOKO_GPUIX_THREAD: THREAD_TITLE,
      KOKO_ENVIRONMENT_NAME: 'This computer',
      KOKO_URL: process.env.KOKO_URL ?? 'http://127.0.0.1:44173',
      KOKO_TOKEN: process.env.KOKO_TOKEN ?? 'parity',
      KOKO_DATA_DIR: path.join(dir, 'data'),
      KOKO_CLIENT_CONFIG_DIR: path.join(dir, 'client'),
      KOKO_GPUIX_CREDENTIALS_DIR: path.join(dir, 'credentials'),
      ...extra,
    },
  })
  await app.getByTestId('app-ready').waitFor({ timeoutMs: 90_000 })
  return app
}

/** Wait until `probe` holds; on timeout save a debug shot and
 * fail. A connecting/error frame is never filed as a ref. */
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
    console.log(`[refs] r5 ${theme}: ${what}=${ok}`)
    if (ok) return
    if (Date.now() > deadline) {
      await app
        .screenshot({ path: path.join(out, `debug-r5-${theme}-${what}.png`) })
        .catch(() => {})
      throw new Error(`r5 ${theme}: ${what} never appeared`)
    }
    await sleep(1000)
  }
}

const count = (app: App, testId: string) => app.getByTestId(testId).count()

/** Dismiss the fresh-config Machines intro; fail on error toast. */
async function cleanFrame(app: App, theme: string) {
  await sleep(1000)
  if ((await count(app, 'network-intro')) > 0) {
    await app.getByTestId('network-intro-later').click().catch(() => {})
    await sleep(1000)
  }
  await until(app, theme, 'clean', async () =>
    (await count(app, 'network-intro')) === 0 &&
    (await app.getByText('Something went wrong').count()) === 0,
  20_000)
}

/** Select the seeded thread, retrying the row click until
 * `probe` holds. At v1 6b5042c the sidebar Pals section
 * loads async and shifts every project row down ~54px; a
 * click dispatched at pre-shift bounds lands on the row
 * above (r5 dark capture 51849331395 selected Approval
 * fixture, transcript-tail never appeared, no dark
 * terminal/find frames). Bounds re-read per attempt, so a
 * retry after layout settles hits the seeded row. The
 * caller's `until` still owns the final debug shot. */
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

async function shot(
  app: App,
  theme: string,
  scene: string,
  park = { x: 700, y: 23 },
) {
  await cleanFrame(app, theme)
  // Park on the titlebar centre-left, over no row: hover paint
  // must not enter the reference. Onboarding parks in the
  // corner instead: its dot grid lights around the pointer.
  await app.mouse.move(park)
  await sleep(1500)
  const dir = path.join(out, 'r5', 'reference-6b5042c')
  mkdirSync(dir, { recursive: true })
  const file = path.join(dir, `${scene}-${theme}-1280x820.png`)
  await app.screenshot({ path: file })
  console.log(`[refs] wrote ${file}`)
}

async function capture(theme: 'light' | 'dark') {
  const app = await launchSeeded(theme)
  try {
    await until(app, theme, 'seeded-thread', async () =>
      (await count(app, `thread-${THREAD_ID}`)) > 0)
    const tail = async () =>
      (await count(app, 'transcript-surface')) > 0 &&
      (await count(app, 'turn-row:u4')) > 0
    await selectThread(app, theme, THREAD_ID, tail)
    await until(app, theme, 'transcript-tail', tail)

    // Projects: the sidebar add-project menu (repository /
    // group), the Rune `projects` scene's open menu.
    await app.getByTestId('add-project').click()
    await until(app, theme, 'projects', async () =>
      (await count(app, 'add-project-repository')) > 0 &&
      (await count(app, 'add-project-group')) > 0, 20_000)
    await shot(app, theme, 'projects')
    await app.getByTestId('app-ready').press('escape')
    await until(app, theme, 'projects-closed', async () =>
      (await count(app, 'add-project-repository')) === 0, 20_000)

    // Palette: sidebar search opens it; seeded threads,
    // tasks and projects fill the groups.
    await app.getByTestId('sidebar-search').click()
    await until(app, theme, 'palette', async () =>
      (await count(app, 'palette')) > 0 &&
      (await count(app, 'palette-list')) > 0, 20_000)
    await sleep(2000)
    await shot(app, theme, 'palette')
    await app.getByTestId('app-ready').press('escape')
    await until(app, theme, 'palette-closed', async () =>
      (await count(app, 'palette')) === 0, 20_000)

    // Find in thread: Ctrl+F (off macOS), seeded query,
    // daemon hits from threads.find.
    await app.getByTestId('app-ready').press('ctrl-f')
    await until(app, theme, 'find-bar', async () =>
      (await count(app, 'thread-find-bar')) > 0, 20_000)
    await app.getByTestId('thread-find-field').fill('compare-and-swap')
    await until(app, theme, 'find', async () =>
      (await count(app, 'thread-find-results')) > 0 &&
      (await count(app, 'thread-find-result-0')) > 0, 20_000)
    await shot(app, theme, 'find')
    await app.getByTestId('thread-find-close').click()
    await until(app, theme, 'find-closed', async () =>
      (await count(app, 'thread-find-bar')) === 0, 20_000)

    // Terminal: dock toggle, then the empty dock's terminal
    // chip; the seeded terminal replays its lines over the
    // terminal.output notification.
    await app.getByTestId('dock-toggle').click()
    await until(app, theme, 'dock-open', async () =>
      (await count(app, 'right-dock')) > 0 &&
      (await count(app, 'dock-empty-terminal')) > 0, 20_000)
    await app.getByTestId('dock-empty-terminal').click()
    await until(app, theme, 'terminal', async () =>
      (await count(app, 'terminal-screen')) > 0, 20_000)
    await sleep(2000)
    await shot(app, theme, 'terminal')
    await app.getByTestId('dock-toggle').click()
    await sleep(1000)

    // Tasks: rail page, seeded task rows.
    await app.getByTestId('rail-tasks').click()
    await until(app, theme, 'tasks', async () =>
      (await count(app, 'page-tasks')) > 0 &&
      (await count(app, 'task-row-task-ALP-14')) > 0, 20_000)
    await shot(app, theme, 'tasks')

    // Machines: the settings tab (v1 has no standalone
    // machines page; the Rune scene paints this surface).
    await app.getByTestId('rail-settings').click()
    await until(app, theme, 'settings', async () =>
      (await count(app, 'page-settings')) > 0 &&
      (await count(app, 'settings-tab-machines')) > 0, 20_000)
    await app.getByTestId('settings-tab-machines').click()
    await until(app, theme, 'machines', async () =>
      (await count(app, 'settings-content')) > 0 &&
      (await count(app, 'machines-turn-on')) > 0, 20_000)
    await sleep(2000)
    await shot(app, theme, 'machines')
  } finally {
    await app.close().catch(() => {})
  }

  // Onboarding hero: its own launch, forced open the way
  // the app reopens it on an existing data directory.
  const welcome = await launchSeeded(theme, { KOKO_ONBOARDING: '1' })
  try {
    await until(welcome, theme, 'onboarding', async () =>
      (await count(welcome, 'onboarding')) > 0, 30_000)
    await sleep(2000)
    await shot(welcome, theme, 'onboarding', { x: 1279, y: 819 })
  } finally {
    await welcome.close().catch(() => {})
  }
}

await capture('light')
await capture('dark')
console.log('[refs] done')
