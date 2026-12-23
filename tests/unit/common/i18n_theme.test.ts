import { describe, expect, it } from 'vitest'
import { ALL_SOURCES, DAY, FIVE_HOURS, FULL, WEEK } from '../../../src/common/constants'
import { compactMoney, moveOrderItem, reorderList, sortByUrgency } from '../../../src/common/format'
import { breakdownLabel, errorText, MESSAGES, windowLabel } from '../../../src/common/i18n'
import { exportThemeJson, findTheme, hexToRgba, themeStyleText } from '../../../src/common/theme'
import type { ProviderSnapshot, QuotaRimTheme } from '../../../src/common/types'

const LARGE_AMOUNT = 84.2
const SMALL_AMOUNT = 4.25
const HALF_ALPHA = 0.5
const INDEX_TWO = 2
const SAMPLE_BLUR = 24
const SAMPLE_SAT = 180
const SAMPLE_RADIUS = 10

const SAMPLE_THEME: QuotaRimTheme = {
  schemaVersion: 1,
  id: 'sample-glass',
  name: { 'zh-CN': '测试玻璃', 'en-US': 'Sample Glass' },
  author: 'QuotaRim',
  colorScheme: 'dark',
  material: {
    kind: 'liquid-glass',
    blurPx: SAMPLE_BLUR,
    saturationPct: SAMPLE_SAT,
    panelOpacity: HALF_ALPHA,
    radiusPx: SAMPLE_RADIUS,
    borderWidthPx: 1,
    specularHighlight: true,
    barStyle: 'smooth',
  },
  palette: {
    panelBg: '#102030',
    panelBorder: 'rgba(255,255,255,0.2)',
    surfaceHover: 'rgba(255,255,255,0.1)',
    divider: 'rgba(255,255,255,0.1)',
    textPrimary: '#ffffff',
    textSecondary: '#cccccc',
    textMuted: '#999999',
    trackBg: 'rgba(255,255,255,0.15)',
    accent: '#38bdf8',
    healthy: '#2dd4bf',
    caution: '#f59e0b',
    critical: '#fb7185',
    shadow: 'none',
  },
  builtin: false,
}

describe('双语词典与排序工具', () => {
  it('快捷菜单明确标注设置入口与移动目标', () => {
    expect(MESSAGES['zh-CN'].menuSettings).toBe('设置…')
    expect(MESSAGES['en-US'].menuSettings).toBe('Settings…')
    for (const text of Object.values(MESSAGES)) {
      expect(text.snapLeft).not.toBe(text.snapRight)
      expect(text.manageServices).not.toBe(text.customizeThemes)
    }
  })

  it('中英文词典键集合完全一致', () => {
    expect(Object.keys(MESSAGES['zh-CN']).sort()).toEqual(Object.keys(MESSAGES['en-US']).sort())
    expect(Object.keys(MESSAGES['zh-CN'].statusLabels).sort()).toEqual(
      Object.keys(MESSAGES['en-US'].statusLabels).sort(),
    )
    expect(Object.keys(MESSAGES['zh-CN'].errorHints).sort()).toEqual(
      Object.keys(MESSAGES['en-US'].errorHints).sort(),
    )
    expect(windowLabel('en-US', FIVE_HOURS)).toBe('5h')
    expect(windowLabel('en-US', WEEK)).toBe('7d')
    expect(windowLabel('en-US', DAY)).toBe('Day')
    expect(breakdownLabel('en-US', '充值')).toBe('Topped up')
    expect(breakdownLabel('en-US', '赠送')).toBe('Granted')
    expect(errorText('en-US', 'gpt_auth', null)).toContain('ChatGPT')
  })

  it('中英文订阅诊断与官方登录入口使用一致的账号名称', () => {
    for (const locale of ['zh-CN', 'en-US'] as const) {
      expect(MESSAGES[locale].testAgyBtn).toContain('Antigravity')
      for (const code of ['agy_missing', 'agy_auth', 'agy_job']) {
        expect(errorText(locale, code, null)).toContain('Antigravity')
      }
      expect(errorText(locale, 'agy_auth', null)).toContain('Google')
      expect(MESSAGES[locale].googleLogin).toContain('Google')
      expect(MESSAGES[locale].codexLogin).toContain('ChatGPT')
      expect(errorText(locale, 'codex_missing', null)).toContain('Codex')
    }
  })

  it('支持拖拽重排、紧缺度动态排序与紧凑金额格式', () => {
    const base = [...ALL_SOURCES]
    expect(moveOrderItem(base, 0, -1)).toEqual(base)
    expect(moveOrderItem(base, INDEX_TWO, -1)[1]).toBe(base[INDEX_TWO])
    expect(reorderList(base, 0, INDEX_TWO)[INDEX_TWO]).toBe(base[0])
    expect(compactMoney(LARGE_AMOUNT, 'CNY')).toBe('¥84.2')
    expect(compactMoney(SMALL_AMOUNT, 'USD')).toBe('$4.25')
    const healthyItem: ProviderSnapshot = {
      id: 'gpt', displayName: 'GPT', kind: 'subscription', planBadge: null,
      status: 'healthy', primaryWindow: null, secondaryWindow: null, modelBuckets: [],
      apiBalance: null, credits: null, fetchedAt: 0, errorHint: null, errorCode: null,
    }
    const criticalItem: ProviderSnapshot = {
      ...healthyItem, id: 'agy', displayName: 'Antigravity', status: 'critical',
      primaryWindow: { label: '5h', windowSeconds: FIVE_HOURS, usedPercent: FULL, remainingPercent: 0, resetAt: null, limitReached: true },
    }
    expect(sortByUrgency([healthyItem, criticalItem])[0].id).toBe('agy')
  })
})

describe('主题引擎前端样式转换与导出', () => {
  it('合成 RGBA、生成 CSS 变量并导出干净 JSON', () => {
    expect(hexToRgba('#102030', HALF_ALPHA)).toBe('rgba(16, 32, 48, 0.5)')
    const style = themeStyleText(SAMPLE_THEME)
    expect(style).toContain('--qt-panel-bg:rgba(16, 32, 48, 0.5)')
    expect(style).toContain(`--qt-blur:${SAMPLE_BLUR}px`)
    expect(style).toContain(`--qt-radius:${SAMPLE_RADIUS}px`)
    expect(findTheme([SAMPLE_THEME], 'missing')?.id).toBe('sample-glass')
    const exported = exportThemeJson(SAMPLE_THEME)
    expect(exported).toContain('"sample-glass"')
    expect(exported).not.toContain('"builtin"')
  })
})
