import { useEffect, useMemo, useReducer, useRef, useState } from 'react'
import type { MouseEvent } from 'react'
import { Board } from './Board.tsx'
import './sudoku.css'
import { loadBestTimes, saveBestTimes } from './bestTimes.ts'
import { conflicts } from './game.ts'
import {
  formatTime,
  gameReducer,
  pickPuzzle,
  secondsTaken,
  startGame,
} from './gameState.ts'
import { describe } from './readout.ts'
import { LEVELS } from './types.ts'
import type { Level } from './types.ts'

const DEFAULT_LEVEL: Level = 'easy'
const LEVEL_NAMES: Record<Level, string> = { easy: 'Easy', medium: 'Medium', hard: 'Hard' }
const DIGITS = [1, 2, 3, 4, 5, 6, 7, 8, 9]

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

/** Buttons that leave the focus on the grid when clicked, so the keys go on working. */
const keepFocus = (event: MouseEvent) => event.preventDefault()

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_LEVEL, pickPuzzle(DEFAULT_LEVEL), loadBestTimes(), Date.now()),
  )
  const { level, number, givens, grid, marks, selected, pencil, hints, shown, best } = state
  const isOver = state.endedAt !== null
  const board = useRef<HTMLDivElement>(null)

  useEffect(() => saveBestTimes(best), [best])

  const focusBoard = () => board.current?.focus({ preventScroll: true })
  useEffect(() => focusBoard(), [])

  const now = useClock(!isOver)
  const seconds = secondsTaken(state, now)
  const clashes = useMemo(() => new Set(shown ? [] : conflicts(grid)), [grid, shown])
  const showing = shown ?? grid
  const left = showing.filter((digit) => digit === 0).length
  const bestTime = best[level]

  const enter = (digit: number) => dispatch({ type: 'enter', digit, now: Date.now() })
  const newGame = (nextLevel: Level) =>
    dispatch({
      type: 'new',
      level: nextLevel,
      number: pickPuzzle(nextLevel, nextLevel === level ? number : null),
      now: Date.now(),
    })

  return (
    <main className="game sudoku">
      <header className="game-top">
        <h1>Sudoku</h1>
        <dl className="stats">
          <div className="stat stat-time">
            <dt>Time</dt>
            <dd>{formatTime(seconds)}</dd>
          </div>
          <div className="stat stat-time">
            <dt>Best</dt>
            <dd>{bestTime === null ? '–' : formatTime(bestTime)}</dd>
          </div>
          <div className="stat">
            <dt>Left</dt>
            <dd>{left}</dd>
          </div>
        </dl>
      </header>

      <Board
        givens={givens}
        grid={showing}
        played={shown && grid}
        marks={marks}
        selected={selected}
        clashes={clashes}
        readout={describe(state, clashes)}
        boardRef={board}
        onSelect={(position) => dispatch({ type: 'select', position })}
        onMove={(rows, cols) => dispatch({ type: 'move', rows, cols })}
        onDigit={enter}
        onPencil={() => dispatch({ type: 'pencil' })}
      >
        {isOver && !shown && (
          <div className="result" role="status">
            <h2>Solved!</h2>
            <p>{LEVEL_NAMES[level]} puzzle, in</p>
            <p className="result-score">
              {formatTime(seconds)}
              {state.isRecord && <span className="record">New best</span>}
            </p>
            {hints > 0 && (
              <p className="result-note">
                With {count(hints, 'hint')}, so it doesn’t count for Best.
              </p>
            )}
            <button
              type="button"
              className="primary"
              onClick={() => {
                newGame(level)
                focusBoard()
              }}
            >
              New game
            </button>
          </div>
        )}
      </Board>

      <div
        className={pencil ? 'keypad is-pencil' : 'keypad'}
        role="group"
        aria-label={pencil ? 'Pencil marks' : 'Digits'}
      >
        {DIGITS.map((digit) => (
          <button
            key={digit}
            type="button"
            className={showing.filter((each) => each === digit).length >= 9 ? 'is-complete' : undefined}
            onMouseDown={keepFocus}
            onClick={() => enter(digit)}
            disabled={isOver}
          >
            {digit}
          </button>
        ))}
      </div>

      <div className="tools">
        <button
          type="button"
          className={pencil ? 'is-on' : undefined}
          aria-pressed={pencil}
          aria-keyshortcuts="N"
          onMouseDown={keepFocus}
          onClick={() => dispatch({ type: 'pencil' })}
          disabled={isOver}
        >
          Pencil
        </button>
        <button type="button" onMouseDown={keepFocus} onClick={() => enter(0)} disabled={isOver}>
          Erase
        </button>
        <button
          type="button"
          onMouseDown={keepFocus}
          onClick={() => dispatch({ type: 'fillMarks' })}
          disabled={isOver}
        >
          Fill marks
        </button>
        <button
          type="button"
          onMouseDown={keepFocus}
          onClick={() => dispatch({ type: 'hint', now: Date.now() })}
          disabled={isOver}
        >
          Hint
        </button>
      </div>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Level</legend>
          {LEVELS.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="level"
                checked={each === level}
                onChange={() => newGame(each)}
                // After a click, the keys go to the grid. Without one, they're
                // choosing a level, so they stay here.
                onClick={(event) => event.detail > 0 && focusBoard()}
              />
              <span>{LEVEL_NAMES[each]}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onMouseDown={keepFocus}
            onClick={() => dispatch({ type: 'giveUp', now: Date.now() })}
            disabled={isOver}
          >
            Give up
          </button>
          <button
            type="button"
            onMouseDown={keepFocus}
            onClick={() => newGame(level)}
          >
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
