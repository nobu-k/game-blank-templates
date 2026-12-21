import { useId, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  PointerEvent,
  ReactNode,
  Ref,
} from 'react'
import { flipsFor, nextCell, pieceAt } from './game.ts'
import { isOnBoard, otherPlayer, sameCell } from './gameState.ts'
import { SIZE } from './types.ts'
import type {
  Board as BoardData,
  Cell,
  Direction,
  Move,
  Player,
} from './types.ts'

const ARROWS: Record<string, Direction> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const CELLS: readonly Cell[] = Array.from(
  { length: SIZE * SIZE },
  (_, index) => ({ col: index % SIZE, row: Math.floor(index / SIZE) }),
)

/** Where the keyboard cursor starts when there's no move to start on. */
const MIDDLE: Cell = { col: SIZE / 2 - 1, row: SIZE / 2 - 1 }

/** How much later each disc in a line flips than the one before it, in ms. */
const FLIP_STAGGER = 70

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** How many steps apart two cells are, diagonals included. */
function distance(a: Cell, b: Cell): number {
  return Math.max(Math.abs(a.col - b.col), Math.abs(a.row - b.row))
}

/**
 * Yellow plays solid discs and purple plays rings, so the two differ in
 * shape, not only in color.
 */
export function Disc({
  player,
  className,
  style,
}: {
  player: Player
  className?: string
  style?: CSSProperties
}) {
  const classes = ['disc', `disc-${player}`]
  if (className) classes.push(className)
  return (
    <svg
      className={classes.join(' ')}
      style={style}
      viewBox="0 0 24 24"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r={player === 'yellow' ? 10 : 7.5} />
    </svg>
  )
}

interface BoardProps {
  board: BoardData
  /** Whose disc a click places now, or null while clicks do nothing. */
  turn: Player | null
  /** Where `turn` may play. */
  moves: readonly Cell[]
  lastMove: Move | null
  /** The computer is about to move. */
  isWaiting: boolean
  /** What is going on, for the line under the board. */
  status: string
  onPlay: (cell: Cell) => void
  ref?: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  turn,
  moves,
  lastMove,
  isWaiting,
  status,
  onPlay,
  ref,
  children,
}: BoardProps) {
  const readoutId = useId()
  // The square picked with the keyboard, or null while the mouse or a finger
  // is used.
  const [cursor, setCursor] = useState<Cell | null>(null)
  // The square under the mouse.
  const [hover, setHover] = useState<Cell | null>(null)

  const isMove = (cell: Cell) => moves.some((move) => sameCell(move, cell))
  const target = cursor ?? hover
  const preview =
    turn !== null && target !== null && isMove(target)
      ? flipsFor(board, target, turn)
      : []

  function play(cell: Cell) {
    if (turn !== null) onPlay(cell)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      if (cursor === null) {
        setCursor(moves[0] ?? MIDDLE)
      } else {
        const next = nextCell(cursor, arrow)
        if (next && isOnBoard(next)) setCursor(next)
      }
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor === null) setCursor(moves[0] ?? MIDDLE)
      else play(cursor)
    } else {
      return
    }
    event.preventDefault()
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'mouse' && cursor !== null) setCursor(null)
  }

  function describeCursor(): string {
    if (cursor === null) return ''
    const where = `Row ${cursor.row + 1}, column ${cursor.col + 1}`
    const piece = pieceAt(board, cursor)
    if (piece) return `${where}: ${piece} disc. `
    if (turn === null) return `${where}: empty. `
    if (!isMove(cursor)) return `${where}: no move. `
    return `${where}: flips ${count(preview.length, 'disc')}. `
  }

  const classes = ['board']
  if (turn !== null) classes.push('is-playable')
  if (isWaiting) classes.push('is-waiting')
  if (cursor !== null) classes.push('is-keyboard')

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label="Game board, 8 by 8 squares. Move with the arrow keys and press Enter or Space to place a disc."
          aria-describedby={readoutId}
          tabIndex={0}
          onKeyDown={handleKeyDown}
          onPointerMove={handlePointerMove}
          onPointerLeave={() => setHover(null)}
          onBlur={() => setCursor(null)}
        >
          {CELLS.map((cell) => {
            const piece = pieceAt(board, cell) ?? null
            const showMove = turn !== null && piece === null && isMove(cell)
            const isNew =
              lastMove !== null &&
              piece === lastMove.player &&
              sameCell(lastMove.cell, cell)
            const wasFlipped =
              lastMove !== null &&
              piece === lastMove.player &&
              lastMove.flipped.some((flip) => sameCell(flip, cell))
            const willFlip =
              piece !== null && preview.some((flip) => sameCell(flip, cell))
            // Discs further away from the new one flip a little later.
            const flipDelay =
              lastMove === null
                ? 0
                : (distance(lastMove.cell, cell) - 1) * FLIP_STAGGER
            const delay = wasFlipped
              ? ({ '--delay': `${flipDelay}ms` } as CSSProperties)
              : undefined

            const squareClasses = ['square']
            if (showMove) squareClasses.push('is-move')
            if (isNew) squareClasses.push('is-last')
            if (target !== null && sameCell(target, cell)) {
              squareClasses.push('is-target')
            }
            if (cursor !== null && sameCell(cursor, cell)) {
              squareClasses.push('is-focused')
            }

            return (
              <div
                key={`${cell.col},${cell.row}`}
                className={squareClasses.join(' ')}
                onClick={() => play(cell)}
                onPointerEnter={(event) => {
                  if (event.pointerType === 'mouse') setHover(cell)
                }}
              >
                {wasFlipped && piece !== null && (
                  <Disc
                    key={`out-${piece}`}
                    player={otherPlayer(piece)}
                    className="flip-out"
                    style={delay}
                  />
                )}
                {piece !== null ? (
                  <Disc
                    key={piece}
                    player={piece}
                    className={
                      isNew ? 'is-new' : wasFlipped ? 'flip-in' : undefined
                    }
                    style={delay}
                  />
                ) : (
                  showMove &&
                  turn !== null && (
                    <Disc key="ghost" player={turn} className="ghost" />
                  )
                )}
                {willFlip && turn !== null && (
                  <Disc key="mark" player={turn} className="flip-mark" />
                )}
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {describeCursor()}
        {status}
      </p>
    </div>
  )
}
