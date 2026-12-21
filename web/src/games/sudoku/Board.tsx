import { useId } from 'react'
import type { KeyboardEvent, ReactNode, RefObject } from 'react'
import { boxOf, colOf, rowOf } from './game.ts'
import type { Grid, Marks, Position } from './types.ts'

const ARROWS: Record<string, Position> = {
  ArrowUp: { row: -1, col: 0 },
  ArrowDown: { row: 1, col: 0 },
  ArrowLeft: { row: 0, col: -1 },
  ArrowRight: { row: 0, col: 1 },
}

const DIGITS = [1, 2, 3, 4, 5, 6, 7, 8, 9]
const NINE = [0, 1, 2, 3, 4, 5, 6, 7, 8]

/**
 * Whether two cells are in the same row, column or box, by the numbers that
 * rowOf, colOf or boxOf give them. In learning mode those start out as -1,
 * which is no row at all, so nothing lights up.
 */
const sameUnit = (a: number, b: number) => a === b && a >= 0 && a < 9

interface BoardProps {
  givens: Grid
  /** The grid to draw. */
  grid: Grid
  /** The player's own grid once `grid` is the solution, so the digits they didn't have can stand out. */
  played: Grid | null
  marks: readonly Marks[]
  selected: Position | null
  clashes: ReadonlySet<number>
  readout: string
  /** The grid itself, for the page to give it the focus. */
  boardRef: RefObject<HTMLDivElement | null>
  onSelect: (position: Position) => void
  onMove: (rows: number, cols: number) => void
  /** A digit typed into the selected cell. 0 erases. */
  onDigit: (digit: number) => void
  onPencil: () => void
  /** Shown on top of the grid. */
  children?: ReactNode
}

export function Board({
  givens,
  grid,
  played,
  marks,
  selected,
  clashes,
  readout,
  boardRef,
  onSelect,
  onMove,
  onDigit,
  onPencil,
  children,
}: BoardProps) {
  const readoutId = useId()
  const chosen = selected && selected.row * 9 + selected.col
  const chosenDigit = chosen === null ? 0 : grid[chosen]

  function isInHouse(cell: number): boolean {
    if (chosen === null) return false
    return (
      sameUnit(rowOf(cell), rowOf(chosen)) ||
      sameUnit(colOf(cell), colOf(chosen)) ||
      sameUnit(boxOf(cell), boxOf(chosen))
    )
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.altKey || event.ctrlKey || event.metaKey) return
    const arrow = ARROWS[event.key]
    if (arrow) onMove(arrow.row, arrow.col)
    else if (/^[1-9]$/.test(event.key)) onDigit(Number(event.key))
    else if (['0', 'Backspace', 'Delete'].includes(event.key)) onDigit(0)
    else if (event.key === 'n' || event.key === 'N') onPencil()
    else return
    event.preventDefault()
  }

  const cells = NINE.flatMap((row) =>
    NINE.map((col) => {
      const cell = row * 9 + col
      const digit = grid[cell]
      const classes = ['cell']
      if (givens[cell] !== 0) classes.push('is-given')
      if (played && played[cell] !== digit) classes.push('is-revealed')
      if (cell === chosen) classes.push('is-selected')
      else if (digit !== 0 && digit === chosenDigit) classes.push('is-same')
      else if (isInHouse(cell)) classes.push('is-house')
      if (clashes.has(cell)) classes.push('is-clash')
      return (
        <div
          key={cell}
          className={classes.join(' ')}
          onClick={() => onSelect({ row, col })}
        >
          {digit !== 0 ? (
            digit
          ) : marks[cell].length > 0 ? (
            <span className="marks">
              {DIGITS.map((mark) => (
                <span
                  key={mark}
                  className={mark === chosenDigit ? 'is-same' : undefined}
                >
                  {marks[cell].includes(mark) ? mark : ''}
                </span>
              ))}
            </span>
          ) : null}
        </div>
      )
    }),
  )

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className="board"
          role="application"
          aria-label="Sudoku grid. Move with the arrow keys, type a digit from 1 to 9, press Backspace to erase it and N to switch pencil marks on or off."
          aria-describedby={readoutId}
          tabIndex={0}
          onKeyDown={handleKeyDown}
        >
          {cells}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
