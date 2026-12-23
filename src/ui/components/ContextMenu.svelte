<script module lang="ts">
  export interface MenuAnchor {
    x: number
    y: number
    height: number
    rail: boolean
  }
</script>

<script lang="ts">
  import { msg } from '../../common/i18n'
  import { orderedProviders } from '../../common/provider_catalog'
  import type { Bootstrap, DisplayMode, QuotaRimTheme } from '../../common/types'
  import { menuAction, quota, refresh, setDisplayMode, type MenuAction } from '../stores/quota_store.svelte'
  import Icon from './Icon.svelte'

  const ICON_SIZE = 14
  const MODES = ['minimal', 'full'] as const

  let { anchor, data, theme, pinned, dismiss }: {
    anchor: MenuAnchor
    data: Bootstrap
    theme: QuotaRimTheme | null
    pinned: boolean
    dismiss: () => void
  } = $props()

  let view = $state<'root' | 'sources' | 'themes'>('root')
  let height = $state(0)
  let menu: HTMLDivElement
  const locale = $derived(data.resolvedLocale)
  const tr = $derived(msg(locale))
  const config = $derived(data.config)
  const providers = $derived(orderedProviders(config.providerOrder))
  const themeName = $derived(theme?.name[locale] ?? config.themeId)

  function navigate(next: typeof view) {
    menu.scrollTop = 0
    view = next
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault()
      dismiss()
    } else if (event.key === 'ArrowLeft' && view !== 'root') {
      navigate('root')
    }
  }

  function selectMode(mode: DisplayMode) {
    if (mode !== config.displayMode) void setDisplayMode(mode)
  }

  function run(action: MenuAction) {
    dismiss()
    void menuAction(action)
  }
</script>

<svelte:window onkeydown={keydown} />

<button
  class="menu-backdrop"
  aria-label={tr.closeMenu}
  tabindex="-1"
  onclick={dismiss}
  oncontextmenu={event => { event.preventDefault(); dismiss() }}
></button>
<div
  class="qr-context-menu"
  class:rail={anchor.rail}
  role="dialog"
  tabindex="-1"
  aria-label={tr.contextMenu}
  bind:this={menu}
  bind:offsetHeight={height}
  style:--anchor-x={`${anchor.x}px`}
  style:--anchor-y={`${anchor.y}px`}
  style:--initial-height={`${anchor.height}px`}
  style:--menu-height={`${height}px`}
  oncontextmenu={event => event.preventDefault()}
>
  {#key view}
    <div class="menu-page">
      {#if view === 'root'}
        <div class="quick">
          <div class="modes">
            {#each MODES as mode}
              <button aria-pressed={config.displayMode === mode} onclick={() => selectMode(mode)}>
                {mode === 'minimal' ? tr.toMinimal : tr.toFull}
              </button>
            {/each}
          </div>
          <button title={tr.refreshNow} aria-label={tr.refreshNow} onclick={refresh} disabled={quota.refreshing}>
            <span class:animate-spin={quota.refreshing}><Icon name="refresh" size={ICON_SIZE} /></span>
          </button>
          <button title={tr.copyQuota} aria-label={tr.copyQuota} onclick={() => run('copy')}>
            <Icon name="copy" size={ICON_SIZE} />
          </button>
          <button title={tr.pinPanel} aria-label={tr.pinPanel} aria-pressed={pinned} onclick={() => menuAction('pin')}>
            <Icon name="pin" size={ICON_SIZE} />
          </button>
        </div>
        <hr />
        <button class="item" onclick={() => navigate('sources')}>
          <Icon name="plug" size={ICON_SIZE} />
          {tr.tabSources}
          <span class="status">
            <span class="badge">{config.enabled.length}/{providers.length}</span>
            <Icon name="chevron-right" size={ICON_SIZE} />
          </span>
        </button>
        <button class="item" onclick={() => navigate('themes')}>
          <Icon name="palette" size={ICON_SIZE} />
          {tr.tabThemes}
          <span class="status">
            <span class="badge truncate" title={themeName}>{themeName}</span>
            <Icon name="chevron-right" size={ICON_SIZE} />
          </span>
        </button>
        <hr />
        <button class="item" aria-pressed={config.lockPosition} onclick={() => menuAction('lock')}>
          <Icon name="lock" size={ICON_SIZE} />
          {tr.lockPosition}
          {#if config.lockPosition}
            <span class="selected"><Icon name="check" size={ICON_SIZE} /></span>
          {/if}
        </button>
        <button class="item" onclick={() => run('side')}>
          <Icon name="move" size={ICON_SIZE} />
          {config.dockSide === 'right' ? tr.snapLeft : tr.snapRight}
        </button>
        <hr />
        <button class="item settings" onclick={() => run('settings:sources')}>
          <Icon name="settings" size={ICON_SIZE} />
          {tr.menuSettings}
        </button>
        <button class="item" onclick={() => run('hide')}>
          <Icon name="eye-off" size={ICON_SIZE} />
          {tr.hideToTray}
        </button>
        <hr />
        <button class="item quit" onclick={() => run('quit')}>
          <Icon name="power" size={ICON_SIZE} />
          {tr.quitApp}
        </button>
      {:else}
        <div class="subhead">
          <button class="item" onclick={() => navigate('root')}>
            <Icon name="chevron-left" size={ICON_SIZE} />
            {tr.menuBack}
          </button>
          <span>{view === 'sources' ? tr.tabSources : tr.tabThemes}</span>
        </div>
        <hr />
        {#if view === 'sources'}
          {#each providers as provider (provider.id)}
            <button class="item choice" role="switch" aria-checked={config.enabled.includes(provider.id)}
              onclick={() => menuAction(`source:${provider.id}`)}>
              <span class="monogram" aria-hidden="true" style:--brand={provider.accent}>{provider.monogram}</span>
              {provider.displayName}
              <span class="toggle"></span>
            </button>
          {/each}
          <hr />
          <button class="item settings" onclick={() => run('settings:sources')}>
            <Icon name="settings" size={ICON_SIZE} />
            {tr.manageServices}
          </button>
        {:else}
          {#each data.themes as preset (preset.id)}
            {@const active = theme?.id === preset.id}
            <button class="item choice" aria-pressed={active} title={preset.name[locale]}
              onclick={() => { if (!active) void menuAction(`theme:${preset.id}`) }}>
              <span class="swatch" style:--panel={preset.palette.panelBg} style:--brand={preset.palette.accent}></span>
              <span class="truncate">{preset.name[locale]}</span>
              {#if active}
                <span class="selected"><Icon name="check" size={ICON_SIZE} /></span>
              {/if}
            </button>
          {/each}
          <hr />
          <button class="item settings" onclick={() => run('settings:themes')}>
            <Icon name="sliders" size={ICON_SIZE} />
            {tr.customizeThemes}
          </button>
        {/if}
      {/if}
    </div>
  {/key}
</div>

<style>
  .menu-backdrop {
    position: absolute;
    inset: 0;
    z-index: 4;
    cursor: default;
    background: transparent;
  }

  .qr-context-menu {
    --ink: #f8fafc;
    --muted: #b4bfd2;
    --surface: rgb(20 25 37 / 97%);
    --border: rgb(255 255 255 / 14%);
    --shadow: 0 12px 28px -8px rgb(0 0 0 / 46%), 0 2px 7px rgb(0 0 0 / 24%);
    --danger: #ff8b88;
    --accent: color-mix(in srgb, var(--qt-accent) 80%, var(--ink));
    --hover: color-mix(in srgb, var(--ink) 8%, transparent);
    --inset: 6px;
    --width: 232px;
    --space: calc(100% - 2 * var(--inset));
    /* A taller WebView moves upward by the dock ratio of its added height. */
    --cursor-y: calc(var(--anchor-y) + (100% - var(--initial-height)) * var(--dock-y));
    position: absolute;
    z-index: 5;
    left: clamp(var(--inset), var(--anchor-x), 100% - var(--width) - var(--inset));
    top: clamp(var(--inset), var(--cursor-y), 100% - var(--menu-height) - var(--inset));
    width: min(var(--width), var(--space));
    max-height: var(--space);
    overflow-y: auto;
    overflow-x: hidden;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--border) transparent;
    background: var(--surface);
    color: var(--ink);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 6px;
    box-shadow: var(--shadow);
    font-size: 13px;
    font-weight: 450;
    line-height: 1.25;
    transform-origin: top right;
    animation: reveal 120ms ease-out;
  }

  :global([data-scheme="light"]) .qr-context-menu {
    --ink: #0f172a;
    --muted: #536278;
    --surface: rgb(255 255 255 / 98%);
    --border: rgb(15 23 42 / 12%);
    --shadow: 0 10px 26px -8px rgb(15 23 42 / 22%), 0 2px 5px rgb(15 23 42 / 10%);
    --danger: #ca3f43;
  }

  :global([data-side="left"]) .qr-context-menu { transform-origin: top left; }
  .rail {
    --edge: clamp(var(--inset), var(--rail-width) + var(--inset), 100% - var(--width) - var(--inset));
    top: clamp(var(--inset), var(--cursor-y) - var(--menu-height) / 2, 100% - var(--menu-height) - var(--inset));
    left: auto;
    right: var(--edge);
  }
  :global([data-side="left"]) .rail { left: var(--edge); right: auto; }

  @keyframes reveal {
    from { opacity: 0; transform: scale(.96); }
    to { opacity: 1; transform: scale(1); }
  }
  @keyframes enter {
    from { opacity: .5; transform: translateX(3px); }
    to { opacity: 1; transform: translateX(0); }
  }
  .menu-page { animation: enter 120ms ease-out; }
  hr {
    border: 0;
    height: 1px;
    margin: 1px 6px;
    background: color-mix(in srgb, var(--ink) 10%, transparent);
  }
  .menu-page button {
    display: flex;
    align-items: center;
    flex-shrink: 0;
    border-radius: 6px;
    white-space: nowrap;
    transition: background-color 90ms, color 90ms;
  }
  .menu-page button:focus-visible { outline-offset: -2px; }
  .menu-page button:enabled:is(:hover, :focus-visible) { background-color: var(--hover); }
  .menu-page button:disabled { opacity: .55; }
  .quick {
    display: flex;
    align-items: center;
    gap: 3px;
    padding: 1px 3px;
  }
  .quick button { justify-content: center; }
  .quick > button { width: 28px; height: 28px; color: var(--muted); }
  .quick > button:hover { color: var(--ink); }
  .quick > button[aria-pressed="true"] {
    background-color: var(--qt-accent-soft);
    color: var(--accent);
  }
  .modes {
    display: flex;
    padding: 2px;
    background: var(--hover);
    border-radius: 7px;
    margin-right: auto;
    width: 47%;
  }
  .modes button {
    flex: 1;
    height: 22px;
    font-size: 12px;
    border-radius: 5px;
    color: var(--muted);
  }
  .modes button[aria-pressed="true"] {
    background: var(--surface);
    color: var(--ink);
    box-shadow: 0 1px 3px rgb(0 0 0 / 15%), inset 0 0 0 1px var(--hover);
    font-weight: 600;
  }
  .item { height: 30px; width: 100%; gap: 9px; padding: 0 8px; }
  .item :global(svg) { flex-shrink: 0; color: var(--muted); }
  .item.settings { font-weight: 650; }
  .settings :global(svg), .selected :global(svg) { color: var(--accent); }
  .menu-page .quit:enabled:is(:hover, :focus-visible) {
    color: var(--danger);
    background: color-mix(in srgb, var(--danger) 10%, transparent);
  }
  .quit:is(:hover, :focus-visible) :global(svg) { color: inherit; }
  .selected, .status { display: flex; align-items: center; margin-left: auto; }
  .status { min-width: 0; gap: 4px; margin-right: -3px; }
  .badge {
    font-size: 11px;
    line-height: 18px;
    padding: 0 6px;
    border-radius: 5px;
    background: var(--hover);
    color: var(--muted);
  }
  .subhead {
    display: flex;
    height: 31px;
    align-items: center;
    justify-content: space-between;
    padding-right: 8px;
    font-weight: 600;
  }
  .subhead .item { width: auto; gap: 4px; color: var(--muted); font-weight: 450; }
  .choice { height: 37px; }
  .monogram {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    color: color-mix(in srgb, var(--brand) 70%, var(--ink));
    background: color-mix(in srgb, var(--brand) 16%, transparent);
    font-size: 11px;
    font-weight: 700;
  }
  .swatch {
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: linear-gradient(135deg, var(--panel) 48%, var(--brand) 52%);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .toggle {
    width: 26px;
    height: 15px;
    padding: 2px;
    margin-left: auto;
    border-radius: 9px;
    background: color-mix(in srgb, var(--muted) 46%, transparent);
    transition: background-color 120ms;
  }
  .toggle::after {
    content: '';
    display: block;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 22%);
    transition: transform 120ms;
  }
  [aria-checked="true"] .toggle { background: var(--qt-accent); }
  [aria-checked="true"] .toggle::after { transform: translateX(11px); }
</style>
