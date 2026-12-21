import { useEffect, useReducer, useRef } from 'react'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { Board } from './Board.tsx'
import './towers.css'
import { describeState } from './describe.ts'
import { fewestMoves, rating } from './game.ts'
import { gameReducer, isOver, startGame, threePegs } from './gameState.ts'
import { loadBest, loadSize, saveBest, saveSize } from './saved.ts'
import { SIZES, WATCH_SECONDS } from './types.ts'
import type { Size } from './types.ts'

/** Where keys are for typing, not for the game. Radio buttons don't count. */
const TYPING = 'textarea, [contenteditable], input:not([type=radio])'

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadSize(), loadBest()),
  )
  const { size, pegs, lifted, moves, best, last, watch } = state
  const boardRef = useRef<HTMLDivElement>(null)
  const isTouch = useIsTouchScreen()

  useEffect(() => saveBest(best), [best])
  useEffect(() => saveSize(size), [size])

  const isWatching = watch !== null && watch.ending === null
  const isPaused = isWatching && watch.isPaused
  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds }),
    isWatching && !isPaused,
  )

  const fewest = fewestMoves(size)
  const isDone = isOver(state)
  const readout = describeState(state, isTouch)

  // Buttons keep the focus after a click, and Space would press them again.
  const focusBoard = () => boardRef.current?.focus({ preventScroll: true })
  const restart = () => {
    dispatch({ type: 'restart' })
    focusBoard()
  }
  const newGame = (nextSize: Size) => dispatch({ type: 'new', size: nextSize })

  // Keys 1, 2 and 3 pick a peg wherever the focus is.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest(TYPING)) return
      // Space belongs to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary, input') != null
      const peg = ['1', '2', '3'].indexOf(event.key)
      if (peg >= 0) {
        dispatch({ type: 'pick', peg })
      } else if (event.key === 'Escape') {
        dispatch({ type: 'letGo' })
      } else if (
        isWatching &&
        (event.code === 'KeyP' || (event.code === 'Space' && !isOnControl))
      ) {
        dispatch({ type: 'togglePause' })
      } else {
        return
      }
      event.preventDefault()
    }

    // Leaving the page pauses Watch, so it doesn't play on unseen.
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
  }, [isWatching])

  return (
    <main className="game towers">
      <header className="game-top">
        <h1>Towers</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Moves</dt>
            <dd>{moves}</dd>
          </div>
          <div className="stat">
            <dt>Fewest</dt>
            <dd>{fewest}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[size] ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <Board
        pegs={threePegs(pegs)}
        size={size}
        lifted={lifted}
        last={last}
        round={state.round}
        isLocked={isDone || watch !== null}
        watchSeconds={watch ? WATCH_SECONDS[size] : null}
        readout={readout}
        boardRef={boardRef}
        dispatch={dispatch}
      >
        {isDone && (
          <div className="result" role="status">
            <h2>{rating(moves, size)}</h2>
            <p>
              {watch
                ? 'That was the solver. Now you try!'
                : moves <= fewest
                  ? 'The fewest moves there can be.'
                  : `It can be done in ${fewest}.`}
            </p>
            <p className="result-score">
              {moves} <small>{moves === 1 ? 'move' : 'moves'}</small>
              {state.isRecord && <span className="record">New best</span>}
            </p>
            <button type="button" className="primary" onClick={restart}>
              {watch ? 'Your turn' : 'Play again'}
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Discs</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="discs"
                checked={each === size}
                onChange={() => newGame(each)}
              />
              <span>{each}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          {isWatching ? (
            <>
              <button
                type="button"
                className="primary"
                onClick={() => {
                  dispatch({ type: 'togglePause' })
                  focusBoard()
                }}
              >
                {isPaused ? 'Resume' : 'Pause'}
              </button>
              <button type="button" onClick={restart}>
                Stop
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                onClick={() => {
                  dispatch({ type: 'watch' })
                  focusBoard()
                }}
              >
                Watch
              </button>
              <button
                type="button"
                onClick={restart}
                disabled={moves === 0 && watch === null}
              >
                Restart
              </button>
            </>
          )}
        </div>
      </div>
    </main>
  )
}

export default App
