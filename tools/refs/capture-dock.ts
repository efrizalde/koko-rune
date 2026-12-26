/**
 * Capture the v1 (`3a8730e`) R3 dock reference scenes, light +
 * dark: changes, history (Changes > Commit source), explorer,
 * editor (file tab), PRs & issues, artifacts, notes.
 *
 * Copied into the v1 checkout at `apps/gpuix/scripts/
 * refs-capture-dock.ts` by `capture-v1-dock.sh` and run there
 * with bun under Xvfb. Not part of the Rune build.
 *
 *   bun scripts/refs-capture-dock.ts <out-root>
 *
 * One launch per theme on the transcript fixture thread
 * (fakedaemon `full` + the R3 dock seed in xtask/src/seed_dock.rs).
 * Scenes run in sequence; each panel tab is closed before the
 * next opens so every strip shows exactly the tabs that scene
 * owns (editor keeps Explorer + the file preview tab).
 * Probes are testids from the v1 dock source, never text.
 *
 * Env in: REFS_SCRATCH, KOKO_URL/KOKO_TOKEN. Everything else
 * pinned (appearance, opaque, Solid, reduced motion,
 * 1280x820, `This computer`, TZ=UTC, fresh scratch dirs).
 */
import { mkdirSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const out = process.argv[2]
if (!out) throw new Error('usage: refs-capture-dock.ts <out-root>')
mkdirSync(out, { recursive: true })
const scratch = process.env.REFS_SCRATCH ?? path.join(out, 'scratch')
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** fakedaemon tid(13): the seeded transcript/dock thread. */
const THREAD_ID = '01a2583e-0000-7000-8000-000000000013'
const THREAD_TITLE = 'Transcript parity fixture'

type App = Awaited<ReturnType<typeof launch>>

async function launchSeeded(theme: 'light' | 'dark') {
  const dir = path.join(scratch, `dock-${theme}`)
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
    console.log(`[refs] dock ${theme}: ${what}=${ok}`)
    if (ok) return
    if (Date.now() > deadline) {
      await app
        .screenshot({ path: path.join(out, `debug-dock-${theme}-${what}.png`) })
        .catch(() => {})
      throw new Error(`dock ${theme}: ${what} never appeared`)
    }
    await sleep(1000)
  }
}

const count = (app: App, testId: string) => app.getByTestId(testId).count()

/** Dismiss the fresh-config Machines intro; fail on error toast. */
async function cleanFrame(app: App, theme: string) {
  await sleep(1000)
  if ((await count(app, 'network-intro')) > 0) {
    // The intro can dismiss itself between count and click.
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
  // Park on the titlebar centre-left, over no dock row and no
  // transcript turn: hover paint must not enter the reference.
  await app.mouse.move({ x: 500, y: 23 })
  await sleep(1500)
  const dir = path.join(out, 'dock', 'reference-3a8730e')
  mkdirSync(dir, { recursive: true })
  const file = path.join(dir, `${scene}-${theme}-1280x820.png`)
  await app.screenshot({ path: file })
  console.log(`[refs] wrote ${file}`)
}

/** Open a panel through the dock's + menu (the user route). */
async function openPanel(app: App, theme: string, panel: string) {
  await app.getByTestId('dock-add').click()
  await until(app, theme, `add-${panel}`, async () =>
    (await count(app, `dock-add-${panel}`)) > 0, 20_000)
  await app.getByTestId(`dock-add-${panel}`).click()
  await until(app, theme, `tab-${panel}`, async () =>
    (await count(app, `dock-tab-${panel}`)) > 0, 20_000)
}

async function closeTab(app: App, theme: string, tab: string) {
  await app.getByTestId(`dock-tab-close-${tab}`).click()
  await until(app, theme, `closed-${tab}`, async () =>
    (await count(app, `dock-tab-${tab}`)) === 0, 20_000)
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

    // Open the dock (titlebar toggle): NoPanels empty state.
    await app.getByTestId('dock-toggle').click()
    await until(app, theme, 'dock-open', async () =>
      (await count(app, 'right-dock')) > 0 &&
      (await count(app, 'dock-empty')) > 0)

    // Changes: environment rows + seeded file list.
    await openPanel(app, theme, 'changes')
    await until(app, theme, 'changes', async () =>
      (await count(app, 'dock-diff-list')) > 0 &&
      (await count(app, 'dock-change-src/payments/webhook.rs')) > 0 &&
      (await count(app, 'dock-commit')) > 0)
    await shot(app, theme, 'changes')

    // History: same tab, Commit diff source + commit graph.
    await app.getByTestId('diff-source-commit').click()
    await until(app, theme, 'history', async () =>
      (await count(app, 'commit-history')) > 0 &&
      (await count(app, 'history-list')) > 0)
    await shot(app, theme, 'history')
    await closeTab(app, theme, 'changes')

    // Explorer: expand src > payments over the seeded tree.
    await openPanel(app, theme, 'explorer')
    await until(app, theme, 'explorer', async () =>
      (await count(app, 'dock-file-tree')) > 0 &&
      (await count(app, 'dock-file-src')) > 0)
    await app.getByTestId('dock-file-src').click()
    await until(app, theme, 'explorer-src', async () =>
      (await count(app, 'dock-file-src/payments')) > 0, 20_000)
    await app.getByTestId('dock-file-src/payments').click()
    await until(app, theme, 'explorer-payments', async () =>
      (await count(app, 'dock-file-src/payments/webhook.rs')) > 0,
    20_000)
    await shot(app, theme, 'files')

    // Editor: one click opens webhook.rs as the preview tab.
    await app.getByTestId('dock-file-src/payments/webhook.rs').click()
    await until(app, theme, 'editor', async () =>
      (await count(app, 'file-editor')) > 0, 30_000)
    await shot(app, theme, 'editor')
    await closeTab(app, theme, 'file:project:src/payments/webhook.rs')
    await closeTab(app, theme, 'explorer')

    // PRs & issues: seeded open pull requests.
    await openPanel(app, theme, 'links')
    await until(app, theme, 'pulls', async () =>
      (await count(app, 'dock-links-list')) > 0 &&
      (await count(app, 'pr-row-128')) > 0)
    await shot(app, theme, 'pulls')
    await closeTab(app, theme, 'links')

    // Artifacts (previews): seeded published + local cards.
    await openPanel(app, theme, 'artifacts')
    await until(app, theme, 'previews', async () =>
      (await count(app, 'dock-artifacts')) > 0 &&
      (await count(app, 'artifact-41')) > 0)
    await shot(app, theme, 'previews')
    await closeTab(app, theme, 'artifacts')

    // Notes: thread note field + seeded project notes.
    await openPanel(app, theme, 'notes')
    await until(app, theme, 'notes', async () =>
      (await count(app, 'dock-notes')) > 0 &&
      (await count(app, 'dock-note-note-rollout')) > 0)
    await shot(app, theme, 'notes')
    await closeTab(app, theme, 'notes')
  } finally {
    await app.close().catch(() => {})
  }
}

await capture('light')
await capture('dark')
console.log('[refs] done')
