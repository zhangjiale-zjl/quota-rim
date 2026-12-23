const assert = require('node:assert/strict')

const OUTSIDE = -1
const MIN_SCALE = 0.95
const MIN_COVERAGE = 0.85
const MAX_LAYOUTS = 3
const REVERSE_AT = 0.72
const MAX_ALPHA_STEP = 0.05

async function layoutCount(client) {
  const { metrics } = await client.send('Performance.getMetrics')
  return metrics.find(counter => counter.name === 'LayoutCount').value
}

// Sample WebView2's rendered geometry, including the very first open. Record timing
// separately from correctness so slower machines and different refresh rates are supported.
async function measure(page, client, opening, move) {
  await page.evaluate(opening => {
    const stage = document.querySelector('.qr-stage')
    const rail = stage.querySelector('.qr-rail-btn')
    const sizes = new Set()
    const props = new Set()
    const result = window.motion = {
      frames: 0, maxFrameGapMs: 0, minScale: 1, minCoverage: 1, edgeDrift: 0, complete: false,
    }
    let previous
    document.documentElement.addEventListener(opening ? 'mouseenter' : 'mouseleave', () => {
      const start = performance.now()
      const sample = time => {
        const shell = stage.querySelector('.qr-shell')
        const alpha = shell ? Number(getComputedStyle(shell).opacity) : 0
        result.minCoverage = Math.min(result.minCoverage, alpha + Number(getComputedStyle(rail).opacity))
        if (shell && !stage.classList.contains('preparing')) {
          const rect = shell.getBoundingClientRect()
          const anchor = stage.dataset.side === 'right' ? rect.right - stage.getBoundingClientRect().right : rect.left
          result.edgeDrift = Math.max(result.edgeDrift, Math.abs(anchor))
          result.minScale = Math.min(result.minScale, rect.width / shell.offsetWidth, rect.height / shell.offsetHeight)
          sizes.add(shell.offsetWidth + 'x' + shell.offsetHeight)
          for (const a of shell.getAnimations()) props.add(a.transitionProperty)
          if (previous !== undefined) result.maxFrameGapMs = Math.max(result.maxFrameGapMs, Math.round(time - previous))
          previous = time
          result.frames++
        }
        const ready = opening
          ? stage.classList.contains('showing-panel') && alpha === 1 && !shell.getAnimations().length
          : !shell
        if (ready) {
          result.elapsedMs = Math.round(performance.now() - start)
          result.sizes = [...sizes]
          result.properties = [...props].sort()
          result.complete = true
          return
        }
        requestAnimationFrame(sample)
      }
      requestAnimationFrame(sample)
    }, { once: true })
  }, opening)
  const before = await layoutCount(client)
  await move()
  await page.waitForFunction(() => window.motion.complete)
  const sample = await page.evaluate(() => window.motion)
  sample.layouts = await layoutCount(client) - before
  return sample
}

async function motion(session, metrics) {
  const page = session.main
  await page.emulateMedia({ reducedMotion: 'no-preference' })
  await page.locator('.filament[data-status]').first().waitFor()
  await page.locator('.filament[data-status=pending]').first().waitFor({ state: 'hidden' })
  const client = await session.context.newCDPSession(page)
  await client.send('Performance.enable')
  const enter = () => page.locator('.qr-rail').hover()
  const leave = () => page.mouse.move(OUTSIDE, OUTSIDE)
  metrics.open = await measure(page, client, true, enter)
  metrics.close = await measure(page, client, false, leave)
  await client.detach()
  for (const sample of [metrics.open, metrics.close]) {
    assert.equal(sample.sizes.length, 1, 'The drawer must have only one layout size')
    assert.deepEqual(sample.properties, ['opacity', 'transform'])
    assert.ok(sample.layouts <= MAX_LAYOUTS, 'Layout repeated during the transition')
    assert.ok(sample.minCoverage >= MIN_COVERAGE, 'Gap between the panel and the rail')
    assert.ok(sample.minScale >= MIN_SCALE && sample.edgeDrift <= 1, 'Drawer lost its edge anchor')
  }

  // Leave before the dwell expires. Neither an invisible input layer nor a delayed open may survive.
  await page.evaluate(() => {
    const root = document.documentElement
    root.dispatchEvent(new MouseEvent('mouseenter'))
    queueMicrotask(() => {
      const shell = document.querySelector('.qr-shell')
      window.prepared = shell?.inert && Number(getComputedStyle(shell).opacity) === 0
      root.dispatchEvent(new MouseEvent('mouseleave'))
    })
  })
  assert.equal(await page.evaluate(() => window.prepared), true)
  await page.locator('.qr-shell').waitFor({ state: 'detached' })

  // Re-enter on a sampled frame, independent of the CDP round-trip time.
  await enter()
  const surface = page.locator('.qr-shell')
  await page.waitForFunction(() => {
    const shell = document.querySelector('.showing-panel > .qr-shell')
    return shell && !shell.getAnimations().length
  })
  await surface.evaluate((shell, threshold) => {
    const sample = () => {
      if (!shell.isConnected) return
      const alpha = Number(getComputedStyle(shell).opacity)
      if (alpha >= threshold || !shell.classList.contains('closing')) {
        requestAnimationFrame(sample)
        return
      }
      document.documentElement.dispatchEvent(new MouseEvent('mouseenter'))
      queueMicrotask(() => {
        window.interruption = { before: alpha, after: Number(getComputedStyle(shell).opacity), shell }
      })
    }
    requestAnimationFrame(sample)
  }, REVERSE_AT)
  await leave()
  await page.waitForFunction(() => window.interruption && !window.interruption.shell.getAnimations().length)
  metrics.reversal = await page.evaluate(() => {
    const { before, after, shell } = window.interruption
    return { before, after, same: shell === document.querySelector('.showing-panel > .qr-shell'),
      opacity: Number(getComputedStyle(shell).opacity) }
  })
  assert.ok(metrics.reversal.same && metrics.reversal.before > 0 && metrics.reversal.opacity === 1)
  assert.ok(Math.abs(metrics.reversal.before - metrics.reversal.after) < MAX_ALPHA_STEP)
}

module.exports = { motion }
