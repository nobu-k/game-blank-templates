import {
  useCallback,
  useEffect,
  useReducer,
  useRef,
  useState,
} from 'react'
import { load, save } from '../../shared/storage.ts'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { Board } from './Board.tsx'
import './echo.css'
import { padForKey } from './game.ts'
import {
  expectedPad,
  gameReducer,
  isMoving,
  light,
  startGame,
} from './gameState.ts'
import { PADS, padName } from './pads.ts'
import { playBuzz, startTone, wakeAudio } from './sound.ts'
import type { GameState, Pad } from './types.ts'

const BEST_KEY = 'classic-games.echo.best'
const SOUND_KEY = 'classic-games.echo.sound'

function loadBest(): number {
  const best = load<unknown>(BEST_KEY, 0)
  return typeof best === 'number' && best > 0 ? best : 0
}

/** The key's name. Number keys go by their place, whatever the layout. */
function keyName(event: KeyboardEvent): string {
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(event.code)
  return digit ? digit[1] : event.key
}

function describe(state: GameState, isTouch: boolean): string {
  const { status, sequence, presses } = state
  const round = sequence.length
  switch (status) {
    case 'ready':
      return isTouch
        ? 'Tap Start and watch the pads light up. Then tap them in the same order.'
        : 'Press Start and watch the pads light up. Then press them in the same order: click them, or use keys 1 to 4.'
    case 'showing': {
      const right = state.clock < 0 && presses.length > 0 ? 'Right! ' : ''
      const pads = round === 1 ? 'pad' : `${round} pads`
      return `${right}Round ${round}: watch the ${pads}.`
    }
    case 'repeating':
      return `Your turn: ${presses.length} of ${round} pressed.`
    case 'paused':
      return isTouch
        ? 'Paused. The pads play again when you go on.'
        : 'Paused. Press Space or P to go on: the pads play again.'
    case 'over': {
      const pressed = padName(presses.at(-1))
      const expected = expectedPad(state)
      return expected === undefined
        ? `You pressed the ${pressed}, one pad more than the sequence has.`
        : `You pressed the ${pressed}, but the ${padName(expected)} came next.`
    }
  }
}

function SpeakerIcon({ on }: { on: boolean }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path className="speaker" d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
      {on ? (
        <path d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a7.8 7.8 0 0 1 0 11" />
      ) : (
        <path d="M15.5 9.5l5 5m0-5l-5 5" />
      )}
    </svg>
  )
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const [soundOn, setSoundOn] = useState(
    () => load<unknown>(SOUND_KEY, true) !== false,
  )
  const soundOnNow = useRef(soundOn)
  const padsRef = useRef<HTMLDivElement>(null)
  const { status, score, best } = state
  const isTouch = useIsTouchScreen()
  const readout = describe(state, isTouch)
  const lit = light(state)
  const isOver = status === 'over'

  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds }),
    isMoving(state),
  )

  useEffect(() => save(BEST_KEY, best), [best])
  useEffect(() => {
    save(SOUND_KEY, soundOn)
    soundOnNow.current = soundOn
  }, [soundOn])

  // Each pad sounds for as long as it is lit.
  const litKey = lit?.key
  const litPad = lit?.pad
  useEffect(() => {
    const look = litPad === undefined ? undefined : PADS[litPad]
    if (!look || !soundOn) return
    return startTone(look.frequency)
  }, [litKey, litPad, soundOn])

  useEffect(() => {
    // Only when a game ends, not when the sound is switched on afterwards.
    if (isOver && soundOnNow.current) playBuzz()
  }, [isOver])

  const pressPad = useCallback(
    (pad: Pad) => dispatch({ type: 'press', pad, random: Math.random() }),
    [],
  )
  // Buttons keep the focus after a click, and Space would press them again.
  const focusPads = () => padsRef.current?.focus({ preventScroll: true })
  const newGame = () => {
    dispatch({ type: 'start', random: Math.random() })
    focusPads()
  }
  const startOrPause = () => {
    if (status === 'ready') dispatch({ type: 'start', random: Math.random() })
    else dispatch({ type: 'togglePause' })
    focusPads()
  }

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Space and Enter belong to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null
      const canStart = status === 'ready' || status === 'over'

      const pad = padForKey(keyName(event))
      if (pad !== null && pad !== undefined) {
        if (!event.repeat) {
          dispatch({ type: 'press', pad, random: Math.random() })
        }
      } else if (
        (event.code === 'Space' || event.code === 'Enter') &&
        !isOnControl &&
        canStart
      ) {
        dispatch({ type: 'start', random: Math.random() })
      } else if (
        event.code === 'KeyP' ||
        (event.code === 'Space' && !isOnControl)
      ) {
        dispatch({ type: 'togglePause' })
      } else if (event.code === 'KeyM') {
        setSoundOn((on) => !on)
      } else {
        return
      }
      event.preventDefault()
    }

    // Leaving the page pauses the playback, so no pad goes by unseen.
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

  // Browsers only let a page make sounds after a click, a tap or a key.
  useEffect(() => {
    const events = ['pointerdown', 'pointerup', 'keydown'] as const
    for (const name of events) addEventListener(name, wakeAudio, true)
    return () => {
      for (const name of events) removeEventListener(name, wakeAudio, true)
    }
  }, [])

  return (
    <main className="game echo">
      <header className="game-top">
        <h1>Echo</h1>
        <dl className="stats">
          <div className="stat">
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
        lit={lit?.pad ?? null}
        isWatching={status === 'showing'}
        wrong={isOver ? (state.presses.at(-1) ?? null) : null}
        expected={isOver ? (expectedPad(state) ?? null) : null}
        readout={readout}
        onPress={pressPad}
        padsRef={padsRef}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>Game over</h2>
            <p>Longest sequence repeated</p>
            <p className="result-score">
              {score} <small>{score === 1 ? 'pad' : 'pads'}</small>
              {state.isRecord && <span className="record">New best</span>}
            </p>
            <button type="button" className="primary" onClick={newGame}>
              New game
            </button>
          </div>
        )}
        {status === 'paused' && (
          <div className="result is-paused">
            <h2>Paused</h2>
            <p>The pads play again when you go on.</p>
            <button type="button" className="primary" onClick={startOrPause}>
              Resume
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <button
          type="button"
          className="sound-toggle"
          onClick={() => setSoundOn((on) => !on)}
          title="Sound on or off (M)"
        >
          <SpeakerIcon on={soundOn} />
          <span className="sound-label">
            {soundOn ? 'Sound on' : 'Sound off'}
          </span>
        </button>
        <div className="actions">
          <button
            type="button"
            className={
              status === 'ready' ? 'primary main-button' : 'main-button'
            }
            onClick={startOrPause}
            disabled={isOver}
          >
            {status === 'ready'
              ? 'Start'
              : status === 'paused'
                ? 'Resume'
                : 'Pause'}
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
