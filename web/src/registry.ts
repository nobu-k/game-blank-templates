import { lazy } from 'react'
import type { ComponentType, LazyExoticComponent } from 'react'
import type { GameMeta } from './shared/types.ts'

export interface Game extends GameMeta {
  /** The name of the game's folder, which is also its address: #samegame. */
  id: string
  Component: LazyExoticComponent<ComponentType>
}

// Every folder in src/games with a meta.tsx is a game. No list to keep up to date.
const metas = import.meta.glob<{ meta: GameMeta }>('./games/*/meta.tsx', {
  eager: true,
})

export const games: Game[] = Object.entries(metas)
  .map(([path, { meta }]) => ({
    ...meta,
    id: path.split('/')[2],
    Component: lazy(meta.load),
  }))
  .sort((a, b) => a.order - b.order)
