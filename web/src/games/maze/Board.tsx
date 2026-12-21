import { memo, useId, useRef, useState } from 'react'
import type { CSSProperties, PointerEvent, ReactNode, Ref } from 'react'
import { canStep, directionTo } from './game.ts'
import { isOnMaze } from './gameState.ts'
import type {
  Bump,
  Carving,
  Cell,
  Direction,
  Maze,
  Visited,
} from './types.ts'

/** Room around the squares for the outer walls, in squares. */
const PAD = 0.12

/** How thick the walls are, in squares: thinner on bigger squares. */
const wallWidth = (squares: number) => Math.min(0.13, 0.04 + squares * 0.0045)

/** Where each arrow of an opening points, as a turn from pointing right. */
const TURNS: Record<Direction, number> = {
  up: -90,
  right: 0,
  down: 90,
  left: 180,
}

/** From the middle of a square to the middle of its side in each direction. */
const SIDES: Record<Direction, Cell> = {
  up: { col: 0, row: -0.5 },
  right: { col: 0.5, row: 0 },
  down: { col: 0, row: 0.5 },
  left: { col: -0.5, row: 0 },
}

const squarePath = ({ col, row }: Cell, inset = 0) =>
  `M${col + inset} ${row + inset}h${1 - 2 * inset}v${1 - 2 * inset}h${2 * inset - 1}z`

function squaresPath(grid: Visited, isWanted: boolean): string {
  return grid
    .flatMap((squares, row) =>
      squares.map((isSet, col) =>
        isSet === isWanted ? squarePath({ col, row }) : '',
      ),
    )
    .join('')
}

/** Every wall as a line. A wall two squares share is drawn twice, on top of itself. */
function wallsPath(maze: Maze): string {
  const lines: string[] = []
  maze.forEach((squares, row) =>
    squares.forEach((walls, col) => {
      if (walls.up) lines.push(`M${col} ${row}h1`)
      if (walls.right) lines.push(`M${col + 1} ${row}v1`)
      if (walls.down) lines.push(`M${col} ${row + 1}h1`)
      if (walls.left) lines.push(`M${col} ${row}v1`)
    }),
  )
  return lines.join('')
}

const middle = ({ col, row }: Cell) => `${col + 0.5},${row + 0.5}`

interface BoardProps {
  /** How many squares wide and high the maze is. */
  squares: number
  maze: Maze
  /** The carving of a new maze, while it's shown. */
  carving: Carving | null
  player: Cell
  trail: Visited
  /** The way to the exit, when Show way is on. */
  way: readonly Cell[]
  /** The sides of your square that lead to a square you haven't been to. */
  openings: readonly Direction[]
  bump: Bump | null
  isOver: boolean
  /** What is going on, in words, under the board. */
  readout: string
  onStep: (direction: Direction) => void
  onWalkTo: (cell: Cell) => void
  onSkip: () => void
  boardRef: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

interface Drag {
  id: number
  x: number
  y: number
  moved: boolean
}

/** Draws the maze, and turns clicks, taps and swipes into steps. */
export const Board = memo(function Board({
  squares,
  maze,
  carving,
  player,
  trail,
  way,
  openings,
  bump,
  isOver,
  readout,
  onStep,
  onWalkTo,
  onSkip,
  boardRef,
  children,
}: BoardProps) {
  const readoutId = useId()
  const drag = useRef<Drag | null>(null)
  const [hovered, setHovered] = useState<Cell | null>(null)

  const shown = carving?.maze ?? maze
  const exit = { col: squares - 1, row: squares - 1 }
  const digger = carving?.stack.at(-1)

  // The square under the mouse, if a click there takes you one step.
  const hoverDirection =
    hovered && !carving && !isOver ? directionTo(player, hovered) : undefined
  const canWalkThere =
    hoverDirection !== undefined &&
    (!isOnMaze(maze, player) || canStep(maze, player, hoverDirection))

  function cellAt(event: PointerEvent<HTMLElement>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    const scale = (squares + 2 * PAD) / rect.width
    return {
      col: Math.floor((event.clientX - rect.left) * scale - PAD),
      row: Math.floor((event.clientY - rect.top) * scale - PAD),
    }
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    if (event.button !== 0) return
    // A touch during the carving only skips it.
    drag.current = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      moved: carving !== null,
    }
    if (carving) onSkip()
    event.currentTarget.setPointerCapture?.(event.pointerId)
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const start = drag.current
    if (!start || start.id !== event.pointerId) {
      if (event.pointerType !== 'touch') setHovered(cellAt(event))
      return
    }
    // One step for about every square the finger moves.
    const rect = event.currentTarget.getBoundingClientRect()
    const reach = Math.min(44, Math.max(14, (rect.width / squares) * 0.75))
    const dx = event.clientX - start.x
    const dy = event.clientY - start.y
    const isSideways = Math.abs(dx) >= Math.abs(dy)
    const distance = isSideways ? dx : dy
    const count = Math.min(3, Math.floor(Math.abs(distance) / reach))
    if (count === 0) return
    const direction: Direction = isSideways
      ? distance > 0
        ? 'right'
        : 'left'
      : distance > 0
        ? 'down'
        : 'up'
    for (let i = 0; i < count; i++) onStep(direction)
    // Measure on from here, so a long swipe keeps walking.
    const walked = Math.sign(distance) * count * reach
    drag.current = {
      ...start,
      x: isSideways ? start.x + walked : event.clientX,
      y: isSideways ? event.clientY : start.y + walked,
      moved: true,
    }
  }

  function handlePointerUp(event: PointerEvent<HTMLElement>) {
    const start = drag.current
    drag.current = null
    if (start?.id === event.pointerId && !start.moved) onWalkTo(cellAt(event))
  }

  const classes = ['board']
  if (canWalkThere) classes.push('can-walk')
  if (carving) classes.push('is-carving')

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={classes.join(' ')}
          role="application"
          aria-label="Maze. Walk with the arrow keys or W A S D."
          aria-describedby={readoutId}
          tabIndex={0}
          style={{ '--wall': wallWidth(squares) } as CSSProperties}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={() => {
            drag.current = null
          }}
          onPointerLeave={() => setHovered(null)}
        >
          <svg
            viewBox={`${-PAD} ${-PAD} ${squares + 2 * PAD} ${squares + 2 * PAD}`}
            aria-hidden="true"
          >
            {carving ? (
              <>
                <path className="rock" d={squaresPath(carving.carved, false)} />
                <polyline
                  className="dig-path"
                  points={carving.stack.map(middle).join(' ')}
                />
              </>
            ) : (
              <path className="trail" d={squaresPath(trail, true)} />
            )}

            <g
              className="exit"
              transform={`translate(${exit.col} ${exit.row})`}
            >
              <rect x="0.14" y="0.14" width="0.72" height="0.72" rx="0.14" />
              <path
                className="flag"
                d="M0.36 0.27h0.07v0.48h-0.07z M0.43 0.27l0.29 0.12-0.29 0.12z"
              />
            </g>

            {way.length > 0 && (
              <polyline className="way" points={way.map(middle).join(' ')} />
            )}

            <path className="walls" d={wallsPath(shown)} />

            {canWalkThere && hovered && (
              <path className="hover" d={squarePath(hovered, 0.1)} />
            )}

            {openings.map((direction) => {
              // Just past the side, in the square it leads to
              const x = player.col + 0.5 + SIDES[direction].col * 1.36
              const y = player.row + 0.5 + SIDES[direction].row * 1.36
              return (
                <path
                  key={direction}
                  className="opening"
                  d="M-0.07 -0.11L0.05 0L-0.07 0.11"
                  transform={`translate(${x} ${y}) rotate(${TURNS[direction]})`}
                />
              )
            })}

            {digger ? (
              <rect
                className="digger"
                x={digger.col + 0.5 - 0.2}
                y={digger.row + 0.5 - 0.2}
                width="0.4"
                height="0.4"
                rx="0.06"
                transform={`rotate(45 ${digger.col + 0.5} ${digger.row + 0.5})`}
              />
            ) : (
              <g
                className="player"
                style={{
                  transform: `translate(${player.col + 0.5}px, ${player.row + 0.5}px)`,
                }}
              >
                <g
                  key={bump?.count}
                  className={
                    bump?.direction
                      ? `marker nudge-${bump.direction}`
                      : 'marker'
                  }
                >
                  <circle r="0.3" />
                  <circle className="shine" cx="-0.09" cy="-0.09" r="0.08" />
                </g>
              </g>
            )}
          </svg>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
})
