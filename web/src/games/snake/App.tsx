import {
  useCallback,
  useEffect,
  useReducer,
  useRef,
} from 'react'
import { load, save } from '../../shared/storage.ts'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { ArrowPad } from './ArrowPad.tsx'
import { Board } from './Board.tsx'
import { facing, gameReducer, moveSeconds, startGame } from './gameState.ts'
import './snake.css'
import type { Direction, Ending, GameState } from './types.ts'

const BEST_KEY = 'classic-games.snake.best'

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

const ENDINGS: Record<Ending, string> = {
  wall: 'The snake hit the wall.',
  self: 'The snake ran into itself.',
  full: 'The snake fills the whole board.',
}

function loadBest(): number {
  const best = load<unknown>(BEST_KEY, 0)
  return typeof best === 'number' && best > 0 ? best : 0
}

function describe({ status, ending }: GameState, isTouch: boolean): string {
  switch (status) {
    case 'ready':
      return isTouch
        ? 'Swipe on the board or tap an arrow to start.'
        : 'Press an arrow key or W A S D to start. Space or P pauses.'
    case 'playing':
      return 'Eat the apples to grow. Keep clear of the walls and your tail.'
    case 'paused':
      return isTouch ? 'Paused.' : 'Paused. Press Space or P to go on.'
    case 'over':
      return ending ? ENDINGS[ending] : ''
  }
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const { status, score, best } = state
  const boardRef = useRef<HTMLDivElement>(null)
  const isTouch = useIsTouchScreen()
  const readout = describe(state, isTouch)

  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds, random: Math.random() }),
    status === 'playing',
  )

  useEffect(() => save(BEST_KEY, best), [best])

  const steer = useCallback(
    (direction: Direction) => dispatch({ type: 'steer', direction }),
    [],
  )
  const togglePause = () => dispatch({ type: 'togglePause' })
  // A tap on the board starts the game, or goes on after a pause.
  const handleTap = useCallback(() => {
    if (status === 'ready' || status === 'paused') {
      dispatch({ type: 'togglePause' })
    }
  }, [status])
  const newGame = () => dispatch({ type: 'new', random: Math.random() })

  // Buttons keep the focus after a click, and Space would press them again.
  const focusBoard = () => boardRef.current?.focus({ preventScroll: true })

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Space and Enter belong to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null

      const direction = DIRECTION_KEYS[event.code]
      const isPauseKey =
        event.code === 'KeyP' || (event.code === 'Space' && !isOnControl)
      if (direction && status !== 'over') {
        dispatch({ type: 'steer', direction })
      } else if (isPauseKey && status !== 'over') {
        dispatch({ type: 'togglePause' })
      } else if (event.code === 'Enter' && !isOnControl && status === 'over') {
        dispatch({ type: 'new', random: Math.random() })
      } else {
        return
      }
      event.preventDefault()
    }

    // Leaving the page pauses the game, so the snake doesn't crash unseen.
    const pause = () => dispatch({ type: 'pause' })
    const pauseIfHidden = () => document.hidden && pause()

    addEventListener('keydown', handleKeyDown)
    addEventListener('blur', pause)
    document.addEventListener('visibilitychange', pauseIfHidden)
    return () => {
      removeEventListener('keydown', handleKeyDown)
      removeEventListener('blur', pause)
      document.removeEventListener('visibilitychange', pauseIfHidden)
    }
  }, [status])

  return (
    <main className="game snake">
      <header className="game-top">
        <h1>Snake</h1>
        <dl className="stats">
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{score}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best}</dd>
          </div>
        </dl>
      </header>

      <Board
        snake={state.snake}
        food={state.food}
        facing={facing(state)}
        isOver={status === 'over'}
        moveSeconds={moveSeconds(state)}
        round={state.round}
        readout={readout}
        onSteer={steer}
        onTap={handleTap}
        boardRef={boardRef}
      >
        {status === 'over' && (
          <div className="result" role="status">
            <h2>{state.ending === 'full' ? 'You win!' : 'Game over'}</h2>
            <p>{readout}</p>
            <p className="result-score">
              {score}
              {state.isRecord && <span className="record">New best</span>}
            </p>
            <button
              type="button"
              className="primary"
              onClick={() => {
                newGame()
                focusBoard()
              }}
            >
              New game
            </button>
          </div>
        )}
        {status === 'paused' && (
          <div className="result is-paused">
            <h2>Paused</h2>
            {!isTouch && <p>Press Space or P to go on.</p>}
            <button
              type="button"
              className="primary"
              onClick={() => {
                togglePause()
                focusBoard()
              }}
            >
              Resume
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <ArrowPad onSteer={steer} />
        <div className="actions">
          <button
            type="button"
            className="pause-button"
            onClick={() => {
              togglePause()
              focusBoard()
            }}
            disabled={status === 'over'}
          >
            {status === 'ready'
              ? 'Start'
              : status === 'paused'
                ? 'Resume'
                : 'Pause'}
          </button>
          <button
            type="button"
            onClick={() => {
              newGame()
              focusBoard()
            }}
          >
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
