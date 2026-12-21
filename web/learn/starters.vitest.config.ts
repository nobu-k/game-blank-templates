import { defineConfig } from 'vitest/config'

// npm run check:starters: see starters.check.ts.
export default defineConfig({
  test: { include: ['learn/starters.check.ts'] },
})
