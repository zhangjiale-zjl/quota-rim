<script lang="ts">
  import {
    ACCENT_SWATCHES,
    FULL,
    MAX_BLUR_PX,
    MAX_OPACITY_PCT,
    MAX_RADIUS_PX,
    MIN_BLUR_PX,
    MIN_OPACITY_PCT,
    MIN_RADIUS_PX,
    SHORT_NAMES,
    TOAST_MS,
  } from '../../common/constants'
  import { msg } from '../../common/i18n'
  import { result } from '../../common/result'
  import { exportThemeJson, themeStyleText } from '../../common/theme'
  import type { BarVisualStyle, Locale, QuotaRimTheme } from '../../common/types'
  import Icon from '../components/Icon.svelte'
  import UsageBar from '../components/UsageBar.svelte'
  import { importTheme, saveTheme } from '../stores/quota_store.svelte'

  const BAR_OPTIONS: readonly BarVisualStyle[] = ['smooth', 'segmented', 'minimal-line']
  const JSON_TEXTAREA_ROWS = 4
  const BACKDROPS = ['backdropWhite', 'backdropDark', 'backdropColor'] as const
  const PREVIEW_ROWS = [
    { id: 'gpt', fill: 72, color: 'var(--qt-healthy)' },
    { id: 'agy', fill: 26, color: 'var(--qt-caution)' },
    { id: 'deepseek', fill: 22, value: '¥84.2', color: 'var(--qt-healthy)' },
  ] as const
  const SLIDERS = [
    { field: 'blurPx', label: 'panelBlurLabel', min: MIN_BLUR_PX, max: MAX_BLUR_PX, unit: 'px' },
    { field: 'panelOpacity', label: 'panelOpacityLabel', min: MIN_OPACITY_PCT, max: MAX_OPACITY_PCT, unit: '%' },
    { field: 'radiusPx', label: 'radiusLabel', min: MIN_RADIUS_PX, max: MAX_RADIUS_PX, unit: 'px' },
  ] as const
  let backdrop = $state<(typeof BACKDROPS)[number]>('backdropColor')

  let {
    themes,
    activeTheme,
    locale,
    onSelect,
  }: {
    themes: QuotaRimTheme[]
    activeTheme: QuotaRimTheme
    locale: Locale
    onSelect: (theme: QuotaRimTheme) => void
  } = $props()

  let showDevJson = $state(false)
  let importBuffer = $state('')
  let statusNote = $state('')
  const tr = $derived(msg(locale))

  function flash(note: string) {
    statusNote = note
    setTimeout(() => {
      if (statusNote === note) statusNote = ''
    }, TOAST_MS)
  }

  function cloneTheme(source: QuotaRimTheme): QuotaRimTheme {
    return structuredClone($state.snapshot(source))
  }

  function updateMaterial(patch: Partial<QuotaRimTheme['material']>) {
    const next = cloneTheme(activeTheme)
    next.material = { ...next.material, ...patch }
    if (next.material.blurPx > 0 && next.material.kind === 'solid-matte') {
      next.material.kind = 'frosted'
    }
    onSelect(next)
  }

  function updateAccent(hex: string) {
    const next = cloneTheme(activeTheme)
    next.palette.accent = hex
    onSelect(next)
  }

  async function persistCustomTheme() {
    const toSave = cloneTheme(activeTheme)
    toSave.builtin = false
    const ok = await saveTheme(toSave)
    if (ok) {
      flash(tr.customThemeSaved)
    }
  }

  async function copyJson() {
    const text = exportThemeJson(activeTheme)
    const copied = await result(
      Promise.resolve().then(() => navigator.clipboard.writeText(text)),
    )
    if (copied.ok) flash(tr.copiedJson)
  }

  async function handleImport() {
    const raw = importBuffer.trim()
    if (!raw) return
    const res = await importTheme(raw)
    if (!res.ok) {
      flash(tr.importError)
      return
    }
    importBuffer = ''
    onSelect(res.value)
    flash(tr.importSuccess)
  }

  function barLabel(style: BarVisualStyle): string {
    if (style === 'segmented') return tr.barSegmented
    if (style === 'minimal-line') return tr.barMinimalLine
    return tr.barSmooth
  }
</script>

<div class="qs-content qs-studio">
  <div class="qs-editor qs-scroll">
    <section class="qs-block">
      <h2 class="qs-heading">{tr.themePresetsTitle}</h2>
      <div class="qs-theme-grid">
        {#each themes as theme (theme.id)}
          {@const selected = theme.id === activeTheme.id}
          {@const sample = selected ? activeTheme : theme}
          <button type="button" class="qs-swatch" aria-pressed={selected} title={theme.name[locale]}
            onclick={() => onSelect(cloneTheme(theme))}>
            <span class="qs-mini" style={themeStyleText(sample)} aria-hidden="true">
              <span><i></i><i></i><i></i></span>
            </span>
            <span class="qs-swatch-name">{theme.name[locale]}</span>
            {#if selected}<Icon name="check" />{/if}
          </button>
        {/each}
      </div>
    </section>

    <section class="qs-block">
      <h2 class="qs-heading">{tr.materialTuneTitle}</h2>
      {#each SLIDERS as slider}
        {@const raw = activeTheme.material[slider.field]}
        {@const value = slider.field === 'panelOpacity' ? Math.round(raw * FULL) : raw}
        <label class="qs-slider">
          <span>{tr[slider.label]}</span>
          <input type="range" class="qr-range" min={slider.min} max={slider.max} {value}
            style:--progress={`${(value - slider.min) / (slider.max - slider.min) * FULL}%`}
            oninput={event => {
              const next = event.currentTarget.valueAsNumber
              updateMaterial({ [slider.field]: slider.field === 'panelOpacity' ? next / FULL : next })
            }} />
          <span class="qr-mono">{value}{slider.unit}</span>
        </label>
      {/each}

      <div class="qs-style-control">
        <span>{tr.barStyleLabel}</span>
        <div class="qr-seg">
          {#each BAR_OPTIONS as style}
            <button type="button" class="qr-seg-btn" aria-pressed={activeTheme.material.barStyle === style}
              onclick={() => updateMaterial({ barStyle: style })}>{barLabel(style)}</button>
          {/each}
        </div>
      </div>
      <div class="qs-style-control">
        <span>{tr.accentLabel}</span>
        <div class="qs-colors">
          {#each ACCENT_SWATCHES as hex}
            <button type="button" aria-label={hex} style:background={hex}
              aria-pressed={activeTheme.palette.accent.toLowerCase() === hex.toLowerCase()}
              onclick={() => updateAccent(hex)}></button>
          {/each}
        </div>
      </div>
      <div class="row flex-wrap">
        <button type="button" class="qs-button" onclick={persistCustomTheme}>{tr.saveCustomTheme}</button>
        <button type="button" class="qs-link" aria-expanded={showDevJson}
          onclick={() => { showDevJson = !showDevJson }}>{tr.devJsonToggle} {showDevJson ? '▾' : '▸'}</button>
      </div>
      {#if statusNote}<p class="qs-note" role="status">{statusNote}</p>{/if}
    </section>

    {#if showDevJson}
      <section class="qs-block">
        <div class="row">
          <span class="qs-note qr-mono">{tr.themeDirHint}</span>
          <button type="button" class="qs-button" onclick={copyJson}>{tr.copyJson}</button>
        </div>
        <pre class="qs-json qr-mono qs-scroll">{exportThemeJson(activeTheme)}</pre>
        <textarea rows={JSON_TEXTAREA_ROWS} class="qr-input qr-mono" aria-label={tr.importJson}
          placeholder={tr.importPlaceholder} bind:value={importBuffer}></textarea>
        <button type="button" class="qs-button" disabled={!importBuffer.trim()} onclick={handleImport}>
          {tr.importJson}
        </button>
      </section>
    {/if}
  </div>

  <section class="qs-preview qs-scroll">
    <div class="row">
      <h2 class="qs-heading">{tr.livePreviewTitle}</h2>
      <span class="qs-note truncate">{activeTheme.name[locale]}</span>
    </div>
    <div class="qr-seg">
      {#each BACKDROPS as background}
        <button type="button" class="qr-seg-btn" aria-pressed={backdrop === background}
          onclick={() => { backdrop = background }}>{tr[background]}</button>
      {/each}
    </div>
    <div class="qs-desktop" data-backdrop={backdrop}>
      <div class="qr-shell" style={themeStyleText(activeTheme)} data-material={activeTheme.material.kind}>
        {#if activeTheme.material.specularHighlight}
          <span aria-hidden="true" class="qr-reflection"></span>
        {/if}
        <div class="qr-shell-inner">
          <div class="row px-3 py-2 hairline-b">
            <strong class="flex items-center gap-1.5">
              <span class="w-2 h-2 rounded-full" style="background:var(--qt-accent)"></span>QuotaRim
            </strong>
            <span class="dim flex gap-2"><Icon name="refresh" /><Icon name="pin" /><Icon name="settings" /></span>
          </div>
          <div class="p-2">
            {#each PREVIEW_ROWS as row}
              <div class="qr-row qs-preview-item">
                <span class="whitespace-nowrap">{SHORT_NAMES[row.id]}</span>
                <UsageBar fillPercent={row.fill} color={row.color} barStyle={activeTheme.material.barStyle} thin />
                <span class="qr-mono text-right font-semibold"
                  style:color={row.id === 'agy' ? row.color : undefined}>{'value' in row ? row.value : `${row.fill}%`}</span>
              </div>
            {/each}
          </div>
        </div>
      </div>
    </div>
  </section>
</div>
