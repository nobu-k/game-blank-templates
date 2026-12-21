/** Puts the functions in game.ts together into a game that can be played. */
import {
  applyMove,
  chooseMove,
  jumpsFrom,
  legalMoves,
  pieceAt,
  startBoard,
  winner,
} from './game.ts'
import { DRAW_TURNS, SIZE } from './types.ts'
import type {
  Board,
  Cell,
  GameState,
  Level,
  Move,
  Options,
  Piece,
  Player,
  Players,
} from './types.ts'

export type GameAction =
  /**
   * A click, tap or Enter on `cell`: picks up the piece there, or moves the
   * picked piece there. Anywhere else puts the picked piece down.
   */
  | { type: 'pick'; cell: Cell }
  /** A piece dragged from one square and dropped on another. */
  | { type: 'drop'; from: Cell; to: Cell }
  | { type: 'letGo' }
  | { type: 'computer'; move: Move }
  | { type: 'new' }
  | { type: 'players'; players: Players }
  | { type: 'level'; level: Level }

export function otherPlayer(player: Player): Player {
  return player === 'yellow' ? 'blue' : 'yellow'
}

/** Whether two cells are the same. Copes with a learner's move without one. */
export function sameCell(a: Cell, b: Cell): boolean {
  return a != null && b != null && a.col === b.col && a.row === b.row
}

export function isOnBoard({ col, row }: Cell): boolean {
  return col >= 0 && col < SIZE && row >= 0 && row < SIZE
}

/** Every cell of the board, row by row from the top. */
export const CELLS: readonly Cell[] = Array.from(
  { length: SIZE * SIZE },
  (_, index) => ({ col: index % SIZE, row: Math.floor(index / SIZE) }),
)

/**
 * The piece on a square, read straight from the board so that it shows even
 * before pieceAt works. Anything that isn't a piece counts as empty.
 */
export function squareAt(board: Board, { col, row }: Cell): Piece | null {
  const square: unknown = Array.isArray(board) ? board[row]?.[col] : null
  if (typeof square !== 'object' || square === null) return null
  const { player, isKing } = square as Partial<Piece>
  if (player !== 'yellow' && player !== 'blue') return null
  return { player, isKing: isKing === true }
}

/** Whether `player` has any piece left. */
export function hasPieces(board: Board, player: Player): boolean {
  return CELLS.some((cell) => squareAt(board, cell)?.player === player)
}

export function startGame({ players, level }: Options): GameState {
  return {
    players,
    level,
    board: startBoard(),
    turn: 'yellow',
    chain: null,
    picked: null,
    lastMove: null,
    quietTurns: 0,
  }
}

export function isComputersTurn({ players, turn }: GameState): boolean {
  return players === 1 && turn === 'blue'
}

/** Whether the game has ended in a draw. */
export function isDraw(state: GameState): boolean {
  return state.quietTurns >= DRAW_TURNS
}

/** The winner, or null while the game goes on or ended in a draw. */
export function winnerOf(state: GameState): Player | null {
  if (state.chain !== null || isDraw(state)) return null
  return winner(state.board, state.turn)
}

export function isOver(state: GameState): boolean {
  return isDraw(state) || winnerOf(state) !== null
}

/**
 * The moves the player whose turn it is may make now: only more jumps with
 * the same piece in the middle of a jump, else every legal move.
 */
export function currentMoves(state: GameState): Move[] {
  if (isOver(state)) return []
  if (state.chain !== null) return jumpsFrom(state.board, state.chain)
  return legalMoves(state.board, state.turn)
}

function findMove(moves: readonly Move[], from: Cell, to: Cell) {
  return moves.find(
    (move) => sameCell(move.from, from) && sameCell(move.to, to),
  )
}

/**
 * Makes `move` for the player whose turn it is. After a jump, the same piece
 * goes on jumping while it can, unless it has just been crowned. Otherwise
 * the turn goes to the other player.
 */
function play(state: GameState, move: Move): GameState {
  const { board, turn } = state
  const piece = pieceAt(board, move.from)
  const next = applyMove(board, move)
  const crowned =
    piece?.isKing === false && pieceAt(next, move.to)?.isKing === true
  const captured = move.captured ?? null
  const goesOn =
    captured !== null && !crowned && jumpsFrom(next, move.to).length > 0
  const isQuiet = captured === null && piece?.isKing === true
  return {
    ...state,
    board: next,
    turn: goesOn ? turn : otherPlayer(turn),
    chain: goesOn ? move.to : null,
    picked: goesOn ? move.to : null,
    lastMove: {
      player: turn,
      move,
      taken: captured === null ? null : pieceAt(board, captured),
      crowned,
      count: (state.lastMove?.count ?? 0) + 1,
    },
    quietTurns: isQuiet ? state.quietTurns + 1 : 0,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'pick': {
      if (isComputersTurn(state) || isOver(state)) return state
      const { picked, chain, board, turn } = state
      if (picked !== null) {
        const move = findMove(currentMoves(state), picked, action.cell)
        if (move) return play(state, move)
      }
      if (chain !== null) return state
      if (pieceAt(board, action.cell)?.player === turn) {
        return picked !== null && sameCell(picked, action.cell)
          ? state
          : { ...state, picked: action.cell }
      }
      return picked === null ? state : { ...state, picked: null }
    }

    case 'drop': {
      if (isComputersTurn(state) || isOver(state)) return state
      if (state.chain !== null && !sameCell(state.chain, action.from)) {
        return state
      }
      const move = findMove(currentMoves(state), action.from, action.to)
      if (move) return play(state, move)
      return pieceAt(state.board, action.from)?.player === state.turn
        ? { ...state, picked: action.from }
        : state
    }

    case 'letGo':
      return state.picked === null || state.chain !== null
        ? state
        : { ...state, picked: null }

    case 'computer': {
      if (!isComputersTurn(state)) return state
      const { from, to } = action.move
      const move = findMove(currentMoves(state), from, to)
      return move ? play(state, move) : state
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
 * The computer's next move, or null if it finds none.
 *
 * - Easy: any legal move.
 * - Medium: the move `chooseMove` picks, which looks one move ahead.
 *
 * In the middle of a jump, both go on jumping, preferring a jump after which
 * the piece can jump again.
 */
export function computerMove(
  state: GameState,
  random: () => number = Math.random,
): Move | null {
  const pick = (moves: readonly Move[]) =>
    moves.length === 0 ? null : moves[Math.floor(random() * moves.length)]
  const { board, turn, chain, level } = state

  if (chain !== null) {
    const jumps = jumpsFrom(board, chain)
    const goOn = jumps.filter(
      (jump) => jumpsFrom(applyMove(board, jump), jump.to).length > 0,
    )
    return pick(level === 'medium' && goOn.length > 0 ? goOn : jumps)
  }
  if (level === 'easy') return pick(legalMoves(board, turn))
  return chooseMove(board, turn, random)
}
