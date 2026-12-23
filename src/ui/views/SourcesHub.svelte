<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { MONEY_STEP } from '../../common/constants'
  import { available, compactMoney, headlineWindow, money, percent } from '../../common/format'
  import { errorText, msg, windowLabel } from '../../common/i18n'
  import { filterProviders, PROVIDER_CATALOG, type ApiProvider, type Provider, type ProviderCategory } from '../../common/provider_catalog'
  import type { Bootstrap, Config, CredentialSource, HealthStatus, KeyStatus, Locale, ProviderSnapshot, Source } from '../../common/types'
  import Icon from '../components/Icon.svelte'
  import Switch from '../components/Switch.svelte'
  import SubscriptionAccount from '../components/SubscriptionAccount.svelte'
  import { command } from '../stores/quota_store.svelte'
  import { clean, proxyHost, toggleProvider, validEnvVar, type KeyDrafts } from '../stores/settings'

  const ICON_SIZE = 16
  const PROXY_SIZE = 22
  const CATEGORIES: readonly ProviderCategory[] = ['all', 'subscription', 'api']

  let { data, draft = $bindable(), edits = $bindable(), locale, active, requested, linking = $bindable() }: {
    active: boolean
    requested: { id: Source } | null
    linking: boolean
    data: Bootstrap
    draft: Config
    edits: KeyDrafts
    locale: Locale
  } = $props()

  let selected = $state<Source | 'proxy' | null>(untrack(() => requested?.id ?? draft.enabled[0] ?? PROVIDER_CATALOG[0].id))
  let query = $state('')
  let list: HTMLDivElement
  let category = $state<ProviderCategory>('all')
  const tr = $derived(msg(locale))
  const labels = $derived({ all: tr.allProviders, subscription: tr.kindSubShort, api: tr.kindApiShort })
  const snapshots = $derived(new Map(data.snapshot.providers.map(item => [item.id, item])))
  const matches = $derived(filterProviders(PROVIDER_CATALOG, 'all', query))
  const visible = $derived(filterProviders(matches, category, ''))
  const provider = $derived(visible.find(item => item.id === selected))
  const proxy = $derived(clean(draft.proxyUrl))
  const host = $derived(proxyHost(proxy))
  const invalidProxy = $derived(Boolean(proxy && !host))
  const proxyLabel = $derived(invalidProxy ? tr.invalidProxyLabel : host ?? tr.systemDefault)
  let envMasks = $derived<KeyStatus['envMasks']>(data.keys?.envMasks ?? {})
  let vaultPreviews = $state<Partial<Record<Source, string | null>>>({})
  const rememberedNames: Partial<Record<Source, string>> = {}
  let detectionRequest = 0

  async function detectSavedVariables() {
    const config = data.config
    if (!Object.values(config.apiAuth).some(auth => auth.source === 'env')) return
    const request = ++detectionRequest
    const result = await command<KeyStatus['envMasks']>('env_masks')
    if (result.ok && config === data.config && request === detectionRequest) envMasks = result.value
  }

  const envFetches = $derived(data.snapshot.providers
    .filter(row => data.config.apiAuth[row.id]?.source === 'env')
    .map(row => row.fetchedAt).join())
  let lastFetches: string | undefined
  $effect(() => {
    const changed = lastFetches !== undefined && lastFetches !== envFetches
    lastFetches = envFetches
    if (changed) void detectSavedVariables()
  })

  async function chooseSource(item: ApiProvider, source: CredentialSource) {
    const { id } = item
    const current = draft.apiAuth[id]
    if (source === (current?.source ?? 'vault')) return
    if (source === 'env') {
      const envVar = rememberedNames[id] ?? current?.envVar ?? item.defaultEnvVar
      draft.apiAuth[id] = { source, envVar }
      enableForInput(id, envVar)
      return
    }
    const name = clean(current?.envVar ?? null)
    if (name && validEnvVar(name)) rememberedNames[id] = name
    const saved = data.config.apiAuth[id]
    if (saved) draft.apiAuth[id] = { source, envVar: saved.envVar }
    else delete draft.apiAuth[id]
    enableForInput(id, edits[item.keyField].value)
    if (saved?.source === 'env') {
      delete vaultPreviews[id]
      const result = await command<string | null>('vault_mask', { id })
      if (result.ok) vaultPreviews[id] = result.value
    }
  }

  function authChanged(id: Source) {
    const auth = draft.apiAuth[id]
    const saved = data.config.apiAuth[id]
    return (auth?.source ?? 'vault') !== (saved?.source ?? 'vault') ||
      (auth?.source === 'env' && clean(auth.envVar) !== saved?.envVar)
  }

  function snapshotFor(item: Provider) {
    const snapshot = snapshots.get(item.id)
    if (item.kind === 'subscription') {
      if (clean(draft[item.pathField]) !== data.config[item.pathField] ||
          (item.id === 'gpt' && draft.codexAccount !== data.config.codexAccount)) return undefined
      return snapshot
    }
    if (authChanged(item.id)) return undefined
    if (draft.apiAuth[item.id]?.source !== 'env') return snapshot
    // The focus check may detect a newly added or removed variable before the next poll.
    const detected = envMasks[item.id]
    if (snapshot?.errorCode?.endsWith('_env_missing')) return detected ? undefined : snapshot
    return detected ? snapshot : undefined
  }

  async function filter(nextCategory: ProviderCategory, nextQuery: string) {
    category = nextCategory
    query = nextQuery
    if (!provider) selected = visible[0]?.id ?? null
    await tick()
    list.querySelector('.active')?.scrollIntoView({ block: 'nearest' })
  }

  $effect(() => {
    const target = requested
    if (!target) return
    untrack(() => {
      selected = target.id
      void filter('all', '')
    })
  })

  function toggle(id: Source) {
    draft.enabled = toggleProvider(draft.providerOrder, draft.enabled, id)
  }

  // Only user input can add a service. Saving or refreshing never re-enables it.
  function enableForInput(id: Source, value: string) {
    const active = draft.enabled.includes(id)
    if (value.trim() ? !active : active && !data.config.enabled.includes(id)) toggle(id)
  }

  function toggleRemoval(item: ApiProvider) {
    const edit = edits[item.keyField]
    edit.remove = !edit.remove
    const active = draft.enabled.includes(item.id)
    if (edit.remove ? active : !active && data.config.enabled.includes(item.id)) toggle(item.id)
  }

  function statusFor(item: Provider, snapshot: ProviderSnapshot | undefined): HealthStatus {
    if (!draft.enabled.includes(item.id)) return 'pending'
    const status = snapshot?.status
    if (item.kind !== 'apiCredit' || (status && status !== 'pending')) return status ?? 'pending'
    if (authChanged(item.id)) return 'pending'
    if (draft.apiAuth[item.id]?.source === 'env') return envMasks[item.id] ? 'pending' : 'authRequired'
    return data.keys && !data.keys[item.presentField] ? 'authRequired' : 'pending'
  }

  function readout(item: Provider, snapshot: ProviderSnapshot | undefined, status: HealthStatus): string {
    if (!draft.enabled.includes(item.id)) return tr.disabledLabel
    if (item.kind === 'subscription' && !snapshot) return tr.pendingSave
    if (draft.apiAuth[item.id]?.source === 'env' && authChanged(item.id)) return tr.envPending
    if (!snapshot || status === 'authRequired' || status === 'error' || status === 'pending') {
      return tr.statusLabels[status]
    }
    const api = snapshot.apiBalance
    if (api) return compactMoney(api.primaryAmount, api.currency)
    const track = headlineWindow(snapshot)
    if (!track) return tr.statusLabels[status]
    return track.limitReached ? tr.limitReached : `${tr.remainingShort} ${Math.round(available(track))}%`
  }

  function hint(snapshot: ProviderSnapshot) {
    if (snapshot.status === 'authRequired' && snapshot.kind === 'apiCredit' &&
        draft.apiAuth[snapshot.id]?.source !== 'env') return tr.enterKey
    return errorText(locale, snapshot.errorCode, snapshot.errorHint)
  }

</script>

<svelte:window onfocus={detectSavedVariables} />

{#snippet monogram(item: Provider)}
  <span class="qs-monogram" style:--provider-accent={item.accent} aria-hidden="true">{item.monogram}</span>
{/snippet}

{#snippet summary(snapshot: ProviderSnapshot | undefined, enabled: boolean, status: HealthStatus)}
  <div class="qs-summary">
    {#if !enabled}
      <span>{tr.hiddenHint}</span>
    {:else if status === 'authRequired' && (!snapshot || snapshot.status === 'pending')}
      <span class="qs-summary-error"><Icon name="alert" size={ICON_SIZE} />{tr.checkCredentials}</span>
    {:else if !snapshot && status === 'pending'}
      <span>{tr.connectionPending}</span>
    {:else if !snapshot || snapshot.status === 'pending'}
      <span>{tr.waitingSync}</span>
    {:else if snapshot.errorHint || snapshot.errorCode || snapshot.status === 'authRequired' || snapshot.status === 'error'}
      <span class="qs-summary-error"><Icon name="alert" size={ICON_SIZE} />{hint(snapshot)}</span>
    {:else if snapshot.apiBalance}
      {@const api = snapshot.apiBalance}
      <div class="row">
        <span>{api.mode === 'prepaidWallet' ? tr.usageBalance : tr.monthUtcSpend}</span>
        <strong class="qr-mono">{money(api.primaryAmount, api.currency)}</strong>
      </div>
      {#if api.usedPercent !== null}
        <div class="qs-meter"><span style:width={`${percent(api.usedPercent)}%`}></span></div>
      {/if}
    {:else if snapshot.primaryWindow || snapshot.secondaryWindow}
      {#each [snapshot.primaryWindow, snapshot.secondaryWindow] as track}
        {#if track}
          {@const remaining = available(track)}
          <div class="qs-track">
            <span>{windowLabel(locale, track.windowSeconds)}</span>
            <div class="qs-meter"><span style:width={`${remaining}%`}></span></div>
            <span>{tr.remainingShort} <strong class="qr-mono">{Math.round(remaining)}%</strong></span>
          </div>
        {/if}
      {/each}
    {:else}
      <span>{snapshot.planBadge ?? tr.statusLabels[snapshot.status]}</span>
    {/if}
  </div>
{/snippet}

<div class="qs-hub">
  <div class="qs-master">
    <div class="qs-filter">
      <div class="qs-search">
        <Icon name="search" size={ICON_SIZE} />
        <input class="qr-input" type="search" placeholder={tr.searchProviders} aria-label={tr.searchProviders}
          value={query} oninput={event => filter(category, event.currentTarget.value)}
          onkeydown={event => { if (event.key === 'Enter') event.preventDefault() }} />
      </div>
      <div class="qr-seg">
        {#each CATEGORIES as group}
          <button class="qr-seg-btn" type="button" aria-pressed={category === group}
            onclick={() => filter(group, query)}>
            {labels[group]} <span class="qs-count">{filterProviders(matches, group, '').length}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="qs-provider-list qs-scroll" bind:this={list}>
      {#each visible as item (item.id)}
        {@const enabled = draft.enabled.includes(item.id)}
        {@const snapshot = snapshotFor(item)}
        {@const status = statusFor(item, snapshot)}
        <div class="qs-provider-row" class:active={selected === item.id} data-status={status}>
          <button type="button" class="qs-pick" aria-pressed={selected === item.id}
            title={item.displayName} onclick={() => { selected = item.id }}>
            {@render monogram(item)}
            <span class="min-w-0">
              <span class="qs-name">{item.shortName}</span>
              <span class="qs-readout">
                <span class="qs-dot" aria-hidden="true" title={enabled ? tr.statusLabels[status] : tr.disabledLabel}></span>
                {readout(item, snapshot, status)}
              </span>
            </span>
          </button>
          <Switch checked={enabled} label={item.displayName} onchange={() => toggle(item.id)} />
        </div>
      {:else}
        <div class="qs-empty">
          <span>{tr.noResults}</span>
          <button type="button" class="qs-link" onclick={() => filter('all', '')}>{tr.clearSearch}</button>
        </div>
      {/each}
    </div>

    <div class="qs-network">
      <h3>{tr.network}</h3>
      <button type="button" class="qs-pick qs-provider-row" class:active={selected === 'proxy'}
        aria-pressed={selected === 'proxy'} onclick={() => { selected = 'proxy' }}>
        <span class="qs-monogram"><Icon name="globe" size={ICON_SIZE} /></span>
        <span class="min-w-0">
          <span class="qs-name">{tr.globalProxy}</span>
          <span class="qs-readout truncate">{proxyLabel}</span>
        </span>
      </button>
    </div>
  </div>

  {#key selected}
    <section class="qs-detail qs-scroll">
      {#if selected === 'proxy'}
        <div class="qs-identity">
          <span class="qs-monogram"><Icon name="globe" size={PROXY_SIZE} /></span>
          <div class="min-w-0">
            <h2>{tr.globalProxy}</h2>
            <span class="qs-note">{proxyLabel}</span>
          </div>
        </div>
        <div class="qs-block">
          <label for="proxy-url" class="qs-heading">{tr.proxyLabel}</label>
          <div class="row">
            <input class="qr-input qr-mono" type="url" id="proxy-url" placeholder={tr.proxyPlaceholder}
              spellcheck="false" aria-invalid={invalidProxy} bind:value={draft.proxyUrl} />
            <button class="qs-button" type="button" disabled={!draft.proxyUrl}
              onclick={() => { draft.proxyUrl = null }}>{tr.clearProxy}</button>
          </div>
          <p class="qs-note">{tr.proxyHint}</p>
          {#if invalidProxy}<p class="qs-note invalid">{tr.invalidProxy}</p>{/if}
        </div>
      {:else if provider}
        {@const item = provider}
        {@const snapshot = snapshotFor(item)}
        {@const enabled = draft.enabled.includes(item.id)}
        {@const status = statusFor(item, snapshot)}
        <div class="qs-provider" data-status={status}>
          <div class="qs-identity">
            {@render monogram(item)}
            <div class="min-w-0 flex-1">
              <h2>{item.displayName}</h2>
              <div class="qs-badges">
                <span class="qs-pill">{item.kind === 'subscription' ? tr.localKind : tr.apiKind}</span>
                <span class="qs-pill tone"><span class="qs-dot"></span>{!enabled ? tr.disabledLabel : !snapshot && item.kind === 'subscription' ? tr.pendingSave : tr.statusLabels[status]}</span>
              </div>
            </div>
            <Switch checked={enabled} label={item.displayName} onchange={() => toggle(item.id)} />
          </div>

          {@render summary(snapshot, enabled, status)}
          {#if item.kind === 'subscription'}
            {#if enabled}
              {#key item.id}
                <SubscriptionAccount {item} bind:draft bind:linking {active} {locale} disconnect={() => toggle(item.id)} />
              {/key}
            {:else}
              <button type="button" class="qs-button" onclick={() => toggle(item.id)}>
                <Icon name="plug" size={ICON_SIZE} />{tr.addSubscription}
              </button>
            {/if}
          {:else}
            {@const auth = draft.apiAuth[item.id]}
            {@const billing = item.billing}
            {@const currency = snapshot?.apiBalance?.currency}
            {@const symbol = currency === 'USD' ? '$' : currency === 'CNY' ? '¥' : item.currencySymbol}
            <div class="qs-block">
              <div class="qr-seg" role="group" aria-label={tr.credentialSource}>
                <button type="button" class="qr-seg-btn" aria-pressed={auth?.source !== 'env'}
                  onclick={() => chooseSource(item, 'vault')}>{tr.sourceVault}</button>
                <button type="button" class="qr-seg-btn" aria-pressed={auth?.source === 'env'}
                  onclick={() => chooseSource(item, 'env')}>{tr.sourceEnv}</button>
              </div>
              {#if auth?.source === 'env'}
                {@const pending = authChanged(item.id)}
                {@const mask = envMasks[item.id]}
                {@const invalid = !validEnvVar(clean(auth.envVar))}
                <div class="qs-vault">
                  <label class="qs-heading" for="source-env"><Icon name="shield" size={ICON_SIZE} />{tr.envVarLabel}</label>
                  <span class="qs-pill tone" role="status" data-status={pending ? 'pending' : mask ? 'healthy' : 'caution'}>
                    {pending ? tr.envPending : mask ? `${tr.envDetected} · ${mask}` : tr.envMissing}
                  </span>
                </div>
                <input type="text" id="source-env" class="qr-input qr-mono" placeholder={item.defaultEnvVar}
                  oninput={event => enableForInput(item.id, event.currentTarget.value)}
                  autocomplete="off" spellcheck="false" aria-invalid={invalid} aria-describedby="env-note"
                  bind:value={auth.envVar} />
                <p class="qs-note" id="env-note" class:invalid>{invalid ? tr.invalidEnvVar : tr.envHint}</p>
              {:else}
                {@const edit = edits[item.keyField]}
                {@const preview = data.config.apiAuth[item.id]?.source === 'env'}
                {@const mask = preview ? vaultPreviews[item.id] : data.keys?.[item.maskField]}
                {@const stored = preview ? Boolean(mask) : data.keys?.[item.presentField]}
                {@const keyLabel = item.authMode === 'admin-key' ? 'Organization Admin API Key' : 'API Key'}
                <div class="qs-vault">
                  <label class="qs-heading" for="source-secret"><Icon name="shield" size={ICON_SIZE} />{tr.apiVaultTitle}</label>
                  <span class="qs-pill tone" data-status={edit.remove ? 'critical' : stored ? 'healthy' : 'pending'}>
                    {edit.remove ? tr.removalPending : stored ? tr.vaultSaved : mask === undefined ? tr.vaultUnknown : tr.vaultEmpty}
                  </span>
                </div>
                <div class="row">
                  <input type="password" id="source-secret" autocomplete="new-password" class="qr-input qr-mono"
                    aria-label={keyLabel} placeholder={mask || keyLabel} disabled={edit.remove}
                    oninput={event => enableForInput(item.id, event.currentTarget.value)}
                    bind:value={edits[item.keyField].value} />
                  {#if stored}
                    <button type="button" class="qs-button danger" aria-pressed={edit.remove}
                      onclick={() => toggleRemoval(item)}>
                      {edit.remove ? tr.cancelRemoval : tr.deleteKey}
                    </button>
                  {/if}
                </div>
                {#if stored && !edit.remove}<p class="qs-note">{tr.keyHint}</p>{/if}
              {/if}
              {#if item.authMode === 'admin-key'}<p class="qs-note">{tr.openaiAdminNote}</p>{/if}
            </div>
            {#if billing?.mode === 'thresholds'}
              <div class="qs-block">
                <h3 class="qs-heading">{tr.thresholdTitle}</h3>
                <div class="qs-pair">
                  <label>{tr.dsWarnLabel}
                    <span class="qs-unit prefix"><span>{symbol}</span>
                      <input class="qr-input qr-mono" type="number" min="0" step={MONEY_STEP}
                        required bind:value={draft[billing.warning]} />
                    </span>
                  </label>
                  <label>{tr.dsCritLabel}
                    <span class="qs-unit prefix"><span>{symbol}</span>
                      <input class="qr-input qr-mono" type="number" min="0" max={draft[billing.warning]}
                        step={MONEY_STEP} required bind:value={draft[billing.critical]} />
                    </span>
                  </label>
                </div>
                <p class="qs-note">{tr.thresholdHint}</p>
              </div>
            {:else if billing?.mode === 'budget'}
              <div class="qs-block">
                <label for="source-budget" class="qs-heading">{tr.monthlyBudgetUsd} (USD)</label>
                <span class="qs-unit prefix"><span>{symbol}</span>
                  <input type="number" id="source-budget" class="qr-input qr-mono" placeholder={tr.optionalPlaceholder}
                    min={MONEY_STEP} step={MONEY_STEP} bind:value={draft[billing.limit]} />
                </span>
                <p class="qs-note">{tr.budgetHint}</p>
              </div>
            {/if}
          {/if}
        </div>
      {:else}
        <div class="qs-empty"><Icon name="search" size={PROXY_SIZE} />{tr.noResults}</div>
      {/if}
      <p class="qs-catalog-note">{tr.catalogHint}</p>
    </section>
  {/key}
</div>
