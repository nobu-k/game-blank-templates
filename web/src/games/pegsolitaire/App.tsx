import { useEffect, useReducer } from 'react'
import { Board } from './Board.tsx'
import './pegsolitaire.css'
import { loadBestPegs, saveBestPegs } from './bestPegs.ts'
import { anyJumpLeft, pegAt, pegsLeft, ratingFor } from './game.ts'
import { gameReducer, startGame } from './gameState.ts'
import { CENTER } from './types.ts'

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBestPegs()),
  )
  const { history, picked, best, isRecord } = state

  useEffect(() => saveBestPegs(best), [best])

  const board = history[history.length - 1]
  const pegs = pegsLeft(board)
  const jumps = history.length - 1
  const isOver = !anyJumpLeft(board)
  const pegInCenter = pegAt(board, CENTER)

  let summary = 'No jumps left.'
  if (pegs === 1) {
    summary = pegInCenter
      ? 'The last peg is right in the center.'
      : 'One peg left. Next time, in the center?'
  }

  const restart = () => dispatch({ type: 'restart' })

  return (
    <main className="game pegsolitaire">
      <header className="game-top">
        <h1>Peg Solitaire</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Pegs</dt>
            <dd>{pegs}</dd>
          </div>
          <div className="stat">
            <dt>Jumps</dt>
            <dd>{jumps}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <Board
        history={history}
        picked={picked}
        isOver={isOver}
        dispatch={dispatch}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>{ratingFor(pegs, pegInCenter)}</h2>
            <p>{summary}</p>
            <p className="result-score">
              {pegs} <small>{pegs === 1 ? 'peg' : 'pegs'} left</small>
              {isRecord && <span className="record">New best</span>}
            </p>
            <button type="button" className="primary" onClick={restart}>
              Play again
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <div className="actions">
          <button
            type="button"
            onClick={() => dispatch({ type: 'undo' })}
            disabled={jumps === 0}
          >
            Undo
          </button>
          <button type="button" onClick={restart} disabled={jumps === 0}>
            Restart
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
