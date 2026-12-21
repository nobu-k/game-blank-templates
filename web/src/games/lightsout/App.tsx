import { useEffect, useReducer } from 'react'
import { Board } from './Board.tsx'
import './lightsout.css'
import { loadBestPresses, saveBestPresses } from './bestPresses.ts'
import { countLit, isSolved } from './game.ts'
import { createPuzzle, gameReducer, startGame } from './gameState.ts'
import { DEFAULT_SIZE, SIZES } from './types.ts'
import type { Size } from './types.ts'

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_SIZE, createPuzzle(DEFAULT_SIZE), loadBestPresses()),
  )
  const { size, best, board, presses, hint, isRecord } = state

  useEffect(() => saveBestPresses(best), [best])

  const lightsOn = countLit(board)
  const isOver = isSolved(board)

  const newGame = (nextSize: Size) =>
    dispatch({ type: 'new', size: nextSize, board: createPuzzle(nextSize) })

  return (
    <main className="game lightsout">
      <header className="game-top">
        <h1>Lights Out</h1>
        <dl className="stats">
          <div className="stat stat-wide">
            <dt>Presses</dt>
            <dd>{presses}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[size] ?? '–'}</dd>
          </div>
          <div className="stat stat-wide">
            <dt>Lights on</dt>
            <dd>{lightsOn}</dd>
          </div>
        </dl>
      </header>

      <Board
        board={board}
        hint={hint}
        isOver={isOver}
        onPress={(cell) => dispatch({ type: 'press', cell })}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>Lights out!</h2>
            <p>Every light is off.</p>
            <p className="result-score">
              {presses} <small>{presses === 1 ? 'press' : 'presses'}</small>
              {isRecord && <span className="record">New best</span>}
            </p>
            <button
              type="button"
              className="primary"
              onClick={() => newGame(size)}
            >
              New game
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Size</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="size"
                checked={each === size}
                onChange={() => newGame(each)}
              />
              <span>
                {each} × {each}
              </span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onClick={() => dispatch({ type: 'hint' })}
            disabled={isOver}
          >
            Hint
          </button>
          <button
            type="button"
            onClick={() => dispatch({ type: 'restart' })}
            disabled={presses === 0}
          >
            Restart
          </button>
          <button type="button" onClick={() => newGame(size)}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
