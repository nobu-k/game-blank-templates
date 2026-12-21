import { useEffect, useReducer, useRef, useState } from 'react'
import { Board } from './Board.tsx'
import './tictactoe.css'
import { lineName, squareName } from './describe.ts'
import { emptySquares, isFull, nextMark, winner } from './game.ts'
import {
  computerMove,
  gameReducer,
  litLines,
  opponentOf,
  startGame,
} from './gameState.ts'
import { loadOptions, loadTally, saveOptions, saveTally } from './saved.ts'
import { LEVELS } from './types.ts'
import type { Board as BoardData, Level, Mark, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 450

const LEVEL_NAMES: Record<Level, string> = {
  easy: 'Easy',
  medium: 'Medium',
  hard: 'Hard',
}

const PLAYER_COUNTS: readonly Players[] = [1, 2]

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadOptions(), loadTally()),
  )
  const { board, players, level, lastMove, tally } = state
  const boardRef = useRef<HTMLDivElement>(null)
  // The board on which the computer found no square to play, if any.
  const [stuckOn, setStuckOn] = useState<BoardData | null>(null)

  useEffect(() => saveTally(tally), [tally])
  useEffect(() => saveOptions({ players, level }), [players, level])

  const won = winner(board)
  const isDraw = won === null && isFull(board)
  const isOver = won !== null || isDraw
  const turn = nextMark(board)
  const isComputersTurn = players === 1 && !isOver && turn === 'O'
  const lines = litLines(board)
  const score = tally[opponentOf(state)]

  useEffect(() => {
    if (!isComputersTurn) return
    // Worked out at once, so that an error in a step shows on the page.
    const square = computerMove(board, level)
    const timer = setTimeout(() => {
      if (square === -1) setStuckOn(board)
      else dispatch({ type: 'place', square })
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [board, level, isComputersTurn])

  /** "You" and "the computer" with 1 player, "X" and "O" with 2. */
  const nameOf = (mark: Mark) =>
    players === 2 ? mark : mark === 'X' ? 'You' : 'The computer'

  const title =
    won === null
      ? 'It’s a draw'
      : players === 2
        ? `${won} wins!`
        : won === 'X'
          ? 'You win!'
          : 'The computer wins'
  const how =
    won !== null && lines.length > 0
      ? `Three ${lineName(lines[0])}.`
      : 'Nobody got three in a row.'

  function describeTurn(): string {
    if (isOver) return `${title}${title.endsWith('!') ? '' : '.'} ${how}`
    if (isComputersTurn) {
      if (stuckOn !== board) return 'The computer is thinking…'
      return emptySquares(board).length === 0
        ? 'The computer can’t find a free square.'
        : 'The computer can’t decide where to play.'
    }
    const mark = lastMove === null ? null : board[lastMove]
    if (lastMove === null || mark === null) {
      return players === 1 ? 'You play X. Pick a square.' : 'X begins.'
    }
    const last = `${nameOf(mark)} took the ${squareName(lastMove)}.`
    return players === 1 ? last : `${last} ${turn}’s turn.`
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game tictactoe">
      <header className="game-top">
        <h1>Tic-Tac-Toe</h1>
        <dl className="stats">
          <div className="stat">
            <dt>{players === 1 ? 'Wins' : 'X wins'}</dt>
            <dd>{score.X}</dd>
          </div>
          <div className="stat">
            <dt>{players === 1 ? 'Losses' : 'O wins'}</dt>
            <dd>{score.O}</dd>
          </div>
          <div className="stat">
            <dt>Draws</dt>
            <dd>{score.draws}</dd>
          </div>
        </dl>
      </header>

      <Board
        ref={boardRef}
        board={board}
        lit={new Set(lines.flat())}
        next={isOver || isComputersTurn ? null : turn}
        hasWinner={won !== null}
        isWaiting={isComputersTurn}
        status={describeTurn()}
        onPlace={(square) => dispatch({ type: 'place', square })}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>{title}</h2>
            <p>{how}</p>
            <button
              type="button"
              className="primary"
              onClick={() => {
                newGame()
                boardRef.current?.focus()
              }}
            >
              Play again
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Players</legend>
          {PLAYER_COUNTS.map((count) => (
            <label key={count}>
              <input
                type="radio"
                name="players"
                checked={count === players}
                onChange={() => dispatch({ type: 'players', players: count })}
              />
              <span>{count}</span>
            </label>
          ))}
        </fieldset>
        <fieldset className="segmented" disabled={players === 2}>
          <legend>Level</legend>
          {LEVELS.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="level"
                checked={each === level}
                onChange={() => dispatch({ type: 'level', level: each })}
              />
              <span>{LEVEL_NAMES[each]}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button type="button" onClick={newGame}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
