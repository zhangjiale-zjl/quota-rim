<script lang="ts">
  type IconName = 'refresh' | 'pin' | 'settings' | 'plug' | 'sliders' | 'palette' | 'search'
    | 'globe' | 'shield' | 'check' | 'close' | 'grip' | 'clock' | 'brand' | 'alert'
    | 'copy' | 'lock' | 'move' | 'eye-off' | 'power' | 'chevron-right' | 'chevron-left'

  const DEFAULT_SIZE = 13
  let { name, size = DEFAULT_SIZE }: { name: IconName; size?: number } = $props()
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === 'refresh'}
    <path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/>
  {:else if name === 'copy'}
    <rect x="8" y="8" width="13" height="13" rx="2.5"/><path d="M15 5V4a1 1 0 0 0-1-1H5a2 2 0 0 0-2 2v9a1 1 0 0 0 1 1h1"/>
  {:else if name === 'lock'}
    <rect x="4" y="10" width="16" height="11" rx="2.5"/><path d="M7.5 10V7a4.5 4.5 0 1 1 9 0v3M12 14.5v2"/>
  {:else if name === 'move'}
    <path d="M3 12h18m-5-5 5 5-5 5M8 7l-5 5 5 5"/>
  {:else if name === 'eye-off'}
    <path d="m3 3 18 18M9 5.5a11 11 0 0 1 3-.5c6.5 0 10 7 10 7a18 18 0 0 1-3 4M6 7C3.5 9 2 12 2 12s3.5 7 10 7a10 10 0 0 0 5-1.3M10 10a3 3 0 0 0 4 4"/>
  {:else if name === 'power'}
    <path d="M12 2v10M6.5 5.5a9 9 0 1 0 11 0"/>
  {:else if name === 'chevron-right'}
    <path d="m9 6 6 6-6 6"/>
  {:else if name === 'chevron-left'}
    <path d="m15 6-6 6 6 6"/>
  {:else if name === 'pin'}
    <line x1="12" y1="17" x2="12" y2="22"/><path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"/>
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>
  {:else if name === 'plug'}
    <path d="m14 6 4-4m0 8 4-4M9 5l10 10M10 6l-4 4a5.66 5.66 0 0 0 8 8l4-4M6 18l-4 4"/>
  {:else if name === 'sliders'}
    <path d="M3 6h3m4 0h11M3 12h11m4 0h3M3 18h5m4 0h9"/>
    <circle cx="8" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="10" cy="18" r="2"/>
  {:else if name === 'palette'}
    <path d="M12 3a9 9 0 1 0 0 18c1.7 0 2.3-1.4 1.7-2.5-1-2-.1-3.5 2.1-3.5H18a3 3 0 0 0 3-3 9 9 0 0 0-9-9Z"/>
    <path d="M7 12h.1M9 8h.1M14 7.5h.1M17 11h.1" stroke-width="2.7"/>
  {:else if name === 'search'}
    <circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>
  {:else if name === 'globe'}
    <circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>
  {:else if name === 'shield'}
    <path d="m12 3 8 3v5c0 4.4-2.8 7.6-8 10-5.2-2.4-8-5.6-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/>
  {:else if name === 'check'}
    <path d="m5 12 4.5 4.5L19 7" stroke-width="2.4"/>
  {:else if name === 'close'}
    <path d="m6 6 12 12M18 6 6 18"/>
  {:else if name === 'grip'}
    <path d="M9 5h.1M15 5h.1M9 12h.1M15 12h.1M9 19h.1M15 19h.1" stroke-width="3"/>
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>
  {:else if name === 'alert'}
    <circle cx="12" cy="12" r="9"/><path d="M12 7v6m0 4h.1"/>
  {:else if name === 'brand'}
    <path d="M19.8 13.7A8 8 0 1 0 14 19.75M14.5 14.5l6 6" stroke-width="3"/>
    <path d="M8 12a4 4 0 0 1 6.8-2.85" stroke-width="2.4" opacity=".65"/>
  {/if}
</svg>
