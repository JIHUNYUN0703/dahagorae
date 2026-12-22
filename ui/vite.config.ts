import { readFileSync } from 'node:fs'
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

const displayVersion = readFileSync(
  new URL('../assets/display-version.txt', import.meta.url),
  'utf8',
).trim()

export default defineConfig({
  plugins: [
    react(),
    {
      name: 'display-version',
      transformIndexHtml: (html) => html.replace('%DISPLAY_VERSION%', displayVersion),
    },
  ],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: 'localhost',
    fs: { allow: ['.', '../assets', '../whale-bg.png'] },
  },
  build: { target: 'es2022', sourcemap: false },
})
