<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import {
    ALL_SOURCES,
    MAX_REFRESH_MINUTES,
    MIN_REFRESH_MINUTES,
    MINUTE,
    REFRESH_PRESET_MINUTES,
  } from '../../common/constants'
  import { msg } from '../../common/i18n'
  import { findTheme } from '../../common/theme'
  import type { Config, KeyStatus, Locale, QuotaRimTheme } from '../../common/types'
  import Icon from '../components/Icon.svelte'
  import SortableSourceList from '../components/SortableSourceList.svelte'
  import Switch from '../components/Switch.svelte'
  import { command, connect, quota, save, saveTheme } from '../stores/quota_store.svelte'
  import { emptyKeyDrafts, hasChanges, invalidField, keyChanges, mergeDraft, normalizedConfig } from '../stores/settings'
  import SourcesHub from './SourcesHub.svelte'
  import ThemeStudio from './ThemeStudio.svelte'

  const TABS = [
    { id: 'sources', title: 'tabSources', subtitle: 'sourcesSubtitle', icon: 'plug' },
    { id: 'display', title: 'tabDisplay', subtitle: 'displaySubtitle', icon: 'sliders' },
    { id: 'themes', title: 'tabThemes', subtitle: 'themesSubtitle', icon: 'palette' },
  ] as const
  type Tab = (typeof TABS)[number]['id']
  const LANGUAGES = [
    { value: 'auto', label: 'langAuto' },
    { value: 'zh-CN', label: 'langZh' },
    { value: 'en-US', label: 'langEn' },
  ] as const
  const MODES = ['minimal', 'full'] as const
  const BEHAVIORS = [
    { field: 'lockPosition', label: 'lockPositionLabel' },
    { field: 'shortcutEnabled', label: 'hotkeyLabel' },
    { field: 'hideFullscreen', label: 'hideFullscreen' },
    { field: 'notifications', label: 'lowQuotaAlerts' },
  ] as const
  const NAV_ICON = 17
  const BRAND_ICON = 27
  const SMALL_ICON = 15

  function tabFor(value: string | null) {
    return TABS.find(item => item.id === value)
  }

  function targetSource(value: string | null) {
    const id = ALL_SOURCES.find(item => item === value)
    return id ? { id } : null
  }

  const initial = new URLSearchParams(window.location.search).get('tab')
  let requested = $state.raw(targetSource(initial))
  let tab = $state<Tab>(targetSource(initial) ? 'sources' : tabFor(initial)?.id ?? 'themes')
  let sourcesMounted = $state(false)
  let baseline = $state.raw<Config | null>(null)
  let initialLaunch = $state(false)
  let draft = $state<Config | null>(null)
  let launch = $state(false)
  let subMinutes = $state(MIN_REFRESH_MINUTES)
  let apiMinutes = $state(MIN_REFRESH_MINUTES)
  let edits = $state(emptyKeyDrafts())
  let busy = $state(false)
  let linking = $state(false)
  let workingTheme = $state<QuotaRimTheme | null>(null)
  let showValidation = $state(false)

  const page = $derived(tabFor(tab)!)
  const locale = $derived<Locale>(
    draft && draft.language !== 'auto' ? draft.language : quota.data?.resolvedLocale ?? 'zh-CN',
  )
  const tr = $derived(msg(locale))
  const savedTheme = $derived(quota.data && workingTheme && findTheme(quota.data.themes, workingTheme.id))
  const themeDirty = $derived(Boolean(workingTheme && savedTheme &&
    (hasChanges(savedTheme.material, workingTheme.material) || hasChanges(savedTheme.palette, workingTheme.palette))))
  const config = $derived(draft && normalizedConfig(draft))
  const keys = $derived(keyChanges(edits, config?.apiAuth))
  const invalid = $derived(config && invalidField(config, subMinutes, apiMinutes))
  const warning = $derived(showValidation && invalid ? tr[invalid] : quota.warning)
  const dirty = $derived(Boolean(config && baseline && (
    hasChanges(baseline, config) || themeDirty || launch !== initialLaunch ||
    subMinutes !== minutes(baseline.pollSeconds) || apiMinutes !== minutes(baseline.apiPollSeconds) ||
    Object.values(keys).some(value => value !== null)
  )))

  function minutes(seconds: number) {
    return Math.max(MIN_REFRESH_MINUTES, Math.round(seconds / MINUTE))
  }

  $effect(() => {
    if (tab !== 'sources') return
    sourcesMounted = true
    const view = quota.data
    if (!view || view.keys) return
    let current = true
    void command<KeyStatus>('credential_status').then(result => {
      if (current && result.ok && quota.data === view) quota.data.keys = result.value
    })
    return () => { current = false }
  })

  $effect(() => {
    const loaded = quota.data
    if (!loaded) return
    const incoming = $state.snapshot(loaded.config)
    const startup = loaded.autostart
    untrack(() => {
      draft = baseline && draft
        ? mergeDraft(baseline, $state.snapshot(draft), incoming)
        : structuredClone(incoming)
      if (!baseline || launch === initialLaunch) launch = startup
      if (!baseline || subMinutes === minutes(baseline.pollSeconds)) subMinutes = minutes(incoming.pollSeconds)
      if (!baseline || apiMinutes === minutes(baseline.apiPollSeconds)) apiMinutes = minutes(incoming.apiPollSeconds)
      if (themeDirty && workingTheme) {
        draft.themeId = workingTheme.id
      } else if (workingTheme?.id !== draft.themeId) {
        const current = findTheme(loaded.themes, draft.themeId)
        workingTheme = current ? $state.snapshot(current) : null
      }
      baseline = incoming
      initialLaunch = startup
    })
  })

  onMount(() => connect({
    onSettingsTab: value => {
      requested = targetSource(value)
      if (requested) {
        tab = 'sources'
        return
      }
      const target = tabFor(value)
      if (target) tab = target.id
    },
  }))

  function selectTheme(theme: QuotaRimTheme) {
    if (!draft) return
    draft.themeId = theme.id
    workingTheme = theme
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault()
    if (!config || busy || linking) return
    showValidation = Boolean(invalid)
    if (invalid) return
    busy = true
    if (themeDirty && workingTheme && !(await saveTheme(workingTheme))) {
      busy = false
      return
    }
    const saved = await save({
      config: { ...config, pollSeconds: subMinutes * MINUTE, apiPollSeconds: apiMinutes * MINUTE },
      ...keys,
      autostart: launch,
    })
    if (saved && quota.data) {
      draft = $state.snapshot(quota.data.config)
      launch = quota.data.autostart
      edits = emptyKeyDrafts()
    }
    busy = false
  }
</script>

<div class="qr-settings-shell qr-sans" lang={locale} data-scheme={workingTheme?.colorScheme ?? 'dark'}>
  <aside class="qr-settings-sidebar">
    <div class="qs-brand">
      <span><Icon name="brand" size={BRAND_ICON} /></span>
      <div><strong>QuotaRim</strong><p>{tr.settingsTitle}</p></div>
    </div>
    <nav aria-label={tr.settingsTitle}>
      {#each TABS as item}
        <button type="button" class="qr-nav-item" aria-current={tab === item.id ? 'page' : undefined}
          onclick={() => { tab = item.id }}>
          <Icon name={item.icon} size={NAV_ICON} />
          {tr[item.title]}
          {#if item.id === 'sources' && draft}
            <span class="qs-enabled qr-mono">{draft.enabled.length}/{ALL_SOURCES.length}</span>
          {/if}
        </button>
      {/each}
    </nav>
    <div class="qs-side-foot">
      {#if quota.data}
        <div title={tr.detectedTzLabel}>
          <Icon name="clock" size={SMALL_ICON} />
          <span>{quota.data.detectedTimezone}</span>
        </div>
      {/if}
      <p>{tr.rightClickTip}</p>
    </div>
  </aside>

  {#if quota.data && draft}
    <form class="qs-form" inert={busy} onsubmit={submit} autocomplete="off">
      <header class="qs-page-heading">
        <h1>{tr[page.title]}</h1>
        <p>{tr[page.subtitle]}</p>
      </header>
      {#if sourcesMounted}
        <fieldset class="qs-content" hidden={tab !== 'sources'} disabled={tab !== 'sources'}>
          <SourcesHub data={quota.data} bind:draft bind:edits bind:linking active={tab === 'sources'} {requested} {locale} />
        </fieldset>
      {/if}
      {#if tab === 'display'}
        <div class="qs-content qs-display">
          <SortableSourceList order={draft.providerOrder} enabled={draft.enabled} sortMode={draft.sortMode}
            {locale} onChange={(order, enabled, mode) => {
              if (!draft) return
              draft.providerOrder = order
              draft.enabled = enabled
              draft.sortMode = mode
            }} />

          <div class="qs-preferences qs-scroll">
            <section class="qs-block">
              <h2 class="qs-heading">{tr.defaultModeLabel}</h2>
              <div class="qr-seg">
                {#each MODES as mode}
                  <button type="button" class="qr-seg-btn" aria-pressed={draft.displayMode === mode}
                    onclick={() => { if (draft) draft.displayMode = mode }}>
                    {mode === 'minimal' ? tr.modeMinimalDesc : tr.modeFullDesc}
                  </button>
                {/each}
              </div>
            </section>
            <section class="qs-block">
              <h2 class="qs-heading">{tr.languageSection}</h2>
              <div class="qr-seg">
                {#each LANGUAGES as language}
                  <button type="button" class="qr-seg-btn" aria-pressed={draft.language === language.value}
                    onclick={() => { if (draft) draft.language = language.value }}>{tr[language.label]}</button>
                {/each}
              </div>
              <p class="qs-note">{tr.autoTimezone} {quota.data.detectedTimezone}</p>
            </section>
            <section class="qs-block">
              <h2 class="qs-heading">{tr.refreshSection}</h2>
              <div class="qr-seg">
                {#each REFRESH_PRESET_MINUTES as mins}
                  <button type="button" class="qr-seg-btn qr-mono" aria-pressed={subMinutes === mins && apiMinutes === mins}
                    onclick={() => { subMinutes = mins; apiMinutes = mins }}>{mins}m</button>
                {/each}
              </div>
              <div class="qs-pair">
                <label>{tr.subRefreshMin}
                  <span class="qs-unit">
                    <input class="qr-input qr-mono" type="number" min={MIN_REFRESH_MINUTES}
                      max={MAX_REFRESH_MINUTES} required bind:value={subMinutes} />
                    <span>{tr.minutesUnit}</span>
                  </span>
                </label>
                <label>{tr.apiRefreshMin}
                  <span class="qs-unit">
                    <input class="qr-input qr-mono" type="number" min={MIN_REFRESH_MINUTES}
                      max={MAX_REFRESH_MINUTES} required bind:value={apiMinutes} />
                    <span>{tr.minutesUnit}</span>
                  </span>
                </label>
              </div>
            </section>
            <section class="qs-block">
              <h2 class="qs-heading">{tr.windowSection}</h2>
              <div class="qs-pair">
                <label>{tr.dockSideLabel}
                  <select class="qr-select" bind:value={draft.dockSide}>
                    <option value="right">{tr.dockRight}</option>
                    <option value="left">{tr.dockLeft}</option>
                  </select>
                </label>
                <label>{tr.monitorLabel}
                  <select class="qr-select" title={draft.monitor ?? tr.primaryMonitor} bind:value={draft.monitor}>
                    <option value={null}>{tr.primaryMonitor}</option>
                    {#each quota.data.monitors as name}<option value={name}>{name}</option>{/each}
                  </select>
                </label>
              </div>
              {#each BEHAVIORS as behavior}
                <div class="qs-behavior">
                  <label for={behavior.field}>{tr[behavior.label]}
                    {#if behavior.field === 'shortcutEnabled'}<kbd>Alt+Shift+Q</kbd>{/if}
                  </label>
                  <Switch id={behavior.field} label={tr[behavior.label]} checked={draft[behavior.field]}
                    onchange={checked => { if (draft) draft[behavior.field] = checked }} />
                </div>
              {/each}
              <div class="qs-behavior">
                <label for="launch">{tr.launchAtLogin}</label>
                <Switch id="launch" label={tr.launchAtLogin} checked={launch} onchange={checked => { launch = checked }} />
              </div>
            </section>
          </div>
        </div>
      {:else if tab === 'themes' && workingTheme}
        <ThemeStudio themes={quota.data.themes} activeTheme={workingTheme} {locale}
          onSelect={selectTheme} />
      {/if}

      <footer class="qs-footer">
        {#if warning}
          <div role="alert" class="qs-warning">
            <Icon name="alert" size={SMALL_ICON} /><span>{warning}</span>
            <button type="button" aria-label={tr.dismiss} onclick={() => {
              if (showValidation && invalid) showValidation = false
              else quota.warning = ''
            }}><Icon name="close" size={SMALL_ICON} /></button>
          </div>
        {/if}
        <div class="row">
          <span class="qs-save-state" role="status" class:dirty>
            {#if dirty}<span class="qs-dot"></span>{tr.unsaved}
            {:else}<Icon name="check" size={SMALL_ICON} />{tr.savedToast}{/if}
          </span>
          <button type="submit" class="qs-primary" disabled={busy || linking}>
            <Icon name="refresh" size={SMALL_ICON} />{busy ? tr.saving : tr.saveAndRefresh}
          </button>
        </div>
      </footer>
    </form>
  {:else if quota.warning}
    <div role="alert" class="qs-warning">{quota.warning}</div>
  {/if}
</div>
