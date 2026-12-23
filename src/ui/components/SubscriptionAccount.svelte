<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import { errorText, msg } from '../../common/i18n'
  import type { Provider } from '../../common/provider_catalog'
  import { result } from '../../common/result'
  import type { Config, Locale } from '../../common/types'
  import { clean } from '../stores/settings'
  import Icon from './Icon.svelte'

  type Action = 'local' | 'login' | 'test'
  type Subscription = Extract<Provider, { kind: 'subscription' }>
  const ICON_SIZE = 15

  let { item, draft = $bindable(), linking = $bindable(), active, locale, disconnect }: {
    item: Subscription
    draft: Config
    linking: boolean
    active: boolean
    locale: Locale
    disconnect: () => void
  } = $props()
  const tr = $derived(msg(locale))
  const codex = $derived(item.id === 'gpt')
  const separate = $derived(codex && !clean(draft.codexPath) && draft.codexAccount === 'separate')
  const path = $derived(clean(draft[item.pathField]))
  let action = $state<Action | null>(null)
  let notice = $state<{ error?: string; account?: string | null; test?: boolean } | null>(null)
  let generation = 0

  function cancel() {
    if (!action) return
    generation++
    action = null
    linking = false
    notice = { error: 'connection_cancelled' }
    void result(invoke('cancel_connection'))
  }

  onDestroy(cancel)

  async function installHelp() {
    const page = codex ? 'codexInstall' : 'agyInstall'
    const response = await result(invoke('open_subscription_page', { page }))
    if (!response.ok) notice = { error: 'login_browser' }
  }
  $effect(() => {
    if (!active) cancel()
  })

  async function connect(next: Action) {
    if (linking || !active || !draft.enabled.includes(item.id)) return
    const current = ++generation
    action = next
    linking = true
    notice = null
    const response = await result(invoke<string | null>('connect_subscription', {
      id: item.id,
      action: next,
      path: item.id === 'agy' ? path : null,
    }))
    if (current !== generation) return
    action = null
    linking = false
    if (!response.ok) {
      notice = { error: typeof response.error === 'string' ? response.error : 'login_failed' }
      return
    }
    if (codex) {
      draft.codexAccount = next === 'login' ? 'separate' : 'local'
      draft.codexPath = null
    }
    notice = { account: response.value, test: next === 'test' }
  }
</script>

<div class="qs-block account">
  <div class="row">
    <h3 class="qs-heading">{tr.accountTitle}</h3>
    <button type="button" class="qs-link" onclick={disconnect}>{tr.disconnect}</button>
  </div>
  <div class="actions">
    <button type="button" class="qs-button" disabled={linking} onclick={() => connect('local')}
      aria-pressed={codex ? !separate && !path : undefined}>
      <Icon name="plug" size={ICON_SIZE} />{tr.localAccount}
    </button>
    <button type="button" class="qs-button" disabled={linking} onclick={() => connect('login')}
      aria-pressed={codex ? separate : undefined}>
      <Icon name="globe" size={ICON_SIZE} />
      {codex ? (separate ? tr.switchAccount : tr.codexLogin) : tr.googleLogin}
    </button>
  </div>
  <p class="qs-note">{codex ? tr.accountLocalHint : tr.accountAgyHint}</p>
  {#if action}
    <div class="row feedback">
      <span role="status">{action === 'login' ? tr.waitingLogin : tr.testingAgy}</span>
      <button class="qs-link" type="button" onclick={cancel}>{tr.cancelConnection}</button>
    </div>
  {:else if notice?.error}
    <p class="qs-note invalid" role="alert">{errorText(locale, notice.error, tr.desktopDisconnected)}</p>
    {#if notice.error === 'agy_missing' || notice.error === 'codex_missing'}
      <button type="button" class="qs-link test" onclick={installHelp}>{tr.installGuide}</button>
    {/if}
  {:else if notice}
    <div class="feedback success" role="status">
      <Icon name="check" size={ICON_SIZE} /> {notice.test ? tr.agyOk : tr.connectionReady}
      {#if notice.account}<span>{notice.account}</span>{/if}
    </div>
  {:else if separate || (codex && path)}
    <span class="qs-note">{path ? tr.manualAccount : tr.separateAccount}</span>
  {/if}
  <details class="advanced">
    <summary><Icon name="chevron-right" size={ICON_SIZE} />{tr.advancedSettings}
      {#if path}<span class="qs-pill">{item.authMode === 'cli-cmd' ? tr.commandLabel : tr.pathLabel}</span>{/if}
    </summary>
    <div class="qs-block">
      <label class="qs-heading" for="source-path">{item.authMode === 'cli-cmd' ? tr.commandLabel : tr.pathLabel}</label>
      <input id="source-path" class="qr-input qr-mono" placeholder={item.defaultPathHint}
        oninput={() => { notice = null }} spellcheck="false" disabled={linking}
        bind:value={draft[item.pathField]} />
      {#if path}
        <p class="qs-note">{tr.defaultHint} <span class="qr-mono">{item.defaultPathHint}</span></p>
      {/if}
      <p class="qs-note">{item.authMode === 'cli-cmd' ? tr.commandNote : tr.codexPathNote}</p>
      {#if item.supportsDiagnostic}
        <button type="button" class="qs-button test" disabled={linking} onclick={() => connect('test')}>
          <Icon name="plug" size={ICON_SIZE} />{tr.testAgyBtn}
        </button>
      {/if}
    </div>
  </details>
</div>

<style>
  .account { gap: 11px; }
  .actions { display: flex; gap: 8px; flex-wrap: wrap; }
  .actions button { flex: 1 1 auto; }
  .actions button[aria-pressed="true"] {
    border-color: var(--qs-active);
    background: var(--qs-highlight);
    color: var(--qs-accent);
  }
  .feedback { display: flex; gap: 7px; align-items: center; font-size: 12px; color: var(--qs-body); }
  .feedback.success { color: var(--qs-success); flex-wrap: wrap; }
  .feedback span { overflow-wrap: anywhere; }
  .advanced { padding-top: 11px; border-top: 1px solid var(--qs-border); }
  summary {
    display: flex; align-items: center; gap: 6px; cursor: pointer;
    font-size: 12px; font-weight: 500; color: var(--qs-muted);
  }
  summary:hover { color: var(--qs-accent); }
  .advanced[open] summary :global(svg) { transform: rotate(90deg); }
  .advanced .qs-block { margin-top: 13px; }
  .test { justify-self: start; }
</style>
