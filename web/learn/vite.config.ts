import { resolve } from 'node:path'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import type { Plugin } from 'vite'

const here = import.meta.dirname

/**
 * Learning mode: in every src/games/<game>/ folder, an import of './game.ts'
 * gets learn/<game>/game.ts instead, so each game runs on the learner's code.
 */
function learnerCode(): Plugin {
  return {
    name: 'learner-code',
    enforce: 'pre',
    resolveId(source, importer) {
      const game = importer?.match(/[\\/]src[\\/]games[\\/]([^\\/]+)[\\/][^\\/]+$/)?.[1]
      return source === './game.ts' && game
        ? resolve(here, game, 'game.ts')
        : null
    },
  }
}

export default defineConfig({
  root: here,
  publicDir: resolve(here, '../public'),
  cacheDir: resolve(here, '../node_modules/.vite-learn'),
  plugins: [learnerCode(), react()],
  // Another port than npm run dev, so the two keep their own best scores.
  server: { port: 5174 },
})
