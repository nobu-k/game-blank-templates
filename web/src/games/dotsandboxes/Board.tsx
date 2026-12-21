import { useId, useRef, useState } from 'react'
import type {
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
  Ref,
} from 'react'
import { lineName } from './describe.ts'
import {
  allLines,
  completedBy,
  isDrawn,
  nearestLine,
  sidesDrawn,
} from './game.ts'
import {
  boxesFor,
  endsOf,
  isArrow,
  lineAfterKey,
  lineKey,
  onBoard,
} from './geometry.ts'
import type { Box, GameState, Line, Move, Player, Point } from './types.ts'

/** Board units: one box is 100 wide, with some room around the outer dots. */
const UNIT = 100
const PAD = 34

/** Where the keyboard cursor starts: the top left line. */
const FIRST_LINE: Line = { dir: 'across', col: 0, row: 0 }

/**
 * Blue claims boxes with a circle and red with a triangle, so color is never
 * the only cue.
 */
const SYMBOLS: Record<Player, string> = {
  blue: 'M12 5a7 7 0 1 0 0 14a7 7 0 0 0 0-14z',
  red: 'M12 4.5 20.5 19H3.5z',
}

/** A player's symbol on a square in their color, for the text by the board. */
export function PlayerBadge({ player }: { player: Player }) {
  return (
    <svg
      className={`badge badge-${player}`}
      viewBox="0 0 24 24"
      aria-hidden="true"
    >
      <rect width="24" height="24" rx="5" />
      <path d={SYMBOLS[player]} transform="translate(4.2 4.2) scale(0.65)" />
    </svg>
  )
}

function linePath(line: Line): string {
  const [from, to] = endsOf(line)
  return `M${from.x * UNIT} ${from.y * UNIT}L${to.x * UNIT} ${to.y * UNIT}`
}

/** A symbol in the middle of a box. */
function BoxMark({
  box,
  player,
  isGhost = false,
}: {
  box: Box
  player: Player
  isGhost?: boolean
}) {
  const scale = 2
  const x = (box.col + 0.5) * UNIT - 12 * scale
  const y = (box.row + 0.5) * UNIT - 12 * scale
  return (
    <path
      className={isGhost ? `mark mark-${player} is-ghost` : `mark mark-${player}`}
      d={SYMBOLS[player]}
      transform={`translate(${x} ${y}) scale(${scale})`}
    />
  )
}

interface Cursor {
  line: Line
  source: 'mouse' | 'touch' | 'keyboard'
}

interface BoardProps {
  game: GameState
  moves: readonly Move[]
  /** The player whose line a click draws now, or null while clicks do nothing. */
  next: Player | null
  /** The computer is about to draw. */
  isWaiting: boolean
  /** What is going on, for the line under the board. */
  status: string
  onDraw: (line: Line) => void
  ref?: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  game,
  moves,
  next,
  isWaiting,
  status,
  onDraw,
  ref,
  children,
}: BoardProps) {
  const { size, lines, owners } = game
  const readoutId = useId()
  const lastPointerType = useRef('mouse')
  const [cursor, setCursor] = useState<Cursor | null>(null)

  // The cursor may come from another board size, or from a line the learner's
  // nearestLine put off the board: only a line on this board counts.
  const active = cursor && onBoard(cursor.line, size) ? cursor.line : null
  const preview =
    active && next !== null && !isDrawn(lines, active) ? active : null
  const previewBoxes = preview ? completedBy(lines, preview, size) : []

  const drawnBy = new Map(moves.map((move) => [lineKey(move.line), move.player]))
  const lastMove = moves.at(-1)

  function lineAt(event: MouseEvent<HTMLElement>): Line | null {
    const rect = event.currentTarget.getBoundingClientRect()
    const span = size * UNIT + 2 * PAD
    // Kept on the board, and just short of its right and bottom edges.
    const toBoard = (offset: number, length: number) =>
      Math.min(Math.max(((offset / length) * span - PAD) / UNIT, 0), size - 0.001)
    const point: Point = {
      x: toBoard(event.clientX - rect.left, rect.width),
      y: toBoard(event.clientY - rect.top, rect.height),
    }
    const line = nearestLine(point)
    return line && onBoard(line, size) ? line : null
  }

  function draw(line: Line) {
    if (next !== null && !isDrawn(lines, line)) onDraw(line)
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'touch') return
    const line = lineAt(event)
    setCursor((current) =>
      line === null
        ? null
        : current?.source === 'mouse' && lineKey(current.line) === lineKey(line)
          ? current
          : { line, source: 'mouse' },
    )
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    if (event.pointerType !== 'touch' && cursor?.source === 'mouse') {
      setCursor(null)
    }
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    const line = lineAt(event)
    if (line === null) return
    if (lastPointerType.current !== 'touch') {
      draw(line)
      return
    }
    // Fingers can't hover: the first tap shows the line, the second draws it.
    if (next === null || isDrawn(lines, line)) {
      setCursor(null)
    } else if (
      cursor?.source === 'touch' &&
      lineKey(cursor.line) === lineKey(line)
    ) {
      draw(line)
      setCursor(null)
    } else {
      setCursor({ line, source: 'touch' })
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (isArrow(event.key)) {
      setCursor({
        line: active ? lineAfterKey(active, event.key, size) : FIRST_LINE,
        source: 'keyboard',
      })
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (active) {
        draw(active)
        setCursor({ line: active, source: 'keyboard' })
      } else {
        setCursor({ line: FIRST_LINE, source: 'keyboard' })
      }
    } else {
      return
    }
    event.preventDefault()
  }

  const classes = ['board']
  if (next !== null) classes.push('is-playable')
  if (isWaiting) classes.push('is-waiting')

  let focused = ''
  if (active && cursor?.source === 'keyboard') {
    const drawn = isDrawn(lines, active) ? 'drawn' : 'free'
    focused = `${lineName(active)}: ${drawn}. `
  } else if (preview && cursor?.source === 'touch') {
    focused = `${lineName(preview)}: tap again to draw it. `
  }

  const span = size * UNIT + 2 * PAD
  const dots: Point[] = []
  for (let y = 0; y <= size; y++) {
    for (let x = 0; x <= size; x++) dots.push({ x, y })
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label="Game board. Move between lines with the arrow keys, and press Enter or Space to draw one."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={(event) => {
            lastPointerType.current = event.pointerType
          }}
          onPointerMove={handlePointerMove}
          onPointerLeave={handlePointerLeave}
          onClick={handleClick}
          onKeyDown={handleKeyDown}
          onBlur={() => {
            if (cursor?.source === 'keyboard') setCursor(null)
          }}
        >
          <svg viewBox={`${-PAD} ${-PAD} ${span} ${span}`} aria-hidden="true">
            {boxesFor(size).map((box) => {
              const owner = owners[box.row]?.[box.col] ?? null
              const isOpen = owner === null && sidesDrawn(lines, box) === 3
              const isPreview =
                owner === null &&
                next !== null &&
                previewBoxes.some(
                  (each) => each.col === box.col && each.row === box.row,
                )
              const boxClasses = ['box']
              if (owner) boxClasses.push(`box-${owner}`)
              if (isOpen) boxClasses.push('is-open')
              return (
                <g
                  key={`${box.col} ${box.row} ${owner ?? ''}`}
                  className={boxClasses.join(' ')}
                >
                  <rect
                    x={box.col * UNIT + 13}
                    y={box.row * UNIT + 13}
                    width={UNIT - 26}
                    height={UNIT - 26}
                    rx="9"
                  />
                  {owner && <BoxMark box={box} player={owner} />}
                  {isPreview && <BoxMark box={box} player={next} isGhost />}
                </g>
              )
            })}

            {allLines(size)
              .filter((line) => onBoard(line, size) && !isDrawn(lines, line))
              .map((line) => (
                <path key={lineKey(line)} className="slot" d={linePath(line)} />
              ))}

            {active && cursor?.source === 'keyboard' && (
              <path className="cursor-ring" d={linePath(active)} />
            )}

            {lines
              .filter((line) => onBoard(line, size))
              .map((line, index) => {
                const player = drawnBy.get(lineKey(line))
                const lineClasses = ['line']
                if (player) lineClasses.push(`line-${player}`)
                if (lastMove && lineKey(lastMove.line) === lineKey(line)) {
                  lineClasses.push('is-last')
                }
                return (
                  <path
                    key={`${lineKey(line)} ${index}`}
                    className={lineClasses.join(' ')}
                    d={linePath(line)}
                    pathLength={1}
                  />
                )
              })}

            {preview && next !== null && (
              <path className={`preview line-${next}`} d={linePath(preview)} />
            )}

            {dots.map(({ x, y }) => (
              <circle
                key={`${x} ${y}`}
                className="dot"
                cx={x * UNIT}
                cy={y * UNIT}
                r="9"
              />
            ))}
          </svg>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {focused}
        {status}
      </p>
    </div>
  )
}
