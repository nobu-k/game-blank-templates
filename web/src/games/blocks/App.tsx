import {
  useCallback,
  useEffect,
  useId,
  useReducer,
  useRef,
} from 'react'
import { load, save } from '../../shared/storage.ts'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import './blocks.css'
import { Board, NextPiece } from './Board.tsx'
import { gameReducer, levelFor, startGame } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { Pad } from './Pad.tsx'
import type { PadAction } from './Pad.tsx'
import type { GameState } from './types.ts'

const BEST_KEY = 'classic-games.blocks.best'

/** By the key's place on the keyboard, like the other games here. */
const KEY_ACTIONS: Record<string, PadAction> = {
  ArrowLeft: 'left',
  ArrowRight: 'right',
  ArrowDown: 'down',
  ArrowUp: 'rotate',
  KeyX: 'rotate',
  Space: 'drop',
}

function loadBest(): number {
  const best = load<unknown>(BEST_KEY, 0)
  return typeof best === 'number' && best > 0 ? best : 0
}

function toAction(action: PadAction): GameAction {
  switch (action) {
    case 'left':
      return { type: 'move', dx: -1 }
    case 'right':
      return { type: 'move', dx: 1 }
    case 'rotate':
      return { type: 'rotate' }
    case 'down':
      return { type: 'softDrop', random: Math.random() }
    case 'drop':
      return { type: 'hardDrop', random: Math.random() }
  }
}

function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? '' : 's'}`
}

function describe({ status, lastClear }: GameState, isTouch: boolean): string {
  switch (status) {
    case 'ready':
      return isTouch
        ? 'Tap a button below to start.'
        : 'Press an arrow key or Space to start.'
    case 'playing': {
      if (!lastClear) return 'Fill a whole row to clear it.'
      const { lines, points, level } = lastClear
      const score = points.toLocaleString('en')
      const cleared = `Cleared ${plural(lines, 'row')}: ${score} points.`
      return level ? `${cleared} Level ${level}!` : cleared
    }
    case 'paused':
      return isTouch ? 'Paused.' : 'Paused. Press P to go on.'
    case 'over':
      return 'The blocks reached the top.'
  }
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const { status, score, lines, best } = state
  const boardRef = useRef<HTMLDivElement>(null)
  const readoutId = useId()
  const isTouch = useIsTouchScreen()
  const readout = describe(state, isTouch)

  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds, random: Math.random() }),
    status === 'playing',
  )

  useEffect(() => save(BEST_KEY, best), [best])

  const act = useCallback(
    (action: PadAction) => dispatch(toAction(action)),
    [],
  )
  const togglePause = () => dispatch({ type: 'togglePause' })
  const newGame = () =>
    dispatch({ type: 'new', random: [Math.random(), Math.random()] })

  // A tap on the well starts the game, or goes on after a pause.
  const handleTap = useCallback(() => {
    if (status === 'ready' || status === 'paused') {
      dispatch({ type: 'togglePause' })
    }
  }, [status])

  // Buttons keep the focus after a click, and Space would press them again.
  const focusBoard = () => boardRef.current?.focus({ preventScroll: true })

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Space and Enter belong to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null

      const action = KEY_ACTIONS[event.code]
      const isGameKey = action && !(action === 'drop' && isOnControl)
      if (isGameKey && (status === 'ready' || status === 'playing')) {
        // Held down, only moves repeat: not turns or drops.
        const repeats = action !== 'rotate' && action !== 'drop'
        if (!event.repeat || repeats) dispatch(toAction(action))
      } else if (isGameKey) {
        // Arrow keys and Space don't scroll the page while paused or over.
      } else if (event.code === 'KeyP' && status !== 'over') {
        if (!event.repeat) dispatch({ type: 'togglePause' })
      } else if (event.code === 'Escape' && status === 'playing') {
        dispatch({ type: 'pause' })
      } else if (event.code === 'Enter' && !isOnControl && status === 'over') {
        dispatch({ type: 'new', random: [Math.random(), Math.random()] })
      } else {
        return
      }
      event.preventDefault()
    }

    // Leaving the page pauses the game, so pieces don't pile up unseen.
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
    <main className="game blocks">
      <header className="game-top">
        <h1>Falling Blocks</h1>
        <dl className="stats">
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{score.toLocaleString('en')}</dd>
          </div>
          <div className="stat">
            <dt>Lines</dt>
            <dd>{lines}</dd>
          </div>
          <div className="stat">
            <dt>Level</dt>
            <dd>{levelFor(lines)}</dd>
          </div>
          <div className="stat stat-best">
            <dt>Best</dt>
            <dd>{best.toLocaleString('en')}</dd>
          </div>
        </dl>
      </header>

      <div className="play-area">
        <Board
          well={state.well}
          piece={state.piece}
          clearing={state.clearing}
          isOver={status === 'over'}
          onTap={handleTap}
          boardRef={boardRef}
          readoutId={readoutId}
        />

        <div className="side">
          <NextPiece shape={state.next} />
          <dl className="keys">
            <div>
              <dt>← →</dt>
              <dd>Move</dd>
            </div>
            <div>
              <dt>↑ X</dt>
              <dd>Rotate</dd>
            </div>
            <div>
              <dt>↓</dt>
              <dd>Faster</dd>
            </div>
            <div>
              <dt>Space</dt>
              <dd>Drop</dd>
            </div>
            <div>
              <dt>P</dt>
              <dd>Pause</dd>
            </div>
          </dl>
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

        {status === 'over' && (
          <div className="result" role="status">
            <h2>Game over</h2>
            <p>{readout}</p>
            <p className="result-score">
              {score.toLocaleString('en')}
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
            {!isTouch && <p>Press P to go on.</p>}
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
      </div>

      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>

      <div className="controls">
        <Pad onAction={act} />
      </div>
    </main>
  )
}

export default App
