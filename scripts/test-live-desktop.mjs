// Run against an extracted full desktop build with PW set to the Playwright module.
import { createRequire } from 'node:module'
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import assert from 'node:assert/strict'

const { _electron } = createRequire(import.meta.url)(process.env.PW || 'playwright')
const executablePath = resolve(process.argv[2])
const home = mkdtempSync(join(tmpdir(), 'mesh-live-check-'))
const cli = join(home, 'puku-cli')
let app
try {
  writeFileSync(cli, '#!/bin/sh\necho "1.8.71"\n', { mode: 0o700 })
  app = await _electron.launch({
    executablePath,
    args: ['--user-data-dir=' + join(home, 'profile'), '--meshlit-view=Plan'],
    env: { ...process.env, HOME: home, PUKU_CLI_PATH: cli, PUKU_LIVE_TEST: '1' },
    timeout: 35000,
  })
  const page = await app.firstWindow({ timeout: 20000 })
  page.setDefaultTimeout(12000)
  await page.waitForFunction(() => document.getElementById('mode')?.value === 'Plan')
  assert.equal(await page.locator('#meshReturn').count(), 1)
  await app.evaluate(({ BrowserWindow }) => {
    const main = BrowserWindow.getAllWindows().find(w => w.webContents.getURL().startsWith('http://localhost:'))
    main.webContents.send('app:action', 'mesh-Autopilot')
  })
  await page.waitForFunction(() => document.getElementById('mode').value === 'Autopilot')
  await page.evaluate(() => document.getElementById('routePick').click())
  await page.waitForSelector('#routePanel[open]')
  await page.fill('#routeText', 'compare two models')
  await page.click('#routeRun')
  await page.waitForSelector('#routeUse:visible')
  assert.match(await page.locator('#routeResult').innerText(), /Research/)
  await page.fill('#routeText', 'hello')
  assert(await page.locator('#routeUse').isHidden())
  await page.click('#routeRun')
  await page.click('#routeUse')
  assert.equal(await page.inputValue('#mode'), 'Chat')
  console.log('Live workspace opened and passed Plan, Autopilot and local routing checks')
} finally {
  await app?.close()
  rmSync(home, { recursive: true, force: true })
}
