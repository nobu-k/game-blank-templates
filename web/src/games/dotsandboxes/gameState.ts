/** Puts the functions in game.ts together into a game that can be played. */
import {
  allLines,
  chooseLine,
  drawLine,
  isDrawn,
  isOver,
  scores,
} from './game.ts'
import { onBoard } from './geometry.ts'
import type {
  GameState,
  Level,
  Line,
  Match,
  Move,
  Options,
  Owners,
  Player,
} from './types.ts'

export type GameAction =
  | { type: 'draw'; line: Line }
  | { type: 'new' }
  | { type: 'options'; options: Partial<Options> }

export function otherPlayer(player: Player): Player {
  return player === 'blue' ? 'red' : 'blue'
}

/** A board of `size` × `size` boxes without lines, and blue to begin. */
export function newGame(size: number): GameState {
  return {
    size,
    lines: [],
    owners: Array.from({ length: size }, () =>
      Array<Player | null>(size).fill(null),
    ),
    turn: 'blue',
  }
}

export function startMatch({ players, level, size }: Options): Match {
  return { players, level, size, game: newGame(size), moves: [] }
}

/** How many boxes have an owner in `after` but had none in `before`. */
export function countTaken(before: Owners, after: Owners): number {
  let taken = 0
  before.forEach((row, rowIndex) =>
    row.forEach((owner, col) => {
      if (owner === null && (after[rowIndex]?.[col] ?? null) !== null) taken++
    }),
  )
  return taken
}

export function matchReducer(match: Match, action: GameAction): Match {
  switch (action.type) {
    case 'draw': {
      const { game } = match
      const { line } = action
      if (isOver(game) || !onBoard(line, game.size)) return match
      if (isDrawn(game.lines, line)) return match

      const next = drawLine(game, line)
      const move: Move = {
        line,
        player: game.turn,
        taken: countTaken(game.owners, next.owners),
      }
      return { ...match, game: next, moves: [...match.moves, move] }
    }

    case 'new':
      return startMatch(match)

    case 'options':
      return startMatch({ ...match, ...action.options })
  }
}

/**
 * The line the computer draws next, or undefined if it finds none.
 *
 * - Easy: any free line.
 * - Medium: a line that takes a box, else one that gives none away (see
 *   `chooseLine`).
 */
export function computerLine(
  game: GameState,
  level: Level,
  random: () => number = Math.random,
): Line | undefined {
  if (level === 'medium') return chooseLine(game, random)
  const free = allLines(game.size).filter((line) => !isDrawn(game.lines, line))
  return free[Math.floor(random() * free.length)]
}

/** The player with more boxes, or null for a draw. */
export function winnerOf(game: GameState): Player | null {
  const { blue, red } = scores(game.owners)
  if (blue === red) return null
  return blue > red ? 'blue' : 'red'
}

/** The moves of the latest turn: the last moves, all by the same player. */
export function lastTurn(moves: readonly Move[]): Move[] {
  const last = moves.at(-1)
  if (!last) return []
  let start = moves.length - 1
  while (start > 0 && moves[start - 1].player === last.player) start--
  return moves.slice(start)
}
