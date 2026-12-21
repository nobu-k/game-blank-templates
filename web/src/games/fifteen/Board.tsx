import { useId, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
  RefObject,
} from 'react'
import { cellOf, findGap, slideLine, tileForArrow } from './game.ts'
import type { Cell, Direction, Size, Tiles } from './types.ts'

/** Each tile has the color of the row it belongs in, so you can see where it goes. */
const ROW_COLORS = ['red', 'yellow', 'blue', 'green']

const ARROWS: Record<string, Direction> = {
  ArrowLeft: { row: 0, col: -1 },
  ArrowRight: { row: 0, col: 1 },
  ArrowUp: { row: -1, col: 0 },
  ArrowDown: { row: 1, col: 0 },
}

interface Move {
  /** The numbers on the tiles that move. */
  tiles: number[]
  /** Which way they go, or null if they jump further than one place. */
  way: string | null
}

function wayBetween(from: Cell, to: Cell): string | null {
  const rows = to.row - from.row
  const cols = to.col - from.col
  if (Math.abs(rows) + Math.abs(cols) !== 1) return null
  if (rows !== 0) return rows < 0 ? 'up' : 'down'
  return cols < 0 ? 'left' : 'right'
}

/** The tiles that are somewhere else in `after` than in `before`, nearest the gap first. */
function findMove(before: Tiles, after: Tiles, size: number): Move | null {
  const gap = findGap(before)
  const tiles = before
    .filter((tile, index) => tile !== 0 && after[index] !== tile)
    .sort((a, b) => Math.abs(before.indexOf(a) - gap) - Math.abs(before.indexOf(b) - gap))
  if (tiles.length === 0) return null
  const from = cellOf(before.indexOf(tiles[0]), size)
  const to = cellOf(after.indexOf(tiles[0]), size)
  return { tiles, way: wayBetween(from, to) }
}

function describeMove({ tiles, way }: Move, isDone: boolean): string {
  const names =
    tiles.length === 1
      ? `Tile ${tiles[0]}`
      : `Tiles ${tiles.slice(0, -1).join(', ')} and ${tiles.at(-1)}`
  const verb = isDone
    ? way ? 'slid' : 'jumped'
    : (way ? 'slide' : 'jump') + (tiles.length === 1 ? 's' : '')
  return way ? `${names} ${verb} ${way}.` : `${names} ${verb} into the gap.`
}

interface BoardProps {
  size: Size
  tiles: Tiles
  /** The tiles before the last move, if there was one. */
  previous: Tiles | null
  isOver: boolean
  onSlide: (index: number) => void
  /** The board itself, for the page to give it the focus. */
  boardRef: RefObject<HTMLDivElement | null>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  size,
  tiles,
  previous,
  isOver,
  onSlide,
  boardRef,
  children,
}: BoardProps) {
  const readoutId = useId()
  // The place under the mouse. Tiles move away under it, so what it would do
  // always follows from the current tiles.
  const [hovered, setHovered] = useState<number | null>(null)
  const [isTouch, setIsTouch] = useState(() => matchMedia('(pointer: coarse)').matches)

  const gap = findGap(tiles)
  const pointsAtTile =
    hovered !== null && hovered !== gap && hovered < tiles.length && !isOver
  const preview = pointsAtTile ? slideLine(tiles, hovered, size) : null
  const move = preview && findMove(tiles, preview, size)
  const lastMove = previous && findMove(previous, tiles, size)
  const selected = new Set(move?.tiles)

  let readout = isTouch
    ? 'Tap a tile to slide it into the gap.'
    : 'Click a tile or press an arrow key to slide it.'
  if (pointsAtTile) {
    readout = move
      ? describeMove(move, false)
      : `Tile ${tiles[hovered]} can’t reach the gap.`
  } else if (lastMove) {
    readout = describeMove(lastMove, true)
  }

  function indexFromEvent(event: MouseEvent<HTMLElement>): number | null {
    const rect = event.currentTarget.getBoundingClientRect()
    const col = Math.floor(((event.clientX - rect.left) / rect.width) * size)
    const row = Math.floor(((event.clientY - rect.top) / rect.height) * size)
    if (row < 0 || row >= size || col < 0 || col >= size) return null
    return row * size + col
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const direction = ARROWS[event.key]
    if (!direction || event.altKey || event.ctrlKey || event.metaKey) return
    event.preventDefault()
    setHovered(null)
    const index = tileForArrow(tiles, direction, size)
    if (index >= 0 && index < tiles.length) onSlide(index)
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    setIsTouch(event.pointerType === 'touch')
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType !== 'touch') setHovered(indexFromEvent(event))
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    const index = indexFromEvent(event)
    if (index !== null) onSlide(index)
  }

  // Drawn in the order of their numbers, which never changes, so that each
  // tile keeps its element and slides to its new place. A new size gets new ones.
  const numbers = Array.from({ length: size * size }, (_, number) => number)

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={selected.size > 0 ? 'board has-selection' : 'board'}
          role="application"
          aria-label="Puzzle. Press the arrow keys to slide a tile into the gap."
          aria-describedby={readoutId}
          tabIndex={0}
          style={{ '--size': size } as CSSProperties}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerLeave={() => setHovered(null)}
          onClick={handleClick}
          onKeyDown={handleKeyDown}
        >
          <div className="slots" aria-hidden="true">
            {numbers.map((number) => (
              <span key={number} />
            ))}
          </div>
          {numbers.map((number) => {
            const index = tiles.indexOf(number)
            if (index < 0 || index === gap) return null
            const { row, col } = cellOf(index, size)
            const home = cellOf((number + size * size - 1) % (size * size), size)
            const classes = ['tile', `tile-${ROW_COLORS[home.row] ?? 'red'}`]
            if (selected.has(number)) classes.push('is-selected')
            return (
              <div
                key={`${size}-${number}`}
                className={classes.join(' ')}
                style={{ transform: `translate(${col * 100}%, ${row * 100}%)` }}
              >
                <span className="tile-face">{number}</span>
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
