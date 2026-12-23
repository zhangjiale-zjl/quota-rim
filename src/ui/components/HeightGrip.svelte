<script lang="ts">
  import { onDestroy } from 'svelte'
  import { DEFAULT_DOCK_RATIO, DRAG_THRESHOLD, MIN_PANEL_HEIGHT } from '../../common/constants'
  import { saveFullPanelHeight } from '../stores/quota_store.svelte'

  let { ratio, hint, preview = $bindable(), ondrag }: {
    ratio: number
    hint: string
    preview: number | null
    ondrag: (active: boolean) => void
  } = $props()

  // Use the edge with more travel. The panel maintains its anchor at the rail.
  const top = $derived(ratio > DEFAULT_DOCK_RATIO)
  let drag: { id: number; y: number; height: number; travel: number } | null = null
  let saving = false

  function down(event: PointerEvent & { currentTarget: HTMLButtonElement }) {
    if (drag || saving || !event.isPrimary || event.button !== 0) return
    const panel = event.currentTarget.parentElement
    if (!panel) return
    event.stopPropagation()
    event.currentTarget.setPointerCapture(event.pointerId)
    drag = {
      id: event.pointerId, y: event.clientY, height: panel.offsetHeight,
      travel: top ? -ratio : 1 - ratio,
    }
    ondrag(true)
  }

  function move(event: PointerEvent) {
    if (event.pointerId !== drag?.id) return
    const distance = event.clientY - drag.y
    if (preview === null && Math.abs(distance) < DRAG_THRESHOLD) return
    const height = Math.round(drag.height + distance / drag.travel)
    preview = Math.min(window.innerHeight, Math.max(MIN_PANEL_HEIGHT, height))
  }

  async function save(height: number | null) {
    if (saving) return
    saving = true
    await saveFullPanelHeight(height)
    saving = false
    preview = null
  }

  function finish(event: PointerEvent) {
    if (event.pointerId !== drag?.id) return
    const commit = event.type === 'pointerup'
    if (commit) move(event)
    const changed = preview !== null && preview !== drag.height
    drag = null
    ondrag(false)
    if (commit && changed) void save(preview)
    else preview = null
  }

  onDestroy(() => {
    if (drag) ondrag(false)
    preview = null
  })
</script>

<button
  class="qr-height-grip"
  class:top
  class:active={preview !== null}
  type="button"
  title={hint}
  aria-label={hint}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={finish}
  onpointercancel={finish}
  onlostpointercapture={finish}
  ondblclick={() => save(null)}
  onclick={event => { if (!event.detail) void save(null) }}
>
  {#if preview !== null}
    <span class="qr-mono">{preview} px</span>
  {/if}
</button>

<style>
  .qr-height-grip {
    position: absolute;
    z-index: 4;
    left: 50%;
    bottom: 0;
    translate: -50% 0;
    display: grid;
    place-items: center;
    width: 76px;
    height: 12px;
    cursor: ns-resize;
    touch-action: none;
  }
  .qr-height-grip.top { top: 0; bottom: auto; }
  .qr-height-grip::before {
    content: '';
    width: 28px;
    height: 3px;
    border-radius: 2px;
    background: var(--qt-text-muted);
    opacity: 0.55;
    transition: background-color 120ms ease, opacity 120ms ease, transform 120ms ease;
  }
  .qr-height-grip:is(:hover, :focus-visible, .active)::before {
    opacity: 1;
    background: var(--qt-accent);
    transform: scaleX(1.3);
  }
  .qr-height-grip span {
    position: absolute;
    bottom: 100%;
    background: var(--qt-text-primary);
    color: var(--qt-panel-bg);
    padding: 2px 7px;
    font-size: 11px;
    border-radius: 5px;
    white-space: nowrap;
    pointer-events: none;
  }
  .qr-height-grip.top span { top: 100%; bottom: auto; }
</style>
