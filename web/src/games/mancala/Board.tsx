import { useId, useRef, useState } from 'react'
import type {
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
  Ref,
} from 'react'
import { pitNumber, stoneCount } from './describe.ts'
import { isExtraTurn, nextPit, oppositePit, pitsOf, storeOf } from './game.ts'
import { isSpot, otherPlayer, sowing, stonesIn } from './gameState.ts'
import {
  HEIGHT,
  PIT_RADIUS,
  STORE_WIDTH,
  TRAY_BOTTOM,
  TRAY_HEIGHT,
  TRAY_TOP,
  WIDTH,
  centerOf,
  columnOf,
  handOf,
  isStore,
  labelOf,
  pitAt,
  stonesOf,
} from './layout.ts'
import type { Point } from './layout.ts'
import { PLAYERS } from './types.ts'
import type { Board as BoardData, Frame, Move, Player } from './types.ts'

/** Green's symbol is a circle and purple's a diamond: color is never the only cue. */
const SYMBOLS: Record<Player, string> = {
  green: 'M12 5a7 7 0 1 0 0 14a7 7 0 0 0 0-14z',
  purple: 'M12 3.2 20.8 12 12 20.8 3.2 12z',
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

/** A player's symbol, `size` wide, centered on `at`. */
function Mark({
  player,
  at,
  size,
}: {
  player: Player
  at: Point
  size: number
}) {
  return (
    <path
      className={`mark mark-${player}`}
      d={SYMBOLS[player]}
      transform={`translate(${at.x - size / 2} ${at.y - size / 2}) scale(${size / 24})`}
    />
  )
}

const SPOTS = Array.from({ length: 14 }, (_, index) => index)

/** The pits of `player`, as far as `pitsOf` knows them so far. */
function ownPits(player: Player): number[] {
  const pits: unknown = pitsOf(player)
  return Array.isArray(pits) ? pits.filter((pit) => isSpot(pit)) : []
}

/**
 * The pits and stores that the stones in `pit` go to, one per stone, as
 * `nextPit` says. It stops where `nextPit` goes nowhere.
 */
function pathFrom(board: BoardData, pit: number, player: Player): number[] {
  const path: number[] = []
  let at = pit
  const stones = Math.min(stonesIn(board, pit), 48)
  for (let stone = 0; stone < stones; stone++) {
    const next = nextPit(at, player)
    if (!isSpot(next) || next === at) break
    path.push(next)
    at = next
  }
  return path
}

interface Preview {
  path: number[]
  /** Where the last stone lands, as the path shows. */
  last: number | null
  /** The last stone lands in the player's store. */
  again: boolean
  /** The pit across whose stones the move takes, if it captures. */
  target: number | null
  /** How many stones the capture takes, the last one included. */
  taken: number
}

function previewOf(board: BoardData, pit: number, player: Player): Preview {
  const path = pathFrom(board, pit, player)
  const { board: after, last } = sowing(board, pit, player)
  const across =
    ownPits(player).includes(last) && stonesIn(after, last) === 1
      ? oppositePit(last)
      : null
  const target =
    across !== null && ownPits(otherPlayer(player)).includes(across)
      ? across
      : null
  return {
    path,
    last: path.at(-1) ?? null,
    again: isExtraTurn(last, player),
    target,
    taken: target === null ? 0 : 1 + stonesIn(after, target),
  }
}

/** The ring around a pit or store, a little outside it. */
function Ring({ index, className }: { index: number; className: string }) {
  const { x, y } = centerOf(index)
  if (isStore(index)) {
    const width = STORE_WIDTH + 12
    const height = TRAY_BOTTOM - TRAY_TOP + 12
    return (
      <rect
        className={className}
        x={x - width / 2}
        y={y - height / 2}
        width={width}
        height={height}
        rx={width / 2}
      />
    )
  }
  return <circle className={className} cx={x} cy={y} r={PIT_RADIUS + 7} />
}

/** A count to show: a whole number, or ? if a step put something else there. */
function countText(value: unknown): string {
  return Number.isInteger(value) && (value as number) >= 0 ? String(value) : '?'
}

interface Cursor {
  pit: number
  source: 'mouse' | 'touch' | 'keyboard'
}

interface BoardProps {
  board: BoardData
  /** The player who picks a pit now, or null while nobody can. */
  turn: Player | null
  /** Whose tray is lit: the player to move, or the one whose move is shown. */
  mover: Player | null
  /** The computer is about to move. */
  isWaiting: boolean
  /** The picture of a move being shown, if one is. */
  frame: Frame | null
  lastMove: Move | null
  /** What is going on, for the line under the board. */
  status: string
  onSow: (pit: number) => void
  ref?: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  turn,
  mover,
  isWaiting,
  frame,
  lastMove,
  status,
  onSow,
  ref,
  children,
}: BoardProps) {
  const readoutId = useId()
  const lastPointerType = useRef('mouse')
  const [cursor, setCursor] = useState<Cursor | null>(null)

  const mine = turn === null ? [] : ownPits(turn)
  // Left to right, the way the arrow keys go.
  const order = [...new Set(mine)]
    .filter((pit) => !isStore(pit))
    .sort((a, b) => columnOf(a) - columnOf(b))
  const playable = order.filter((pit) => stonesIn(board, pit) > 0)
  const active = cursor && order.includes(cursor.pit) ? cursor.pit : null
  const preview =
    active !== null && turn !== null && playable.includes(active)
      ? previewOf(board, active, turn)
      : null

  const storeOwner = (index: number) =>
    PLAYERS.find((player) => storeOf(player) === index) ?? null

  function pitAtPointer(event: MouseEvent<HTMLElement>): number | null {
    const rect = event.currentTarget.getBoundingClientRect()
    return pitAt({
      x: ((event.clientX - rect.left) / rect.width) * WIDTH,
      y: ((event.clientY - rect.top) / rect.height) * HEIGHT,
    })
  }

  function sowPit(pit: number) {
    if (playable.includes(pit)) onSow(pit)
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'touch') return
    const pit = pitAtPointer(event)
    setCursor((current) =>
      pit === null
        ? current?.source === 'mouse'
          ? null
          : current
        : current?.source === 'mouse' && current.pit === pit
          ? current
          : { pit, source: 'mouse' },
    )
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    if (event.pointerType !== 'touch' && cursor?.source === 'mouse') {
      setCursor(null)
    }
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    const pit = pitAtPointer(event)
    if (pit === null) return
    if (lastPointerType.current !== 'touch') {
      sowPit(pit)
      return
    }
    // Fingers can't hover: the first tap shows where the stones go, the
    // second sows them.
    if (!playable.includes(pit)) {
      setCursor(null)
    } else if (cursor?.source === 'touch' && cursor.pit === pit) {
      sowPit(pit)
      setCursor(null)
    } else {
      setCursor({ pit, source: 'touch' })
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const { key } = event
    const at = active === null ? -1 : order.indexOf(active)
    const first = playable[0] ?? order[0]
    let pit: number | undefined
    if (key === 'ArrowLeft') {
      pit = at === -1 ? first : order[Math.max(at - 1, 0)]
    } else if (key === 'ArrowRight') {
      pit = at === -1 ? first : order[Math.min(at + 1, order.length - 1)]
    } else if (key === 'Home') {
      pit = order[0]
    } else if (key === 'End') {
      pit = order.at(-1)
    } else if (key === 'Enter' || key === ' ') {
      if (active !== null) sowPit(active)
      pit = active ?? first
    } else {
      return
    }
    event.preventDefault()
    if (pit !== undefined) setCursor({ pit, source: 'keyboard' })
  }

  let focused = ''
  if (active !== null && cursor?.source !== 'mouse') {
    const stones = stonesIn(board, active)
    focused = `Pit ${pitNumber(active)}: `
    if (stones === 0) {
      focused += 'empty. '
    } else {
      focused += stoneCount(stones)
      if (preview?.again) focused += ', ending in your store: another turn'
      if (preview?.target != null) {
        focused += `, ending in an empty pit: you take ${preview.taken}`
      }
      focused += cursor?.source === 'touch' ? '. Tap again to sow. ' : '. '
    }
  }

  const classes = ['board']
  if (turn !== null) classes.push('is-playable')
  if (isWaiting) classes.push('is-waiting')

  const showLast = frame === null && preview === null && lastMove !== null
  const pathCounts = new Map<number, number>()
  for (const index of preview?.path ?? []) {
    pathCounts.set(index, (pathCounts.get(index) ?? 0) + 1)
  }
  const hand =
    frame &&
    (frame.kind === 'pick' || frame.kind === 'drop') &&
    isSpot(frame.hand)
      ? frame.hand
      : null

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label="Board. Move between your pits with the arrow keys, and press Enter to sow one."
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
          <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} aria-hidden="true">
            {PLAYERS.map((player) => (
              <rect
                key={player}
                className={
                  mover === player
                    ? `tray tray-${player} is-turn`
                    : `tray tray-${player}`
                }
                x={104}
                y={player === 'purple' ? TRAY_TOP : TRAY_BOTTOM - TRAY_HEIGHT}
                width={592}
                height={TRAY_HEIGHT}
                rx={TRAY_HEIGHT / 2}
              />
            ))}

            {SPOTS.map((index) => {
              const { x, y } = centerOf(index)
              const spotClasses = [isStore(index) ? 'store' : 'pit']
              const owner = isStore(index) ? storeOwner(index) : null
              if (owner) spotClasses.push(`store-${owner}`)
              if (playable.includes(index)) spotClasses.push('is-playable')
              if (frame?.taken.includes(index)) {
                spotClasses.push('is-taken')
              }
              if (hand === index && frame?.kind === 'drop') {
                spotClasses.push('is-landing')
              }
              if (showLast && lastMove.pit === index) {
                spotClasses.push(`is-from from-${lastMove.player}`)
              }
              const stones = stonesOf(
                Math.min(stonesIn(board, index), 96),
                index,
              )
              return (
                <g key={index} className={spotClasses.join(' ')}>
                  {isStore(index) ? (
                    <rect
                      className="well"
                      x={x - STORE_WIDTH / 2}
                      y={TRAY_TOP}
                      width={STORE_WIDTH}
                      height={TRAY_BOTTOM - TRAY_TOP}
                      rx={STORE_WIDTH / 2}
                    />
                  ) : (
                    <circle className="well" cx={x} cy={y} r={PIT_RADIUS} />
                  )}
                  {stones.map((stone, number) => (
                    <g
                      key={number}
                      transform={`translate(${x + stone.x} ${y + stone.y})`}
                    >
                      <g className={`stone shade-${stone.shade}`}>
                        <circle r={stone.r} />
                        <circle
                          className="shine"
                          cx={-stone.r * 0.32}
                          cy={-stone.r * 0.36}
                          r={stone.r * 0.34}
                        />
                      </g>
                    </g>
                  ))}
                </g>
              )
            })}

            {preview?.target != null && turn && (
              <Ring
                index={preview.target}
                className={`target target-${turn}`}
              />
            )}
            {preview?.again && turn && isSpot(preview.last) && (
              <Ring index={preview.last} className={`target target-${turn}`} />
            )}
            {[...pathCounts.keys()].map((index) => (
              <Ring
                key={index}
                index={index}
                className={
                  index === preview?.last
                    ? `path path-last path-${turn}`
                    : 'path'
                }
              />
            ))}
            {active !== null && <Ring index={active} className="cursor-ring" />}
            {showLast && isSpot(lastMove.last) && !isStore(lastMove.last) && (
              <Ring index={lastMove.last} className="last-ring" />
            )}

            {SPOTS.map((index) => {
              const { x, y } = labelOf(index)
              const owner = isStore(index) ? storeOwner(index) : null
              const count = countText(board[index])
              return (
                <g
                  key={index}
                  className={isStore(index) ? 'count store-count' : 'count'}
                >
                  {owner && (
                    <Mark player={owner} at={{ x: x - 18, y }} size={22} />
                  )}
                  <text x={owner ? x + 12 : x} y={y}>
                    {count}
                  </text>
                </g>
              )
            })}

            {[...pathCounts].map(([index, count]) => {
              if (count < 2) return null
              const { x, y } = handOf(index)
              return (
                <text key={index} className="laps" x={x + 30} y={y}>
                  ×{count}
                </text>
              )
            })}

            {hand !== null && frame && lastMove && (
              <g
                className={`hand hand-${lastMove.player}`}
                style={{
                  transform: `translate(${handOf(hand).x}px, ${handOf(hand).y}px)`,
                }}
              >
                <circle r={frame.holding > 0 ? 19 : 9} />
                {frame.holding > 0 && <text>{frame.holding}</text>}
              </g>
            )}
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
