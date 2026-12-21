import { useEffect, useMemo, useReducer, useState } from 'react'
import { Board } from './Board.tsx'
import { Palette } from './Palette.tsx'
import { Peg } from './Peg.tsx'
import { describeCode } from './pegs.ts'
import './codebreaker.css'
import { allCodes, isComplete, stillPossible } from './game.ts'
import { gameReducer, newCode, startGame } from './gameState.ts'
import {
  loadBest,
  loadShowPossible,
  saveBest,
  saveShowPossible,
} from './saved.ts'
import { CODE_LENGTH, COLORS, MAX_GUESSES } from './types.ts'

const guesses = (amount: number) =>
  amount === 1 ? '1 guess' : `${amount} guesses`

/** Keys typed into these mean something else. */
const TYPING =
  'textarea, select, [contenteditable], input:not([type="radio"], [type="checkbox"])'
/** Enter on these presses them instead of checking the guess. */
const PRESSABLE = 'button, a, summary'

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(newCode(), loadBest()),
  )
  const { code, history, guess, status, best, isRecord, round } = state
  const [showPossible, setShowPossible] = useState(loadShowPossible)

  useEffect(() => saveBest(best), [best])
  useEffect(() => saveShowPossible(showPossible), [showPossible])

  // Pick with 1 to 6, take back with Backspace and check with Enter, wherever
  // the focus is, unless it's somewhere that needs those keys itself.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.ctrlKey || event.metaKey || event.altKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest(TYPING)) return
      const color = Number(event.key) - 1
      if (/^[0-9]$/.test(event.key) && color >= 0 && color < COLORS) {
        dispatch({ type: 'add', color })
      } else if (event.key === 'Backspace' || event.key === 'Delete') {
        dispatch({ type: 'remove' })
      } else if (event.key === 'Enter' && !target?.closest(PRESSABLE)) {
        dispatch({ type: 'check' })
      } else {
        return
      }
      event.preventDefault()
    }
    addEventListener('keydown', handleKeyDown)
    return () => removeEventListener('keydown', handleKeyDown)
  }, [])

  const codes = useMemo(
    () => (showPossible ? allCodes(CODE_LENGTH, COLORS) : []),
    [showPossible],
  )
  const possible = useMemo(
    () => (showPossible ? stillPossible(codes, history).length : 0),
    [showPossible, codes, history],
  )

  const isPlaying = status === 'playing'
  const newGame = () => dispatch({ type: 'new', code: newCode() })

  return (
    <main className="game codebreaker">
      <header className="game-top">
        <h1>Code Breaker</h1>
        <dl className="stats">
          <div className="stat stat-guesses">
            <dt>Guesses</dt>
            <dd>
              {history.length}
              <span className="stat-of">/{MAX_GUESSES}</span>
            </dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best ?? '–'}</dd>
          </div>
          {showPossible && (
            <div className="stat stat-possible">
              <dt>Possible</dt>
              <dd>{possible.toLocaleString('en')}</dd>
            </div>
          )}
        </dl>
      </header>

      <Board
        code={code}
        history={history}
        guess={guess}
        status={status}
        round={round}
      >
        {!isPlaying && (
          <div className="result">
            {status === 'won' ? (
              <>
                <h2>Code cracked!</h2>
                <p>You found it in</p>
                <p className="result-score">
                  {guesses(history.length)}
                  {isRecord && <span className="record">New best</span>}
                </p>
              </>
            ) : (
              <>
                <h2>{status === 'lost' ? 'Out of guesses' : 'You gave up'}</h2>
                <p>The code was</p>
                <p className="result-code">
                  {Array.from({ length: CODE_LENGTH }, (_, index) => (
                    <Peg key={index} color={code[index]} />
                  ))}
                  <span className="visually-hidden">{describeCode(code)}</span>
                </p>
              </>
            )}
            <button type="button" className="primary" onClick={newGame}>
              New game
            </button>
          </div>
        )}
      </Board>

      <Palette
        isPlaying={isPlaying}
        canRemove={guess.length > 0}
        canCheck={isComplete(guess)}
        onAdd={(color) => dispatch({ type: 'add', color })}
        onRemove={() => dispatch({ type: 'remove' })}
        onCheck={() => dispatch({ type: 'check' })}
      />

      <div className="controls">
        <fieldset className="segmented">
          <legend>Possible codes</legend>
          {[false, true].map((show) => (
            <label key={String(show)}>
              <input
                type="radio"
                name="possible"
                checked={show === showPossible}
                onChange={() => setShowPossible(show)}
              />
              <span>{show ? 'Show' : 'Hide'}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onClick={() => dispatch({ type: 'giveUp' })}
            disabled={!isPlaying}
          >
            Give up
          </button>
          <button
            type="button"
            onClick={(event) => {
              newGame()
              // So that Enter checks the next guess instead of starting yet
              // another game.
              event.currentTarget.blur()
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
