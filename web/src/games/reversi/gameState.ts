/** Puts the functions in game.ts together into a game that can be played. */
import {
  flipsFor,
  legalMoves,
  mostFlips,
  nextPlayer,
  placeDiscs,
  squareValue,
} from './game.ts'
import { SIZE } from './types.ts'
import type {
  Board,
  Cell,
  GameState,
  Level,
  Options,
  Player,
  Players,
  Square,
} from './types.ts'

export type GameAction =
  | { type: 'play'; cell: Cell }
  | { type: 'new' }
  | { type: 'players'; players: Players }
  | { type: 'level'; level: Level }

export function otherPlayer(player: Player): Player {
  return player === 'yellow' ? 'purple' : 'yellow'
}

export function sameCell(a: Cell, b: Cell): boolean {
  return a.col === b.col && a.row === b.row
}

export function isOnBoard({ col, row }: Cell): boolean {
  return col >= 0 && col < SIZE && row >= 0 && row < SIZE
}

/** An empty board with two discs of each player crossed in the middle. */
export function startBoard(): Board {
  const board = Array.from({ length: SIZE }, () =>
    Array<Square>(SIZE).fill(null),
  )
  const middle = SIZE / 2
  board[middle - 1][middle - 1] = 'purple'
  board[middle - 1][middle] = 'yellow'
  board[middle][middle - 1] = 'yellow'
  board[middle][middle] = 'purple'
  return board
}

export function startGame({ players, level }: Options): GameState {
  return {
    players,
    level,
    board: startBoard(),
    turn: 'yellow',
    lastMove: null,
    passed: null,
  }
}

export function isLegal(board: Board, cell: Cell, player: Player): boolean {
  return legalMoves(board, player).some((move) => sameCell(move, cell))
}

/** The board after `player` puts a disc on `cell` and flips what it traps. */
export function play(board: Board, cell: Cell, player: Player): Board {
  return placeDiscs(board, [cell, ...flipsFor(board, cell, player)], player)
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'play': {
      const { board, turn } = state
      if (turn === null || !isLegal(board, action.cell, turn)) return state
      const flipped = flipsFor(board, action.cell, turn)
      const next = placeDiscs(board, [action.cell, ...flipped], turn)
      if (next === board) return state

      const nextTurn = nextPlayer(next, turn)
      return {
        ...state,
        board: next,
        turn: nextTurn,
        lastMove: { player: turn, cell: action.cell, flipped },
        passed: nextTurn === turn ? otherPlayer(turn) : null,
      }
    }

    case 'new':
      return startGame(state)

    case 'players':
      return startGame({ ...state, players: action.players })

    case 'level':
      return startGame({ ...state, level: action.level })
  }
}

/**
 * The values of the squares that `player` holds, minus those of the squares
 * the other player holds.
 */
export function positionScore(board: Board, player: Player): number {
  let score = 0
  board.forEach((squares, row) =>
    squares.forEach((square, col) => {
      if (square === null) return
      const value = squareValue({ col, row })
      score += square === player ? value : -value
    }),
  )
  return score
}

/**
 * The cell for the computer's next disc, or null if it finds none.
 *
 * - Easy: any move.
 * - Medium: the move that flips the most discs.
 * - Hard: the move after which it holds the best squares, as `squareValue`
 *   rates them, even after the other player's best answer. Of equally good
 *   moves, one that leaves the other player the fewest moves.
 */
export function computerMove(
  board: Board,
  player: Player,
  level: Level,
  random: () => number = Math.random,
): Cell | null {
  const pick = (cells: readonly Cell[]) =>
    cells.length === 0 ? null : cells[Math.floor(random() * cells.length)]
  const moves = legalMoves(board, player)

  if (level === 'easy') return pick(moves)
  if (level === 'medium') return mostFlips(board, player)

  const other = otherPlayer(player)
  const rated = moves.map((move) => {
    const after = play(board, move, player)
    const replies = legalMoves(after, other)
    const scores = replies.map((reply) =>
      positionScore(play(after, reply, other), player),
    )
    const score =
      replies.length > 0 ? Math.min(...scores) : positionScore(after, player)
    return { move, score, replies: replies.length }
  })
  const bestScore = Math.max(...rated.map(({ score }) => score))
  const best = rated.filter(({ score }) => score === bestScore)
  const fewestReplies = Math.min(...best.map(({ replies }) => replies))
  return pick(
    best
      .filter(({ replies }) => replies === fewestReplies)
      .map(({ move }) => move),
  )
}
