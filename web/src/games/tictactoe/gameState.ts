/** Puts the functions in game.ts together into a game that can be played. */
import {
  emptySquares,
  isFull,
  minimax,
  nextMark,
  placeMark,
  threeInARow,
  winner,
  winningMove,
} from './game.ts'
import { EMPTY_BOARD, LINES } from './types.ts'
import type {
  Board,
  GameState,
  Level,
  Line,
  Mark,
  Opponent,
  Options,
  Players,
  Score,
  Tally,
} from './types.ts'

export type GameAction =
  | { type: 'place'; square: number }
  | { type: 'new' }
  | { type: 'players'; players: Players }
  | { type: 'level'; level: Level }

export function otherMark(mark: Mark): Mark {
  return mark === 'X' ? 'O' : 'X'
}

export function opponentOf({ players, level }: Options): Opponent {
  return players === 2 ? 'friend' : level
}

export function isOver(board: Board): boolean {
  return winner(board) !== null || isFull(board)
}

/** Every line with three in a row: usually none, at most two. */
export function litLines(board: Board): Line[] {
  return LINES.filter((line) => threeInARow(board, line))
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
  if (won !== null) return { ...score, [won]: score[won] + 1 }
  if (isFull(board)) return { ...score, draws: score.draws + 1 }
  return score
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'place': {
      if (isOver(state.board)) return state
      const board = placeMark(state.board, action.square, nextMark(state.board))
      if (board === state.board) return state

      const opponent = opponentOf(state)
      const score = addResult(state.tally[opponent], board)
      const tally =
        score === state.tally[opponent]
          ? state.tally
          : { ...state.tally, [opponent]: score }
      return { ...state, board, lastMove: action.square, tally }
    }

    case 'new':
      return startGame(state, state.tally)

    case 'players':
      return startGame({ ...state, players: action.players }, state.tally)

    case 'level':
      return startGame({ ...state, level: action.level }, state.tally)
  }
}

/** The free squares where `mark` does best if both play perfectly after it. */
export function bestSquares(board: Board, mark: Mark): number[] {
  const squares = emptySquares(board)
  const scores = squares.map((square) =>
    minimax(placeMark(board, square, mark), mark),
  )
  const best = Math.max(...scores)
  return squares.filter((_, index) => scores[index] === best)
}

/**
 * The square for the computer's next mark, or -1 if it finds none.
 *
 * - Easy: any free square.
 * - Medium: a square that wins, else one that blocks a win, else any.
 * - Hard: a square that wins, else one of the best squares by minimax.
 */
export function computerMove(
  board: Board,
  level: Level,
  random: () => number = Math.random,
): number {
  const pick = (squares: readonly number[]) =>
    squares.length === 0 ? -1 : squares[Math.floor(random() * squares.length)]
  const mark = nextMark(board)

  if (level === 'easy') return pick(emptySquares(board))

  const win = winningMove(board, mark)
  if (win !== -1) return win
  if (level === 'hard') return pick(bestSquares(board, mark))

  const block = winningMove(board, otherMark(mark))
  return block !== -1 ? block : pick(emptySquares(board))
}
