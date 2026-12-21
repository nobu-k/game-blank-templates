import { useEffect, useReducer } from 'react'
import { Board } from './Board.tsx'
import { Keyboard } from './Keyboard.tsx'
import './wordguess.css'
import { missesLeft } from './game.ts'
import { gameReducer, newEntry, startGame } from './gameState.ts'
import { loadStreak, saveStreak } from './saved.ts'
import { CHANCES } from './types.ts'

/** Keys typed into these mean something else. */
const TYPING =
  'textarea, select, [contenteditable], input:not([type="radio"], [type="checkbox"])'
/** Enter on these presses them instead of starting the next word. */
const PRESSABLE = 'button, a, summary'

/** A number of balloons the page can draw: a whole number from 0 to CHANCES. */
function balloonCount(value: unknown): number {
  return typeof value === 'number' && Number.isFinite(value)
    ? Math.max(0, Math.min(Math.floor(value), CHANCES))
    : CHANCES
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(newEntry(), loadStreak()),
  )
  const { entry, guessed, status, streak, isRecord, news, round } = state
  const isPlaying = status === 'playing'

  useEffect(() => saveStreak(streak), [streak])

  // Guess by typing letters wherever the focus is, unless it's somewhere that
  // needs them. Once the game is over, Enter starts the next word.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.ctrlKey || event.metaKey || event.altKey || event.repeat) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest(TYPING)) return
      if (event.key === 'Enter' && !isPlaying) {
        if (target?.closest(PRESSABLE)) return
        event.preventDefault()
        dispatch({ type: 'new', random: Math.random() })
        return
      }
      dispatch({ type: 'key', key: event.key })
    }
    addEventListener('keydown', handleKeyDown)
    return () => removeEventListener('keydown', handleKeyDown)
  }, [isPlaying])

  const left = balloonCount(missesLeft(entry.word, guessed, CHANCES))
  const newGame = () => dispatch({ type: 'new', random: Math.random() })

  return (
    <main className="game wordguess">
      <header className="game-top">
        <h1>Word Guess</h1>
        <dl className="stats">
          <div className="stat stat-balloons">
            <dt>Balloons</dt>
            <dd>
              {left}
              <span className="stat-of">/{CHANCES}</span>
            </dd>
          </div>
          <div className="stat">
            <dt>Streak</dt>
            <dd>{streak.current}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{streak.best}</dd>
          </div>
        </dl>
      </header>

      <Board
        entry={entry}
        guessed={guessed}
        status={status}
        left={left}
        news={news}
        round={round}
      >
        {!isPlaying && (
          <div className="result">
            {status === 'won' ? (
              <>
                <h2>You got it!</h2>
                <p className="result-word">{entry.word}</p>
                <p>
                  Streak: {streak.current}
                  {isRecord && <span className="record">New best</span>}
                </p>
              </>
            ) : (
              <>
                <h2>Out of balloons</h2>
                <p>The word was</p>
                <p className="result-word">{entry.word}</p>
              </>
            )}
            <button
              type="button"
              className="primary"
              aria-keyshortcuts="Enter"
              onClick={newGame}
            >
              Next word
            </button>
          </div>
        )}
      </Board>

      <Keyboard
        word={entry.word}
        guessed={guessed}
        isPlaying={isPlaying}
        onGuess={(letter) => dispatch({ type: 'guess', letter })}
      />

      <div className="controls">
        <p className="tip">You can type the letters, too.</p>
        <div className="actions">
          <button
            type="button"
            onClick={(event) => {
              newGame()
              // So that Enter doesn't press it again.
              event.currentTarget.blur()
            }}
          >
            New word
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
