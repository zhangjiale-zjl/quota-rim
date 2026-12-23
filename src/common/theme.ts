import {
  HEX_B_END,
  HEX_BASE,
  HEX_G_END,
  HEX_LEN,
  HEX_R_END,
  JSON_INDENT,
} from './constants'
import type { QuotaRimTheme } from './types'

const SOFT_ALPHA = 0.16

export function hexToRgba(hex: string, alpha: number): string {
  const clean = hex.trim().replace(/^#/, '')
  if (clean.length !== HEX_LEN) return hex
  const r = Number.parseInt(clean.slice(0, HEX_R_END), HEX_BASE)
  const g = Number.parseInt(clean.slice(HEX_R_END, HEX_G_END), HEX_BASE)
  const b = Number.parseInt(clean.slice(HEX_G_END, HEX_B_END), HEX_BASE)
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) return hex
  const clamped = Math.max(0, Math.min(1, alpha))
  return `rgba(${r}, ${g}, ${b}, ${clamped})`
}

export function themeStyleText(theme: QuotaRimTheme): string {
  const m = theme.material
  const p = theme.palette
  const bg = hexToRgba(p.panelBg, m.panelOpacity)
  const inputBg =
    theme.colorScheme === 'dark' ? 'rgba(8, 11, 18, 0.56)' : 'rgba(15, 23, 42, 0.055)'
  const criticalSoft = hexToRgba(p.critical, SOFT_ALPHA)
  const accentSoft = hexToRgba(p.accent, SOFT_ALPHA)
  const entries: [string, string][] = [
    ['--qt-radius', `${m.radiusPx}px`],
    ['--qt-border-width', `${m.borderWidthPx}px`],
    ['--qt-blur', `${m.blurPx}px`],
    ['--qt-sat', `${m.saturationPct}%`],
    ['--qt-panel-bg', bg],
    ['--qt-panel-border', p.panelBorder],
    ['--qt-row-hover', p.surfaceHover],
    ['--qt-divider', p.divider],
    ['--qt-text-primary', p.textPrimary],
    ['--qt-text-secondary', p.textSecondary],
    ['--qt-text-muted', p.textMuted],
    ['--qt-track-bg', p.trackBg],
    ['--qt-accent', p.accent],
    ['--qt-accent-soft', accentSoft],
    ['--qt-healthy', p.healthy],
    ['--qt-caution', p.caution],
    ['--qt-critical', p.critical],
    ['--qt-critical-soft', criticalSoft],
    ['--qt-shadow', p.shadow],
    ['--qt-input-bg', inputBg],
  ]
  return entries.map(([k, v]) => `${k}:${v}`).join(';')
}

export function findTheme(themes: QuotaRimTheme[], id: string): QuotaRimTheme | null {
  return themes.find(item => item.id === id) ?? themes[0] ?? null
}

export function exportThemeJson(theme: QuotaRimTheme): string {
  const { builtin: _ignored, ...clean } = theme
  return JSON.stringify(clean, null, JSON_INDENT)
}
