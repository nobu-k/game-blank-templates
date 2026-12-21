import { useEffect, useReducer, useRef, useState } from 'react'
import { Board, DiscShape } from './Board.tsx'
import './fourinarow.css'
import { lineName } from './describe.ts'
import { isFull, nextDisc, validColumns, winner } from './game.ts'
import {
  cellNumber,
  computerMove,
  gameReducer,
  litCells,
  opponentOf,
  startGame,
} from './gameState.ts'
import { loadOptions, loadTally, saveOptions, saveTally } from './saved.ts'
import { LEVELS } from './types.ts'
import type { Board as BoardData, Disc, Level, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 500

const LEVEL_NAMES: Record<Level, string> = {
  easy: 'Easy',
  medium: 'Medium',
  hard: 'Hard',
}

const DISC_NAMES: Record<Disc, string> = { red: 'Red', yellow: 'Yellow' }

const PLAYER_COUNTS: readonly Players[] = [1, 2]

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadOptions(), loadTally()),
  )
  const { board, players, level, lastMove, tally } = state
  const boardRef = useRef<HTMLDivElement>(null)
  // The board on which the computer found no column to play, if any.
  const [stuckOn, setStuckOn] = useState<BoardData | null>(null)

  useEffect(() => saveTally(tally), [tally])
  useEffect(() => saveOptions({ players, level }), [players, level])

  const won = winner(board)
  const isDraw = won === null && isFull(board)
  const isOver = won !== null || isDraw
  const turn = nextDisc(board)
  const isComputersTurn = players === 1 && !isOver && turn === 'yellow'
  // The four that won, or before that any four in a row: in learning mode,
  // they light up a step before they win.
  const winningCells = Array.isArray(won?.cells) ? won.cells : []
  const lit =
    won === null ? litCells(board) : new Set(winningCells.map(cellNumber))
  const score = tally[opponentOf(state)]

  useEffect(() => {
    if (!isComputersTurn) return
    // Worked out at once, so that an error in a step shows on the page.
    const col = computerMove(board, level)
    const timer = setTimeout(() => {
      if (col === -1) setStuckOn(board)
      else dispatch({ type: 'drop', col })
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [board, level, isComputersTurn])

  /** "You" and "the computer" with 1 player, "Red" and "Yellow" with 2. */
  const nameOf = (disc: Disc) =>
    players === 2 ? DISC_NAMES[disc] : disc === 'red' ? 'You' : 'The computer'

  const title =
    won === null
      ? 'It’s a draw'
      : players === 2
        ? `${DISC_NAMES[won.disc]} wins!`
        : won.disc === 'red'
          ? 'You win!'
          : 'The computer wins'
  const how =
    won === null
      ? 'Nobody got four in a row.'
      : `Four ${lineName(winningCells)}.`

  function describeTurn(): string {
    if (isOver) return `${title}${title.endsWith('!') ? '' : '.'} ${how}`
    if (isComputersTurn) {
      if (stuckOn !== board) return 'The computer is thinking…'
      return validColumns(board).length === 0
        ? 'The computer can’t find a free column.'
        : 'The computer can’t decide where to play.'
    }
    if (lastMove === null) {
      return players === 1
        ? 'You play red, the round discs. Pick a column.'
        : 'Red begins, with round discs. Yellow plays the square ones.'
    }
    const who = nameOf(lastMove.disc)
    const last = `${who} dropped a disc into column ${lastMove.col + 1}.`
    return players === 1 ? last : `${last} ${DISC_NAMES[turn]}’s turn.`
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game fourinarow">
      <header className="game-top">
        <h1>Four in a Row</h1>
        <dl className="stats">
          <div className="stat">
            <dt>
              <DiscShape disc="red" />
              {players === 1 ? 'Wins' : 'Red wins'}
            </dt>
            <dd>{score.red}</dd>
          </div>
          <div className="stat">
            <dt>
              <DiscShape disc="yellow" />
              {players === 1 ? 'Losses' : 'Yellow wins'}
            </dt>
            <dd>{score.yellow}</dd>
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
        lit={lit}
        next={isOver || isComputersTurn ? null : turn}
        hasWinner={won !== null}
        isWaiting={isComputersTurn}
        status={describeTurn()}
        onDrop={(col) => dispatch({ type: 'drop', col })}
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
