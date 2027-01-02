/**
 * Capture the v1 (`2f5f43a`, v0.5.9) reference scenes the
 * 48-frame denominator does not cover yet, light + dark:
 * sidebar group-by-worktree, Settings > Storage worktrees,
 * Usage Profile, composer queued tray, skill
 * insert-as-text list, startup-failed recovery.
 *
 * Copied into the v1 checkout at `apps/gpuix/scripts/
 * refs-capture-v052.ts` by `capture-v1-v052.sh` and run
 * there with bun under Xvfb. Not part of the Rune build.
 *
 *   bun scripts/refs-capture-v052.ts <out-root>
 *
 * One launch per theme against the fakedaemon `v052`
 * profile (xtask/src/seed_v052.rs, values mirroring the
 * Rune seeded scenes), plus a second launch per theme
 * with no daemon URL and an empty data dir: the bundled
 * kokod cannot start there, which is the real route to
 * the startup-failed surface (#343). Scene names match
 * the Rune `--scene` names. Probes are testids from the
 * v1 source, never text; a scene whose probe never
 * appears fails the capture with a debug shot instead of
 * filing a wrong frame.
 *
 * Env in: REFS_SCRATCH, KOKO_URL/KOKO_TOKEN. Everything
 * else pinned (appearance, opaque, Solid, reduced
 * motion, 1280x820, `This computer`, TZ=UTC, fresh
 * scratch dirs).
 */
import { mkdirSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const out = process.argv[2]
if (!out) throw new Error('usage: refs-capture-v052.ts <out-root>')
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
    `v052-${theme}${extra.KOKO_URL === '' ? '-startup' : ''}`,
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
      KOKO_GROUPS: '1',
      KOKO_WINDOW_SIZE: '1280x820',
      TZ: 'UTC',
      KOKO_GPUIX_THREAD: THREAD_TITLE,
      KOKO_ENVIRONMENT_NAME: 'This computer',
      KOKO_URL: process.env.KOKO_URL ?? 'http://127.0.0.1:44173',
      KOKO_TOKEN: process.env.KOKO_TOKEN ?? 'refs',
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
    console.log(`[refs] v052 ${theme}: ${what}=${ok}`)
    if (ok) return
    if (Date.now() > deadline) {
      await app
        .screenshot({ path: path.join(out, `debug-v052-${theme}-${what}.png`) })
        .catch(() => {})
      throw new Error(`v052 ${theme}: ${what} never appeared`)
    }
    await sleep(1000)
  }
}

const count = (app: App, testId: string) => app.getByTestId(testId).count()

/** Dismiss the fresh-config Machines intro; fail on error toast. */
async function cleanFrame(app: App, theme: string) {
  await sleep(1000)
  // One click sometimes misses while the intro animates in
  // (refs-v052 52405897995: intro still up at timeout);
  // retry until it is actually gone.
  for (let i = 0; i < 8; i++) {
    if ((await count(app, 'network-intro')) === 0) break
    await app.getByTestId('network-intro-later').click().catch(() => {})
    await sleep(1000)
  }
  await until(app, theme, 'clean', async () =>
    (await count(app, 'network-intro')) === 0 &&
    (await app.getByText('Something went wrong').count()) === 0,
  20_000)
}

/** Select the seeded thread, retrying the row click until
 * `probe` holds (Pals section shifts rows async; see the
 * r5 capture note). */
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
  // Park on the titlebar centre-left, over no row: hover
  // paint must not enter the reference.
  await app.mouse.move({ x: 700, y: 23 })
  await sleep(1500)
  const dir = path.join(out, 'v052', 'reference-2f5f43a')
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
    // Fresh config opens the Machines intro over the whole
    // window; dismiss it before the first sidebar click or
    // the click lands on the modal and the filter menu
    // never opens (refs-v052 52325536830 debug shot).
    await cleanFrame(app, theme)

    // Worktree groups (#267): the sidebar filter menu's
    // Group by worktree toggle, then the cluster rows
    // (Alpha retry-backoff, Beta offline-queue).
    await app.getByTestId('sidebar-filter').click()
    await until(app, theme, 'filter-menu', async () =>
      (await count(app, 'filter-group-by-worktree')) > 0, 20_000)
    await app.getByTestId('filter-group-by-worktree').click()
    await app.getByTestId('app-ready').press('escape')
    await until(app, theme, 'projects-worktrees', async () =>
      (await count(app, 'worktree-alpha-koko/retry-backoff')) > 0 &&
      (await count(app, 'worktree-beta-koko/offline-queue')) > 0, 20_000)
    await shot(app, theme, 'projects-worktrees')

    // Queued tray: the fixture thread's three seeded
    // follow-ups (last paused) above its composer.
    // Queued-only tray with no hold is unlabelled in v1
    // (ComposerTray.tsx `unlabelled`), so
    // composer-tray-label-queued never paints here; probe
    // the section + the three seeded queued rows instead
    // (refs-v052 52402485876 debug shot: tray painted,
    // label absent).
    const tray = async () =>
      (await count(app, 'composer-tray-section-queued')) > 0 &&
      (await count(app, 'queued-preview')) >= 3
    await selectThread(app, theme, THREAD_ID, tray)
    await until(app, theme, 'queued-tray', tray, 20_000)
    await shot(app, theme, 'queued-tray')

    // Skill insert-as-text (#857): the Rune scene's draft,
    // caret on the bare trailing `$`, seeded catalog.
    await app.getByTestId('composer').fill('Review this with $review, then $')
    await until(app, theme, 'composer-skill-insert', async () =>
      (await count(app, 'completion')) > 0 &&
      (await count(app, 'completion-insert-text')) > 0 &&
      (await count(app, 'completion-0')) > 0, 20_000)
    await sleep(2000)
    await shot(app, theme, 'composer-skill-insert')
    await app.getByTestId('app-ready').press('escape')

    // Usage Profile (#293): rail Usage page. At 44e1640 (re-verify at 4dcaca7 capture)
    // the profile ("Most active" highlight tiles) is a
    // section below chart + breakdown in a virtual list,
    // and there is no usage-calendar testid in v1
    // (UsageProfile.tsx); scroll until the section mounts
    // (refs-v052 52404838290 debug shot: page painted,
    // profile below the fold).
    await app.getByTestId('rail-usage').click()
    await until(app, theme, 'usage-page', async () =>
      (await count(app, 'page-usage')) > 0, 20_000)
    for (let i = 0; i < 16; i++) {
      if ((await count(app, 'usage-profile')) > 0) break
      await app.mouse.wheel({ x: 700, y: 500 }, 0, -900)
      await sleep(700)
    }
    await until(app, theme, 'usage-profile', async () =>
      (await count(app, 'usage-profile')) > 0, 20_000)
    // Mounting puts "Most active" at the bottom edge
    // (52406709283 frame); scroll on so the highlight
    // tiles paint inside the frame, backing off if the
    // virtual list unmounts the section.
    for (let i = 0; i < 3; i++) {
      await app.mouse.wheel({ x: 700, y: 500 }, 0, -500)
      await sleep(700)
      if ((await count(app, 'usage-profile')) === 0) {
        await app.mouse.wheel({ x: 700, y: 500 }, 0, 500)
        await sleep(700)
        break
      }
    }
    await sleep(2000)
    await shot(app, theme, 'usage-profile')

    // Storage worktrees (#1071): Settings search lands on
    // the Worktrees section scrolled into view.
    await app.getByTestId('rail-settings').click()
    await until(app, theme, 'settings', async () =>
      (await count(app, 'page-settings')) > 0 &&
      (await count(app, 'settings-search')) > 0, 20_000)
    await app.getByTestId('settings-search').fill('worktrees')
    await until(app, theme, 'storage-result', async () =>
      (await count(app, 'settings-result-storage-worktrees')) > 0, 20_000)
    await app.getByTestId('settings-result-storage-worktrees').click()
    await until(app, theme, 'settings-storage', async () =>
      (await count(app, 'storage-worktrees-total')) > 0 &&
      (await count(app, 'storage-worktrees-free')) > 0 &&
      (await count(app, 'storage-worktree')) >= 4, 20_000)
    await sleep(2000)
    await shot(app, theme, 'settings-storage')
  } finally {
    await app.close().catch(() => {})
  }

  // Startup-failed (#343): no daemon URL, empty data dir,
  // so the bundled kokod start fails and the recovery
  // surface paints. If a kokod binary is somehow runnable
  // in the capture image this probe times out and the
  // debug shot shows what painted instead — the frame is
  // never faked.
  const failed = await launchSeeded(theme, { KOKO_URL: '', KOKO_TOKEN: '' })
  try {
    await until(failed, theme, 'startup-failed', async () =>
      (await count(failed, 'startup-failed')) > 0 &&
      (await count(failed, 'startup-retry')) > 0, 90_000)
    await sleep(2000)
    await shot(failed, theme, 'startup-failed')
  } finally {
    await failed.close().catch(() => {})
  }
}

await capture('light')
await capture('dark')
console.log('[refs] done')
