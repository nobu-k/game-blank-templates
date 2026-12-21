/** Puts the functions in game.ts together into a game that can be played. */
import {
  capture,
  chooseMove,
  isExtraTurn,
  isOver,
  pitsOf,
  sow,
  sweep,
} from './game.ts'
import { PITS, START_STONES } from './types.ts'
import type {
  Board,
  Frame,
  GameState,
  Level,
  Match,
  Move,
  Options,
  Player,
} from './types.ts'

export type GameAction =
  | { type: 'sow'; pit: number; animate: boolean }
  | { type: 'tick' }
  | { type: 'new' }
  | { type: 'options'; options: Partial<Options> }

/** Every stone in the game: no move can sow more. */
const ALL_STONES = 2 * PITS * START_STONES

export function otherPlayer(player: Player): Player {
  return player === 'green' ? 'purple' : 'green'
}

/** Whether `index` is a pit or store on the board. */
export function isSpot(index: unknown): index is number {
  return (
    Number.isInteger(index) && (index as number) >= 0 && (index as number) < 14
  )
}

/**
 * The stones in a pit or store. A step that isn't finished yet can put
 * something other than a whole number there: that counts as none.
 */
export function stonesIn(board: Board, index: number): number {
  const stones = board[index]
  return Number.isInteger(stones) && stones > 0 ? stones : 0
}

/**
 * What a step returned, if it is a board. A step that forgot to return gets
 * a clear message on the page, instead of a crash somewhere else later.
 */
function asBoard(name: string, value: unknown): Board {
  if (Array.isArray(value)) return value
  throw new Error(`${name} returned ${String(value)} instead of a board.`)
}

/** `sow`, with its result checked like `asBoard` does. */
export function sowing(
  board: Board,
  pit: number,
  player: Player,
): { board: Board; last: number } {
  const result: unknown = sow([...board], pit, player)
  if (typeof result === 'object' && result !== null && 'board' in result) {
    const { board: sown, last } = result as { board: unknown; last: number }
    return { board: asBoard('sow', sown), last }
  }
  throw new Error(`sow returned ${String(result)} instead of { board, last }.`)
}

/** Four stones in every pit, and none in the stores. */
export function startBoard(): number[] {
  return Array.from({ length: 14 }, (_, index) =>
    index === 6 || index === 13 ? 0 : START_STONES,
  )
}

/** A new game, which green begins. */
export function newGame(): GameState {
  return { board: startBoard(), turn: 'green' }
}

export function startMatch({ players, level }: Options): Match {
  return {
    players,
    level,
    game: newGame(),
    lastMove: null,
    frames: [],
    frame: 0,
  }
}

/** The pits that `player` can sow: their own pits that hold stones. */
export function playablePits(board: Board, player: Player): number[] {
  const pits = pitsOf(player)
  if (!Array.isArray(pits)) return []
  return pits.filter((pit) => isSpot(pit) && stonesIn(board, pit) > 0)
}

/** Whether the player whose turn it is can sow `pit` now. */
export function canSow(game: GameState, pit: number): boolean {
  return (
    !isOver(game.board) && playablePits(game.board, game.turn).includes(pit)
  )
}

/** A copy of `board` with `stones` in `pit`. */
function withStones(board: Board, pit: number, stones: number): number[] {
  const copy = [...board]
  copy[pit] = stones
  return copy
}

/** The pits and stores that hold fewer stones in `after` than in `before`. */
function emptied(before: Board, after: Board): number[] {
  const pits: number[] = []
  for (let index = 0; index < 14; index++) {
    if (stonesIn(after, index) < stonesIn(before, index)) pits.push(index)
  }
  return pits
}

/** How many stones the pits in `pits` lost from `before` to `after`. */
function stonesMoved(
  before: Board,
  after: Board,
  pits: readonly number[],
): number {
  return pits.reduce(
    (sum, pit) => sum + stonesIn(before, pit) - stonesIn(after, pit),
    0,
  )
}

/**
 * The pictures of a move: the stones picked up, then the board after each
 * stone, by sowing one stone, then two, and so on. That shows the sowing
 * just as `sow` does it. Then a capture and a sweep, if there are any.
 */
function framesOf(
  board: Board,
  pit: number,
  player: Player,
  sown: Board,
  captured: Board,
  final: Board,
): Frame[] {
  const stones = stonesIn(board, pit)
  if (stones > ALL_STONES) return []
  const frames: Frame[] = [
    {
      kind: 'pick',
      board: withStones(board, pit, 0),
      hand: pit,
      holding: stones,
      taken: [],
    },
  ]
  for (let dropped = 1; dropped <= stones; dropped++) {
    const step = sowing(withStones(board, pit, dropped), pit, player)
    frames.push({
      kind: 'drop',
      board: step.board,
      hand: step.last,
      holding: stones - dropped,
      taken: [],
    })
  }
  const hand = frames[frames.length - 1].hand
  const capturedPits = emptied(sown, captured)
  if (capturedPits.length > 0) {
    frames.push({
      kind: 'capture',
      board: captured,
      hand,
      holding: 0,
      taken: capturedPits,
    })
  }
  const sweptPits = emptied(captured, final)
  if (sweptPits.length > 0) {
    frames.push({
      kind: 'sweep',
      board: final,
      hand,
      holding: 0,
      taken: sweptPits,
    })
  }
  return frames
}

/**
 * The player whose turn it is sows `pit`: the game after it, what
 * happened, and the pictures that show it happening.
 */
export function playMove(
  game: GameState,
  pit: number,
): { game: GameState; move: Move; frames: Frame[] } {
  const { board, turn: player } = game
  const { board: sown, last } = sowing(board, pit, player)
  const captured = asBoard('capture', capture([...sown], last, player))
  const again = isExtraTurn(last, player)
  const over = isOver(captured)
  const final = over ? asBoard('sweep', sweep([...captured])) : captured
  const move: Move = {
    player,
    pit,
    stones: stonesIn(board, pit),
    last,
    again: again && !over,
    captured: stonesMoved(sown, captured, emptied(sown, captured)),
    swept: stonesMoved(captured, final, emptied(captured, final)),
  }
  return {
    game: { board: final, turn: again || over ? player : otherPlayer(player) },
    move,
    frames: framesOf(board, pit, player, sown, captured, final),
  }
}

export function matchReducer(match: Match, action: GameAction): Match {
  switch (action.type) {
    case 'sow': {
      // A move waits until the one before it has been shown.
      if (match.frame < match.frames.length) return match
      if (!canSow(match.game, action.pit)) return match
      const { game, move, frames } = playMove(match.game, action.pit)
      return {
        ...match,
        game,
        lastMove: move,
        frames: action.animate ? frames : [],
        frame: 0,
      }
    }

    case 'tick':
      if (match.frame >= match.frames.length) return match
      return { ...match, frame: match.frame + 1 }

    case 'new':
      return startMatch(match)

    case 'options':
      return startMatch({ ...match, ...action.options })
  }
}

/** How long a picture of a move stays, in milliseconds. */
export function frameDuration(frame: Frame, stones: number): number {
  switch (frame.kind) {
    case 'pick':
      return 320
    case 'drop':
      // Quicker when there are many stones to sow.
      return Math.round(Math.min(260, Math.max(90, 2600 / Math.max(stones, 1))))
    case 'capture':
      return 750
    case 'sweep':
      return 900
  }
}

/**
 * The pit the computer sows next, or undefined if it finds none.
 *
 * - Easy: any pit with stones.
 * - Medium: one that gives it another turn, else one that captures (see
 *   `chooseMove`).
 */
export function computerMove(
  board: Board,
  player: Player,
  level: Level,
  random: () => number = Math.random,
): number | undefined {
  if (level === 'medium') return chooseMove(board, player, random)
  const pits = playablePits(board, player)
  return pits[Math.floor(random() * pits.length)]
}
