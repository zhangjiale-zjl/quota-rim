import { PROVIDER_CATALOG } from './provider_catalog'
import type { Source } from './types'

export const HOVER_MS = 100
export const SLIDE_MS = 300
export const DEFAULT_DOCK_RATIO = 0.5
export const MIN_PANEL_HEIGHT = 148
export const MIN_PACE_USED_PCT = 5
export const MIN_PACE_ELAPSED_SECS = 300
export const PACE_FAST_RATIO = 1.25
export const PACE_STEADY_RATIO = 0.75
export const DRAG_THRESHOLD = 4
export const SECOND_MS = 1_000
export const MINUTE = 60
export const HOUR = 3_600
export const FIVE_HOURS = 18_000
export const WEEK = 604_800
export const DAY = 86_400
export const DIGITS = 2
export const COMPACT_DIGITS = 1
export const COMPACT_THRESHOLD = 10
export const FULL = 100
export const HOUR_CELLS = 5
export const SEGMENT_CELLS = 10
export const CAUTION = 32
export const CRITICAL = 10
export const MONEY_STEP = 0.01
export const JSON_INDENT = 2
export const TOAST_MS = 1_400
export const MIN_REFRESH_MINUTES = 1
export const MAX_REFRESH_MINUTES = 1_440
export const REFRESH_PRESET_MINUTES = [1, 3, 5, 10] as const

export const MIN_BLUR_PX = 0
export const MAX_BLUR_PX = 36
export const MIN_OPACITY_PCT = 14
export const MAX_OPACITY_PCT = 100
export const MIN_RADIUS_PX = 4
export const MAX_RADIUS_PX = 18

export const HEX_LEN = 6
export const HEX_BASE = 16
export const HEX_R_END = 2
export const HEX_G_END = 4
export const HEX_B_END = 6

export const ALL_SOURCES: readonly Source[] = PROVIDER_CATALOG.map(item => item.id)
const SUB_IDS = PROVIDER_CATALOG.filter(item => item.kind === 'subscription').map(item => item.id)
const API_IDS = PROVIDER_CATALOG.filter(item => item.kind === 'apiCredit').map(item => item.id)
export const ORDER_SUBS_FIRST: readonly Source[] = [...SUB_IDS, ...API_IDS]
export const ORDER_APIS_FIRST: readonly Source[] = [...API_IDS, ...SUB_IDS]
export const ORDER_ALPHA: readonly Source[] = [...PROVIDER_CATALOG]
  .sort((a, b) => a.displayName.localeCompare(b.displayName, 'en'))
  .map(item => item.id)

export const NAMES = Object.fromEntries(
  PROVIDER_CATALOG.map(item => [item.id, item.displayName]),
) as Record<Source, string>

export const SHORT_NAMES = Object.fromEntries(
  PROVIDER_CATALOG.map(item => [item.id, item.shortName]),
) as Record<Source, string>

export const ACCENT_SWATCHES = [
  '#38bdf8',
  '#2dd4bf',
  '#ff5500',
  '#f472b6',
  '#a78bfa',
  '#22c55e',
  '#dc2626',
] as const
