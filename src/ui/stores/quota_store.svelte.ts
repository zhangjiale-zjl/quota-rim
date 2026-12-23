import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { tick } from 'svelte'
import { msg } from '../../common/i18n'
import { result } from '../../common/result'
import type {
  AppSnapshot,
  Bootstrap,
  Changes,
  Config,
  DisplayMode,
  DragOutcome,
  Locale,
  QuotaRimTheme,
  Source,
} from '../../common/types'

export const quota = $state({
  data: null as Bootstrap | null,
  warning: '',
  refreshing: false,
})

function activeLocale(): Locale {
  return quota.data?.resolvedLocale ?? 'zh-CN'
}

// Empty preference maps are omitted by the desktop serializer.
function completeConfig(config: Config): Config {
  return { ...config, apiAuth: config.apiAuth ?? {} }
}

export async function command<T = void>(name: string, args?: Record<string, unknown>) {
  const response = await result(invoke<T>(name, args))
  if (!response.ok) {
    quota.warning =
      typeof response.error === 'string'
        ? response.error
        : msg(activeLocale()).desktopDisconnected
  }
  return response
}

export async function refresh() {
  if (quota.refreshing) return
  quota.refreshing = true
  quota.warning = ''
  const response = await command('refresh')
  if (!response.ok) quota.refreshing = false
}

export async function save(changes: Changes) {
  quota.warning = ''
  quota.refreshing = true
  const previous = quota.data?.snapshot
  const response = await command<Bootstrap>('save_config', { changes })
  if (!response.ok) {
    quota.refreshing = false
    return false
  }
  // Refresh events may already have delivered a newer snapshot while saving.
  if (quota.data && quota.data.snapshot !== previous) response.value.snapshot = quota.data.snapshot
  response.value.config = completeConfig(response.value.config)
  quota.data = response.value
  quota.warning = response.value.warning ?? ''
  return true
}

export async function setDisplayMode(mode: DisplayMode) {
  const response = await command<DisplayMode>('set_display_mode', { mode })
  if (response.ok && quota.data) {
    quota.data.config.displayMode = response.value
  }
  return response.ok
}

export async function openSettingsWindow(tab: 'themes' | 'display' | 'sources' | Source = 'themes') {
  return command('open_settings', { tab })
}

export function setContextMenu(open: boolean) {
  return command('set_context_menu', { open })
}

export type MenuAction = 'pin' | 'copy' | 'lock' | 'side' | 'hide' | 'quit'
  | 'settings:sources' | 'settings:themes' | `source:${Source}` | `theme:${string}`

export function menuAction(action: MenuAction) {
  return command('menu_action', { action })
}

export async function copySummary() {
  return command('copy_summary')
}

export async function saveTheme(theme: QuotaRimTheme) {
  const response = await command<QuotaRimTheme[]>('save_theme', { theme })
  if (response.ok && quota.data) {
    quota.data.themes = response.value
  }
  return response.ok
}

export async function importTheme(rawJson: string) {
  return command<QuotaRimTheme>('import_theme', { rawJson })
}

export async function startNativeDrag() {
  return command<boolean>('start_native_drag')
}

export async function setPanelSurface(expanded: boolean) {
  return command('set_panel', { expanded })
}

export function fitPanel(height: number) {
  return command('fit_panel', { height })
}

export async function saveFullPanelHeight(height: number | null) {
  const response = await command<number | null>('set_full_panel_height', { height })
  if (response.ok && quota.data) quota.data.config.fullPanelHeight = response.value
}

export interface ConnectHandlers {
  tray?: (action: string) => void
  onCloseMenu?: (reason: 'escape' | 'outside') => void
  onDragCommitted?: (outcome: DragOutcome) => void
  onSettingsTab?: (tab: string) => void
}

export function connect(handlers: ConnectHandlers | ((action: string) => void)) {
  const cb: ConnectHandlers = typeof handlers === 'function' ? { tray: handlers } : handlers
  let disconnected = false
  let latest: AppSnapshot | undefined
  const events = [
    listen<AppSnapshot>('quota-updated', ({ payload }) => {
      if (quota.data) quota.data.snapshot = payload
      else latest = payload
    }),
    listen<Config>('config-changed', ({ payload }) => {
      if (quota.data) quota.data.config = completeConfig(payload)
    }),
    listen<QuotaRimTheme[]>('themes-changed', ({ payload }) => {
      if (quota.data) quota.data.themes = payload
    }),
    listen<Locale>('locale-changed', ({ payload }) => {
      if (quota.data) quota.data.resolvedLocale = payload
    }),
    listen<DragOutcome>('drag-committed', ({ payload }) => {
      if (quota.data) {
        quota.data.config.dockSide = payload.dockSide
        quota.data.config.dockYRatio = payload.dockYRatio
        quota.data.config.monitor = payload.monitor
      }
      cb.onDragCommitted?.(payload)
    }),
    listen<string>('settings-tab', ({ payload }) => {
      cb.onSettingsTab?.(payload)
    }),
    listen<string>('warning', ({ payload }) => {
      quota.warning = payload
    }),
    listen<boolean>('autostart-changed', ({ payload }) => {
      if (quota.data) quota.data.autostart = payload
    }),
    listen('refresh-finished', () => {
      quota.refreshing = false
    }),
    listen<string>('tray-action', ({ payload }) => cb.tray?.(payload)),
    listen<'escape' | 'outside'>('close-context-menu', ({ payload }) => cb.onCloseMenu?.(payload)),
  ].map(item => result(item))

  // Boot in parallel with listener registration. Initial paint never waits on the keyring.
  const registered = Promise.all(events)
  void command<Bootstrap>('bootstrap').then(async response => {
    if (disconnected) return
    if (response.ok) {
      if (latest) response.value.snapshot = latest
      latest = undefined
      response.value.config = completeConfig(response.value.config)
      quota.data = response.value
      quota.warning = response.value.warning ?? ''
    }
    await tick()
    if (disconnected) return
    if (cb.onSettingsTab) {
      // Flush the selected page before the native window becomes visible.
      document.querySelector('.qs-form')?.getBoundingClientRect()
    }
    if (cb.tray) await registered
    if (!disconnected) await command('frontend_ready')
  })

  void registered.then(results => {
    if (!disconnected && results.some(item => !item.ok)) quota.warning = msg(activeLocale()).desktopDisconnected
  })

  return () => {
    disconnected = true
    for (const item of events) {
      void item.then(value => {
        if (value.ok) value.value()
      })
    }
  }
}
