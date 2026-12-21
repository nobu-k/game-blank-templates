import { useRef, useState } from 'react'
import type {
  CSSProperties,
  MouseEvent,
  PointerEvent,
  ReactNode,
  RefObject,
} from 'react'
import { canMove, topDisc } from './game.ts'
import type { GameAction } from './gameState.ts'
import { PEG_NAMES } from './types.ts'
import type { GameEvent, Pegs } from './types.ts'

/** How far a disc has to move under the pointer before it counts as dragged. */
const DRAG_START = 6

/** The base at the bottom and the room at the top, in percent of the height. */
const BASE = 9
const TOP = 3

/** The narrowest and widest disc, in percent of a peg's share of the width. */
const NARROWEST = 30
const WIDEST = 94

const PEG_NUMBERS = [0, 1, 2]

/** Marks over the pegs: where the lifted disc may land, and where not. */
const ARROW = 'M5 8.5 12 16l7-7.5'
const CROSS = 'M7 7l10 10M17 7 7 17'

/** A finger or mouse button that is down on the board. */
interface Press {
  id: number
  peg: number
  x: number
  y: number
  canDrag: boolean
  isDragging: boolean
  /** Whether the disc was up already when the drag began. */
  wasLifted: boolean
}

interface Drag {
  from: number
  dx: number
  dy: number
  /** The peg under the pointer. */
  over: number
  wasLifted: boolean
}

interface PlacedDisc {
  key: string
  disc: number
  peg: number
  /** How many discs are below it on its peg. */
  level: number
  isLifted: boolean
  isTop: boolean
}

/**
 * Every disc with its place. Discs are keyed by their size, and stay in the
 * same order whatever peg they are on, so that they glide from peg to peg.
 */
function placeDiscs(
  pegs: Pegs,
  tops: readonly number[],
  lifted: number | null,
  round: number,
): PlacedDisc[] {
  const placed: PlacedDisc[] = []
  const copies = new Map<number, number>()
  pegs.forEach((peg, pegNumber) => {
    const liftedAt =
      pegNumber === lifted ? peg.lastIndexOf(tops[pegNumber]) : -1
    peg.forEach((disc, index) => {
      // Two discs of the same size only come from a mistake, but need keys too.
      const copy = copies.get(disc) ?? 0
      copies.set(disc, copy + 1)
      const isLifted = index === liftedAt
      const below = liftedAt >= 0 && liftedAt < index ? index - 1 : index
      placed.push({
        key: `${round}:${disc}:${copy}`,
        disc,
        peg: pegNumber,
        level: isLifted ? index : below,
        isLifted,
        isTop: index === peg.length - 1,
      })
    })
  })
  return placed.sort((a, b) => (a.key < b.key ? -1 : 1))
}

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

interface BoardProps {
  pegs: Pegs
  size: number
  lifted: number | null
  last: GameEvent | null
  round: number
  /** Whether the board takes no moves: the game is over, or Watch has it. */
  isLocked: boolean
  /** Seconds per move while Watch plays, which sets how fast discs fly. */
  watchSeconds: number | null
  readout: string
  boardRef: RefObject<HTMLDivElement | null>
  dispatch: (action: GameAction) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  pegs,
  size,
  lifted,
  last,
  round,
  isLocked,
  watchSeconds,
  readout,
  boardRef,
  dispatch,
  children,
}: BoardProps) {
  const press = useRef<Press | null>(null)
  const [hovered, setHovered] = useState<number | null>(null)
  const [drag, setDrag] = useState<Drag | null>(null)

  const tops = pegs.map(topDisc)
  const discs = placeDiscs(pegs, tops, lifted, round)

  const levels = Math.max(size + 2, 7)
  const unit = (100 - BASE - TOP) / levels
  const pegX = (peg: number) => ((peg * 2 + 1) / 6) * 100
  const levelY = (level: number) => BASE + level * unit
  const discWidth = (disc: number) => {
    const share = size > 1 ? (disc - 1) / (size - 1) : 1
    const clamped = Math.max(0, Math.min(share, 1))
    return (NARROWEST + (WIDEST - NARROWEST) * clamped) / 3
  }

  const active = isLocked ? null : lifted
  const canGo = PEG_NUMBERS.map(
    (peg) => active !== null && peg !== active && canMove(pegs, active, peg),
  )
  const aim = drag ? drag.over : hovered
  const pointed =
    !isLocked && lifted === null && hovered !== null && tops[hovered] > 0
      ? hovered
      : null

  function pegAt(x: number): number {
    const rect = boardRef.current?.getBoundingClientRect()
    if (!rect || rect.width === 0) return 0
    const peg = Math.floor(((x - rect.left) / rect.width) * 3)
    return Math.max(0, Math.min(peg, 2))
  }

  function handlePointerDown(event: PointerEvent<HTMLDivElement>) {
    if (event.pointerType === 'mouse' && event.button !== 0) return
    const peg = pegAt(event.clientX)
    const canDrag =
      !isLocked && tops[peg] > 0 && (lifted === null || lifted === peg)
    press.current = {
      id: event.pointerId,
      peg,
      x: event.clientX,
      y: event.clientY,
      canDrag,
      isDragging: false,
      wasLifted: lifted === peg,
    }
    if (canDrag) event.currentTarget.setPointerCapture(event.pointerId)
  }

  function handlePointerMove(event: PointerEvent<HTMLDivElement>) {
    const peg = pegAt(event.clientX)
    if (event.pointerType === 'mouse') setHovered(peg)
    const down = press.current
    if (!down || down.id !== event.pointerId || !down.canDrag) return
    const dx = event.clientX - down.x
    const dy = event.clientY - down.y
    if (!down.isDragging && Math.hypot(dx, dy) < DRAG_START) return
    if (!down.isDragging) {
      down.isDragging = true
      if (!down.wasLifted) dispatch({ type: 'pick', peg: down.peg })
    }
    setDrag({ from: down.peg, dx, dy, over: peg, wasLifted: down.wasLifted })
  }

  function handlePointerUp(event: PointerEvent<HTMLDivElement>) {
    const down = press.current
    if (!down || down.id !== event.pointerId) return
    press.current = null
    if (down.isDragging) {
      setDrag(null)
      dispatch({ type: 'drop', from: down.peg, to: pegAt(event.clientX) })
    } else {
      dispatch({ type: 'pick', peg: down.peg })
    }
  }

  function handlePointerCancel() {
    if (press.current?.isDragging) dispatch({ type: 'letGo' })
    press.current = null
    setDrag(null)
  }

  // Enter or Space on a focused peg. Mouse and touch go through the pointer
  // handlers above, so their clicks, which have a detail of 1 or more, don't
  // count.
  function handleClick(event: MouseEvent<HTMLButtonElement>, peg: number) {
    if (event.detail === 0) dispatch({ type: 'pick', peg })
  }

  function describePeg(peg: number): string {
    const name = `${capitalize(PEG_NAMES[peg])} peg, key ${peg + 1}`
    const discsOn = pegs[peg]?.length ?? 0
    if (discsOn === 0 && active === null) return `${name}: empty`
    const what =
      discsOn === 0
        ? 'empty'
        : `${count(discsOn, 'disc')}, disc ${tops[peg]} on top`
    if (active === null) return `${name}: ${what}`
    if (active === peg) return `${name}: ${what}, lifted`
    const verdict = canGo[peg] ? 'can go here' : 'can’t go here'
    return `${name}: ${what}. The lifted disc ${verdict}`
  }

  const timing = (
    watchSeconds === null
      ? {}
      : {
          '--lift-time': `${watchSeconds * 0.3}s`,
          '--across-time': `${watchSeconds * 0.25}s`,
          '--down-time': `${watchSeconds * 0.25}s`,
        }
  ) as CSSProperties

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={drag ? 'board is-dragging' : 'board'}
          style={timing}
          tabIndex={-1}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerCancel}
          onPointerLeave={(event) => {
            if (event.pointerType === 'mouse') setHovered(null)
          }}
        >
          <div className="base" aria-hidden="true" />
          {PEG_NUMBERS.map((peg) => (
            <span
              key={peg}
              className="peg-key"
              aria-hidden="true"
              style={{ '--x': pegX(peg) } as CSSProperties}
            >
              {peg + 1}
            </span>
          ))}

          {/* Where the tower has to go: outlines on the right peg. */}
          {Array.from({ length: size }, (_, level) => (
            <div
              key={`goal-${level}`}
              className="goal"
              aria-hidden="true"
              style={
                {
                  '--x': pegX(2),
                  '--y': levelY(level),
                  '--w': discWidth(size - level),
                  '--h': unit,
                } as CSSProperties
              }
            />
          ))}

          {PEG_NUMBERS.map((peg) => {
            const classes = ['peg']
            if (tops[peg] > 0 && !isLocked) classes.push('has-disc')
            return (
              <button
                key={peg}
                type="button"
                className={classes.join(' ')}
                style={{ '--peg': peg } as CSSProperties}
                aria-label={describePeg(peg)}
                aria-pressed={active === peg}
                onClick={(event) => handleClick(event, peg)}
              >
                <span
                  className="pole"
                  style={
                    {
                      '--y': BASE,
                      '--h': (size + 0.6) * unit,
                    } as CSSProperties
                  }
                />
              </button>
            )
          })}

          {active !== null &&
            PEG_NUMBERS.filter((peg) => peg !== active).map((peg) => {
              const classes = [
                'drop-mark',
                canGo[peg] ? 'is-target' : 'is-blocked',
              ]
              if (aim === peg) classes.push('is-aim')
              return (
                <svg
                  key={peg}
                  className={classes.join(' ')}
                  viewBox="0 0 24 24"
                  aria-hidden="true"
                  style={
                    {
                      '--x': pegX(peg),
                      '--y': levelY((pegs[peg]?.length ?? 0) + 0.2),
                      '--h': unit * 0.8,
                    } as CSSProperties
                  }
                >
                  <path d={canGo[peg] ? ARROW : CROSS} />
                </svg>
              )
            })}

          {discs.map(({ key, disc, peg, level, isLifted, isTop }) => {
            const isDragged = drag !== null && drag.from === peg && isLifted
            const offset = isDragged ? `${drag.dx}px ${drag.dy}px` : undefined
            const classes = ['disc', `disc-${disc}`]
            let y = levelY(level)
            if (isLifted && !(isDragged && !drag.wasLifted)) {
              y = levelY(size + 1)
              classes.push('is-lifted')
            }
            if (isDragged) classes.push('is-dragged')
            if (isTop && peg === pointed) classes.push('is-pointed')
            if (
              last?.type === 'moved' &&
              !last.isDragged &&
              last.disc === disc &&
              last.move.to === peg &&
              isTop
            ) {
              classes.push('is-landing')
            }
            return (
              <div
                key={key}
                className={classes.join(' ')}
                aria-hidden="true"
                style={
                  {
                    '--x': pegX(peg),
                    '--y': y,
                    '--w': discWidth(disc),
                    '--h': unit,
                    '--level': level,
                    translate: offset,
                  } as CSSProperties
                }
              >
                {disc}
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" role="status">
        {readout}
      </p>
    </div>
  )
}
