import { useEffect, useMemo, useReducer } from 'react'
import { Board } from './Board.tsx'
import './samegame.css'
import { loadBestScores, saveBestScores } from './bestScores.ts'
import { countTiles, hasMoves } from './game.ts'
import { createBoard, gameReducer, startGame } from './gameState.ts'
import { CLEAR_BONUS, COLOR_COUNTS } from './types.ts'
import type { ColorCount } from './types.ts'

const DEFAULT_COLORS: ColorCount = 4

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_COLORS, createBoard(DEFAULT_COLORS), loadBestScores()),
  )
  const { colors, best, past, present } = state

  useEffect(() => saveBestScores(best), [best])

  const history = useMemo(
    () => [...past, present].map((turn) => turn.board),
    [past, present],
  )
  const tilesLeft = countTiles(present.board)
  const isOver = !hasMoves(present.board)

  const undo = () => dispatch({ type: 'undo' })
  const newGame = (nextColors: ColorCount) =>
    dispatch({
      type: 'new',
      colors: nextColors,
      board: createBoard(nextColors),
    })

  return (
    <main className="game samegame">
      <header className="game-top">
        <h1>SameGame</h1>
        <dl className="stats">
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{present.score.toLocaleString('en')}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[colors].toLocaleString('en')}</dd>
          </div>
          <div className="stat">
            <dt>Tiles</dt>
            <dd>{tilesLeft}</dd>
          </div>
        </dl>
      </header>

      <Board
        history={history}
        onRemove={(cell) => dispatch({ type: 'remove', cell })}
        onUndo={undo}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>{tilesLeft === 0 ? 'Board cleared!' : 'No moves left'}</h2>
            <p>
              {tilesLeft === 0
                ? `${CLEAR_BONUS.toLocaleString('en')} point bonus included.`
                : `${tilesLeft} ${tilesLeft === 1 ? 'tile' : 'tiles'} left.`}
            </p>
            <p className="result-score">
              {present.score.toLocaleString('en')}
              {present.isRecord && <span className="record">New best</span>}
            </p>
            <button
              type="button"
              className="primary"
              onClick={() => newGame(colors)}
            >
              New game
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Colors</legend>
          {COLOR_COUNTS.map((count) => (
            <label key={count}>
              <input
                type="radio"
                name="colors"
                checked={count === colors}
                onChange={() => newGame(count)}
              />
              <span>{count}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button type="button" onClick={undo} disabled={past.length === 0}>
            Undo
          </button>
          <button
            type="button"
            onClick={() => dispatch({ type: 'restart' })}
            disabled={past.length === 0}
          >
            Restart
          </button>
          <button type="button" onClick={() => newGame(colors)}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
