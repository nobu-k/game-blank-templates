import { useEffect, useReducer, useRef, useState } from 'react'
import { Board, PlayerBadge } from './Board.tsx'
import './dotsandboxes.css'
import { boxCount, playerName } from './describe.ts'
import { isDrawn, isOver, scores } from './game.ts'
import { onBoard } from './geometry.ts'
import {
  computerLine,
  lastTurn,
  matchReducer,
  startMatch,
  winnerOf,
} from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { LEVELS, SIZES } from './types.ts'
import type { GameState, Level, Player, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 500

const LEVEL_NAMES: Record<Level, string> = { easy: 'Easy', medium: 'Medium' }
const PLAYER_COUNTS: readonly Players[] = [1, 2]
const PLAYERS: readonly Player[] = ['blue', 'red']

function App() {
  const [match, dispatch] = useReducer(matchReducer, null, () =>
    startMatch(loadOptions()),
  )
  const { game, moves, players, level, size } = match
  const boardRef = useRef<HTMLDivElement>(null)
  // The game in which the computer found no line to draw, if any.
  const [stuckOn, setStuckOn] = useState<GameState | null>(null)

  useEffect(() => saveOptions({ players, level, size }), [players, level, size])

  const over = isOver(game)
  const score = scores(game.owners)
  const isComputersTurn = players === 1 && !over && game.turn === 'red'

  useEffect(() => {
    if (!isComputersTurn) return
    // Worked out at once, so that an error in a step shows on the page.
    const line = computerLine(game, level)
    const isValid =
      line !== undefined && onBoard(line, game.size) && !isDrawn(game.lines, line)
    const timer = setTimeout(() => {
      if (line && isValid) dispatch({ type: 'draw', line })
      else setStuckOn(game)
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [game, level, isComputersTurn])

  /** "You" and "The computer" with 1 player, "Blue" and "Red" with 2. */
  const nameOf = (player: Player) =>
    players === 2
      ? playerName(player)
      : player === 'blue'
        ? 'You'
        : 'The computer'

  const won = winnerOf(game)
  const title =
    won === null
      ? 'It’s a draw'
      : players === 2
        ? `${playerName(won)} wins!`
        : won === 'blue'
          ? 'You win!'
          : 'The computer wins'

  function describeTurn(): string {
    if (over) {
      const end = title.endsWith('!') ? '' : '.'
      return `${title}${end} ${score.blue} to ${score.red}.`
    }
    const turn = lastTurn(moves)
    const taken = turn.reduce((sum, move) => sum + move.taken, 0)
    const mover = turn[0]?.player
    const goesAgain = mover === game.turn

    if (isComputersTurn) {
      if (stuckOn === game) return 'The computer can’t find a line to draw.'
      return goesAgain && taken > 0
        ? `The computer took ${boxCount(taken)} and goes again…`
        : 'The computer is thinking…'
    }
    if (mover === undefined) {
      return players === 1
        ? 'You begin: draw a line between two dots.'
        : 'Blue begins: draw a line between two dots.'
    }
    if (goesAgain) {
      return players === 1
        ? `You took ${boxCount(taken)}. Draw again.`
        : `${nameOf(mover)} took ${boxCount(taken)} and goes again.`
    }
    const before = taken > 0 ? `${nameOf(mover)} took ${boxCount(taken)}. ` : ''
    return players === 1
      ? `${before}Your turn.`
      : `${before}${playerName(game.turn)}’s turn.`
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game dotsandboxes">
      <header className="game-top">
        <h1>Dots and Boxes</h1>
        <dl className="stats">
          {PLAYERS.map((player) => (
            <div
              key={player}
              className={
                !over && game.turn === player ? 'stat is-turn' : 'stat'
              }
            >
              <dt>
                <PlayerBadge player={player} />
                {players === 1
                  ? player === 'blue'
                    ? 'You'
                    : 'Computer'
                  : playerName(player)}
                {!over && game.turn === player && (
                  <span className="visually-hidden"> (to play)</span>
                )}
              </dt>
              <dd>{score[player]}</dd>
            </div>
          ))}
        </dl>
      </header>

      <Board
        ref={boardRef}
        game={game}
        moves={moves}
        next={over || isComputersTurn ? null : game.turn}
        isWaiting={isComputersTurn}
        status={describeTurn()}
        onDraw={(line) => dispatch({ type: 'draw', line })}
      >
        {over && (
          <div className="result" role="status">
            <h2>{title}</h2>
            <p className="result-score">
              {score.blue} to {score.red}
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
        <fieldset className="segmented players">
          <legend>Players</legend>
          {PLAYER_COUNTS.map((count) => (
            <label key={count}>
              <input
                type="radio"
                name="players"
                checked={count === players}
                onChange={() =>
                  dispatch({ type: 'options', options: { players: count } })
                }
              />
              <span>{count}</span>
            </label>
          ))}
        </fieldset>
        <fieldset className="segmented level" disabled={players === 2}>
          <legend>Level</legend>
          {LEVELS.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="level"
                checked={each === level}
                onChange={() =>
                  dispatch({ type: 'options', options: { level: each } })
                }
              />
              <span>{LEVEL_NAMES[each]}</span>
            </label>
          ))}
        </fieldset>
        <fieldset className="segmented size">
          <legend>Boxes</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="size"
                aria-label={`${each} by ${each}`}
                checked={each === size}
                onChange={() =>
                  dispatch({ type: 'options', options: { size: each } })
                }
              />
              <span>
                {each}×{each}
              </span>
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
