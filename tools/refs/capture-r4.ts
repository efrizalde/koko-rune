/**
 * Capture the v1 (`3a8730e`) R4 reference scenes, light +
 * dark: requests (front approval card), schedules (list +
 * choose-a-schedule page), settings general / appearance /
 * agents / accounts.
 *
 * Copied into the v1 checkout at `apps/gpuix/scripts/
 * refs-capture-r4.ts` by `capture-v1-r4.sh` and run there
 * with bun under Xvfb. Not part of the Rune build.
 *
 *   bun scripts/refs-capture-r4.ts <out-root>
 *
 * One launch per theme on the selected checkout thread
 * (fakedaemon `r4` profile, xtask/src/seed_r4.rs). Scenes
 * run in sequence through the real user route: thread ->
 * rail schedules -> rail settings -> settings tabs. Probes
 * are testids from the v1 source, never text.
 *
 * Env in: REFS_SCRATCH, KOKO_URL/KOKO_TOKEN. Everything else
 * pinned (appearance, opaque, Solid, reduced motion,
 * 1280x820, `This computer`, TZ=UTC, fresh scratch dirs).
 */
import { mkdirSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const out = process.argv[2]
if (!out) throw new Error('usage: refs-capture-r4.ts <out-root>')
mkdirSync(out, { recursive: true })
const scratch = process.env.REFS_SCRATCH ?? path.join(out, 'scratch')
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** fakedaemon tid(1): the seeded selected thread. */
const THREAD_ID = '01a2583e-0000-7000-8000-000000000001'
const THREAD_TITLE = 'Fix the flaky checkout test'

type App = Awaited<ReturnType<typeof launch>>

async function launchSeeded(theme: 'light' | 'dark') {
  const dir = path.join(scratch, `r4-${theme}`)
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
      KOKO_WINDOW_SIZE: '1280x820',
      TZ: 'UTC',
      KOKO_GPUIX_THREAD: THREAD_TITLE,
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
    console.log(`[refs] r4 ${theme}: ${what}=${ok}`)
    if (ok) return
    if (Date.now() > deadline) {
      await app
        .screenshot({ path: path.join(out, `debug-r4-${theme}-${what}.png`) })
        .catch(() => {})
      throw new Error(`r4 ${theme}: ${what} never appeared`)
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

async function shot(app: App, theme: string, scene: string) {
  await cleanFrame(app, theme)
  // Park on the titlebar centre-left, over no row: hover paint
  // must not enter the reference.
  await app.mouse.move({ x: 700, y: 23 })
  await sleep(1500)
  const dir = path.join(out, 'r4', 'reference-3a8730e')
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
    // Requests: front pending approval over the composer;
    // its panel is also the seeded-thread selection probe.
    const requests = async () =>
      (await count(app, 'approval-panel')) > 0 &&
      (await count(app, 'approval-row-3')) > 0
    await selectThread(app, theme, THREAD_ID, requests)
    await until(app, theme, 'requests', requests)
    await shot(app, theme, 'requests')

    // Schedules: rail page, seeded list, none open.
    await app.getByTestId('rail-schedules').click()
    await until(app, theme, 'schedules', async () =>
      (await count(app, 'schedules-sidebar')) > 0 &&
      (await count(app, 'schedule-row-morning-triage')) > 0 &&
      (await count(app, 'schedules-empty')) > 0)
    await shot(app, theme, 'schedules')

    // Settings: rail gear, then each tab in turn.
    await app.getByTestId('rail-settings').click()
    await until(app, theme, 'settings', async () =>
      (await count(app, 'page-settings')) > 0 &&
      (await count(app, 'settings-tab-general')) > 0 &&
      (await count(app, 'settings-content')) > 0)
    await shot(app, theme, 'settings-general')
    for (const tab of ['appearance', 'agents', 'accounts']) {
      await app.getByTestId(`settings-tab-${tab}`).click()
      await until(app, theme, `settings-${tab}`, async () =>
        (await count(app, 'settings-content')) > 0, 20_000)
      // Pane data (providers/accounts) settles async; the
      // shot's own settle covers paint, this covers fetch.
      await sleep(2500)
      await shot(app, theme, `settings-${tab}`)
    }
  } finally {
    await app.close().catch(() => {})
  }
}

await capture('light')
await capture('dark')
console.log('[refs] done')
