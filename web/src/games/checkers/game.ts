/**
 * The logic of Checkers as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { SIZE } from './types.ts'
import type {
  Board,
  Cell,
  Direction,
  Move,
  Piece,
  PieceCounts,
  Player,
  Square,
} from './types.ts'

/**
 * Whether `cell` is one of the dark squares, where the pieces stand. The
 * corner at the top left is light. Cells off the board are never dark.
 */
export function isDarkSquare({ col, row }: Cell): boolean {
  const isOnBoard = col >= 0 && col < SIZE && row >= 0 && row < SIZE
  return isOnBoard && (col + row) % 2 === 1
}

/**
 * The board a game starts with: blue pieces on the dark squares of the top
 * three rows, yellow ones on those of the bottom three, and no kings.
 */
export function startBoard(): Board {
  const board: Square[][] = []
  for (let row = 0; row < SIZE; row++) {
    const squares: Square[] = []
    for (let col = 0; col < SIZE; col++) {
      let square: Square = null
      if (isDarkSquare({ col, row }) && row < 3) {
        square = { player: 'blue', isKing: false }
      } else if (isDarkSquare({ col, row }) && row >= SIZE - 3) {
        square = { player: 'yellow', isKing: false }
      }
      squares.push(square)
    }
    board.push(squares)
  }
  return board
}

/** The piece at `cell`, or null if its square is empty or off the board. */
export function pieceAt(board: Board, { col, row }: Cell): Square {
  return board[row]?.[col] ?? null
}

/**
 * The diagonal directions a piece may move in: forward for a plain piece,
 * which is up for yellow and down for blue, and all four ways for a king.
 */
export function forwardDirections(piece: Piece): Direction[] {
  const up = [
    { col: -1, row: -1 },
    { col: 1, row: -1 },
  ]
  const down = [
    { col: -1, row: 1 },
    { col: 1, row: 1 },
  ]
  if (piece.isKing) return [...up, ...down]
  return piece.player === 'yellow' ? up : down
}

/**
 * The moves of the piece at `cell` without a jump: one step onto an empty
 * square.
 */
export function simpleMoves(board: Board, cell: Cell): Move[] {
  const piece = pieceAt(board, cell)
  if (piece === null) return []
  const moves: Move[] = []
  for (const direction of forwardDirections(piece)) {
    const to = { col: cell.col + direction.col, row: cell.row + direction.row }
    if (isDarkSquare(to) && pieceAt(board, to) === null) {
      moves.push({ from: cell, to, captured: null })
    }
  }
  return moves
}

/**
 * The jumps for the piece at `cell`: over a piece of the other player right
 * next to it, onto the empty square just beyond.
 */
export function jumpsFrom(board: Board, cell: Cell): Move[] {
  const piece = pieceAt(board, cell)
  if (piece === null) return []
  const jumps: Move[] = []
  for (const { col, row } of forwardDirections(piece)) {
    const over = { col: cell.col + col, row: cell.row + row }
    const to = { col: cell.col + 2 * col, row: cell.row + 2 * row }
    const jumped = pieceAt(board, over)
    if (
      jumped !== null &&
      jumped.player !== piece.player &&
      isDarkSquare(to) &&
      pieceAt(board, to) === null
    ) {
      jumps.push({ from: cell, to, captured: over })
    }
  }
  return jumps
}

/**
 * The board after `move`: the piece moves, the piece it jumps over comes
 * off, and a piece that reaches the far row becomes a king.
 */
export function applyMove(board: Board, { from, to, captured }: Move): Board {
  const next = board.map((squares) => [...squares])
  const piece = next[from.row][from.col]
  next[from.row][from.col] = null
  if (captured !== null) next[captured.row][captured.col] = null
  const farRow = piece?.player === 'yellow' ? 0 : SIZE - 1
  next[to.row][to.col] =
    piece !== null && to.row === farRow ? { ...piece, isKing: true } : piece
  return next
}

/**
 * Every move `player` may make, row by row from the top left. Jumping is a
 * must: if any piece can jump, only the jumps are allowed.
 */
export function legalMoves(board: Board, player: Player): Move[] {
  const moves: Move[] = []
  const jumps: Move[] = []
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      const cell = { col, row }
      if (pieceAt(board, cell)?.player === player) {
        moves.push(...simpleMoves(board, cell))
        jumps.push(...jumpsFrom(board, cell))
      }
    }
  }
  return jumps.length > 0 ? jumps : moves
}

/**
 * Who has won when it's `player`'s turn: the other player if `player`
 * can't move, which includes having no pieces left, or else nobody yet.
 */
export function winner(board: Board, player: Player): Player | null {
  if (legalMoves(board, player).length > 0) return null
  return player === 'yellow' ? 'blue' : 'yellow'
}

/** How many pieces each player has on the board, kings included. */
export function countPieces(board: Board): PieceCounts {
  const counts = { yellow: 0, blue: 0 }
  for (const squares of board) {
    for (const square of squares) {
      if (square !== null) counts[square.player] += 1
    }
  }
  return counts
}

/**
 * The move the computer plays on Medium, or null if `player` can't move. It
 * looks one move ahead: after each of its moves, it expects the other player
 * to answer with the move that leaves `player` the fewest pieces compared
 * with theirs. Of the moves where that is best for `player`, it picks one
 * at random.
 */
export function chooseMove(
  board: Board,
  player: Player,
  random: () => number = Math.random,
): Move | null {
  const other = player === 'yellow' ? 'blue' : 'yellow'
  let best: Move[] = []
  let bestScore = -Infinity
  for (const move of legalMoves(board, player)) {
    const after = applyMove(board, move)
    let score = Infinity
    for (const reply of legalMoves(after, other)) {
      const counts = countPieces(applyMove(after, reply))
      score = Math.min(score, counts[player] - counts[other])
    }
    if (score > bestScore) best = []
    if (score >= bestScore) {
      best.push(move)
      bestScore = score
    }
  }
  if (best.length === 0) return null
  return best[Math.floor(random() * best.length)]
}
