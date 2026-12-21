/** Puts the functions in game.ts together into a game that can be played. */
import {
  dropDisc,
  isFull,
  lineOfFour,
  minimax,
  nextDisc,
  validColumns,
  winner,
  winningColumn,
} from './game.ts'
import { COLS, DIRECTIONS, EMPTY_BOARD, ROWS } from './types.ts'
import type {
  Board,
  Cell,
  Disc,
  GameState,
  Level,
  Opponent,
  Options,
  Players,
  Score,
  Tally,
} from './types.ts'

/** How many discs ahead the computer looks on Hard, its own next included. */
export const HARD_DEPTH = 5

export type GameAction =
  | { type: 'drop'; col: number }
  | { type: 'new' }
  | { type: 'players'; players: Players }
  | { type: 'level'; level: Level }

export function otherDisc(disc: Disc): Disc {
  return disc === 'red' ? 'yellow' : 'red'
}

export function opponentOf({ players, level }: Options): Opponent {
  return players === 2 ? 'friend' : level
}

export function isOver(board: Board): boolean {
  return winner(board) !== null || isFull(board)
}

/** A number for each cell, `row * COLS + col`, to keep cells in a set. */
export function cellNumber({ col, row }: Cell): number {
  return row * COLS + col
}

/** Every cell that is part of four in a row: usually none. */
export function litCells(board: Board): Set<number> {
  const lit = new Set<number>()
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      for (const direction of DIRECTIONS) {
        for (const cell of lineOfFour(board, { col, row }, direction)) {
          lit.add(cellNumber(cell))
        }
      }
    }
  }
  return lit
}

export function startGame(
  { players, level }: Options,
  tally: Tally,
): GameState {
  return { players, level, board: EMPTY_BOARD, lastMove: null, tally }
}

/** The score with the result of this board added, if its game is over. */
function addResult(score: Score, board: Board): Score {
  const won = winner(board)
  if (won !== null) return { ...score, [won.disc]: score[won.disc] + 1 }
  if (isFull(board)) return { ...score, draws: score.draws + 1 }
  return score
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'drop': {
      if (isOver(state.board)) return state
      const disc = nextDisc(state.board)
      const board = dropDisc(state.board, action.col, disc)
      if (board === state.board) return state

      const opponent = opponentOf(state)
      const score = addResult(state.tally[opponent], board)
      const tally =
        score === state.tally[opponent]
          ? state.tally
          : { ...state.tally, [opponent]: score }
      return { ...state, board, lastMove: { col: action.col, disc }, tally }
    }

    case 'new':
      return startGame(state, state.tally)

    case 'players':
      return startGame({ ...state, players: action.players }, state.tally)

    case 'level':
      return startGame({ ...state, level: action.level }, state.tally)
  }
}

/**
 * The columns where `disc` does best if both play well for `depth` discs,
 * this one included, and how well that is: 1, 0 or -1.
 */
export function bestColumns(
  board: Board,
  disc: Disc,
  depth = HARD_DEPTH,
): { columns: number[]; result: number } {
  const columns = validColumns(board)
  const results = columns.map((col) =>
    minimax(dropDisc(board, col, disc), disc, depth - 1),
  )
  const result = Math.max(...results)
  return {
    columns: columns.filter((_, index) => results[index] === result),
    result,
  }
}

/** The columns nearest to the middle, where most lines of four pass. */
function middleMost(columns: readonly number[]): number[] {
  const middle = (COLS - 1) / 2
  const distance = (col: number) => Math.abs(col - middle)
  const nearest = Math.min(...columns.map(distance))
  return columns.filter((col) => distance(col) === nearest)
}

/**
 * The column for the computer's next disc, or -1 if it finds none.
 *
 * - Easy: any column with room.
 * - Medium: a column that wins, else one that blocks a win, else any.
 * - Hard: a column that wins, else one of the best by minimax, nearest to
 *   the middle. When every column loses, it blocks where it can.
 */
export function computerMove(
  board: Board,
  level: Level,
  random: () => number = Math.random,
): number {
  const pick = (columns: readonly number[]) =>
    columns.length === 0 ? -1 : columns[Math.floor(random() * columns.length)]
  const disc = nextDisc(board)

  if (level === 'easy') return pick(validColumns(board))

  const win = winningColumn(board, disc)
  if (win !== -1) return win
  const block = winningColumn(board, otherDisc(disc))

  if (level === 'hard') {
    const best = bestColumns(board, disc)
    if (best.result === -1 && block !== -1) return block
    return pick(middleMost(best.columns))
  }

  return block !== -1 ? block : pick(validColumns(board))
}
