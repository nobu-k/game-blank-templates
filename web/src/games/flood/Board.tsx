import type {
  CSSProperties,
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
} from 'react'
import { useRef } from 'react'
import { colorAt } from './game.ts'
import { styleOf } from './look.ts'
import type { Board as BoardData, Cell } from './types.ts'

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

/** The mark sits in the middle of its square, at this share of its width. */
const MARK = 0.56

/** The outline of a set of squares: a line wherever one of them ends. */
function edgeOf(cells: readonly Cell[], has: (cell: Cell) => boolean): string {
  return cells
    .map(({ col, row }) => {
      let path = ''
      if (!has({ col, row: row - 1 })) path += `M${col} ${row}h1`
      if (!has({ col, row: row + 1 })) path += `M${col} ${row + 1}h1`
      if (!has({ col: col - 1, row })) path += `M${col} ${row}v1`
      if (!has({ col: col + 1, row })) path += `M${col + 1} ${row}v1`
      return path
    })
    .join('')
}

interface BoardProps {
  board: BoardData
  /** The player's region: each cell once, all of them on the board. */
  region: readonly Cell[]
  /** Where the keyboard cursor is, if it's on the board. */
  cursor: Cell | null
  /** The id of the line that says what is going on. */
  describedBy: string
  onPoint: (cell: Cell | null, source: 'mouse' | 'keyboard') => void
  onPick: (cell: Cell) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  region,
  cursor,
  describedBy,
  onPoint,
  onPick,
  children,
}: BoardProps) {
  const lastPointerType = useRef('mouse')
  const size = board.length
  const key = ({ col, row }: Cell) => row * size + col
  const inRegion = new Set(region.map(key))
  const has = (cell: Cell) =>
    cell.col >= 0 && cell.col < size && inRegion.has(key(cell))
  const clamp = ({ col, row }: Cell): Cell => ({
    col: Math.max(0, Math.min(col, size - 1)),
    row: Math.max(0, Math.min(row, size - 1)),
  })

  function cellFromEvent(event: MouseEvent<Element>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    return clamp({
      col: Math.floor(((event.clientX - rect.left) / rect.width) * size),
      row: Math.floor(((event.clientY - rect.top) / rect.height) * size),
    })
  }

  function handlePointerMove(event: PointerEvent<SVGSVGElement>) {
    if (event.pointerType !== 'touch') onPoint(cellFromEvent(event), 'mouse')
  }

  function handlePointerLeave(event: PointerEvent<SVGSVGElement>) {
    if (event.pointerType !== 'touch') onPoint(null, 'mouse')
  }

  function handleClick(event: MouseEvent<SVGSVGElement>) {
    onPick(cellFromEvent(event))
    // Fingers can't hover, so a tap leaves nothing pointed at.
    if (lastPointerType.current === 'touch') onPoint(null, 'mouse')
  }

  function handleKeyDown(event: KeyboardEvent<SVGSVGElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      const to = cursor
        ? { col: cursor.col + arrow.col, row: cursor.row + arrow.row }
        : { col: 0, row: 0 }
      onPoint(clamp(to), 'keyboard')
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor) onPick(cursor)
      else onPoint({ col: 0, row: 0 }, 'keyboard')
    } else {
      return
    }
    event.preventDefault()
  }

  // Marks are drawn in a 24 × 24 box.
  const inset = (1 - MARK) / 2
  const scale = MARK / 24
  const edge = edgeOf(region, has)

  return (
    <div className="board-frame">
      <svg
        className="board"
        viewBox={`0 0 ${size} ${size}`}
        role="application"
        aria-label="Board. Move with the arrow keys and press Enter to pick the color of a square, or press 1 to 6."
        aria-describedby={describedBy}
        tabIndex={0}
        onPointerDown={(event) => {
          lastPointerType.current = event.pointerType
        }}
        onPointerMove={handlePointerMove}
        onPointerLeave={handlePointerLeave}
        onClick={handleClick}
        onKeyDown={handleKeyDown}
        onBlur={() => {
          if (cursor) onPoint(null, 'keyboard')
        }}
      >
        {board.map((squares, row) =>
          squares.map((_, col) => {
            const { name, symbol } = styleOf(colorAt(board, { col, row }))
            const isInRegion = inRegion.has(key({ col, row }))
            return (
              <g
                key={`${col},${row}`}
                className={`square c-${name}${isInRegion ? ' in-region' : ''}`}
                style={{ '--wave': col + row } as CSSProperties}
              >
                <rect
                  className="tile"
                  x={col}
                  y={row}
                  width="1"
                  height="1"
                  rx={isInRegion ? 0 : 0.16}
                />
                <path
                  className="mark"
                  d={symbol}
                  transform={`translate(${col + inset} ${row + inset}) scale(${scale})`}
                />
              </g>
            )
          }),
        )}
        <path className="edge edge-shade" d={edge} />
        <path className="edge edge-line" d={edge} />
        {cursor && (
          <g className="cursor">
            {['shade', 'line'].map((part) => (
              <rect
                key={part}
                x={cursor.col + 0.06}
                y={cursor.row + 0.06}
                width="0.88"
                height="0.88"
              />
            ))}
          </g>
        )}
      </svg>
      {children}
    </div>
  )
}
