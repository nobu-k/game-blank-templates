import { useEffect, useReducer, useRef, useState } from 'react'
import { Board, Disc } from './Board.tsx'
import './reversi.css'
import { countDiscs, legalMoves } from './game.ts'
import { computerMove, gameReducer, isLegal, startGame } from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { LEVELS, PLAYERS, SIZE } from './types.ts'
import type { Board as BoardData, Level, Player, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 700

const LEVEL_NAMES: Record<Level, string> = {
  easy: 'Easy',
  medium: 'Medium',
  hard: 'Hard',
}

const COLOR_NAMES: Record<Player, string> = {
  yellow: 'Yellow',
  purple: 'Purple',
}

const PLAYER_COUNTS: readonly Players[] = [1, 2]

function discs(amount: number): string {
  return `${amount} ${amount === 1 ? 'disc' : 'discs'}`
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadOptions()),
  )
  const { board, turn, players, level, lastMove, passed } = state
  const boardRef = useRef<HTMLDivElement>(null)
  // The board on which the computer found no move to play, if any.
  const [stuckOn, setStuckOn] = useState<BoardData | null>(null)

  useEffect(() => saveOptions({ players, level }), [players, level])

  const isOver = turn === null
  const isComputersTurn = players === 1 && turn === 'purple'
  const humanTurn = isOver || isComputersTurn ? null : turn
  const moves = humanTurn === null ? [] : legalMoves(board, humanTurn)
  const counts = countDiscs(board)
  const winner =
    counts.yellow > counts.purple
      ? 'yellow'
      : counts.purple > counts.yellow
        ? 'purple'
        : null

  useEffect(() => {
    if (!isComputersTurn) return
    // Worked out at once, so that an error in a step shows on the page.
    const move = computerMove(board, 'purple', level)
    const timer = setTimeout(() => {
      if (move == null || !isLegal(board, move, 'purple')) setStuckOn(board)
      else dispatch({ type: 'play', cell: move })
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [board, level, isComputersTurn])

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
  const how =
    counts.yellow + counts.purple === SIZE * SIZE
      ? 'The board is full.'
      : 'Neither player can move.'

  function describeTurn(): string {
    if (isOver) {
      const score = `${counts.yellow} to ${counts.purple}`
      return `${title}${title.endsWith('!') ? '' : '.'} ${score}. ${how}`
    }
    const parts: string[] = []
    if (lastMove) {
      const flipped = lastMove.flipped.length
      parts.push(`${nameOf(lastMove.player)} flipped ${discs(flipped)}.`)
    }
    if (passed) {
      parts.push(
        players === 1 && passed === 'yellow'
          ? 'You have no move and pass.'
          : `${nameOf(passed)} has no move and passes.`,
      )
    }
    if (isComputersTurn) {
      if (stuckOn !== board) parts.push('The computer is thinking…')
      else if (legalMoves(board, 'purple').length === 0) {
        parts.push('The computer has no move.')
      } else parts.push('The computer can’t decide where to play.')
    } else if (turn !== null) {
      if (moves.length === 0) {
        parts.push(
          players === 1 ? 'You have no move.' : `${nameOf(turn)} has no move.`,
        )
      } else if (lastMove === null) {
        parts.push(
          players === 1
            ? 'You play yellow and go first. The dots show where you can play.'
            : 'Yellow goes first. The dots show where you can play.',
        )
      } else {
        const again = passed ? ' again' : ''
        parts.push(
          players === 1
            ? `Your turn${again}.`
            : `${nameOf(turn)}’s turn${again}.`,
        )
      }
    }
    return parts.join(' ')
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game reversi">
      <header className="game-top">
        <h1>Reversi</h1>
        <dl className="stats">
          {PLAYERS.map((player) => (
            <div
              key={player}
              className={turn === player ? 'stat is-turn' : 'stat'}
            >
              <dt>
                <Disc player={player} className="stat-disc" />
                {players === 1 && player === 'purple'
                  ? 'Computer'
                  : nameOf(player)}
                {turn === player && (
                  <span className="visually-hidden"> (to move)</span>
                )}
              </dt>
              <dd>{counts[player]}</dd>
            </div>
          ))}
        </dl>
      </header>

      <Board
        ref={boardRef}
        board={board}
        turn={humanTurn}
        moves={moves}
        lastMove={lastMove}
        isWaiting={isComputersTurn}
        status={describeTurn()}
        onPlay={(cell) => dispatch({ type: 'play', cell })}
      >
        {isOver && (
          <div className="result" role="status">
            <h2>{title}</h2>
            <p>{how}</p>
            <p className="result-score">
              <Disc player="yellow" className="result-disc" />
              <span>
                {counts.yellow} – {counts.purple}
              </span>
              <Disc player="purple" className="result-disc" />
            </p>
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
