import { resolve } from 'node:path'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Learning mode: the real game, running on the functions in this folder.
export default defineConfig({
  root: import.meta.dirname,
  publicDir: resolve(import.meta.dirname, '../public'),
  cacheDir: resolve(import.meta.dirname, '../node_modules/.vite-learn'),
  plugins: [react()],
  resolve: {
    alias: [
      {
        find: /^\.\/game\.ts$/,
        replacement: resolve(import.meta.dirname, 'game.ts'),
      },
    ],
  },
})
