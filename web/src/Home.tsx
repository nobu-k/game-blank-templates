import type { ReactNode } from 'react'
import { games } from './registry.ts'
import type { Game } from './registry.ts'

interface HomeProps {
  title: string
  intro: ReactNode
  /** Extra lines for a game's card. */
  renderExtra?: (game: Game) => ReactNode
}

export function Home({ title, intro, renderExtra }: HomeProps) {
  return (
    <main className="home">
      <header className="home-top">
        <h1>{title}</h1>
        {intro}
      </header>
      <ul className="game-list">
        {games.map((game) => (
          <li key={game.id}>
            <a className="game-card" href={`#${game.id}`}>
              <svg className="game-icon" viewBox="0 0 64 64" aria-hidden="true">
                {game.icon}
              </svg>
              <span className="game-card-text">
                <span className="game-card-title">{game.title}</span>
                <span className="game-card-blurb">{game.blurb}</span>
                {renderExtra?.(game)}
              </span>
            </a>
          </li>
        ))}
      </ul>
    </main>
  )
}
