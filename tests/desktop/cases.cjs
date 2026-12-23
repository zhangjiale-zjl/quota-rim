const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { setTimeout: delay } = require('node:timers/promises')
const { until } = require('./session.cjs')
const { motion } = require('./motion.cjs')
const { fitCases } = require('./fit.cjs')
const { subscriptionCase } = require('./quota.cjs')

const SOURCES = '服务与 API'
const DISPLAY = '显示与偏好'
const THEMES = '外观与材质'
const ADD = '添加订阅或 API'
const CONTROL = '控制中心'
const GPT = 'GPT / Codex'
const WALLET = 'DeepSeek API'
const PROVIDER_COUNT = 4
const PRESET_COUNT = 5
const OUTSIDE = -1
const POST_IDLE_MS = 16000
const RAIL_CYCLES = 3

const button = (page, name) => page.getByRole('button', { name, exact: true })
const toggle = (page, name) => page.locator('.qs-provider-list').getByRole('switch', { name, exact: true })
const config = session => fs.readFileSync(session.config, 'utf8')

async function expand(page, pin = true) {
  await page.locator('.qr-rail').hover()
  const shell = page.locator('.qr-stage.showing-panel > .qr-shell')
  await shell.waitFor()
  await until(() => shell.evaluate(node => !node.getAnimations().length), 'panel expansion')
  if (pin) await button(page, '钉选面板').click()
}

async function settings(session, entry = CONTROL) {
  await button(session.main, entry).click()
  const page = await session.page(true)
  await page.locator('.qs-form .qs-content:not([hidden])').waitFor()
  await page.waitForFunction(() => document.visibilityState === 'visible')
  return page
}

async function tab(page, name) {
  await page.locator('.qr-nav-item').filter({ hasText: name }).click()
  await page.getByRole('heading', { name, exact: true, level: 1 }).waitFor()
}

async function save(page) {
  await page.locator('.qs-save-state.dirty').waitFor()
  await button(page, '保存并刷新').click()
  await page.locator('.qs-save-state:not(.dirty)').waitFor()
  assert.equal(await page.locator('.qs-warning').count(), 0)
}

function enabled(session, expected) {
  const list = config(session).match(/^enabled\s*=\s*\[([^\]]*)\]/m)
  assert.ok(list, 'Missing enabled array in persisted config')
  assert.deepEqual(Array.from(list[1].matchAll(/"(\w+)"/g), match => match[1]), expected)
}

async function empty(page) {
  await button(page, ADD).waitFor()
  assert.equal(await page.locator('.qr-row').count(), 0)
}

async function readout(page, label, value) {
  const rows = page.locator('.qr-row')
  await rows.filter({ hasText: label }).filter({ hasText: value }).waitFor()
  assert.equal(await rows.count(), 1)
}

async function startup(session, metrics) {
  const page = session.main
  await page.waitForFunction(() => document.visibilityState === 'visible')
  const start = performance.now()
  // Leave the WebView untouched across the native 15 s memory-policy timer.
  await delay(POST_IDLE_MS)
  metrics.idleMs = Math.round(performance.now() - start)
  assert.equal(session.context.pages().length, 1)
  assert.equal(await page.locator('.qr-shell').count(), 0)
  assert.deepEqual(session.calls, [])
  const wake = performance.now()
  await expand(page)
  await empty(page)
  metrics.hoverToReadyMs = Math.round(performance.now() - wake)
  await settings(session, ADD)
  assert.deepEqual(session.calls, [])
}

async function rail(session, metrics) {
  const page = session.main
  await page.emulateMedia({ reducedMotion: 'no-preference' })
  await page.evaluate(() => {
    const anchor = document.querySelector('.qr-rail').getBoundingClientRect()
    const sample = window.panelSample = { openingFrames: 0, offEdgeFrames: 0 }
    const frame = () => {
      const shell = document.querySelector('.qr-stage.showing-panel > .qr-shell')
      if (shell) {
        const rect = shell.getBoundingClientRect()
        sample.openingFrames++
        if (Math.abs(rect.right - anchor.right) > 1 || rect.top > anchor.top + 1 ||
            rect.bottom < anchor.bottom - 1) sample.offEdgeFrames++
        if (!shell.getAnimations().length) return
      }
      requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  })
  await expand(page, false)
  await empty(page)
  Object.assign(metrics, await page.evaluate(() => window.panelSample))
  assert.ok(metrics.openingFrames > 0, 'No opening frames observed')
  assert.equal(metrics.offEdgeFrames, 0)
  await page.evaluate(() => {
    const edge = document.querySelector('.qr-rail')
    const sample = window.edgeSample = { closingFrames: 0, missingFrames: 0, finished: false }
    const frame = () => {
      const shell = document.querySelector('.qr-stage > .qr-shell')
      if (!shell || shell.classList.contains('closing')) {
        const style = getComputedStyle(edge)
        const rect = edge.getBoundingClientRect()
        if (shell) sample.closingFrames++
        if (style.visibility !== 'visible' || Number(style.opacity) === 0 ||
            !parseFloat(style.borderTopWidth) || !rect.width || !rect.height ||
            rect.right <= 0 || rect.left >= innerWidth || rect.bottom <= 0 || rect.top >= innerHeight) {
          sample.missingFrames++
        }
      }
      if (shell) requestAnimationFrame(frame)
      else sample.finished = true
    }
    requestAnimationFrame(frame)
  })
  await page.mouse.move(OUTSIDE, OUTSIDE)
  await page.locator('.qr-shell').waitFor({ state: 'detached' })
  await page.waitForFunction(() => window.edgeSample.finished)
  Object.assign(metrics, await page.evaluate(() => window.edgeSample))
  assert.ok(metrics.closingFrames > 0, 'No closing frames observed')
  assert.equal(metrics.missingFrames, 0)
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await expand(page)
  await page.mouse.move(OUTSIDE, OUTSIDE)
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  assert.equal(await button(page, '钉选面板').getAttribute('aria-pressed'), 'true')
  await button(page, '钉选面板').click()
  await page.mouse.move(OUTSIDE, OUTSIDE)
  await page.locator('.qr-shell').waitFor({ state: 'detached' })
  await page.locator('.qr-rail').waitFor()
}

function prepareRail(session, side, theme, mode = 'minimal') {
  const defaults = fs.readFileSync(path.resolve(__dirname, '../../configs/default_config.toml'), 'utf8')
  const prefs = defaults
    .replace(/^dockSide = .*$/m, 'dockSide = "' + side + '"')
    .replace(/^themeId = .*$/m, 'themeId = "' + theme + '"')
    .replace(/^displayMode = .*$/m, 'displayMode = "' + mode + '"')
    .replace(/^hideFullscreen = .*$/m, 'hideFullscreen = false')
    .replace(/^enabled = .*$/m, 'enabled = ["gpt", "agy", "deepseek", "openai_api"]')
  fs.writeFileSync(session.config, prefs)
}

async function railPixels(page, file) {
  const png = await page.screenshot({ omitBackground: true, path: file })
  return page.evaluate(async bytes => {
    const png = new Blob([new Uint8Array(bytes)], { type: 'image/png' })
    const frame = await createImageBitmap(png)
    const ctx = new OffscreenCanvas(frame.width, frame.height).getContext('2d')
    ctx.drawImage(frame, 0, 0)
    const pixels = ctx.getImageData(0, 0, frame.width, frame.height).data
    const pill = document.querySelector('.qr-rail').getBoundingClientRect()
    const left = Math.floor(pill.left * devicePixelRatio)
    const top = Math.floor(pill.top * devicePixelRatio)
    const right = Math.ceil(pill.right * devicePixelRatio)
    const bottom = Math.ceil(pill.bottom * devicePixelRatio)
    const RGBA = 4
    const ALPHA = 3
    let outside = 0
    let inside = 0
    for (let y = 0; y < frame.height; y++) {
      for (let x = 0; x < frame.width; x++) {
        if (!pixels[(y * frame.width + x) * RGBA + ALPHA]) continue
        if (x < left || x >= right || y < top || y >= bottom) outside++
        else inside++
      }
    }
    frame.close()
    return { inside, outside, scale: devicePixelRatio }
  }, [...png])
}

async function railPaint(session, metrics) {
  fs.mkdirSync(session.output, { recursive: true })
  for (const side of ['right', 'left']) {
    if (side === 'left') {
      await session.stop()
      prepareRail(session, side, 'liquid-glass')
      await session.start()
    }
    const page = session.main
    const stage = page.locator('.qr-stage[data-side=' + side + ']')
    await stage.waitFor()
    await until(async () => await stage.locator('.filament:not([data-status=pending])').count() === PROVIDER_COUNT,
      'all rail indicators')
    const results = metrics[side] = []
    for (let cycle = 0; cycle <= RAIL_CYCLES; cycle++) {
      if (cycle) {
        await expand(page, false)
        await page.mouse.move(OUTSIDE, OUTSIDE)
        await page.locator('.qr-shell').waitFor({ state: 'detached' })
        await page.locator('.qr-rail-btn:not([inert])').waitFor()
      }
      const sample = await railPixels(page, path.join(session.output, side + '-' + cycle + '.png'))
      results.push(sample)
      assert.ok(sample.inside > 0, 'The rail must remain painted')
      assert.equal(sample.outside, 0, 'Paint outside the collapsed pill on ' + side)
      assert.equal(sample.inside, results[0].inside, 'Rail coverage changed on collapse')
    }
  }
}

async function contextMenu(session, metrics) {
  const page = session.main
  const MENU_HEIGHT = 296
  const INSET = 6
  const SCRIM = 1
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await page.waitForFunction(() => document.visibilityState === 'visible')
  const initial = await page.evaluate(() => innerHeight)
  const menu = page.locator('.qr-context-menu')
  const open = async target => {
    await target.click({ button: 'right' })
    await menu.waitFor()
    await page.waitForFunction(height => innerHeight >= height, MENU_HEIGHT)
    const box = await menu.boundingBox()
    const view = await page.evaluate(() => ({ width: innerWidth, height: innerHeight }))
    assert.ok(box.x >= INSET && box.y >= INSET)
    assert.ok(box.x + box.width <= view.width - INSET && box.y + box.height <= view.height - INSET)
    assert.equal(await menu.evaluate(node => node.scrollHeight > node.clientHeight), false)
    metrics.menu = box
  }
  await open(page.locator('.qr-rail'))
  assert.equal(session.context.pages().length, 1)
  assert.equal(await page.locator('.qr-shell').count(), 0)
  for (const action of ['source:unknown', 'theme:missing', 'settings:unknown', 'startup']) {
    const rejected = await page.evaluate(id =>
      window.__TAURI_INTERNALS__.invoke('menu_action', { action: id }).then(() => false, () => true), action)
    assert.equal(rejected, true, action)
  }
  await menu.getByText(SOURCES).click()
  assert.equal(await menu.getByRole('switch').count(), PROVIDER_COUNT)
  const gpt = menu.getByRole('switch', { name: GPT })
  for (const value of [true, false, true]) {
    await gpt.click()
    await until(async () => await gpt.getAttribute('aria-checked') === String(value), 'menu service toggle')
    enabled(session, value ? ['gpt'] : [])
  }
  await button(menu, '返回').click()
  await menu.getByText(THEMES).click()
  await button(menu, '雾面瓷霜').click()
  await page.locator('.qr-stage[data-scheme="light"]').waitFor()
  await page.keyboard.press('Escape')
  await menu.waitFor({ state: 'detached' })
  await page.waitForFunction(height => innerHeight === height, initial)
  assert.equal(await page.locator('.qr-shell').count(), 0)
  await page.mouse.move(OUTSIDE, OUTSIDE)
  await expand(page)
  await readout(page, 'GPT', '78%')
  const shell = page.locator('.qr-shell')
  await open(shell)
  await button(menu, '钉选面板').click()
  await menu.locator('button[aria-pressed="false"][aria-label="钉选面板"]').waitFor()
  await page.mouse.move(OUTSIDE, OUTSIDE)
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  assert.equal(await shell.count(), 1)
  await button(menu, '钉选面板').click()
  await menu.locator('button[aria-pressed="true"][aria-label="钉选面板"]').waitFor()
  await page.mouse.click(SCRIM, SCRIM)
  await menu.waitFor({ state: 'detached' })
  await page.waitForFunction(height => innerHeight === height, initial)
  await open(shell)
  const center = await settings(session, '设置…')
  await center.getByRole('heading', { name: SOURCES, level: 1 }).waitFor()
  await open(shell)
  await menu.getByText(THEMES).click()
  await button(menu, '自定义主题…').click()
  await center.getByRole('heading', { name: THEMES, level: 1 }).waitFor()
  assert.equal(session.context.pages().filter(p => p.url().includes('view=settings')).length, 1)
}

async function controlCenter(session, metrics) {
  await expand(session.main)
  const start = performance.now()
  const page = await settings(session, ADD)
  metrics.openToContentMs = Math.round(performance.now() - start)
  assert.equal(await page.locator('h1').innerText(), SOURCES)
  assert.equal(await page.locator('.qs-enabled').innerText(), '0/' + PROVIDER_COUNT)
  assert.equal(await page.locator('.qs-provider-list .qs-pick').count(), PROVIDER_COUNT)
  await tab(page, DISPLAY)
  assert.equal(await page.locator('.qs-sort-row').count(), PROVIDER_COUNT)
  await tab(page, THEMES)
  assert.equal(await page.locator('.qs-swatch').count(), PRESET_COUNT)
  assert.equal(await settings(session), page)
  await page.getByRole('heading', { name: SOURCES, level: 1 }).waitFor()
  assert.equal(session.context.pages().filter(p => p.url().includes('view=settings')).length, 1)
  // The settings renderer is destroyed by this command. Await its reply in the surviving HUD.
  await session.main.evaluate(() => window.__TAURI_INTERNALS__.invoke('plugin:window|close', { label: 'settings' }))
  await until(() => page.isClosed(), 'native settings close')
  const reopened = await settings(session)
  assert.notEqual(reopened, page)
  assert.equal(await reopened.locator('h1').innerText(), SOURCES)
  assert.deepEqual(session.calls, [])
}

async function services(session, metrics) {
  await expand(session.main)
  await empty(session.main)
  const page = await settings(session, ADD)
  assert.deepEqual(session.calls, [])
  await toggle(page, GPT).click()
  await save(page)
  await readout(session.main, 'GPT', '78%')
  enabled(session, ['gpt'])
  await session.restart()
  await expand(session.main)
  await readout(session.main, 'GPT', '78%')
  const opened = await settings(session)
  await tab(opened, SOURCES)
  assert.equal(await toggle(opened, GPT).getAttribute('aria-checked'), 'true')
  await toggle(opened, GPT).click()
  await save(opened)
  enabled(session, [])
  await empty(session.main)
  assert.ok(session.calls.every(call => call.route === '/usage' && call.authorized))
  const count = session.calls.length
  await session.restart()
  await expand(session.main)
  await empty(session.main)
  await button(session.main, '立即刷新').click()
  await settings(session, ADD)
  metrics.requestsAfterDisable = session.calls.length - count
  assert.equal(metrics.requestsAfterDisable, 0)
}

async function credentials(session) {
  await expand(session.main)
  const page = await settings(session, ADD)
  await page.getByTitle(WALLET, { exact: true }).click()
  const secret = page.locator('#source-secret')
  await secret.fill('fixture-wallet')
  await save(page)
  await readout(session.main, 'DeepSeek', '¥84.2')
  enabled(session, ['deepseek'])
  assert.doesNotMatch(config(session), /fixture-wallet/)
  assert.equal(await secret.inputValue(), '')
  await toggle(page, WALLET).click()
  await save(page)
  await empty(session.main)
  enabled(session, [])
  assert.match(await secret.getAttribute('placeholder'), /llet$/)
  await toggle(page, WALLET).click()
  await save(page)
  await readout(session.main, 'DeepSeek', '¥84.2')
  await button(page, '移除密钥').click()
  await save(page)
  await empty(session.main)
  enabled(session, [])
  assert.equal(await button(page, '移除密钥').count(), 0)
  assert.ok(session.calls.length && session.calls.every(call => call.route === '/balance' && call.authorized))
}

async function environment(session) {
  await expand(session.main)
  const page = await settings(session, ADD)
  await page.getByTitle('OpenAI API', { exact: true }).click()
  await button(page, '系统环境变量').click()
  const env = page.locator('#source-env')
  await env.fill('9BAD')
  await button(page, '保存并刷新').click()
  await page.locator('#env-note.invalid').waitFor()
  assert.equal(await env.getAttribute('aria-invalid'), 'true')
  assert.deepEqual(session.calls, [])
  await env.fill('QUOTARIM_TEST_KEY')
  await save(page)
  await readout(session.main, 'OpenAI', '$2.00')
  enabled(session, ['openai_api'])
  assert.match(config(session), /QUOTARIM_TEST_KEY/)
  assert.doesNotMatch(config(session), /fixture-environment|9BAD/)
  await session.restart()
  await expand(session.main)
  await readout(session.main, 'OpenAI', '$2.00')
  assert.ok(session.calls.length && session.calls.every(call => call.route === '/costs' && call.authorized))
}

async function preferences(session) {
  await expand(session.main)
  const page = await settings(session, ADD)
  await tab(page, THEMES)
  await page.getByTitle('雾面瓷霜', { exact: true }).click()
  await tab(page, DISPLAY)
  await button(page, '全量模式').click()
  await page.locator('.qs-preferences select').first().selectOption('left')
  await save(page)
  const stage = '.qr-stage[data-side=left][data-scheme=light][data-material=frosted]'
  await session.main.locator(stage).waitFor()
  assert.match(config(session), /^displayMode = "full"/m)
  assert.match(config(session), /^themeId = "frosted-mist"/m)
  await session.restart()
  await session.main.locator(stage).waitFor()
  await expand(session.main)
  await button(session.main, '极简').waitFor()
  await empty(session.main)
  assert.deepEqual(session.calls, [])
}

async function cancellation(session, metrics) {
  await expand(session.main)
  session.stalledRoute = '/usage'
  const page = await settings(session, ADD)
  await toggle(page, GPT).click()
  await toggle(page, 'Antigravity').click()
  await save(page)
  const pending = await until(() => session.calls.find(call => call.route === '/usage'), 'pending GPT request')
  const rows = session.main.locator('.qr-row')
  await rows.filter({ hasText: 'Antigravity' }).filter({ hasText: '82%' }).waitFor()
  await rows.filter({ hasText: 'GPT' }).filter({ hasText: '…' }).waitFor()
  assert.ok(pending.authorized && !pending.cancelled)
  await toggle(page, GPT).click()
  const start = performance.now()
  await save(page)
  await until(() => pending.cancelled, 'client cancellation of pending HTTP response')
  metrics.disableToCancelMs = Math.round(performance.now() - start)
  await readout(session.main, 'Antigravity', '82%')
  enabled(session, ['agy'])
  assert.equal(session.calls.filter(call => call.route === '/usage').length, 1)
}

async function catalog(session) {
  await expand(session.main)
  const page = await settings(session, ADD)
  await page.getByTitle('Antigravity', { exact: true }).click()
  await button(page, '添加订阅').click()
  await page.locator('.advanced summary').click()
  await page.locator('#source-path').fill(session.cli)
  await button(page, '测试 Antigravity CLI').click()
  await page.getByText('连接成功', { exact: true }).waitFor()
  await page.getByTitle(WALLET, { exact: true }).click()
  await page.locator('#source-secret').fill('fixture-wallet')
  await tab(page, DISPLAY)
  await button(page, 'API 优先').click()
  await save(page)
  enabled(session, ['deepseek', 'agy'])
  const rows = session.main.locator('.qr-row')
  await rows.first().filter({ hasText: 'DeepSeek' }).filter({ hasText: '¥84.2' }).waitFor()
  await rows.last().filter({ hasText: 'Antigravity' }).filter({ hasText: '82%' }).waitFor()
  await button(page, '重置排序').click()
  await save(page)
  enabled(session, ['agy', 'deepseek'])
  await rows.first().filter({ hasText: 'Antigravity' }).filter({ hasText: '82%' }).waitFor()
  await button(session.main, '全量').click()
  const card = session.main.locator('.qr-full-item').filter({ hasText: 'Antigravity' })
  await card.locator('button[aria-expanded=false]').click()
  await card.getByText('External', { exact: true }).waitFor()
  await card.getByText('Gemini', { exact: true }).waitFor()
  assert.ok(session.calls.every(call => call.route === '/balance'))
}

const INVALID_CONFIG = 'enabled = ["gpt",'

async function recovery(session) {
  await expand(session.main)
  await session.main.getByText('配置文件无效', { exact: false }).waitFor()
  await empty(session.main)
  await button(session.main, '立即刷新').click()
  await settings(session, ADD)
  assert.equal(config(session), INVALID_CONFIG)
  assert.deepEqual(session.calls, [])
}

function installCodex(session) {
  for (const file of ['codex.cmd', 'codex.cjs']) {
    fs.copyFileSync(path.resolve(__dirname, '../fixtures', file), path.join(session.root, file))
  }
}

async function startConnection(session) {
  await expand(session.main)
  const page = await settings(session, ADD)
  assert.equal(await button(page, '使用本机已有账号').count(), 0)
  await button(page, '添加订阅').click()
  assert.equal(await page.locator('#source-path').isVisible(), false)
  assert.equal(fs.existsSync(path.join(session.root, 'calls.log')), false)
  return page
}

async function codexAccounts(session) {
  const page = await startConnection(session)
  await button(page, '使用本机已有账号').click()
  await page.getByText('l•••@example.org').waitFor()
  assert.equal(fs.existsSync(path.join(session.root, 'browser-requested')), false)
  await save(page)
  await readout(session.main, 'GPT', '87%')
  await button(page, '使用 ChatGPT 登录').click()
  await page.getByText('s•••@example.org').waitFor()
  assert.ok(fs.existsSync(path.join(session.root, 'browser-requested')))
  await save(page)
  await readout(session.main, 'GPT', '69%')
  assert.match(config(session), /^codexAccount = "separate"/m)
  assert.doesNotMatch(config(session), /example\.org|access_token|loginId|authUrl|codexPath/)
  await session.restart()
  await expand(session.main)
  await readout(session.main, 'GPT', '69%')
  const restored = await settings(session)
  await tab(restored, SOURCES)
  await button(restored, '登录其他 ChatGPT 账号').waitFor()
  await button(restored, '使用本机已有账号').click()
  await restored.getByText('l•••@example.org').waitFor()
  await save(restored)
  await readout(session.main, 'GPT', '87%')
  await button(restored, '断开连接').click()
  await save(restored)
  await empty(session.main)
  const log = path.join(session.root, 'calls.log')
  const before = fs.readFileSync(log, 'utf8')
  assert.match(before, /local account\/rateLimits\/read/)
  assert.match(before, /separate account\/rateLimits\/read/)
  assert.doesNotMatch(before, /local account\/login|account\/logout/)
  await session.restart()
  await expand(session.main)
  await empty(session.main)
  assert.equal(fs.readFileSync(log, 'utf8'), before)
  assert.deepEqual(session.calls, [])
}

async function connectionErrors(session) {
  const page = await startConnection(session)
  const marker = name => path.join(session.root, name)
  const login = button(page, '使用 ChatGPT 登录')
  const alert = page.locator('.account [role=alert]')
  fs.writeFileSync(marker('signed-out'), '')
  await button(page, '使用本机已有账号').click()
  await alert.filter({ hasText: '未检测到有效' }).waitFor()
  fs.writeFileSync(marker('untrusted'), '')
  await login.click()
  await alert.filter({ hasText: '官方登录页' }).waitFor()
  assert.equal(fs.existsSync(marker('browser-requested')), false)
  fs.unlinkSync(marker('untrusted'))
  fs.writeFileSync(marker('reject'), '')
  await login.click()
  await alert.filter({ hasText: '登录未完成' }).waitFor()
  assert.doesNotMatch(await page.locator('body').innerText(), /sensitive-fixture/)
  fs.unlinkSync(marker('reject'))
  fs.unlinkSync(marker('browser-requested'))
  fs.writeFileSync(marker('hold'), '')
  await login.click()
  await until(() => fs.existsSync(marker('browser-requested')), 'official sign-in requested')
  assert.ok(await button(page, '保存并刷新').isDisabled())
  await button(page, '取消连接').click()
  await alert.filter({ hasText: '已取消' }).waitFor()
  await login.click()
  await button(page, '取消连接').waitFor()
  await page.getByTitle('Antigravity', { exact: true }).click()
  await page.getByTitle(GPT, { exact: true }).click()
  assert.ok(await login.isEnabled())
  fs.unlinkSync(marker('hold'))
  await page.locator('.advanced summary').click()
  await page.locator('#source-path').fill(marker('login.json'))
  await save(page)
  await readout(session.main, 'GPT', '78%')
  assert.match(config(session), /^codexPath = /m)
  assert.doesNotMatch(config(session), /separate|example\.org|sensitive-fixture/)
  const rejected = await session.main.evaluate(() => window.__TAURI_INTERNALS__
    .invoke('connect_subscription', { id: 'gpt', action: 'login', path: null })
    .then(() => '', error => String(error)))
  assert.match(rejected, /connection_denied/)
}

async function agyAccounts(session) {
  fs.copyFileSync(path.join(__dirname, '../fixtures/agy-groups.json'), path.join(session.root, 'agy.json'))
  await expand(session.main)
  const page = await settings(session, ADD)
  await page.getByTitle('Antigravity', { exact: true }).click()
  await button(page, '添加订阅').click()
  const local = button(page, '使用本机已有账号')
  await local.click()
  await page.locator('.account [role=alert]').filter({ hasText: 'Google' }).waitFor()
  await button(page, '使用 Google 登录').click()
  await page.getByText('账号已连接', { exact: true }).waitFor()
  assert.ok(fs.existsSync(path.join(session.root, 'agy-signed-in')))
  await local.click()
  await page.getByText('账号已连接', { exact: true }).waitFor()
  await save(page)
  await readout(session.main, 'Antigravity', '76%')
  enabled(session, ['agy'])
  await page.locator('.advanced summary').click()
  await page.locator('#source-path').fill(session.cli)
  await button(page, '测试 Antigravity CLI').click()
  await page.getByText('连接成功', { exact: true }).waitFor()
  await save(page)
  await session.restart()
  await expand(session.main)
  await readout(session.main, 'Antigravity', '76%')
  await button(session.main, '全量').click()
  const detail = session.main.locator('.qr-full-item').filter({ hasText: 'Antigravity' })
  await detail.locator('button[aria-expanded=false]').click()
  await detail.getByText('Gemini Models', { exact: true }).waitFor()
  await detail.getByText('Other Models', { exact: true }).waitFor()
  await detail.getByText('8%', { exact: true }).first().waitFor()
  assert.deepEqual(session.calls, [])
}

async function loginLifecycle(session) {
  const page = await startConnection(session)
  const marker = path.join(session.root, 'browser-requested')
  const hold = path.join(session.root, 'hold')
  fs.writeFileSync(hold, '')
  const login = button(page, '使用 ChatGPT 登录')
  await login.click()
  await until(() => fs.existsSync(marker), 'first browser request')
  const busy = await page.evaluate(() => window.__TAURI_INTERNALS__
    .invoke('connect_subscription', { id: 'gpt', action: 'local', path: null })
    .then(() => '', error => String(error)))
  assert.match(busy, /connection_busy/)
  await page.locator('.account [role=alert]').filter({ hasText: '连接超时' }).waitFor()
  assert.ok(await login.isEnabled())
  fs.unlinkSync(marker)
  await login.click()
  await until(() => fs.existsSync(marker), 'next browser request')
  await session.main.evaluate(() => window.__TAURI_INTERNALS__.invoke('plugin:window|close', { label: 'settings' }))
  await until(() => page.isClosed(), 'account window close')
  const reopened = await settings(session, ADD)
  assert.equal(await toggle(reopened, GPT).getAttribute('aria-checked'), 'false')
  fs.unlinkSync(hold)
  await button(reopened, '添加订阅').click()
  await button(reopened, '使用本机已有账号').click()
  await reopened.getByText('l•••@example.org').waitFor()
  assert.equal(fs.existsSync(path.join(session.settings, 'codex', 'authorized')), false)
  await save(reopened)
  await readout(session.main, 'GPT', '87%')
}

async function missingClients(session) {
  const page = await startConnection(session)
  const marker = path.join(session.root, 'install-page')
  await button(page, '使用 ChatGPT 登录').click()
  await page.locator('.account [role=alert]').filter({ hasText: '未找到 Codex' }).waitFor()
  assert.equal(fs.existsSync(marker), false)
  await button(page, '查看官方安装说明').click()
  await until(() => fs.existsSync(marker), 'Codex installation page')
  assert.equal(fs.readFileSync(marker, 'utf8'), 'https://learn.chatgpt.com/docs/cli')
  fs.unlinkSync(marker)
  await page.getByTitle('Antigravity', { exact: true }).click()
  await button(page, '添加订阅').click()
  await page.locator('.advanced summary').click()
  await page.locator('#source-path').fill(path.join(session.root, 'absent.exe'))
  await button(page, '使用 Google 登录').click()
  await page.locator('.account [role=alert]').filter({ hasText: '未找到 Antigravity' }).waitFor()
  await button(page, '查看官方安装说明').click()
  await until(() => fs.existsSync(marker), 'Antigravity installation page')
  assert.equal(fs.readFileSync(marker, 'utf8'), 'https://antigravity.google/docs/getting-started/?tab=cli')
  const invalid = await page.evaluate(() => window.__TAURI_INTERNALS__
    .invoke('open_subscription_page', { page: 'https://example.invalid/' })
    .then(() => false, () => true))
  assert.ok(invalid)
  assert.deepEqual(session.calls, [])
  await empty(session.main)
}

function prepareRetiredSources(session) {
  const defaults = fs.readFileSync(path.resolve(__dirname, '../../configs/default_config.toml'), 'utf8')
  const prefs = defaults
    .replace(/^enabled = .*$/m, 'enabled = ["gemini", "gemini_web", "gpt"]')
    .replace(/^providerOrder = .*$/m, 'providerOrder = ["openai_api", "gemini_web", "gpt", "gemini", "agy", "deepseek"]')
  fs.writeFileSync(session.config, prefs + '\ngeminiPath = "retired.json"\n')
}

async function retiredSources(session) {
  await expand(session.main)
  await readout(session.main, 'GPT', '78%')
  const page = await settings(session)
  await tab(page, SOURCES)
  const rows = page.locator('.qs-provider-list .qs-pick')
  assert.equal(await rows.count(), PROVIDER_COUNT)
  assert.equal(await toggle(page, 'Antigravity').getAttribute('aria-checked'), 'false')
  assert.doesNotMatch(await page.locator('.qs-hub').innerText(), /Code Assist|Gemini Web/)
  enabled(session, ['gpt'])
  assert.doesNotMatch(config(session), /gemini|retired\.json/i)
  await session.restart()
  await expand(session.main)
  await readout(session.main, 'GPT', '78%')
  assert.ok(session.calls.every(call => call.route === '/usage'))
}

module.exports = {
  ...fitCases({ prepareRail, expand, button }),
  'subscription-bars': subscriptionCase({ prepareRail, expand, button, settings, tab, sources: SOURCES }),
  'missing-clients': { description: '缺少客户端时提供官方安装说明并拒绝任意网址', run: missingClients },
  'login-lifecycle': { description: '登录互斥、超时释放、关闭窗口取消授权', prepare: installCodex, run: loginLifecycle },
  'source-migration': { description: '移除停用来源并保留其他服务，重启后只查询已选项', prepare: prepareRetiredSources, run: retiredSources },
  'codex-accounts': { description: '本机账号、独立登录、切换、重启及断开', prepare: installCodex, run: codexAccounts },
  'connection-errors': { description: '未登录、异常地址、拒绝、取消、手动路径和窗口权限', prepare: installCodex, run: connectionErrors },
  'agy-accounts': { description: 'Antigravity 登录、本机复用及高级路径', run: agyAccounts },
  startup: { description: '冷启动静置 16 秒后展开面板并打开设置', run: startup },
  rail: { description: '边栏悬停、逐帧收起与钉选', run: rail },
  motion: {
    description: '四服务全量面板首帧、布局次数、透明度衔接和中途折返',
    prepare: session => prepareRail(session, 'left', 'liquid-glass', 'full'),
    run: motion,
  },
  menu: { description: '边缘条与悬浮窗快捷菜单、服务开关、主题和设置入口', run: contextMenu },
  'rail-paint': {
    description: '浅色右侧和深色左侧反复收起后，胶囊外像素全透明',
    prepare: session => prepareRail(session, 'right', 'frosted-mist'),
    run: railPaint,
  },
  settings: { description: '设置首屏、切页、复用与重新打开', run: controlCenter },
  services: { description: '主动添加订阅、重启恢复、关闭后停止采集', run: services },
  credentials: { description: '录入 API 密钥、关闭保留、启用和移除', run: credentials },
  environment: { description: '变量名校验、API 账单与重启恢复', run: environment },
  preferences: { description: '主题、停靠方向、显示模式持久化', run: preferences },
  cancellation: { description: '慢请求期间刷新其他订阅、关闭服务并取消请求', run: cancellation },
  catalog: { description: 'CLI 诊断、服务排序、重置与展开模型池', run: catalog },
  recovery: {
    description: '配置损坏时启动、警告、保留原文件和暂停采集',
    prepare: session => fs.writeFileSync(session.config, INVALID_CONFIG, { flag: 'wx' }),
    run: recovery,
  },
}
