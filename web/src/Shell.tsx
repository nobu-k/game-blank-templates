import { Suspense, useEffect, useSyncExternalStore } from 'react'
import type { ReactNode } from 'react'
import { games } from './registry.ts'
import type { Game } from './registry.ts'

function subscribe(onChange: () => void) {
  addEventListener('hashchange', onChange)
  return () => removeEventListener('hashchange', onChange)
}

const readHash = () => decodeURIComponent(location.hash.slice(1))

interface ShellProps {
  siteTitle: string
  home: ReactNode
  /** Draws the page of one game. */
  renderGame: (game: Game) => ReactNode
}

/** Shows the home page, or the game named in the address after #. */
export function Shell({ siteTitle, home, renderGame }: ShellProps) {
  const id = useSyncExternalStore(subscribe, readHash)
  const game = games.find((each) => each.id === id)

  useEffect(() => {
    document.title = game ? `${game.title} · ${siteTitle}` : siteTitle
    window.scrollTo(0, 0)
  }, [game, siteTitle])

  if (!game) return home
  return (
    <>
      <nav className="shell-bar">
        <a href="#">← All games</a>
      </nav>
      <Suspense fallback={null}>{renderGame(game)}</Suspense>
    </>
  )
}
