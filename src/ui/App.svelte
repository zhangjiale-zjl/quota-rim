<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { DEFAULT_DOCK_RATIO, DRAG_THRESHOLD, HOVER_MS } from '../common/constants'
  import { sortByUrgency } from '../common/format'
  import { msg } from '../common/i18n'
  import { findTheme, themeStyleText } from '../common/theme'
  import type { Locale, Source } from '../common/types'
  import ContextMenu, { type MenuAnchor } from './components/ContextMenu.svelte'
  import EdgeRail from './components/EdgeRail.svelte'
  import HeightGrip from './components/HeightGrip.svelte'
  import Icon from './components/Icon.svelte'
  import { Hover } from './stores/hover.svelte'
  import {
    connect,
    fitPanel,
    openSettingsWindow,
    quota,
    refresh,
    setContextMenu,
    setDisplayMode,
    setPanelSurface,
    startNativeDrag,
  } from './stores/quota_store.svelte'
  import HudDrawer from './views/HudDrawer.svelte'
  import SettingsWindow from './views/SettingsWindow.svelte'

  const isSettingsWindow =
    typeof window !== 'undefined' &&
    new URLSearchParams(window.location.search).get('view') === 'settings'

  let expanded = $state(false)
  let pinned = $state(false)
  let dragging = false
  let menuAnchor = $state.raw<MenuAnchor | null>(null)
  const menuOpen = $derived(menuAnchor !== null)
  let dragCursor = $state(false)
  let closing = $state(false)
  let mouseX = $state('28%')
  let mouseY = $state('18%')
  let shell = $state<HTMLElement>()
  let previewHeight = $state<number | null>(null)
  let transition = 0

  let dragStartX: number | null = null
  let dragStartY: number | null = null
  let dragMoved = false
  let nativeDragActive = false

  const rawProviders = $derived(
    quota.data?.snapshot.providers.filter(p => quota.data?.config.enabled.includes(p.id)) ?? [],
  )
  const providers = $derived(
    quota.data?.config.sortMode === 'urgency' ? sortByUrgency(rawProviders) : rawProviders,
  )
  const displayMode = $derived(quota.data?.config.displayMode ?? 'minimal')
  const fullHeight = $derived(previewHeight ?? quota.data?.config.fullPanelHeight)
  const dockSide = $derived(quota.data?.config.dockSide ?? 'right')
  const activeTheme = $derived(
    quota.data ? findTheme(quota.data.themes, quota.data.config.themeId) : null,
  )
  const locale = $derived<Locale>(quota.data?.resolvedLocale ?? 'zh-CN')
  const tr = $derived(msg(locale))
  const barStyle = $derived(activeTheme?.material.barStyle ?? 'smooth')
  const dockRatio = $derived(quota.data?.config.dockYRatio ?? DEFAULT_DOCK_RATIO)
  const stageStyle = $derived(activeTheme ? themeStyleText(activeTheme) : '')
  const hover = new Hover(panel)

  // Border-box sizes exclude the reveal transform. The host stays fixed so
  // Windows can limit painting and input to the same rectangle as the drawer.
  $effect(() => {
    if (!shell || displayMode !== 'full' || closing) return
    let pending = 0
    let sending = false
    const observer = new ResizeObserver(async ([entry]) => {
      // Model groups slide open over several frames. Keep only the latest size.
      pending = entry.borderBoxSize[0].blockSize
      if (sending) return
      sending = true
      while (pending > 0) {
        const height = pending
        pending = 0
        await fitPanel(height)
      }
      sending = false
    })
    observer.observe(shell, { box: 'border-box' })
    return () => {
      pending = 0
      observer.disconnect()
    }
  })

  async function toggleDensity() {
    const next = displayMode === 'minimal' ? 'full' : 'minimal'
    await setDisplayMode(next)
  }

  async function panel(show: boolean) {
    hover.cancel()
    if (show === (expanded && !closing)) return
    const current = ++transition
    if (show) {
      closing = false
      if (expanded) return
      expanded = true
      const response = await setPanelSurface(true)
      if (current === transition && !response.ok) {
        expanded = false
        pinned = false
      }
      return
    }
    pinned = false
    closing = true
    await tick()
    if (current !== transition) return
    // A re-entry reverses the CSS transitions on this same surface.
    if (shell && !document.hidden) await Promise.allSettled(shell.getAnimations().map(a => a.finished))
    if (current !== transition) return
    expanded = false
    closing = false
    const response = await setPanelSurface(false)
    if (current === transition && !response.ok) expanded = true
  }

  function enter() {
    if (dragging || menuOpen) return
    if (closing) panel(true)
    hover.enter(expanded)
  }

  function leave() {
    if (!dragging && !menuOpen) hover.leave(expanded, pinned, false)
  }

  function onShellPointerMove(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (activeTheme?.material.specularHighlight && !closing && !dragging) {
      // The fitted HUD can start below the top of the host.
      mouseX = `${event.clientX}px`
      mouseY = displayMode === 'full'
        ? `calc(${event.clientY}px - (100vh - 100%) * var(--dock-y))`
        : `${event.clientY}px`
    }
    if (dragStartX === null || dragStartY === null || nativeDragActive) return
    const dx = event.screenX - dragStartX
    const dy = event.screenY - dragStartY
    if (Math.hypot(dx, dy) < DRAG_THRESHOLD) return
    dragMoved = true
    nativeDragActive = true
    dragStartX = null
    dragStartY = null
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId)
    }
    dragCursor = true
    void startNativeDrag().then(res => {
      if (!res.ok || !res.value) {
        nativeDragActive = false
        dragCursor = false
        dragging = false
      }
    })
  }

  function onShellPointerDown(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (menuOpen || event.button !== 0) return
    if (quota.data?.config.lockPosition) return
    const target = event.target as HTMLElement | null
    if (target?.closest('button, input, select, textarea, a, label')) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    dragging = true
    hover.cancel()
    dragStartX = event.screenX
    dragStartY = event.screenY
    dragMoved = false
    nativeDragActive = false
  }

  function onShellPointerUp(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId)
    }
    if (dragStartX === null) return
    const wasMoved = dragMoved
    dragStartX = null
    dragStartY = null
    if (!wasMoved) {
      dragCursor = false
      dragging = false
    }
  }

  function onContextMenu(event: MouseEvent) {
    event.preventDefault()
    if (menuOpen || dragging || !quota.data) return
    hover.cancel()
    if (closing) void panel(true)
    const anchor = {
      x: event.clientX,
      y: event.clientY,
      height: window.innerHeight,
      rail: !expanded,
    }
    menuAnchor = anchor
    void setContextMenu(true).then(result => {
      if (!result.ok && menuAnchor === anchor) {
        menuAnchor = null
        if (!document.documentElement.matches(':hover')) leave()
      }
    })
  }

  function closeContextMenu(reason?: 'escape' | 'outside') {
    if (!menuAnchor) return
    const collapse = menuAnchor.rail || reason === 'outside' || !document.documentElement.matches(':hover')
    menuAnchor = null
    void setContextMenu(false)
    if (collapse && !pinned) void panel(false)
  }

  function openSettings(tab: 'themes' | 'display' | 'sources' | Source = providers.length ? 'themes' : 'sources') {
    void openSettingsWindow(tab)
  }

  function tray(action: string) {
    if (action !== 'pin') closeContextMenu()
    if (action === 'settings') {
      openSettings()
    } else if (action === 'pin') {
      pinned = !pinned
      if (pinned && (!expanded || closing)) void panel(true)
      hover.cancel()
    } else if (action === 'collapse') {
      panel(false)
    } else {
      panel(action === 'toggle' && (!expanded || closing))
    }
  }

  onMount(() => {
    if (isSettingsWindow) return
    const disconnect = connect({
      tray,
      onCloseMenu: closeContextMenu,
      onDragCommitted: () => {
        nativeDragActive = false
        dragCursor = false
        dragging = false
        dragStartX = null
        dragStartY = null
        if (!document.documentElement.matches(':hover')) leave()
      },
    })
    document.documentElement.addEventListener('mouseenter', enter)
    document.documentElement.addEventListener('mouseleave', leave)
    return () => {
      disconnect()
      hover.cancel()
      transition++
      document.documentElement.removeEventListener('mouseenter', enter)
      document.documentElement.removeEventListener('mouseleave', leave)
    }
  })
</script>

{#if isSettingsWindow}
  <SettingsWindow />
{:else}
  <div
    class="qr-stage qr-sans"
    class:is-dragging={dragCursor}
    class:preparing={hover.pending}
    class:showing-panel={expanded && !closing}
    data-side={dockSide}
    data-scheme={activeTheme?.colorScheme ?? 'dark'}
    data-material={activeTheme?.material.kind ?? 'liquid-glass'}
    style={stageStyle}
    style:--dock-y={dockRatio}
    style:--hover-delay={`${HOVER_MS}ms`}
  >
    <EdgeRail
      {providers}
      {locale}
      inert={expanded || menuOpen}
      open={() => panel(true)}
      ondrag={active => { dragging = active; hover.cancel() }}
      ondragvisual={active => { dragCursor = active }}
      oncontext={onContextMenu}
    />
    <!-- Layout while the pointer dwells. Only a confirmed hover opens the native region. -->
    {#if expanded || hover.pending}
      <aside
        bind:this={shell}
        class="qr-shell"
        class:fit-content={displayMode === 'full'}
        style:--panel-height={fullHeight ? `${fullHeight}px` : undefined}
        inert={!expanded || menuOpen}
        class:closing
        data-material={activeTheme?.material.kind ?? 'liquid-glass'}
        onpointerdown={onShellPointerDown}
        onpointermove={onShellPointerMove}
        onpointerup={onShellPointerUp}
        onpointercancel={onShellPointerUp}
        oncontextmenu={onContextMenu}
      >
        {#if activeTheme?.material.specularHighlight}
          <span aria-hidden="true" class="qr-reflection" style:--mx={mouseX} style:--my={mouseY}></span>
        {/if}
        {#if displayMode === 'full'}
          <HeightGrip ratio={dockRatio} hint={tr.heightHint} bind:preview={previewHeight}
            ondrag={active => { dragging = active; hover.cancel() }} />
        {/if}
        <div class="qr-shell-inner">
          <header
            class="qr-drag-handle row px-3.5 py-2.5 hairline-b shrink-0 touch-none"
            title={tr.dragHint}
          >
            <div class="flex items-center gap-1.5 min-w-0">
              <span class="dim qr-mono opacity-60">⋮⋮</span>
              <span class="w-2 h-2 rounded-full shrink-0" style="background:var(--qt-accent)"></span>
              <span class="font-semibold tracking-tight truncate">QuotaRim</span>
            </div>

            <div class="flex items-center gap-1 shrink-0">
              <button
                class="pill-btn font-medium"
                title={displayMode === 'minimal' ? tr.toFull : tr.toMinimal}
                onclick={toggleDensity}
              >
                {displayMode === 'minimal' ? tr.toFull : tr.toMinimal}
              </button>
              <button
                class="icon-button"
                aria-label={tr.refreshNow}
                title={tr.refreshNow}
                disabled={quota.refreshing}
                onclick={refresh}
              >
                <span class:animate-spin={quota.refreshing}><Icon name="refresh" /></span>
              </button>
              <button
                class="icon-button"
                aria-label={tr.pinPanel}
                title={tr.pinPanel}
                aria-pressed={pinned}
                onclick={() => { pinned = !pinned; hover.cancel() }}
              >
                <Icon name="pin" />
              </button>
              <button
                class="icon-button"
                aria-label={tr.openSettings}
                title={tr.openSettings}
                onclick={() => openSettings()}
              >
                <Icon name="settings" />
              </button>
            </div>
          </header>

          {#if quota.warning}
            <button
              class="px-3.5 py-1.5 text-left hairline-b shrink-0"
              style="color:var(--qt-caution)"
              onclick={() => { quota.warning = '' }}
            >
              {quota.warning} ×
            </button>
          {/if}

          {#if quota.data}
            <HudDrawer
              data={{
                ...quota.data,
                snapshot: { ...quota.data.snapshot, providers },
              }}
              {locale}
              {barStyle}
              settings={openSettings}
            />
          {/if}
        </div>
      </aside>
    {/if}
    {#if menuAnchor && quota.data}
      <ContextMenu
        anchor={menuAnchor}
        data={quota.data}
        theme={activeTheme}
        {pinned}
        dismiss={closeContextMenu}
      />
    {/if}
  </div>
{/if}
