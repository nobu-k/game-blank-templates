import { useEffect, useId, useRef, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
  RefObject,
} from 'react'
import { cellAt, columnOf, lineDone, rowOf } from './game.ts'
import { CrossShape } from './shapes.tsx'
import type {
  Cell,
  Clue,
  Clues,
  Grid,
  Line,
  Mark,
  PictureColor,
  Stroke,
  Tool,
} from './types.ts'

type Source = 'mouse' | 'touch' | 'keyboard'

interface Cursor {
  cell: Cell
  source: Source
}

/** A button or finger that is down on the grid. */
interface Press {
  id: number
  start: Cell
  isTouch: boolean
  /** Waits to see whether a finger stays put long enough to cross out. */
  timer: number | undefined
  /** Whether the stroke has begun. A finger waits until it moves or holds. */
  isStroke: boolean
}

/** How long a finger has to stay down to cross a square out. */
const LONG_PRESS_MS = 400

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const SIDES = [
  { name: 'up', col: 0, row: -1 },
  { name: 'down', col: 0, row: 1 },
  { name: 'left', col: -1, row: 0 },
  { name: 'right', col: 1, row: 0 },
]

const MARK_NAMES: Record<Mark, string> = {
  empty: 'Empty',
  filled: 'Filled',
  crossed: 'Crossed out',
}

/** What a stroke does, by the mark it gives. */
const STROKE_VERBS: Record<Mark, string> = {
  empty: 'Clearing',
  filled: 'Filling',
  crossed: 'Crossing out',
}

const otherTool = (tool: Tool): Tool => (tool === 'fill' ? 'cross' : 'fill')

const isAt = (cell: Cell | undefined, col: number, row: number) =>
  cell?.col === col && cell.row === row

/** The numbers to show for a clue: a 0 for a line with nothing filled. */
function numbersOf(clue: Clue | undefined): readonly number[] {
  return Array.isArray(clue) && clue.length > 0 ? clue : [0]
}

function plural(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** Such as "Row 3: 2 1, done." */
function aboutLine(name: string, clue: Clue | undefined, line: Line): string {
  const done = lineDone(line, clue ?? []) ? ', done' : ''
  return `${name}: ${numbersOf(clue).join(' ')}${done}.`
}

/** How many squares differ between two grids. */
function countChanges(before: Grid, after: Grid): number {
  const old = before.flat()
  return after.flat().filter((mark, index) => mark !== old[index]).length
}

interface ReadoutInfo {
  grid: Grid
  clues: Clues
  stroke: Stroke | null
  isOver: boolean
  summary: string
  cursor: Cursor | null
  mode: Tool
  isTouch: boolean
}

/** The line under the grid: about a stroke, or the cursor's lines. */
function describe(info: ReadoutInfo): string {
  const { grid, clues, stroke, isOver, summary, cursor, mode, isTouch } = info
  if (isOver) return summary

  if (stroke) {
    const changes = countChanges(stroke.before, grid)
    if (changes > 1) {
      return `${STROKE_VERBS[stroke.mark]} ${plural(changes, 'square')}.`
    }
  }

  if (!cursor) {
    const [main, other] =
      mode === 'fill' ? ['fill', 'cross it out'] : ['cross out', 'fill it']
    return isTouch
      ? `Tap to ${main} a square, hold to ${other}. Drag to mark a line.`
      : `Click to ${main} a square, right-click to ${other}. Drag to mark a line.`
  }

  const { col, row } = cursor.cell
  const parts = [
    aboutLine(`Row ${row + 1}`, clues.rows[row], rowOf(grid, row)),
    aboutLine(`Column ${col + 1}`, clues.columns[col], columnOf(grid, col)),
  ]
  if (cursor.source === 'keyboard') {
    const mark = MARK_NAMES[cellAt(grid, cursor.cell)] ?? 'Empty'
    parts.unshift(`${mark} square.`)
  }
  return parts.join(' ')
}

interface BoardProps {
  grid: Grid
  clues: Clues
  stroke: Stroke | null
  isOver: boolean
  /** The color the picture shows in once it's solved. */
  color: PictureColor
  /** What a plain click or tap does. */
  mode: Tool
  /** What the line under the grid says once the puzzle is solved. */
  summary: string
  /** The grid itself, for the page to give it the focus. */
  squaresRef: RefObject<HTMLDivElement | null>
  onPress: (cell: Cell, tool: Tool) => void
  onDrag: (cell: Cell) => void
  onRelease: () => void
  onUndo: () => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  grid,
  clues,
  stroke,
  isOver,
  color,
  mode,
  summary,
  squaresRef,
  onPress,
  onDrag,
  onRelease,
  onUndo,
  children,
}: BoardProps) {
  const size = grid.length
  const readoutId = useId()
  const press = useRef<Press | null>(null)
  const [cursor, setCursor] = useState<Cursor | null>(null)
  const [isTouch, setTouch] = useState(
    () => window.matchMedia?.('(pointer: coarse)').matches ?? false,
  )

  useEffect(() => () => clearTimeout(press.current?.timer), [])

  const moveCursor = (cell: Cell, source: Source) =>
    setCursor((current) =>
      current?.source === source && isAt(current.cell, cell.col, cell.row)
        ? current
        : { cell, source },
    )

  // While a stroke goes on, the cross hairs follow it.
  const lit = isOver ? undefined : (stroke?.to ?? cursor?.cell)

  function cellFromEvent(event: MouseEvent<HTMLElement>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    const clamp = (value: number) =>
      Math.max(0, Math.min(size - 1, Math.floor(value * size)))
    return {
      col: clamp((event.clientX - rect.left) / rect.width),
      row: clamp((event.clientY - rect.top) / rect.height),
    }
  }

  function startStroke(active: Press, tool: Tool) {
    clearTimeout(active.timer)
    active.timer = undefined
    active.isStroke = true
    onPress(active.start, tool)
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    const isFinger = event.pointerType !== 'mouse'
    setTouch(isFinger)
    if (isOver || press.current) return
    if (!isFinger && event.button !== 0 && event.button !== 2) return
    event.currentTarget.setPointerCapture(event.pointerId)
    const start = cellFromEvent(event)
    const active: Press = {
      id: event.pointerId,
      start,
      isTouch: isFinger,
      timer: undefined,
      isStroke: false,
    }
    press.current = active
    moveCursor(start, isFinger ? 'touch' : 'mouse')
    if (!isFinger) {
      startStroke(active, event.button === 2 ? otherTool(mode) : mode)
      return
    }
    // A finger that stays put does the other thing.
    active.timer = window.setTimeout(
      () => startStroke(active, otherTool(mode)),
      LONG_PRESS_MS,
    )
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const cell = cellFromEvent(event)
    const active = press.current
    if (active?.id === event.pointerId) {
      if (!active.isStroke) {
        if (isAt(cell, active.start.col, active.start.row)) return
        startStroke(active, mode)
      }
      onDrag(cell)
      moveCursor(cell, active.isTouch ? 'touch' : 'mouse')
    } else if (event.pointerType === 'mouse' && !active) {
      moveCursor(cell, 'mouse')
    }
  }

  function handlePointerUp(event: PointerEvent<HTMLElement>) {
    const active = press.current
    if (active?.id !== event.pointerId) return
    press.current = null
    // A quick tap: the finger came up before it moved or held.
    if (!active.isStroke) startStroke(active, mode)
    onRelease()
  }

  function handlePointerCancel(event: PointerEvent<HTMLElement>) {
    const active = press.current
    if (active?.id !== event.pointerId) return
    clearTimeout(active.timer)
    press.current = null
    if (active.isStroke) onRelease()
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'mouse' && !press.current) setCursor(null)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.altKey) return
    if (event.ctrlKey || event.metaKey) {
      if (event.key !== 'z' && event.key !== 'Z') return
      onUndo()
      event.preventDefault()
      return
    }
    const here = cursor?.cell ?? { col: 0, row: 0 }
    const arrow = ARROWS[event.key]
    const tool =
      event.key === ' ' || event.key === 'Enter'
        ? 'fill'
        : event.key === 'x' || event.key === 'X'
          ? 'cross'
          : null
    if (arrow) {
      const clamp = (value: number) => Math.max(0, Math.min(size - 1, value))
      const to = cursor
        ? { col: clamp(here.col + arrow.col), row: clamp(here.row + arrow.row) }
        : here
      setCursor({ cell: to, source: 'keyboard' })
    } else if (tool) {
      if (!isOver && !event.repeat && !press.current) {
        onPress(here, tool)
        onRelease()
      }
      setCursor({ cell: here, source: 'keyboard' })
    } else {
      return
    }
    event.preventDefault()
  }

  const squares = grid.flatMap((line, row) =>
    line.map((_, col) => {
      const cell = { col, row }
      const mark = cellAt(grid, cell)
      const names = ['square', `is-${mark}`]
      if (mark === 'filled') {
        // Filled squares that touch join up, so runs show as bars.
        for (const side of SIDES) {
          const next = { col: col + side.col, row: row + side.row }
          if (cellAt(grid, next) === 'filled') names.push(`join-${side.name}`)
        }
      }
      if (lit && (lit.col === col || lit.row === row)) names.push('is-lit')
      if (isAt(lit, col, row)) {
        names.push(cursor?.source === 'keyboard' ? 'is-focused' : 'is-pointed')
      }
      return (
        <div
          key={`${col},${row}`}
          className={names.join(' ')}
          style={{ '--wave': col + row } as CSSProperties}
        >
          <span className="face">{mark === 'crossed' && <CrossShape />}</span>
        </div>
      )
    }),
  )

  /** The numbers of one line, muted once the line matches them. */
  function clueOf(clue: Clue | undefined, line: Line, isLit: boolean) {
    const names = ['clue']
    if (lineDone(line, clue ?? [])) names.push('is-done')
    if (isLit) names.push('is-lit')
    return { names: names.join(' '), numbers: numbersOf(clue) }
  }

  const lines = Array.from({ length: size }, (_, index) => index)
  // The clues get a band on the top and the left, as wide as the longest
  // clue needs, in squares.
  const longest = Math.max(
    ...lines.map((index) => numbersOf(clues.rows[index]).length),
    ...lines.map((index) => numbersOf(clues.columns[index]).length),
  )
  // Lines every 5 squares, to help count.
  const rulers = lines.filter((index) => index > 0 && index % 5 === 0)
  const readout = describe({
    grid,
    clues,
    stroke,
    isOver,
    summary,
    cursor,
    mode,
    isTouch,
  })

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          className={isOver ? 'board is-solved' : 'board'}
          style={
            {
              '--size': size,
              '--band': 0.53 * longest + 0.4,
              '--picture': `var(--${color})`,
            } as CSSProperties
          }
        >
          <div className="col-clues" aria-hidden="true">
            {lines.map((col) => {
              const { names, numbers } = clueOf(
                clues.columns[col],
                columnOf(grid, col),
                lit?.col === col,
              )
              return (
                <div key={col} className={names}>
                  {numbers.map((number, index) => (
                    <span key={index}>{number}</span>
                  ))}
                </div>
              )
            })}
          </div>
          <div className="row-clues" aria-hidden="true">
            {lines.map((row) => {
              const { names, numbers } = clueOf(
                clues.rows[row],
                rowOf(grid, row),
                lit?.row === row,
              )
              return (
                <div key={row} className={names}>
                  {numbers.map((number, index) => (
                    <span key={index}>{number}</span>
                  ))}
                </div>
              )
            })}
          </div>
          <div
            ref={squaresRef}
            className="squares"
            role="application"
            aria-label="Nonogram grid. Move with the arrow keys, press Space to fill a square and X to cross it out."
            aria-describedby={readoutId}
            tabIndex={0}
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
            onPointerCancel={handlePointerCancel}
            onPointerLeave={handlePointerLeave}
            onContextMenu={(event) => event.preventDefault()}
            onKeyDown={handleKeyDown}
          >
            {squares}
            {rulers.map((index) => (
              <span
                key={`across${index}`}
                className="ruler ruler-across"
                style={{ '--at': index / size } as CSSProperties}
              />
            ))}
            {rulers.map((index) => (
              <span
                key={`down${index}`}
                className="ruler ruler-down"
                style={{ '--at': index / size } as CSSProperties}
              />
            ))}
          </div>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
