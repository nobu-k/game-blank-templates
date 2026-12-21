import type { ComponentType, ReactNode } from 'react'

/** What the home page needs to know about a game. Each game exports one as `meta` from its meta.tsx. */
export interface GameMeta {
  title: string
  /** One sentence about how to play. */
  blurb: string
  /** Where the game appears on the home page, lowest first. */
  order: number
  /** A small picture of the game, drawn in a 64 × 64 SVG view box. */
  icon: ReactNode
  /** Loads the game's component when somebody opens it. */
  load: () => Promise<{ default: ComponentType }>
}
