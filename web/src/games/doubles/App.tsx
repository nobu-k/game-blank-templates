import { useEffect, useReducer } from 'react'
import { load, save } from '../../shared/storage.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { ArrowPad } from './ArrowPad.tsx'
import { Board } from './Board.tsx'
import './doubles.css'
import { highestTile } from './game.ts'
import {
  createBoard,
  gameReducer,
  isOver,
  isRecord,
  isWaiting,
  madeTarget,
  startGame,
} from './gameState.ts'
import { Ladder } from './Ladder.tsx'
import { TARGET } from './types.ts'
import type { Board as BoardData, Direction, GameState } from './types.ts'

const BEST_KEY = 'classic-games.doubles.best'

/** By the key's place on the keyboard, so W A S D work on any layout. */
const DIRECTION_KEYS: Record<string, Direction> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  KeyW: 'up',
  KeyS: 'down',
  KeyA: 'left',
  KeyD: 'right',
}

function loadBest(): number {
  const best = load<unknown>(BEST_KEY, 0)
  return typeof best === 'number' && best > 0 ? best : 0
}

const countTiles = (board: BoardData) =>
  board.flat().filter((value) => value > 0).length

/** What just happened, for the line under the board. */
function describe(state: GameState, isTouch: boolean): string {
  const { present, previous, blocked } = state
  if (blocked?.turn === present) return `Nothing can slide ${blocked.direction}.`
  if (state.undone) return 'You took back the last move.'
  if (present.direction === null || previous === null) {
    return isTouch
      ? 'Swipe the board or tap the arrows. Equal tiles join up.'
      : 'Slide the tiles with the arrow keys. Equal tiles join up.'
  }
  const points = present.score - previous.score
  const joins =
    countTiles(previous.board) - countTiles(present.board) + (present.added ? 1 : 0)
  if (joins <= 0) return `Slid ${present.direction}.`
  const pairs = joins === 1 ? 'one pair' : `${joins} pairs`
  return `Slid ${present.direction}: ${pairs} joined, +${points.toLocaleString('en')}.`
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(createBoard(), loadBest()),
  )
  const { present, previous, best } = state
  const isTouch = useIsTouchScreen()
  const highest = highestTile(present.board)
  const over = isOver(state)
  const waiting = isWaiting(state)

  useEffect(() => save(BEST_KEY, best), [best])

  const moveTo = (direction: Direction) =>
    dispatch({ type: 'move', direction, seed: Math.random() })
  const undo = () => dispatch({ type: 'undo' })
  const keepGoing = () => dispatch({ type: 'keepGoing' })
  const newGame = () => dispatch({ type: 'new', seed: Math.random() })

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Enter belongs to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null
      const isUndo =
        (event.code === 'KeyZ' && (event.ctrlKey || event.metaKey) && !event.shiftKey) ||
        (event.code === 'KeyU' && !event.ctrlKey && !event.metaKey && !event.altKey)
      const direction = DIRECTION_KEYS[event.code]

      if (isUndo) {
        dispatch({ type: 'undo' })
      } else if (event.altKey || event.ctrlKey || event.metaKey) {
        return
      } else if (direction) {
        if (!event.repeat) dispatch({ type: 'move', direction, seed: Math.random() })
      } else if (event.key === 'Enter' && !isOnControl && (over || waiting)) {
        dispatch(over ? { type: 'new', seed: Math.random() } : { type: 'keepGoing' })
      } else {
        return
      }
      event.preventDefault()
    }

    addEventListener('keydown', handleKeyDown)
    return () => removeEventListener('keydown', handleKeyDown)
  }, [over, waiting])

  return (
    <main className="game doubles">
      <header className="game-top">
        <h1>Doubles</h1>
        <dl className="stats">
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{present.score.toLocaleString('en')}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best.toLocaleString('en')}</dd>
          </div>
        </dl>
      </header>

      <Ladder highest={highest} />

      <Board
        key={state.round}
        present={present}
        previous={previous}
        blocked={state.blocked}
        readout={over ? 'No moves left.' : describe(state, isTouch)}
        onMove={moveTo}
      >
        {over && (
          <div className="result" role="status">
            <h2>No moves left</h2>
            <p>
              {madeTarget(state)
                ? `You made ${highest.toLocaleString('en')}!`
                : `Highest tile: ${highest.toLocaleString('en')}`}
            </p>
            <p className="result-score">
              {present.score.toLocaleString('en')}
              {isRecord(state) && <span className="record">New best</span>}
            </p>
            <div className="result-actions">
              {previous && (
                <button type="button" onClick={undo}>
                  Undo
                </button>
              )}
              <button type="button" className="primary" onClick={newGame}>
                New game
              </button>
            </div>
          </div>
        )}
        {waiting && (
          <div className="result" role="status">
            <h2>You made {TARGET.toLocaleString('en')}!</h2>
            <p>Keep going for {(TARGET * 2).toLocaleString('en')}, or start over.</p>
            <p className="result-score">{present.score.toLocaleString('en')}</p>
            <div className="result-actions">
              <button type="button" onClick={newGame}>
                New game
              </button>
              <button type="button" className="primary" onClick={keepGoing}>
                Keep going
              </button>
            </div>
          </div>
        )}
      </Board>

      <div className="controls">
        <ArrowPad onMove={moveTo} disabled={over || waiting} />
        <div className="actions">
          <button
            type="button"
            onClick={undo}
            disabled={!previous}
            aria-keyshortcuts="U Control+Z"
          >
            Undo
          </button>
          <button type="button" onClick={newGame}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
