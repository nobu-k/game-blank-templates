import { useEffect, useReducer, useRef, useState } from 'react'
import type { MouseEvent } from 'react'
import { Board } from './Board.tsx'
import './nonogram.css'
import { loadBestTimes, saveBestTimes } from './bestTimes.ts'
import {
  formatTime,
  gameReducer,
  secondsBetween,
  startGame,
} from './gameState.ts'
import { newSeed } from './random.ts'
import { CrossShape, FillShape } from './shapes.tsx'
import { SIZES } from './types.ts'
import type { Cell, Kind, Size, Tool } from './types.ts'

const DEFAULT_SIZE: Size = 5

/** The current time in ms, updated a few times a second while `running`. */
function useNow(running: boolean): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!running) return
    const timer = setInterval(() => setNow(Date.now()), 250)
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
  const end = endedAt ?? Math.max(now, startedAt ?? now)
  return formatTime(secondsBetween(startedAt, end))
}

/** Buttons that leave the focus on the grid, so the keys go on working. */
const keepFocus = (event: MouseEvent) => event.preventDefault()

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_SIZE, 'picture', newSeed(), loadBestTimes()),
  )
  const [mode, setMode] = useState<Tool>('fill')
  const [isResultHidden, setResultHidden] = useState(false)
  const squares = useRef<HTMLDivElement>(null)
  const { size, kind, name, best, startedAt, endedAt, isRecord } = state
  const isOver = endedAt !== null

  useEffect(() => saveBestTimes(best), [best])

  const focusBoard = () => squares.current?.focus({ preventScroll: true })

  const newGame = (nextSize: Size, nextKind: Kind) => {
    dispatch({ type: 'new', size: nextSize, kind: nextKind, seed: newSeed() })
    setResultHidden(false)
  }

  const seconds = secondsBetween(startedAt, endedAt ?? 0)
  const hasMarks = state.grid.some((line) =>
    line.some((mark) => mark !== 'empty'),
  )
  const bestTime = best[size]
  const summary = name
    ? `Solved! It’s ${name}.`
    : 'Solved! Every row and column fits its numbers.'

  /** A choice that, after a click, hands the keys back to the grid. */
  const choose = (event: MouseEvent) => event.detail > 0 && focusBoard()

  return (
    <main className="game nonogram">
      <header className="game-top">
        <h1>Nonogram</h1>
        <dl className="stats">
          <div className="stat stat-time">
            <dt>Time</dt>
            <dd>
              <Timer startedAt={startedAt} endedAt={endedAt} />
            </dd>
          </div>
          <div className="stat stat-time">
            <dt>Best</dt>
            <dd>{bestTime === undefined ? '–' : formatTime(bestTime)}</dd>
          </div>
        </dl>
      </header>

      <Board
        grid={state.grid}
        clues={state.clues}
        stroke={state.stroke}
        isOver={isOver}
        color={state.color}
        mode={mode}
        summary={summary}
        squaresRef={squares}
        onPress={(cell: Cell, tool: Tool) =>
          dispatch({ type: 'press', cell, tool, now: Date.now() })
        }
        onDrag={(cell: Cell) => dispatch({ type: 'drag', cell })}
        onRelease={() => dispatch({ type: 'release', now: Date.now() })}
        onUndo={() => dispatch({ type: 'undo' })}
      >
        {isOver && !isResultHidden && (
          <div className="result" role="status">
            <h2>{name ? `It’s ${name}!` : 'Solved!'}</h2>
            <p>{name ? 'Solved in' : `Random ${size} × ${size} puzzle, in`}</p>
            <p className="result-score">
              {formatTime(seconds)}
              {isRecord && <span className="record">New best</span>}
            </p>
            <div className="result-actions">
              <button
                type="button"
                className="primary"
                onClick={() => {
                  newGame(size, kind)
                  focusBoard()
                }}
              >
                New game
              </button>
              <button
                type="button"
                onClick={() => {
                  setResultHidden(true)
                  focusBoard()
                }}
              >
                See picture
              </button>
            </div>
          </div>
        )}
      </Board>

      <div className="controls">
        <div className="choices">
          <fieldset className="segmented">
            <legend>Size</legend>
            {SIZES.map((each) => (
              <label key={each}>
                <input
                  type="radio"
                  name="size"
                  checked={each === size}
                  onChange={() => newGame(each, kind)}
                  onClick={choose}
                />
                <span>
                  {each} × {each}
                </span>
              </label>
            ))}
          </fieldset>
          <fieldset className="segmented">
            <legend>Puzzle</legend>
            <label>
              <input
                type="radio"
                name="kind"
                checked={kind === 'picture'}
                onChange={() => newGame(size, 'picture')}
                onClick={choose}
              />
              <span>Picture</span>
            </label>
            <label>
              <input
                type="radio"
                name="kind"
                checked={kind === 'random'}
                onChange={() => newGame(size, 'random')}
                onClick={choose}
              />
              <span>Random</span>
            </label>
          </fieldset>
        </div>
        <div className="choices">
          <fieldset className="segmented mode" disabled={isOver}>
            <legend>Click or tap to fill squares or cross them out</legend>
            <label>
              <input
                type="radio"
                name="mode"
                checked={mode === 'fill'}
                onChange={() => setMode('fill')}
                onClick={choose}
              />
              <span>
                <FillShape /> Fill
              </span>
            </label>
            <label>
              <input
                type="radio"
                name="mode"
                checked={mode === 'cross'}
                onChange={() => setMode('cross')}
                onClick={choose}
              />
              <span>
                <CrossShape /> Cross
              </span>
            </label>
          </fieldset>
          <div className="actions">
            <button
              type="button"
              onMouseDown={keepFocus}
              onClick={() => dispatch({ type: 'undo' })}
              disabled={isOver || state.past.length === 0}
              aria-keyshortcuts="Control+Z"
            >
              Undo
            </button>
            <button
              type="button"
              onMouseDown={keepFocus}
              onClick={() => dispatch({ type: 'clear' })}
              disabled={isOver || !hasMarks}
            >
              Clear
            </button>
            <button
              type="button"
              onMouseDown={keepFocus}
              onClick={() => newGame(size, kind)}
            >
              New game
            </button>
          </div>
        </div>
      </div>
    </main>
  )
}

export default App
