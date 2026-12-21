import { useEffect, useReducer, useRef, useState } from 'react'
import { Board } from './Board.tsx'
import './fifteen.css'
import { loadBestMoves, saveBestMoves } from './bestMoves.ts'
import { formatTime } from './game.ts'
import { createTiles, gameReducer, startGame } from './gameState.ts'
import { SIZES } from './types.ts'
import type { Size } from './types.ts'

const DEFAULT_SIZE: Size = 4

/** The time now, in milliseconds, kept up to date while `running` is true. */
function useClock(running: boolean): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!running) return
    const timer = setInterval(() => setNow(Date.now()), 250)
    return () => clearInterval(timer)
  }, [running])
  return now
}

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_SIZE, createTiles(DEFAULT_SIZE), loadBestMoves()),
  )
  const { size, tiles, previous, moves, startedAt, solvedAt, best } = state
  const isOver = solvedAt !== null
  const board = useRef<HTMLDivElement>(null)

  useEffect(() => saveBestMoves(best), [best])

  // The arrow keys work as soon as the page opens, and again after a button.
  const focusBoard = () => board.current?.focus({ preventScroll: true })
  useEffect(() => focusBoard(), [])
  const thenPlay = (action: () => void) => () => {
    action()
    focusBoard()
  }

  const now = useClock(startedAt !== null && !isOver)
  const seconds =
    startedAt === null
      ? 0
      : Math.max(0, Math.floor(((solvedAt ?? now) - startedAt) / 1000))

  const newGame = (nextSize: Size) =>
    dispatch({ type: 'new', size: nextSize, tiles: createTiles(nextSize) })

  return (
    <main className="game fifteen">
      <header className="game-top">
        <h1>{size * size - 1} Puzzle</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Moves</dt>
            <dd>{moves}</dd>
          </div>
          <div className="stat stat-time">
            <dt>Time</dt>
            <dd>{formatTime(seconds)}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[size] ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <Board
        size={size}
        tiles={tiles}
        previous={previous}
        isOver={isOver}
        onSlide={(index) => dispatch({ type: 'slide', index, now: Date.now() })}
        boardRef={board}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>Solved!</h2>
            <p>Your time: {formatTime(seconds)}</p>
            <p className="result-score">
              {count(moves, 'move')}
              {state.isRecord && <span className="record">New best</span>}
            </p>
            {state.startedSolved && (
              <p className="result-note">
                It started out solved, so it doesn’t count for Best.
              </p>
            )}
            <button
              type="button"
              className="primary"
              onClick={thenPlay(() => newGame(size))}
            >
              New game
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Size</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="size"
                checked={each === size}
                onChange={() => newGame(each)}
                // After a click, the arrow keys go to the tiles. Without one,
                // they're choosing a size, so they stay here.
                onClick={(event) => event.detail > 0 && focusBoard()}
              />
              <span>
                {each} × {each}
              </span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onClick={thenPlay(() => dispatch({ type: 'restart' }))}
            disabled={moves === 0}
          >
            Restart
          </button>
          <button type="button" onClick={thenPlay(() => newGame(size))}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
