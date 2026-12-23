<script lang="ts">
  import { DRAG_THRESHOLD } from '../../common/constants'
  import { msg } from '../../common/i18n'
  import type { Locale, ProviderSnapshot } from '../../common/types'
  import { quota, startNativeDrag } from '../stores/quota_store.svelte'

  let { providers, locale, inert, ondrag, ondragvisual, oncontext, open }: {
    providers: ProviderSnapshot[]
    locale: Locale
    inert: boolean
    ondrag: (active: boolean) => void
    ondragvisual: (dragging: boolean) => void
    oncontext: (event: MouseEvent) => void
    open: () => void
  } = $props()

  let startX: number | null = null
  let startY: number | null = null
  let moved = false
  let nativeActive = false
  const tr = $derived(msg(locale))

  function down(event: PointerEvent & { currentTarget: HTMLButtonElement }) {
    if (event.button !== 0) return
    if (quota.data?.config.lockPosition) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    ondrag(true)
    startX = event.screenX
    startY = event.screenY
    moved = false
    nativeActive = false
  }

  function move(event: PointerEvent & { currentTarget: HTMLButtonElement }) {
    if (startX === null || startY === null || nativeActive) return
    const dx = event.screenX - startX
    const dy = event.screenY - startY
    if (Math.hypot(dx, dy) < DRAG_THRESHOLD) return
    moved = true
    nativeActive = true
    startX = null
    startY = null
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId)
    }
    ondragvisual(true)
    void startNativeDrag().then(res => {
      if (!res.ok || !res.value) {
        nativeActive = false
        ondragvisual(false)
        ondrag(false)
      }
    })
  }

  function up(event: PointerEvent & { currentTarget: HTMLButtonElement }) {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId)
    }
    if (startX === null || startY === null) return
    const wasMoved = moved
    startX = null
    startY = null
    nativeActive = false
    if (!wasMoved) {
      ondragvisual(false)
      ondrag(false)
      if (event.type === 'pointerup') open()
    }
  }

  function contextMenu(event: MouseEvent) {
    oncontext(event)
  }
</script>

<button
  {inert}
  aria-label={tr.railAria}
  class="qr-rail-btn flex items-center touch-none shrink-0"
  style:justify-content={quota.data?.config.dockSide === 'left' ? 'start' : 'end'}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  oncontextmenu={contextMenu}
  onclick={event => { if (!event.detail || quota.data?.config.lockPosition) open() }}
>
  <span class="qr-rail py-[6px] flex flex-col items-center justify-center">
    <span class="flex flex-col items-center gap-[3px]">
      {#each providers as p (p.id)}
        <span
          class="filament"
          data-status={p.status}
          style:color={`var(--qr-${p.status})`}
          title={`${p.displayName} · ${tr.statusLabels[p.status]}`}
        ></span>
      {:else}
        <span class="filament muted"></span>
      {/each}
    </span>
  </span>
</button>
