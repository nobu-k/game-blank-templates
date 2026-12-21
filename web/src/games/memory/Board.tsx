import { useId, useRef, useState } from 'react'
import type { KeyboardEvent, ReactNode } from 'react'
import { canFlip, moveCursor } from './game.ts'
import { pictureOf } from './pictures.ts'
import type { Card, Cards, Move, Size } from './types.ts'

const ARROWS: Record<string, Move> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const nameOf = (card: Card) => {
  const { color, name } = pictureOf(card.picture)
  return `${color} ${name}`
}

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

/** What the cards that are face up right now mean. */
function describeTurn(faceUp: readonly Card[], isPair: boolean): string {
  if (faceUp.length === 0) return 'Turn over two cards to find a pair.'
  const [first, second] = faceUp.map(nameOf)
  if (faceUp.length === 1)
    return `${capitalize(first)}. Where is the other one?`
  return `${capitalize(first)} and ${second}: ${isPair ? 'a pair!' : 'not a pair.'}`
}

interface BoardProps {
  cards: Cards
  size: Size
  /** The cards turned over in this turn. */
  faceUp: readonly Card[]
  /** Whether the two face-up cards are a pair. */
  isPair: boolean
  /** Replaces the line under the board when the game is over. */
  summary?: string
  onFlip: (index: number) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  cards,
  size,
  faceUp,
  isPair,
  summary,
  onFlip,
  children,
}: BoardProps) {
  const readoutId = useId()
  const [cursor, setCursor] = useState(0)
  const buttons = useRef<(HTMLButtonElement | null)[]>([])

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const move = ARROWS[event.key]
    if (!move) return
    event.preventDefault()
    const next = moveCursor(cursor, move, size)
    if (!Number.isInteger(next) || next < 0 || next >= cards.length) return
    setCursor(next)
    buttons.current[next]?.focus()
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          className="board"
          role="group"
          aria-label="Cards. Move with the arrow keys and press Enter to turn a card over."
          aria-describedby={readoutId}
          style={{ gridTemplateColumns: `repeat(${size}, 1fr)` }}
          onKeyDown={handleKeyDown}
        >
          {cards.map((card, index) => {
            const { color, path } = pictureOf(card.picture)
            const classes = ['card', `is-${card.status}`, `card-${color}`]
            if (canFlip(cards, index)) classes.push('can-flip')
            if (card.status === 'up' && isPair) classes.push('is-pair')
            const where = `Row ${Math.floor(index / size) + 1}, column ${(index % size) + 1}`
            const what =
              card.status === 'down'
                ? 'face down'
                : `${nameOf(card)}${card.status === 'found' ? ', found' : ''}`
            return (
              <button
                key={index}
                ref={(button) => {
                  buttons.current[index] = button
                }}
                type="button"
                className={classes.join(' ')}
                tabIndex={index === cursor ? 0 : -1}
                aria-label={`${where}: ${what}`}
                onClick={() => {
                  setCursor(index)
                  onFlip(index)
                }}
              >
                <span className="card-inner">
                  <span className="card-back" />
                  <span className="card-face">
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                      <path d={path} />
                    </svg>
                  </span>
                </span>
              </button>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {summary ?? describeTurn(faceUp, isPair)}
      </p>
    </div>
  )
}
