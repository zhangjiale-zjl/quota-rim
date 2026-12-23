const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { until } = require('./session.cjs')
const { checkBars } = require('./quota.cjs')

const WIDTH = 348
const CAP = 580
const ROWS = 4
const MODEL_GROUPS = 10
const WEEK = 604800
const HALF = 0.5
const WEEK_USED = 65
const MODEL_USED = 38
const WEEK_REMAINING = 35
const MODEL_REMAINING = 62
const LONG_WINDOW_DAYS = 1001
const SECOND_MS = 1000
const HOUR = 3600
const DAY = 24 * HOUR
const RESET = Math.floor(Date.now() / SECOND_MS) + 4 * DAY + 2 * HOUR
const MAX_BOTTOM_GAP = 12
const TOLERANCE = 2
const MANUAL_LIMIT = 960
const MIN_HEIGHT = 148
const PREFERRED_HEIGHT = 700
const STEPS = 10
const OUT_OF_RANGE = 64
const EXIT = -1
const WEEK_ONLY = {
  plan_type: 'prolite',
  rate_limit: { secondary_window: { used_percent: WEEK_USED, limit_window_seconds: WEEK, reset_at: RESET } },
  credits: { balance: 0 },
}

function quotaRows(session, count) {
  const pools = Object.fromEntries(Array.from({ length: count }, (_, index) => [
    'Group ' + index, { weekly: { pct_used: MODEL_USED, reset_at: RESET } },
  ]))
  fs.writeFileSync(path.join(session.root, 'agy.json'), JSON.stringify({ model_pools: pools }))
}

async function waitForSlide(page) {
  await page.waitForFunction(() => !document.querySelector('main').getAnimations({ subtree: true }).some(a =>
    a.playState === 'running' && a.effect.getKeyframes().some(key => 'height' in key)))
}

async function dimensions(page) {
  return page.locator('.qr-stage > .qr-shell').evaluate(async node => {
    const rect = node.getBoundingClientRect()
    const main = node.querySelector('main')
    const footer = node.querySelector('footer').getBoundingClientRect()
    const last = main.querySelectorAll('article')
    const bottom = last.length && last[last.length - 1].getBoundingClientRect().bottom
    const bounds = await window.__TAURI_INTERNALS__.invoke('panel_region')
    return {
      width: node.offsetWidth, height: node.offsetHeight, host: innerHeight,
      top: rect.top, bottom: rect.bottom, ratio: Number(getComputedStyle(node).getPropertyValue('--dock-y')),
      dpr: devicePixelRatio, bounds, cards: last.length,
      gap: bottom ? footer.top - bottom : null,
      overflow: main.scrollHeight - main.clientHeight,
      clipped: footer.bottom > rect.bottom + 1 || main.scrollWidth > main.clientWidth + 1,
    }
  })
}

async function measured(page, cards, capped = false) {
  const state = await until(async () => {
    const value = await dimensions(page)
    if (value.cards !== cards || (value.overflow > 1) !== capped) return false
    if (capped && value.height !== Math.min(CAP, value.host)) return false
    if (!value.bounds) return value.height === value.host && value
    const [left, top, right, bottom] = value.bounds
    const matches = left === 0 && Math.abs(top - value.top * value.dpr) < TOLERANCE &&
      Math.abs(right - value.width * value.dpr) < TOLERANCE &&
      Math.abs(bottom - value.bottom * value.dpr) < TOLERANCE
    return matches && value
  }, 'native input region to match the fitted panel (' + cards + ' cards)')
  assert.equal(state.width, WIDTH)
  assert.ok(state.height <= CAP && !state.clipped, JSON.stringify(state))
  assert.ok(Math.abs(state.top - (state.host - state.height) * state.ratio) <= 1)
  if (!capped && cards) assert.ok(state.gap >= 0 && state.gap <= MAX_BOTTOM_GAP, JSON.stringify(state))
  return state
}

function savedHeight(session) {
  const value = fs.readFileSync(session.config, 'utf8').match(/^fullPanelHeight = (\d+)$/m)
  return value ? Number(value[1]) : null
}

async function dragTo(session, target) {
  const page = session.main
  const grip = page.locator('.qr-height-grip')
  const box = await grip.boundingBox()
  const before = await dimensions(page)
  const top = before.ratio > HALF
  const travel = top ? -before.ratio : 1 - before.ratio
  const x = box.x + box.width * HALF
  const y = box.y + box.height * HALF
  const start = savedHeight(session)
  const limit = Math.min(before.host, MANUAL_LIMIT)
  const expected = Math.max(MIN_HEIGHT, Math.min(limit, target))
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x, y + (target - before.height) * travel, { steps: STEPS })
  await grip.locator('span').waitFor()
  assert.equal(savedHeight(session), start, 'pointer movement must not write preferences')
  await page.mouse.up()
  await until(() => Math.abs(savedHeight(session) - expected) <= 1, 'persisted drag height')
  await grip.locator('span').waitFor({ state: 'detached' })
  const result = await until(async () => {
    const view = await dimensions(page)
    if (Math.abs(view.height - savedHeight(session)) > 1) return false
    if (!view.bounds) return view.height === view.host && view
    const [, first, , last] = view.bounds
    return Math.abs(first - view.top * view.dpr) < TOLERANCE &&
      Math.abs(last - view.bottom * view.dpr) < TOLERANCE && view
  }, 'dragged height and native input region')
  assert.equal(result.width, before.width)
  assert.equal(result.ratio, before.ratio)
  assert.ok(!result.clipped)
  return result
}

function fitCases({ prepareRail, expand, button }) {
  function prepare(session, side, enabled, ratio) {
    prepareRail(session, side, 'frosted-mist', 'full')
    const config = fs.readFileSync(session.config, 'utf8')
      .replace(/^enabled = .*$/m, 'enabled = ' + JSON.stringify(enabled))
      .replace(/^dockYRatio = .*$/m, 'dockYRatio = ' + ratio)
    fs.writeFileSync(session.config, config)
    session.gptUsage = WEEK_ONLY
    quotaRows(session, 1)
  }

  async function weekly(session, metrics) {
    const page = session.main
    await until(async () => await page.locator('.filament[data-status="healthy"]').count() === ROWS,
      'all four healthy services')
    await expand(page)
    const shell = page.locator('.qr-shell')
    const base = metrics.weekly = await measured(page, ROWS)
    assert.ok(base.height < base.host)
    const gpt = shell.locator('.qr-full-item').filter({ hasText: 'GPT / Codex' })
    const antigravity = shell.locator('.qr-full-item').filter({ hasText: 'Antigravity' })
    await gpt.getByText('剩余 35%', { exact: true }).waitFor()
    await antigravity.locator('button[aria-expanded]').filter({ hasText: '剩余 62%' }).waitFor()
    metrics.gpt = await checkBars(gpt, [WEEK_REMAINING])
    metrics.agy = await checkBars(antigravity, [MODEL_REMAINING])
    fs.mkdirSync(session.output, { recursive: true })
    await shell.screenshot({ path: path.join(session.output, 'weekly.png'), omitBackground: true })
    const agy = shell.locator('button[aria-expanded]').filter({ hasText: 'Antigravity' })
    await agy.click()
    const detail = shell.getByText('Group 0', { exact: true })
    await detail.waitFor()
    await waitForSlide(page)
    await antigravity.locator('.hairline').getByText('剩余 62%', { exact: true }).waitFor()
    await checkBars(antigravity, [MODEL_REMAINING, MODEL_REMAINING])
    const opened = metrics.details = await measured(page, ROWS)
    assert.ok(opened.height > base.height)
    await agy.click()
    await detail.waitFor({ state: 'detached' })
    assert.equal((await measured(page, ROWS)).height, base.height)

    quotaRows(session, MODEL_GROUPS)
    await button(page, '立即刷新').click()
    await button(page, '立即刷新').waitFor()
    await until(() => button(page, '立即刷新').isEnabled(), 'refresh completed')
    await agy.click()
    await shell.getByText('Group ' + (MODEL_GROUPS - 1), { exact: true }).waitFor()
    await waitForSlide(page)
    metrics.capped = await measured(page, ROWS, true)
    const main = shell.locator('main')
    await main.evaluate(node => { node.scrollTop = node.scrollHeight })
    await until(async () => main.evaluate(node => node.scrollTop > 0), 'scrolling within the content')
    await agy.click()
    await detail.waitFor({ state: 'detached' })
    assert.equal((await measured(page, ROWS)).height, base.height)
    await button(page, '极简').click()
    await button(page, '全量').waitFor()
    await button(page, '全量').click()
    await button(page, '极简').waitFor()
    assert.equal((await measured(page, ROWS)).height, base.height)

    session.gptUsage = {
      ...WEEK_ONLY,
      credits: null,
      rate_limit: { secondary_window: {
        ...WEEK_ONLY.rate_limit.secondary_window,
        reset_at: RESET + LONG_WINDOW_DAYS * DAY,
      } },
    }
    await button(page, '立即刷新').click()
    await gpt.getByText('可用积分', { exact: false }).waitFor({ state: 'detached' })
    metrics.refreshed = await measured(page, ROWS)
    assert.ok(metrics.refreshed.height < base.height, 'missing credits should free a line after refresh')
  }

  async function short(session, metrics) {
    for (const [side, ratio, ids] of [['left', 0, ['gpt']], ['right', 1, []]]) {
      if (side === 'right') {
        await session.stop()
        prepare(session, side, ids, ratio)
        await session.start()
      }
      const page = session.main
      await expand(page)
      if (ids.length) await page.locator('.filament[data-status="healthy"]').waitFor()
      else await button(page, '添加订阅或 API').waitFor()
      const sample = metrics[side] = await measured(page, ids.length)
      assert.ok(sample.height < sample.host * HALF)
      await page.locator('header').click({ button: 'right' })
      await page.locator('.qr-context-menu').waitFor()
      await until(async () => !(await dimensions(page)).bounds, 'menu receives the whole host')
      await page.keyboard.press('Escape')
      await page.locator('.qr-context-menu').waitFor({ state: 'detached' })
      assert.equal((await measured(page, ids.length)).height, sample.height)
    }
  }

  async function heightMemory(session, metrics) {
    const page = session.main
    await expand(page, false)
    await page.locator('.filament[data-status="healthy"]').waitFor()
    metrics.initial = await measured(page, 1)
    assert.equal(savedHeight(session), null)
    metrics.custom = await dragTo(session, PREFERRED_HEIGHT)
    const saved = savedHeight(session)
    assert.ok(saved > metrics.initial.height)
    assert.equal(await page.locator('.qr-height-grip.top').count(), 0)
    await page.mouse.move(EXIT, EXIT)
    await page.locator('.qr-shell').waitFor({ state: 'detached' })
    await expand(page)
    assert.equal((await dimensions(page)).height, saved)
    await button(page, '极简').click()
    await button(page, '全量').waitFor()
    assert.equal(await page.locator('.qr-height-grip').count(), 0)
    await button(page, '全量').click()
    await page.locator('.qr-height-grip').waitFor()
    await until(async () => (await dimensions(page)).height === saved, 'restored full mode')
    await session.restart()
    await expand(session.main)
    const restored = metrics.restored = await dimensions(session.main)
    assert.equal(restored.height, saved)
    assert.equal(restored.width, WIDTH)
    const grip = session.main.locator('.qr-height-grip')
    const box = await grip.boundingBox()
    await grip.evaluate(node => {
      node.addEventListener('gotpointercapture', event => { window.heightPointer = event.pointerId }, { once: true })
    })
    const x = box.x + box.width * HALF
    const y = box.y + box.height * HALF
    await session.main.mouse.move(x, y)
    await session.main.mouse.down()
    await session.main.mouse.move(x, y - OUT_OF_RANGE, { steps: STEPS })
    await grip.locator('span').waitFor()
    await grip.evaluate(node => {
      const pointer = window.heightPointer
      if (node.hasPointerCapture(pointer)) node.releasePointerCapture(pointer)
    })
    await session.main.mouse.up()
    await grip.locator('span').waitFor({ state: 'detached' })
    assert.equal(savedHeight(session), saved)
    assert.equal((await dimensions(session.main)).height, saved)
    await session.main.locator('.qr-height-grip').dblclick()
    await until(() => savedHeight(session) === null, 'double-click to reset')
    const automatic = await measured(session.main, 1)
    assert.equal(automatic.height, metrics.initial.height)
    await session.restart()
    await expand(session.main)
    assert.equal((await measured(session.main, 1)).height, automatic.height)
  }

  async function heightLimits(session, metrics) {
    const page = session.main
    await expand(page)
    await page.locator('.qr-height-grip.top').waitFor()
    metrics.large = await dragTo(session, MANUAL_LIMIT + OUT_OF_RANGE)
    assert.equal(metrics.large.height, Math.min(MANUAL_LIMIT, metrics.large.host))
    assert.ok(Math.abs(metrics.large.bottom - metrics.large.host) <= 1)
    metrics.small = await dragTo(session, MIN_HEIGHT - OUT_OF_RANGE)
    assert.equal(metrics.small.height, MIN_HEIGHT)
    assert.ok(metrics.small.overflow > 0)
    assert.ok(Math.abs(metrics.small.bottom - metrics.small.host) <= 1)
    await session.restart()
    await expand(session.main)
    assert.equal((await dimensions(session.main)).height, MIN_HEIGHT)
  }

  return {
    'height-memory': {
      description: '拖动全量面板、松手保存、切换模式及重启恢复、双击恢复自动高度',
      prepare: session => prepare(session, 'right', ['gpt'], HALF),
      run: heightMemory,
    },
    'height-limits': {
      description: '底部停靠向上拉伸、工作区上限、最小高度和列表滚动',
      prepare: session => prepare(session, 'left', ['gpt', 'agy'], 1),
      run: heightLimits,
    },
    'full-fit': {
      description: '周额度四卡布局、模型展开收起、长列表滚动与模式切换',
      prepare: session => {
        prepare(session, 'right', ['gpt', 'agy', 'deepseek', 'openai_api'], HALF)
        session.walletAuth = 'fixture-environment'
        for (const id of ['deepseek', 'openai_api']) {
          fs.appendFileSync(session.config, '\n[apiAuth.' + id + ']\nsource = "env"\nenvVar = "QUOTARIM_TEST_KEY"\n')
        }
      },
      run: weekly,
    },
    'short-fit': {
      description: '顶部单卡、底部空状态、原生鼠标区域与右键菜单恢复',
      prepare: session => prepare(session, 'left', ['gpt'], 0),
      run: short,
    },
  }
}

module.exports = { fitCases }
