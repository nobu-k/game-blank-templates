import { useEffect, useReducer, useRef } from 'react'
import { load, save } from '../../shared/storage.ts'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { Board } from './Board.tsx'
import './bricks.css'
import { gameReducer, launchSide, startGame } from './gameState.ts'
import type { GameState, Steer } from './types.ts'

const BEST_KEY = 'classic-games.bricks.best'

/** By the key's place on the keyboard, so A and D work on any layout. */
const LEFT_KEYS = ['ArrowLeft', 'KeyA']
const RIGHT_KEYS = ['ArrowRight', 'KeyD']
const LAUNCH_KEYS = ['ArrowUp', 'KeyW']

function loadBest(): number {
  const best = load<unknown>(BEST_KEY, 0)
  return typeof best === 'number' && best > 0 ? best : 0
}

function describe(state: GameState, isTouch: boolean): string {
  const launch = isTouch
    ? 'Tap the board to launch.'
    : 'Click or press Space to launch.'
  switch (state.status) {
    case 'serve':
      if (state.serve === 'missed') {
        const lives = state.lives === 1 ? '1 life' : `${state.lives} lives`
        return `Missed! ${lives} left. ${launch}`
      }
      if (state.serve === 'cleared') {
        return `Level ${state.level}: the ball is a little faster. ${launch}`
      }
      return isTouch
        ? 'Drag on the board to move the paddle. Tap it to launch the ball.'
        : 'Move the paddle with the mouse, or ← → or A D. Click or press Space to launch.'
    case 'playing':
      return 'Break every brick. Don’t let the ball past the paddle.'
    case 'paused':
      return isTouch ? 'Paused.' : 'Paused. Press Space or P to go on.'
    case 'over':
      return `The last ball got away on level ${state.level}.`
  }
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const { status, score, best, steer } = state
  const boardRef = useRef<HTMLDivElement>(null)
  const held = useRef({ left: false, right: false })
  const isTouch = useIsTouchScreen()
  const readout = describe(state, isTouch)

  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds }),
    status === 'playing' || (status === 'serve' && steer !== 0),
  )

  useEffect(() => save(BEST_KEY, best), [best])

  const aim = (x: number) => dispatch({ type: 'aim', x })
  const togglePause = () => dispatch({ type: 'togglePause' })
  // A click or tap on the board launches the ball, or goes on after a pause.
  const handleTap = () => {
    if (status === 'serve' || status === 'paused') togglePause()
  }
  const newGame = () => dispatch({ type: 'new' })

  // Buttons keep the focus after a click, and Space would press them again.
  const focusBoard = () => boardRef.current?.focus({ preventScroll: true })

  useEffect(() => {
    const keys = held.current
    const steerWithKeys = () => {
      const steer: Steer = keys.right === keys.left ? 0 : keys.right ? 1 : -1
      dispatch({ type: 'steer', steer })
    }

    function handleKey(event: KeyboardEvent) {
      const isDown = event.type === 'keydown'
      if (LEFT_KEYS.includes(event.code)) keys.left = isDown
      else if (RIGHT_KEYS.includes(event.code)) keys.right = isDown
      else return false
      steerWithKeys()
      return true
    }

    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Space and Enter belong to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null
      const isPauseKey =
        event.code === 'KeyP' || (event.code === 'Space' && !isOnControl)

      if (handleKey(event)) {
        // Steering, done above.
      } else if (LAUNCH_KEYS.includes(event.code) && status === 'serve') {
        dispatch({ type: 'launch' })
      } else if (isPauseKey && status !== 'over') {
        if (!event.repeat) dispatch({ type: 'togglePause' })
      } else if (event.code === 'Enter' && !isOnControl && status === 'over') {
        dispatch({ type: 'new' })
      } else {
        return
      }
      event.preventDefault()
    }

    function handleKeyUp(event: KeyboardEvent) {
      handleKey(event)
    }

    // Leaving the page pauses the game, so the ball isn't lost unseen.
    const pause = () => {
      keys.left = false
      keys.right = false
      dispatch({ type: 'pause' })
    }
    const pauseIfHidden = () => document.hidden && pause()

    addEventListener('keydown', handleKeyDown)
    addEventListener('keyup', handleKeyUp)
    addEventListener('blur', pause)
    document.addEventListener('visibilitychange', pauseIfHidden)
    return () => {
      removeEventListener('keydown', handleKeyDown)
      removeEventListener('keyup', handleKeyUp)
      removeEventListener('blur', pause)
      document.removeEventListener('visibilitychange', pauseIfHidden)
    }
  }, [status])

  return (
    <main className="game bricks">
      <header className="game-top">
        <h1>Bricks</h1>
        <dl className="stats">
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{score}</dd>
          </div>
          <div className="stat">
            <dt>Level</dt>
            <dd>{state.level}</dd>
          </div>
          <div className="stat">
            <dt>Lives</dt>
            <dd>{state.lives}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best}</dd>
          </div>
        </dl>
      </header>

      <Board
        ball={state.ball}
        paddle={state.paddle}
        bricks={state.bricks}
        broken={state.broken}
        hits={state.hits}
        launchSide={status === 'serve' ? launchSide(state.paddle) : undefined}
        isOver={status === 'over'}
        readout={readout}
        onAim={aim}
        onTap={handleTap}
        boardRef={boardRef}
      >
        {status === 'serve' && state.serve === 'cleared' && (
          <p key={state.level} className="banner" aria-hidden="true">
            Level {state.level}
          </p>
        )}
        {status === 'over' && (
          <div className="result" role="status">
            <h2>Game over</h2>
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
            {status === 'serve'
              ? 'Launch'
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
