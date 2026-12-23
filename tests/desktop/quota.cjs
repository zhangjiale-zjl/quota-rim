const fs = require('node:fs')
const path = require('node:path')
const { until } = require('./session.cjs')

const FULL = 100
const TOLERANCE = 0.2
const PRIMARY_USED = 65
const PRIMARY_LEFT = 35
const WEEK_USED = 38
const WEEK_LEFT = 62
const BUDGET_SPENT = 20

// Measure the painted portion of each track, excluding the gaps between segments.
async function checkBars(scope, expected) {
  const bars = scope.locator('.bar-track, .seg-grid, .qs-meter')
  return until(async () => {
    const ratios = await bars.evaluateAll((nodes, full) => nodes.map(node => {
      const cells = node.matches('.seg-grid') ? Array.from(node.children) : [node]
      const width = part => part.getBoundingClientRect().width
      const track = cells.reduce((sum, cell) => sum + width(cell), 0)
      const fill = cells.reduce((sum, cell) => sum + width(cell.firstElementChild), 0)
      return track > 0 && fill * full / track
    }), FULL)
    return ratios.length === expected.length && ratios.every((ratio, i) =>
      typeof ratio === 'number' && Math.abs(ratio - expected[i]) < TOLERANCE) && ratios
  }, 'visible bar widths in percent ' + expected.join(', '))
}

function usage(primary, weekly, blocked = false) {
  return { rate_limit: {
    primary_window: { used_percent: primary, limit_reached: blocked },
    secondary_window: { used_percent: weekly },
  } }
}

function subscriptionCase({ prepareRail, expand, button, settings, tab, sources }) {
  return {
    description: '订阅双轨剩余比例、满额与耗尽、限流、分段进度、极简与设置读数、API 预算',
    prepare(session) {
      prepareRail(session, 'right', 'frosted-mist', 'full')
      const prefs = fs.readFileSync(session.config, 'utf8')
        .replace(/^enabled = .*$/m, 'enabled = ["gpt", "openai_api"]')
      fs.writeFileSync(session.config, prefs + '\nopenaiMonthlyBudgetUsd = 10.0\n' +
        '[apiAuth.openai_api]\nsource = "env"\nenvVar = "QUOTARIM_TEST_KEY"\n')
      session.gptUsage = usage(0, 0)
    },
    async run(session, metrics) {
      const page = session.main
      await expand(page)
      const gpt = page.locator('article').filter({ hasText: 'GPT / Codex' })
      const api = page.locator('article').filter({ hasText: 'OpenAI API' })
      const refresh = async data => {
        session.gptUsage = data
        await button(page, '立即刷新').click()
        await until(() => button(page, '立即刷新').isEnabled(), 'quota refresh')
      }
      await gpt.getByText('剩余 100%', { exact: true }).waitFor()
      metrics.full = await checkBars(gpt, [FULL, FULL])
      metrics.budget = await checkBars(api, [BUDGET_SPENT])
      await refresh(usage(PRIMARY_USED, WEEK_USED))
      await gpt.getByText('剩余 35%', { exact: true }).waitFor()
      await gpt.getByText('62%', { exact: true }).waitFor()
      await gpt.getByTitle('剩余 35.0%', { exact: true }).waitFor()
      await gpt.getByTitle(/剩余 62\.0% · ↻/).waitFor()
      metrics.smooth = await checkBars(gpt, [PRIMARY_LEFT, WEEK_LEFT])
      for (const [theme, selector] of [['tactile-matte', '.seg-grid'], ['porcelain-solid', '.minimal-line']]) {
        await page.evaluate(id => window.__TAURI_INTERNALS__.invoke('menu_action', { action: 'theme:' + id }), theme)
        await gpt.locator(selector).first().waitFor()
        metrics[theme] = await checkBars(gpt, [PRIMARY_LEFT, WEEK_LEFT])
        await checkBars(api, [BUDGET_SPENT])
        fs.mkdirSync(session.output, { recursive: true })
        await page.locator('.qr-shell').screenshot({ path: path.join(session.output, theme + '.png'), omitBackground: true })
      }
      await refresh(usage(FULL, FULL))
      await gpt.getByText('已限流', { exact: true }).waitFor()
      metrics.depleted = await checkBars(gpt, [0, 0])
      await refresh(usage(PRIMARY_USED, WEEK_USED, true))
      metrics.blocked = await checkBars(gpt, [0, WEEK_LEFT])
      await refresh(usage(PRIMARY_USED, WEEK_USED))
      await gpt.getByText('剩余 35%', { exact: true }).waitFor()
      await button(page, '极简').click()
      const compact = page.locator('.qr-row').filter({ hasText: 'GPT' })
      await compact.getByText('35%', { exact: true }).waitFor()
      await page.getByTitle(/GPT.*剩余 35%/).waitFor()
      metrics.compact = await checkBars(compact, [PRIMARY_LEFT])
      const center = await settings(session)
      await tab(center, sources)
      await center.getByTitle('GPT / Codex', { exact: true }).click()
      await center.locator('.qs-readout').filter({ hasText: '剩余 35%' }).waitFor()
      await center.locator('.qs-track').filter({ hasText: '剩余 62%' }).waitFor()
      metrics.settings = await checkBars(center.locator('.qs-summary'), [PRIMARY_LEFT, WEEK_LEFT])
    },
  }
}

module.exports = { checkBars, subscriptionCase }
