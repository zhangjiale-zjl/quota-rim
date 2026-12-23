import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tailwindcss from '@tailwindcss/vite'

const TAURI_PORT = 1420
export default defineConfig({
  plugins: [svelte(), tailwindcss()],
  server: { port: TAURI_PORT, strictPort: true },
  test: { include: ['tests/unit/**/*.test.ts'] },
})
