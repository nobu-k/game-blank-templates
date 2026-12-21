import { useEffect, useReducer, useState } from 'react'
import { load, save } from '../../shared/storage.ts'
import { Board, FlagShape } from './Board.tsx'
import type { Mode } from './Board.tsx'
import './minesweeper.css'
import { minesLeft } from './game.ts'
import { gameReducer, levelOf, secondsBetween, startGame } from './gameState.ts'
import { newSeed } from './random.ts'
import { LEVELS } from './types.ts'
import type { BestTimes, Cell, LevelId } from './types.ts'

const BEST_KEY = 'classic-games.minesweeper.best'

function loadBestTimes(): BestTimes {
  const stored = load<unknown>(BEST_KEY, {})
  const best: Partial<Record<LevelId, number>> = {}
  if (typeof stored === 'object' && stored !== null) {
    for (const { id } of LEVELS) {
      const seconds = (stored as Record<string, unknown>)[id]
      if (typeof seconds === 'number' && seconds >= 0) best[id] = seconds
    }
  }
  return best
}

/** The current time in ms, updated a few times a second while `running`. */
function useNow(running: boolean): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!running) return
    const timer = setInterval(() => setNow(Date.now()), 200)
    return () => clearInterval(timer)
  }, [running])
  return now
}

function Timer({
  startedAt,
  endedAt,
}: {
  startedAt: number | null
  endedAt: number | null
}) {
  const now = useNow(startedAt !== null && endedAt === null)
  return secondsBetween(startedAt, endedAt ?? Math.max(now, startedAt ?? now))
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame('beginner', newSeed(), loadBestTimes()),
  )
  const [mode, setMode] = useState<Mode>('dig')
  const [isResultHidden, setResultHidden] = useState(false)
  const { board, phase, best, startedAt, endedAt } = state
  const level = levelOf(state.level)

  useEffect(() => save(BEST_KEY, best), [best])

  const newGame = (id: LevelId) => {
    dispatch({ type: 'new', level: id, seed: newSeed() })
    setResultHidden(false)
  }

  const safeSquares = level.size * level.size - level.mines
  const revealed = board
    .flat()
    .filter((square) => square.isRevealed && !square.isMine).length
  const seconds = secondsBetween(startedAt, endedAt ?? 0)
  const isOver = phase === 'won' || phase === 'lost'

  return (
    <main className="game minesweeper">
      <header className="game-top">
        <h1>Minesweeper</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Mines</dt>
            <dd>{minesLeft(board, level.mines)}</dd>
          </div>
          <div className="stat">
            <dt>Time</dt>
            <dd>
              <Timer startedAt={startedAt} endedAt={endedAt} />
            </dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[level.id] ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <Board
        key={level.id}
        board={board}
        phase={phase}
        exploded={state.exploded}
        mode={mode}
        onReveal={(cell: Cell) =>
          dispatch({ type: 'reveal', cell, now: Date.now() })
        }
        onFlag={(cell: Cell) => dispatch({ type: 'flag', cell })}
      >
        {isOver && !isResultHidden && (
          <div className="result" role="status">
            {phase === 'won' ? (
              <>
                <h2>Board cleared!</h2>
                <p>All {level.mines} mines found in</p>
                <p className="result-score">
                  {seconds} {seconds === 1 ? 'second' : 'seconds'}
                  {state.isRecord && <span className="record">New best</span>}
                </p>
              </>
            ) : (
              <>
                <h2>Boom!</h2>
                <p>That was a mine.</p>
                <p className="result-score">
                  {revealed} <span className="result-of">of {safeSquares}</span>
                </p>
                <p>safe squares revealed</p>
              </>
            )}
            <div className="result-actions">
              <button
                type="button"
                className="primary"
                onClick={() => newGame(level.id)}
              >
                New game
              </button>
              <button type="button" onClick={() => setResultHidden(true)}>
                See board
              </button>
            </div>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Level</legend>
          {LEVELS.map(({ id, name }) => (
            <label key={id}>
              <input
                type="radio"
                name="level"
                checked={id === level.id}
                onChange={() => newGame(id)}
              />
              <span>{name}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button type="button" onClick={() => newGame(level.id)}>
            New game
          </button>
        </div>
        <fieldset className="segmented mode">
          <legend>Tap to</legend>
          <label>
            <input
              type="radio"
              name="mode"
              checked={mode === 'dig'}
              onChange={() => setMode('dig')}
            />
            <span>Dig</span>
          </label>
          <label>
            <input
              type="radio"
              name="mode"
              checked={mode === 'flag'}
              onChange={() => setMode('flag')}
            />
            <span>
              <FlagShape /> Flag
            </span>
          </label>
        </fieldset>
      </div>
    </main>
  )
}

export default App
