import { useId, useMemo, useRef, useState } from 'react'
import type { KeyboardEvent, MouseEvent, PointerEvent, ReactNode } from 'react'
import {
  clampCell,
  groupAt,
  groupScore,
  isRemovable,
  tileAt,
} from './game.ts'
import { COLS, ROWS } from './types.ts'
import type { Board as BoardData, Cell, Tile } from './types.ts'

/** Each color also has its own symbol, so color is never the only cue. */
const TILE_STYLES = [
  { name: 'red', symbol: 'M12 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 0 0 0-13z' },
  { name: 'yellow', symbol: 'M12 4 20 12 12 20 4 12z' },
  { name: 'blue', symbol: 'M6 6h12v12H6z' },
  { name: 'green', symbol: 'M12 5 20 18.5H4z' },
  { name: 'purple', symbol: 'M9.5 4.5h5v5h5v5h-5v5h-5v-5h-5v-5h5z' },
]

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: 1 },
  ArrowDown: { col: 0, row: -1 },
}

interface Cursor {
  cell: Cell
  source: 'mouse' | 'touch' | 'keyboard'
}

interface PlacedTile extends Cell {
  tile: Tile
  isGone: boolean
}

/**
 * Places every tile the game started with. Removed tiles stay in the list at
 * the spot where they were last seen, so they can fade out there and come back
 * on undo.
 */
function placeTiles(history: readonly BoardData[]): PlacedTile[] {
  const placed = new Map<number, PlacedTile>()
  history.forEach((board, turn) => {
    const isGone = turn < history.length - 1
    board.forEach((column, col) =>
      column.forEach((tile, row) =>
        placed.set(tile.id, { tile, col, row, isGone }),
      ),
    )
  })
  return [...placed.values()]
}

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

function describeGroup(group: readonly Tile[], isTouch: boolean): string {
  if (group.length === 0) return 'Pick two or more matching tiles that touch.'
  const { name } = TILE_STYLES[group[0].color]
  if (!isRemovable(group)) return `A single ${name} tile can’t be removed.`
  const points = groupScore(group.length)
  const summary = `${count(group.length, `${name} tile`)}, ${count(points, 'point')}`
  return isTouch ? `${summary}. Tap to remove.` : summary
}

interface BoardProps {
  /** Every board of this game so far; the last one is in play. */
  history: readonly BoardData[]
  onRemove: (cell: Cell) => void
  onUndo: () => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({ history, onRemove, onUndo, children }: BoardProps) {
  const board = history[history.length - 1]
  const readoutId = useId()
  const lastPointerType = useRef('mouse')
  const [cursor, setCursor] = useState<Cursor | null>(null)

  const tiles = useMemo(() => placeTiles(history), [history])

  // Tiles move under the cursor, so what it selects always follows from the
  // current board. A keyboard cursor must never be stranded on an empty cell.
  const cell =
    cursor?.source === 'keyboard' ? clampCell(board, cursor.cell) : cursor?.cell
  const group = cell ? groupAt(board, cell) : []
  const selected = new Set(isRemovable(group) ? group : [])
  const focusedTile =
    cell && cursor?.source === 'keyboard' ? tileAt(board, cell) : undefined

  function cellFromEvent(event: MouseEvent<HTMLElement>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    return {
      col: Math.floor(((event.clientX - rect.left) / rect.width) * COLS),
      row: Math.floor(((rect.bottom - event.clientY) / rect.height) * ROWS),
    }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'touch') return
    const next = cellFromEvent(event)
    setCursor((current) =>
      current?.source === 'mouse' &&
      current.cell.col === next.col &&
      current.cell.row === next.row
        ? current
        : { cell: next, source: 'mouse' },
    )
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    if (event.pointerType !== 'touch') setCursor(null)
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    const clicked = cellFromEvent(event)
    if (lastPointerType.current !== 'touch') {
      onRemove(clicked)
      return
    }
    // Fingers can't hover: the first tap previews a group, the second removes it.
    const tile = tileAt(board, clicked)
    if (tile && selected.has(tile)) {
      onRemove(clicked)
      setCursor(null)
    } else {
      setCursor({ cell: clicked, source: 'touch' })
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      const from = cell && clampCell(board, cell)
      const to = from
        ? { col: from.col + arrow.col, row: from.row + arrow.row }
        : { col: 0, row: 0 }
      setCursor({ cell: clampCell(board, to), source: 'keyboard' })
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cell) onRemove(cell)
    } else if (event.key === 'z' && (event.ctrlKey || event.metaKey)) {
      onUndo()
    } else {
      return
    }
    event.preventDefault()
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          className={selected.size > 0 ? 'board has-selection' : 'board'}
          role="application"
          aria-label="Game board. Move with the arrow keys and press Enter to remove a group."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={(event) => {
            lastPointerType.current = event.pointerType
          }}
          onPointerMove={handlePointerMove}
          onPointerLeave={handlePointerLeave}
          onClick={handleClick}
          onKeyDown={handleKeyDown}
        >
          {tiles.map(({ tile, col, row, isGone }) => {
            const classes = ['tile', `tile-${TILE_STYLES[tile.color].name}`]
            if (isGone) classes.push('is-gone')
            if (selected.has(tile)) classes.push('is-selected')
            if (tile === focusedTile) classes.push('is-focused')
            return (
              <div
                key={tile.id}
                className={classes.join(' ')}
                style={{ transform: `translate(${col * 100}%, ${row * -100}%)` }}
              >
                <svg className="tile-face" viewBox="0 0 24 24" aria-hidden="true">
                  <path d={TILE_STYLES[tile.color].symbol} />
                </svg>
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {describeGroup(group, cursor?.source === 'touch')}
      </p>
    </div>
  )
}
