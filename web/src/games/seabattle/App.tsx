import { useEffect, useId, useReducer, useRef, useState } from 'react'
import './seabattle.css'
import { Roster } from './Roster.tsx'
import { Sea } from './Sea.tsx'
import type { DrawnShip, DrawnShot, SeaCursor, Source } from './Sea.tsx'
import { cellName, nameOf, shipName, shipWithLength } from './describe.ts'
import { hasCell, isSunk, shipAt, shipCells, shipsLeft } from './game.ts'
import {
  computerTarget,
  gameReducer,
  isFleetComplete,
  isOnGrid,
  nextShip,
  placementProblem,
  shotResult,
  startGame,
  whoseTurn,
  winnerOf,
} from './gameState.ts'
import { newSeed } from './random.ts'
import { loadLevel, loadTally, saveLevel, saveTally } from './saved.ts'
import { FLEET, LEVELS } from './types.ts'
import type { Cell, Fleet, Level } from './types.ts'

/** How long the computer seems to aim, in milliseconds. */
const COMPUTER_DELAY = 650

const LEVEL_NAMES: Record<Level, string> = { easy: 'Easy', hard: 'Hard' }

interface Cursor {
  side: 'own' | 'target'
  cell: Cell
  source: Source
  /** How many ships you had placed when the cursor got here. */
  placed: number
}

const sameCell = (a: Cell, b: Cell) => a.col === b.col && a.row === b.row

/** Every shot at a fleet, with what it found. */
function drawShots(fleet: Fleet, shots: readonly Cell[]): DrawnShot[] {
  return shots.map((cell) => ({ cell, result: shotResult(fleet, shots, cell) }))
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadLevel(), loadTally(), newSeed()),
  )
  const {
    level,
    tally,
    phase,
    direction,
    playerFleet,
    computerFleet,
    playerShots,
    computerShots,
  } = state
  const readoutId = useId()
  const ownRef = useRef<HTMLDivElement>(null)
  const targetRef = useRef<HTMLDivElement>(null)
  const [cursor, setCursor] = useState<Cursor | null>(null)
  // The shots after which the computer found no square to fire at, if any.
  const [stuckOn, setStuckOn] = useState<readonly Cell[] | null>(null)

  useEffect(() => saveTally(tally), [tally])
  useEffect(() => saveLevel(level), [level])

  const isPlacing = phase === 'placing'
  const winner = winnerOf(state)
  const turn = whoseTurn(state)
  const score = tally[level]

  useEffect(() => {
    if (turn !== 'computer') return
    // Worked out at once, so that an error in a step shows on the page.
    const cell = computerTarget(playerFleet, computerShots, level)
    const timer = setTimeout(() => {
      if (!cell || !isOnGrid(cell)) setStuckOn(computerShots)
      else dispatch({ type: 'computer', cell })
    }, COMPUTER_DELAY)
    return () => clearTimeout(timer)
  }, [turn, playerFleet, computerShots, level])

  // Your grid while you place your fleet, the computer's grid in battle.
  const activeSide = isPlacing ? 'own' : turn === 'player' ? 'target' : null
  // Once a ship is placed, the next one shows up where the mouse or finger
  // goes next, not on top of it. The keyboard cursor stays.
  const isStale =
    cursor !== null &&
    cursor.source !== 'keyboard' &&
    cursor.placed !== playerFleet.length
  const pointed = cursor?.side === activeSide && !isStale ? cursor : null

  // The ship you'd place where you point, and what's wrong with it.
  const ghost = pointed && isPlacing ? nextShip(state, pointed.cell) : undefined
  const problem = ghost ? placementProblem(ghost, playerFleet) : null

  const ownShips: DrawnShip[] = playerFleet.map((ship, index) => ({
    key: `ship${index}`,
    cells: shipCells(ship),
    look: !isPlacing && isSunk(ship, computerShots) ? 'sunk' : 'afloat',
  }))
  if (ghost) {
    ownShips.push({
      key: 'ghost',
      cells: shipCells(ghost),
      look: problem === null ? 'ghost' : 'blocked',
    })
  }

  const targetShips: DrawnShip[] = isPlacing
    ? []
    : computerFleet.flatMap((ship, index) => {
        const look = isSunk(ship, playerShots)
          ? 'sunk'
          : winner !== null
            ? 'revealed'
            : null
        return look === null
          ? []
          : [{ key: `ship${index}`, cells: shipCells(ship), look }]
      })

  const isTaken =
    pointed?.side === 'target' && hasCell(playerShots, pointed.cell)

  let ownCursor: SeaCursor | null = null
  let targetCursor: SeaCursor | null = null
  if (pointed?.side === 'own' && pointed.source !== 'mouse') {
    ownCursor = { cell: pointed.cell, look: 'anchor' }
  }
  if (pointed?.side === 'target') {
    targetCursor = { cell: pointed.cell, look: isTaken ? 'taken' : 'aim' }
  }

  function describePlayerShot(): string {
    const cell = playerShots.at(-1)
    if (!cell) return ''
    const where = cellName(cell)
    const result = shotResult(computerFleet, playerShots, cell)
    if (result === 'miss') return `You fired at ${where}: a miss.`
    if (result === 'hit') return `You fired at ${where}: a hit!`
    const ship = shipAt(computerFleet, cell)
    return `You fired at ${where} and sank their ${ship ? nameOf(computerFleet, ship) : 'ship'}!`
  }

  function describeComputerShot(): string {
    const cell = computerShots.at(-1)
    if (!cell) return ''
    const where = cellName(cell)
    const result = shotResult(playerFleet, computerShots, cell)
    if (result === 'miss') return `The computer fired at ${where} and missed.`
    const ship = shipAt(playerFleet, cell)
    const name = ship ? nameOf(playerFleet, ship) : 'ship'
    return result === 'hit'
      ? `The computer hit your ${name} at ${where}.`
      : `The computer sank your ${name} at ${where}.`
  }

  function describePlacing(): string {
    const index = playerFleet.length
    const name = shipName(index)
    if (ghost && pointed) {
      const where = cellName(pointed.cell)
      if (problem === 'off the grid') {
        return `The ${name} doesn’t fit there: it would stick out of the grid.`
      }
      if (problem === 'touching') {
        return `The ${name} can’t go there: ships can’t touch, not even at a corner.`
      }
      if (pointed.source === 'touch') {
        return `Tap ${where} again to place your ${name} there.`
      }
      if (pointed.source === 'keyboard') {
        return `${where}: press Enter to place your ${name} here, or R to turn it.`
      }
    }
    if (index < FLEET.length) {
      const end = direction === 'across' ? 'left' : 'top'
      return `Place your ${shipWithLength(index)}: pick the square for its ${end} end.`
    }
    return 'Your fleet is ready. Start the battle, or change it with Random or Undo.'
  }

  function describeBattle(): string {
    if (winner === 'player') {
      return `${describePlayerShot()} That was their last ship.`
    }
    if (winner === 'computer') {
      return `${describeComputerShot()} That was your last ship.`
    }
    if (playerShots.length === 0) {
      return 'The battle is on! Fire at the enemy waters: click a square, or use the arrow keys and Enter.'
    }
    const parts: string[] = []
    const lastShot = playerShots.at(-1)
    if (isTaken && pointed && !(lastShot && sameCell(lastShot, pointed.cell))) {
      parts.push(`You fired at ${cellName(pointed.cell)} before.`)
    } else if (pointed?.source === 'keyboard') {
      parts.push(`Aiming at ${cellName(pointed.cell)}.`)
    }
    parts.push(describePlayerShot())
    if (turn === 'computer') {
      parts.push(
        stuckOn === computerShots
          ? 'The computer can’t find a square to fire at.'
          : 'The computer is aiming…',
      )
    } else {
      parts.push(describeComputerShot())
    }
    return parts.join(' ')
  }

  function pickOwn(cell: Cell, source: Source) {
    const isConfirming =
      pointed !== null && pointed.side === 'own' && sameCell(pointed.cell, cell)
    if (source === 'touch' && !isConfirming) {
      setCursor({ side: 'own', cell, source, placed: playerFleet.length })
    } else {
      dispatch({ type: 'place', cell })
    }
  }

  function pickTarget(cell: Cell, source: Source) {
    dispatch({ type: 'fire', cell })
    setCursor(
      source === 'keyboard'
        ? { side: 'target', cell, source, placed: playerFleet.length }
        : null,
    )
  }

  function point(side: Cursor['side']) {
    return (cell: Cell | null, source: Source) => {
      const placed = playerFleet.length
      setCursor((current) => {
        if (cell === null) return null
        const isSame =
          current?.side === side &&
          current.source === source &&
          current.placed === placed &&
          sameCell(current.cell, cell)
        return isSame ? current : { side, cell, source, placed }
      })
    }
  }

  const newGame = () => {
    dispatch({ type: 'new', seed: newSeed() })
    setCursor(null)
    ownRef.current?.focus()
  }

  const startBattle = () => {
    dispatch({ type: 'start' })
    setCursor(null)
  }

  // On small screens the enemy's grid only shows once the battle starts, so
  // it gets the focus after that render.
  useEffect(() => {
    if (phase === 'battle') targetRef.current?.focus()
  }, [phase])

  const turnShip = () => dispatch({ type: 'turn' })
  const isComplete = isFleetComplete(playerFleet)

  const classes = ['game', 'seabattle', isPlacing ? 'is-placing' : 'is-battle']

  return (
    <main className={classes.join(' ')}>
      <header className="game-top">
        <h1>Sea Battle</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Their ships</dt>
            <dd>{shipsLeft(computerFleet, playerShots)}</dd>
          </div>
          <div className="stat">
            <dt>Your ships</dt>
            <dd>{shipsLeft(playerFleet, computerShots)}</dd>
          </div>
          <div className="stat">
            <dt>Wins</dt>
            <dd>{score.wins}</dd>
          </div>
          <div className="stat">
            <dt>Losses</dt>
            <dd>{score.losses}</dd>
          </div>
        </dl>
      </header>

      <div className="seas">
        <Sea
          ref={ownRef}
          side="own"
          title="Your fleet"
          roster={
            <Roster
              label="Your ships"
              fleet={playerFleet}
              shots={computerShots}
              isPlacing={isPlacing}
            />
          }
          ships={ownShips}
          shots={drawShots(playerFleet, computerShots)}
          lastShot={computerShots.at(-1)}
          cursor={ownCursor}
          isActive={activeSide === 'own'}
          label="Your grid. Move with the arrow keys, press Enter to place a ship and R to turn it."
          describedBy={readoutId}
          onPoint={point('own')}
          onPick={pickOwn}
          onTurn={turnShip}
        />
        <Sea
          ref={targetRef}
          side="target"
          title="Enemy waters"
          roster={
            <Roster
              label="Their ships"
              fleet={computerFleet}
              shots={playerShots}
              isPlacing={false}
            />
          }
          ships={targetShips}
          shots={drawShots(computerFleet, playerShots)}
          lastShot={playerShots.at(-1)}
          cursor={targetCursor}
          isActive={activeSide === 'target'}
          isWaiting={turn === 'computer'}
          label="The enemy's grid. Aim with the arrow keys and press Enter to fire."
          describedBy={readoutId}
          onPoint={point('target')}
          onPick={pickTarget}
        >
          {isPlacing && (
            <p className="sea-note">
              The enemy fleet hides here. Place your ships, then start the
              battle.
            </p>
          )}
          {winner !== null && (
            <div className="result" role="status">
              <h2>{winner === 'player' ? 'You win!' : 'The computer wins'}</h2>
              <p>
                {winner === 'player'
                  ? `You sank the enemy fleet with ${playerShots.length} shots.`
                  : `It sank your fleet with ${computerShots.length} shots.`}
              </p>
              <button type="button" className="primary" onClick={newGame}>
                Play again
              </button>
            </div>
          )}
        </Sea>
        <p className="readout" id={readoutId} role="status">
          {isPlacing ? describePlacing() : describeBattle()}
        </p>
      </div>

      <div className="controls">
        <fieldset className="segmented" disabled={turn !== null}>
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
          {isPlacing ? (
            <>
              <button
                type="button"
                onClick={turnShip}
                disabled={isComplete}
                aria-keyshortcuts="R"
              >
                Turn
              </button>
              <button
                type="button"
                onClick={() => dispatch({ type: 'random', seed: newSeed() })}
              >
                Random
              </button>
              <button
                type="button"
                onClick={() => dispatch({ type: 'undo' })}
                disabled={playerFleet.length === 0}
              >
                Undo
              </button>
              <button
                type="button"
                className="primary"
                onClick={startBattle}
                disabled={!isComplete}
              >
                Start battle
              </button>
            </>
          ) : (
            <button type="button" onClick={newGame}>
              New game
            </button>
          )}
        </div>
      </div>
    </main>
  )
}

export default App
