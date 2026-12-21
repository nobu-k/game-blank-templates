import { useEffect, useReducer, useRef, useState } from 'react'
import { Board, PlayerBadge } from './Board.tsx'
import './mancala.css'
import { pitNumber, playerName, stoneCount } from './describe.ts'
import { isOver, storeOf, winner } from './game.ts'
import {
  canSow,
  computerMove,
  frameDuration,
  matchReducer,
  playablePits,
  startMatch,
  stonesIn,
} from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { LEVELS, PLAYERS } from './types.ts'
import type { GameState, Level, Player, Players } from './types.ts'

/** How long the computer seems to think, in milliseconds. */
const COMPUTER_DELAY = 600

const LEVEL_NAMES: Record<Level, string> = { easy: 'Easy', medium: 'Medium' }
const PLAYER_COUNTS: readonly Players[] = [1, 2]

/** Whether to show each stone being sown, or only the result. */
function wantsAnimation(): boolean {
  return !window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function App() {
  const [match, dispatch] = useReducer(matchReducer, null, () =>
    startMatch(loadOptions()),
  )
  const { game, players, level, lastMove, frames, frame } = match
  const boardRef = useRef<HTMLDivElement>(null)
  // The game in which the computer found no pit to sow, if any.
  const [stuckOn, setStuckOn] = useState<GameState | null>(null)

  useEffect(() => saveOptions({ players, level }), [players, level])

  const shown = frame < frames.length ? frames[frame] : null
  const isShowing = shown !== null
  const board = shown ? shown.board : game.board
  const over = isOver(game.board)
  const mover =
    isShowing && lastMove ? lastMove.player : over ? null : game.turn
  const isComputersTurn =
    players === 1 && !over && !isShowing && game.turn === 'purple'
  const humanTurn = over || isShowing || isComputersTurn ? null : game.turn

  // Shows the move one picture after the other.
  useEffect(() => {
    if (!shown) return
    const timer = setTimeout(
      () => dispatch({ type: 'tick' }),
      frameDuration(shown, lastMove?.stones ?? 1),
    )
    return () => clearTimeout(timer)
  }, [shown, lastMove])

  useEffect(() => {
    if (!isComputersTurn) return
    // Worked out at once, so that an error in a step shows on the page.
    const pit = computerMove(game.board, 'purple', level)
    const isValid = pit !== undefined && canSow(game, pit)
    const timer = setTimeout(() => {
      if (isValid) dispatch({ type: 'sow', pit, animate: wantsAnimation() })
      else setStuckOn(game)
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [game, level, isComputersTurn])

  /** The stones in a player's store, as `storeOf` finds it. */
  const scoreOf = (player: Player) => {
    const store = storeOf(player)
    return Number.isInteger(store) ? stonesIn(board, store) : 0
  }
  const score = { green: scoreOf('green'), purple: scoreOf('purple') }

  /** "You" and "The computer" with 1 player, "Green" and "Purple" with 2. */
  const nameOf = (player: Player) =>
    players === 2
      ? playerName(player)
      : player === 'green'
        ? 'You'
        : 'The computer'

  const won = over ? winner(game.board) : null
  const title =
    won !== 'green' && won !== 'purple'
      ? 'It’s a draw'
      : players === 2
        ? `${playerName(won)} wins!`
        : won === 'green'
          ? 'You win!'
          : 'The computer wins'

  function describeShown(): string {
    if (!shown || !lastMove) return ''
    const who = nameOf(lastMove.player)
    if (shown.kind === 'capture') {
      return `${who} captured ${stoneCount(lastMove.captured)}!`
    }
    if (shown.kind === 'sweep') {
      return 'One side is empty: the stones left go to their owner’s store.'
    }
    const sows = who === 'You' ? 'sow' : 'sows'
    return `${who} ${sows} ${stoneCount(lastMove.stones)} from pit ${pitNumber(lastMove.pit)}…`
  }

  function describeTurn(): string {
    if (isShowing) return describeShown()
    if (over) {
      const end = title.endsWith('!') ? '' : '.'
      return `${title}${end} ${score.green} to ${score.purple}.`
    }
    const parts: string[] = []
    if (lastMove) {
      const who = nameOf(lastMove.player)
      if (lastMove.captured > 0) {
        parts.push(`${who} captured ${stoneCount(lastMove.captured)}.`)
      }
      if (lastMove.again && lastMove.player === game.turn) {
        parts.push(
          players === 2
            ? `The last stone landed in ${who}’s store: ${who} goes again.`
            : lastMove.player === 'green'
              ? 'Your last stone landed in your store: go again.'
              : 'Its last stone landed in its store: the computer goes again.',
        )
      }
    }
    const turnName = nameOf(game.turn)
    if (isComputersTurn) {
      if (stuckOn === game) {
        parts.push(
          playablePits(game.board, 'purple').length === 0
            ? 'The computer has no pit it can sow.'
            : 'The computer can’t decide which pit to sow.',
        )
      } else if (!lastMove?.again) {
        parts.push('The computer is thinking…')
      }
      return parts.join(' ')
    }
    if (playablePits(game.board, game.turn).length === 0) {
      parts.push(
        players === 1
          ? 'You have no pit you can sow.'
          : `${turnName} has no pit they can sow.`,
      )
    } else if (!lastMove) {
      parts.push(
        players === 1
          ? 'You begin: pick a pit on your side, the bottom row.'
          : 'Green begins: pick a pit on the bottom row.',
      )
    } else if (!lastMove.again) {
      parts.push(players === 1 ? 'Your turn.' : `${turnName}’s turn.`)
    }
    return parts.join(' ')
  }

  const newGame = () => dispatch({ type: 'new' })

  return (
    <main className="game mancala">
      <header className="game-top">
        <h1>Mancala</h1>
        <dl className="stats">
          {PLAYERS.map((player) => (
            <div
              key={player}
              className={mover === player ? 'stat is-turn' : 'stat'}
            >
              <dt>
                <PlayerBadge player={player} />
                {players === 1
                  ? player === 'green'
                    ? 'You'
                    : 'Computer'
                  : playerName(player)}
                {mover === player && (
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
        board={board}
        turn={humanTurn}
        mover={mover}
        isWaiting={isComputersTurn}
        frame={shown}
        lastMove={lastMove}
        status={describeTurn()}
        onSow={(pit) =>
          dispatch({ type: 'sow', pit, animate: wantsAnimation() })
        }
      >
        {over && !isShowing && (
          <div className="result" role="status">
            <h2>{title}</h2>
            <p className="result-rule">The bigger store wins.</p>
            <p className="result-score">
              <PlayerBadge player="green" />
              <span>
                {score.green} – {score.purple}
              </span>
              <PlayerBadge player="purple" />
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
