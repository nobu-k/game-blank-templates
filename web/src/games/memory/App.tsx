import { useEffect, useReducer } from 'react'
import { Board } from './Board.tsx'
import './memory.css'
import { loadBestScores, saveBestScores } from './bestScores.ts'
import { isMatch, isWon, pairsFound, turnsTaken } from './game.ts'
import { deal, faceUpCards, gameReducer, startGame } from './gameState.ts'
import { MISS_PAUSE, PAIR_PAUSE, SIZES } from './types.ts'
import type { Size } from './types.ts'

const DEFAULT_SIZE: Size = 4

const count = (amount: number, noun: string) =>
  `${amount} ${noun}${amount === 1 ? '' : 's'}`

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_SIZE, deal(DEFAULT_SIZE), loadBestScores()),
  )
  const { size, cards, flips, best, isRecord } = state

  useEffect(() => saveBestScores(best), [best])

  const faceUp = faceUpCards(cards)
  const isTurnOver = faceUp.length >= 2
  const isPair = isTurnOver && isMatch(faceUp[0], faceUp[1])

  // The page's part of a turn: leave both cards up for a moment, then end it.
  useEffect(() => {
    if (!isTurnOver) return
    const timer = setTimeout(
      () => dispatch({ type: 'endTurn' }),
      isPair ? PAIR_PAUSE : MISS_PAUSE,
    )
    return () => clearTimeout(timer)
  }, [cards, isTurnOver, isPair])

  const turns = turnsTaken(flips)
  const pairs = pairsFound(cards)
  const pairCount = cards.length / 2
  const isOver = isWon(cards)

  const newGame = (nextSize: Size) =>
    dispatch({ type: 'new', size: nextSize, cards: deal(nextSize) })

  return (
    <main className="game memory">
      <header className="game-top">
        <h1>Memory</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Turns</dt>
            <dd>{turns}</dd>
          </div>
          <div className="stat stat-pairs">
            <dt>Pairs</dt>
            <dd>
              {pairs}
              <span className="stat-of">/{pairCount}</span>
            </dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[size] ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <Board
        key={state.deal}
        cards={cards}
        size={size}
        faceUp={faceUp}
        isPair={isPair}
        summary={
          isOver
            ? `All ${count(pairCount, 'pair')} found in ${count(turns, 'turn')}.`
            : undefined
        }
        onFlip={(index) => dispatch({ type: 'flip', index })}
      >
        {isOver && (
          <div className="result">
            <h2>All pairs found!</h2>
            <p>
              {size} × {size}, {count(pairCount, 'pair')}
            </p>
            <p className="result-score">
              {count(turns, 'turn')}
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
          <button type="button" onClick={() => newGame(size)}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
