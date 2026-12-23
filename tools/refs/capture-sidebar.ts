/**
 * Capture the v1 (`49fe014`) sidebar reference scene, light + dark.
 *
 * This file is copied into the v1 checkout at
 * `apps/gpuix/scripts/refs-capture-sidebar.ts` by
 * `capture-v1-sidebar.sh` (module resolution for
 * `@gpuix/react/automation` only works inside that tree) and run
 * there with bun under Xvfb. It is not part of the Rune build.
 *
 * Scene (audit §7.2, identical seed to the Rune
 * `sidebar-selected{,-dark}` scenes): fakedaemon `sidebar`
 * profile, 1280x820, Solid material, Geist, sidebar 256,
 * Projects view, "Fix the flaky checkout test" selected.
 *
 *   bun scripts/refs-capture-sidebar.ts <out-dir>
 *
 * Env in: REFS_SCRATCH (fresh client/data dirs are made under
 * it per theme), KOKO_URL/KOKO_TOKEN (fakedaemon). Everything
 * else is pinned here so a capture cannot silently drift.
 */
import { mkdirSync } from 'node:fs'
import path from 'node:path'
import { launch } from '@gpuix/react/automation'

const out = process.argv[2]
if (!out) throw new Error('usage: refs-capture-sidebar.ts <out-dir>')
mkdirSync(out, { recursive: true })
const scratch = process.env.REFS_SCRATCH ?? path.join(out, 'scratch')
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** fakedaemon tid(1): the seeded selection. */
const SELECTED_ID = '01a2583e-0000-7000-8000-000000000001'
const SELECTED_TITLE = 'Fix the flaky checkout test'

async function capture(theme: 'light' | 'dark') {
  const dir = path.join(scratch, theme)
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
      KOKO_GPUIX_THREAD: SELECTED_TITLE,
      // A configured KOKO_URL otherwise labels the machine
      // "Configured environment"; the reference scene is the
      // single local machine, "This computer" (audit §7.2).
      KOKO_ENVIRONMENT_NAME: 'This computer',
      KOKO_URL: process.env.KOKO_URL ?? 'http://127.0.0.1:44173',
      KOKO_TOKEN: process.env.KOKO_TOKEN ?? 'parity',
      KOKO_DATA_DIR: path.join(dir, 'data'),
      KOKO_CLIENT_CONFIG_DIR: path.join(dir, 'client'),
      KOKO_GPUIX_CREDENTIALS_DIR: path.join(dir, 'credentials'),
    },
  })
  try {
    await app.getByTestId('app-ready').waitFor({ timeoutMs: 90_000 })
    // Seeded state must actually be on screen; a connecting or
    // onboarding frame is a failed capture, never a reference.
    // Testids, not text: row labels truncate/marquee.
    const counts = async () => ({
      panel: await app.getByTestId('sidebar-panel').count(),
      search: await app.getByTestId('sidebar-search').count(),
      thread: await app.getByTestId(`thread-${SELECTED_ID}`).count(),
      alpha: await app.getByText('Alpha Service').count(),
    })
    const deadline = Date.now() + 60_000
    let toggled = false
    for (;;) {
      const seen = await counts()
      console.log(`[refs] ${theme}: ${JSON.stringify(seen)}`)
      if (seen.thread > 0) break
      if (seen.panel === 0 && !toggled) {
        toggled = true
        await app.getByTestId('sidebar-toggle').click().catch(() => {})
      }
      if (Date.now() > deadline) {
        await app
          .screenshot({ path: path.join(out, `debug-${theme}.png`) })
          .catch(() => {})
        throw new Error(
          `${theme}: seeded thread row never appeared ${JSON.stringify(seen)}`,
        )
      }
      await sleep(1000)
    }
    // Select by row (KOKO_GPUIX_THREAD already asked; the click
    // makes selection independent of restore timing), then park
    // the pointer over content so no hover paint is captured.
    await app.getByTestId(`thread-${SELECTED_ID}`).click()
    await app.mouse.move({ x: 1200, y: 700 })
    await sleep(1000)
    // Fresh config opens the "New · Machines" intro dialog over
    // a scrim; a reference frame must not contain it (or any
    // error toast). Dismiss via "Not now", then wait clean.
    if ((await app.getByTestId('network-intro').count()) > 0) {
      await app.getByTestId('network-intro-later').click()
      await sleep(1000)
    }
    const cleanDeadline = Date.now() + 20_000
    for (;;) {
      const intro = await app.getByTestId('network-intro').count()
      const toast = await app.getByText('Something went wrong').count()
      console.log(`[refs] ${theme}: intro=${intro} toast=${toast}`)
      if (intro === 0 && toast === 0) break
      if (Date.now() > cleanDeadline) {
        // Expand the error card so the debug shot names the crash.
        await app.getByText('Show details').click().catch(() => {})
        await sleep(500)
        await app
          .screenshot({ path: path.join(out, `debug-${theme}.png`) })
          .catch(() => {})
        throw new Error(`${theme}: frame not clean intro=${intro} toast=${toast}`)
      }
      await sleep(1000)
    }
    await app.mouse.move({ x: 1200, y: 700 })
    await sleep(1000)
    const recents = await app.getByText('Recents').count()
    const selected = await app.getByTestId(`thread-${SELECTED_ID}`).count()
    console.log(`[refs] ${theme}: recents=${recents} selected=${selected}`)
    if (selected === 0) throw new Error(`${theme}: selected thread not on screen`)
    const file = path.join(out, `selected-${theme}-1280x820.png`)
    await app.screenshot({ path: file })
    console.log(`[refs] wrote ${file}`)
  } finally {
    await app.close().catch(() => {})
  }
}

await capture('light')
await capture('dark')
console.log('[refs] done')
