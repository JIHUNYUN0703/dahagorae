import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: 'localhost',
    fs: { allow: ['.', '../assets', '../whale-bg.png'] },
  },
  build: { target: 'es2022', sourcemap: false },
})
