import { memo } from 'react'
import type { CSSProperties, Ref } from 'react'
import { cellsOf } from './game.ts'
import { landing, spawn } from './gameState.ts'
import { COLS, ROWS } from './types.ts'
import type { Cell, Piece, Shape, Well } from './types.ts'

/** Each shape has its own mark as well as its own color. */
const MARKS: Record<Shape, string> = {
  // A plus
  I: 'M9.6 5h4.8v4.6H19v4.8h-4.6V19H9.6v-4.6H5V9.6h4.6z',
  // A square
  O: 'M6.5 6.5h11v11h-11z',
  // A diamond
  T: 'M12 4.5 19.5 12 12 19.5 4.5 12z',
  // A dot
  S: 'M12 5.8a6.2 6.2 0 1 0 0 12.4a6.2 6.2 0 0 0 0-12.4z',
  // A triangle
  Z: 'M12 5 19.5 18.5h-15z',
  // A cross
  J: 'M7.6 5.2 12 9.6l4.4-4.4 2.4 2.4-4.4 4.4 4.4 4.4-2.4 2.4-4.4-4.4-4.4 4.4-2.4-2.4 4.4-4.4-4.4-4.4z',
  // A ring
  L: 'M12 4.8a7.2 7.2 0 1 0 0 14.4a7.2 7.2 0 0 0 0-14.4zm0 3.6a3.6 3.6 0 1 1 0 7.2a3.6 3.6 0 0 1 0-7.2z',
}

const LABEL =
  'Falling Blocks. Left and Right move, Up or X turns, Down falls faster, ' +
  'Space drops, P pauses.'

const key = ({ col, row }: Cell) => `${col}:${row}`

const isInWell = ({ col, row }: Cell) =>
  col >= 0 && col < COLS && row >= 0 && row < ROWS

function place({ col, row }: Cell): CSSProperties {
  return { gridArea: `${row + 1} / ${col + 1}` }
}

interface BlockProps {
  shape: Shape
  cell: Cell
  className?: string
}

function Block({ shape, cell, className }: BlockProps) {
  const classes = ['block', `shape-${shape}`]
  if (className) classes.push(className)
  return (
    <div className={classes.join(' ')} style={place(cell)}>
      <svg className="mark" viewBox="0 0 24 24" aria-hidden="true">
        <path d={MARKS[shape]} fillRule="evenodd" />
      </svg>
    </div>
  )
}

interface NextPieceProps {
  shape: Shape
}

/** The shape that comes next, as it will look when it comes in. */
export function NextPiece({ shape }: NextPieceProps) {
  const cells = cellsOf(spawn(shape)).slice(0, 16)
  const left = Math.min(...cells.map((cell) => cell.col))
  const top = Math.min(...cells.map((cell) => cell.row))
  const width = Math.max(...cells.map((cell) => cell.col)) - left + 1
  const height = Math.max(...cells.map((cell) => cell.row)) - top + 1
  const isDrawable = cells.length > 0 && width <= 4 && height <= 4

  return (
    <div className="next">
      <h2 className="next-label">Next</h2>
      <div className="next-box" role="img" aria-label={`${shape} shape`}>
        {isDrawable && (
          <div
            className="next-piece"
            style={{ '--cols': width, '--rows': height } as CSSProperties}
          >
            {cells.map((cell, index) => (
              <Block
                key={index}
                shape={shape}
                cell={{ col: cell.col - left, row: cell.row - top }}
              />
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

interface BoardProps {
  well: Well
  /** The falling piece, if there is one. */
  piece: Piece | undefined
  /** Rows that flash before they go. */
  clearing: readonly number[]
  isOver: boolean
  /** A tap or click on the well. */
  onTap: () => void
  boardRef: Ref<HTMLDivElement>
  readoutId: string
}

/** Draws the well. It changes only when something moves, not every frame. */
export const Board = memo(function Board({
  well,
  piece,
  clearing,
  isOver,
  onTap,
  boardRef,
  readoutId,
}: BoardProps) {
  const pieceCells = piece ? cellsOf(piece).filter(isInWell) : []
  const taken = new Set(pieceCells.map(key))
  // An outline where the piece would land, wherever the piece doesn't hide it.
  const ghostCells = piece
    ? cellsOf(landing(well, piece)).filter(
        (cell) => isInWell(cell) && !taken.has(key(cell)),
      )
    : []

  return (
    <div className="board-frame">
      <div
        ref={boardRef}
        className={isOver ? 'well is-over' : 'well'}
        role="application"
        aria-label={LABEL}
        aria-describedby={readoutId}
        tabIndex={0}
        onClick={onTap}
      >
        {well.flatMap((row, rowIndex) =>
          row.map((square, col) =>
            square ? (
              <Block
                key={`${col}:${rowIndex}`}
                shape={square}
                cell={{ col, row: rowIndex }}
                className={
                  clearing.includes(rowIndex) ? 'is-clearing' : undefined
                }
              />
            ) : null,
          ),
        )}
        {clearing.map((row) => (
          <div
            key={`flash${row}`}
            className="flash"
            style={{ gridRow: row + 1 }}
          />
        ))}
        {piece &&
          ghostCells.map((cell, index) => (
            <div
              key={`ghost${index}`}
              className={`ghost shape-${piece.shape}`}
              style={place(cell)}
            />
          ))}
        {piece &&
          pieceCells.map((cell, index) => (
            <Block
              key={`piece${index}`}
              shape={piece.shape}
              cell={cell}
              className="is-falling"
            />
          ))}
      </div>
    </div>
  )
})
