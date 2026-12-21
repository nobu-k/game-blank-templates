import { useEffect, useReducer, useRef, useState } from 'react'
import { Board, PieceShape } from './Board.tsx'
import './checkers.css'
import { countPieces } from './game.ts'
import {
  computerMove,
  currentMoves,
  gameReducer,
  hasPieces,
  isComputersTurn,
  isDraw,
  otherPlayer,
  startGame,
  winnerOf,
} from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { DRAW_TURNS, LEVELS, PLAYERS } from './types.ts'
import type { Board as BoardData, Level, Player, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 700

/** How long the computer waits between the hops of a jump. */
const HOP_DELAY = 450

/**
 * After how many quiet turns the line under the board starts counting down
 * to a draw.
 */
const DRAW_WARNING = DRAW_TURNS - 10

const LEVEL_NAMES: Record<Level, string> = {
  easy: 'Easy',
  medium: 'Medium',
}

const COLOR_NAMES: Record<Player, string> = {
  yellow: 'Yellow',
  blue: 'Blue',
}

const PLAYER_COUNTS: readonly Players[] = [1, 2]

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadOptions()),
  )
  const { board, turn, players, level, picked, chain, lastMove, quietTurns } =
    state
  const boardRef = useRef<HTMLDivElement>(null)
  // The board on which the computer found no move to make, if any.
  const [stuckOn, setStuckOn] = useState<BoardData | null>(null)

  useEffect(() => saveOptions({ players, level }), [players, level])

  const winner = winnerOf(state)
  const isDrawn = isDraw(state)
  const isOver = winner !== null || isDrawn
  const isComputers = isComputersTurn(state)
  const humanTurn = isOver || isComputers ? null : turn
  const moves = humanTurn === null ? [] : currentMoves(state)
  const counts = countPieces(board)

  useEffect(() => {
    if (!isComputers || isOver) return
    // Worked out at once, so that an error in a step shows on the page.
    const move = computerMove(state)
    const timer = setTimeout(
      () => {
        if (move === null) setStuckOn(board)
        else dispatch({ type: 'computer', move })
      },
      chain === null ? COMPUTER_DELAY : HOP_DELAY,
    )
    return () => clearTimeout(timer)
  }, [state, board, chain, isComputers, isOver])

  /** "You" and "The computer" with 1 player, the colors with 2. */
  const nameOf = (player: Player) =>
    players === 2
      ? COLOR_NAMES[player]
      : player === 'yellow'
        ? 'You'
        : 'The computer'

  const title =
    winner === null
      ? 'It’s a draw'
      : players === 2
        ? `${COLOR_NAMES[winner]} wins!`
        : winner === 'yellow'
          ? 'You win!'
          : 'The computer wins'

  function describeEnd(): string {
    if (winner === null) {
      return `${DRAW_TURNS} turns without a capture, with only kings moving.`
    }
    const loser = otherPlayer(winner)
    const you = players === 1 && loser === 'yellow'
    if (!hasPieces(board, loser)) {
      return you
        ? 'You have no pieces left.'
        : `${nameOf(loser)} has no pieces left.`
    }
    return you ? 'You can’t move.' : `${nameOf(loser)} can’t move.`
  }

  /** What the latest move did, such as "Blue took a yellow piece." */
  function describeNews(): string {
    if (isOver || lastMove === null) return ''
    const { player, taken, crowned } = lastMove
    const who = nameOf(player)
    const did = taken
      ? `${who} took a ${taken.player} ${taken.isKing ? 'king' : 'piece'}`
      : `${who} moved`
    return crowned ? `${did} and got a king. ` : `${did}. `
  }

  /** What to do now, or how the game ended. */
  function describePrompt(): string {
    if (isOver) {
      return `${title}${title.endsWith('!') ? '' : '.'} ${describeEnd()}`
    }
    const parts: string[] = []
    const you = players === 1
    if (isComputers) {
      parts.push(
        stuckOn === board
          ? 'The computer can’t find a move.'
          : chain !== null
            ? 'It jumps on…'
            : 'The computer is thinking…',
      )
    } else if (chain !== null) {
      parts.push(
        you
          ? 'Keep jumping with the same piece.'
          : `${nameOf(turn)} must keep jumping with the same piece.`,
      )
    } else if (moves.length === 0) {
      parts.push(you ? 'You have no move.' : `${nameOf(turn)} has no move.`)
    } else if (moves.every((move) => move.captured != null)) {
      parts.push(you ? 'You must jump.' : `${nameOf(turn)} must jump.`)
    } else if (lastMove === null) {
      parts.push(
        you ? 'You play yellow and go first.' : 'Yellow goes first.',
      )
    } else {
      parts.push(you ? 'Your turn.' : `${nameOf(turn)}’s turn.`)
    }
    if (quietTurns >= DRAW_WARNING) {
      const left = DRAW_TURNS - quietTurns
      parts.push(`A draw in ${left} turns without a capture.`)
    }
    return parts.join(' ')
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game checkers">
      <header className="game-top">
        <h1>Checkers</h1>
        <dl className="stats">
          {PLAYERS.map((player) => (
            <div
              key={player}
              className={turn === player && !isOver ? 'stat is-turn' : 'stat'}
            >
              <dt>
                <PieceShape
                  piece={{ player, isKing: false }}
                  className="stat-piece"
                />
                {players === 1 && player === 'blue'
                  ? 'Computer'
                  : nameOf(player)}
                {turn === player && !isOver && (
                  <span className="visually-hidden"> (to move)</span>
                )}
              </dt>
              <dd>{counts[player]}</dd>
            </div>
          ))}
        </dl>
      </header>

      <Board
        boardRef={boardRef}
        board={board}
        turn={humanTurn}
        moves={moves}
        picked={picked}
        chain={chain}
        lastMove={lastMove}
        isWaiting={isComputers && !isOver}
        news={describeNews()}
        prompt={describePrompt()}
        dispatch={dispatch}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>{title}</h2>
            <p>{describeEnd()}</p>
            {winner !== null && (
              <p className="result-score">
                <PieceShape
                  piece={{ player: winner, isKing: true }}
                  className="result-piece"
                />
              </p>
            )}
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
