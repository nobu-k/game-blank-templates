import {
  boardFrom,
  copyBoard,
  draw,
  moveMarks,
} from '../../src/games/checkers/testBoards.ts'
import type {
  Board,
  Cell,
  Direction,
  Move,
  Piece,
  PieceCounts,
  Player,
  Square,
} from '../../src/games/checkers/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/checkers/game.ts')

/** A check that can show the board it's about, and the move or cell. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
  extra: { label: string; text: string }[] = [],
): Check {
  return baseCheck(
    call,
    run,
    expected,
    describe,
    board ? [{ label: 'board', text: draw(board) }, ...extra] : extra,
  )
}

/** Players in quotes, as they are written in the code. */
const describePlayer = (player: Player | null) =>
  typeof player === 'string' ? `'${player}'` : String(player)

const describeCell = (cell: Cell | null | undefined) =>
  cell === null || cell === undefined || typeof cell !== 'object'
    ? String(cell)
    : `{ col: ${cell.col}, row: ${cell.row} }`

const describePiece = (square: Square | undefined) => {
  if (typeof square !== 'object' || square === null) return String(square)
  const { player, isKing } = square as Partial<Piece>
  return `{ player: ${describePlayer(player ?? null)}, isKing: ${isKing} }`
}

/** One direction per line, sorted, because their order doesn't matter. */
const describeDirections = (directions: readonly Direction[]) => {
  if (!Array.isArray(directions)) return String(directions)
  if (directions.length === 0) return 'an empty list'
  return directions.map(describeCell).sort().join('\n')
}

/** A move, one part per line, so it fits the narrow panel. */
const describeMove = (move: Move | null) => {
  if (typeof move !== 'object' || move === null) return String(move)
  return [
    `from ${describeCell(move.from)}`,
    `to ${describeCell(move.to)}`,
    `captured ${describeCell(move.captured)}`,
  ].join('\n')
}

/** The moves drawn on the board, and how many the list has. */
const describeMovesOn = (board: Board) => (moves: readonly Move[]) => {
  if (!Array.isArray(moves)) return String(moves)
  const noun = moves.length === 1 ? 'move' : 'moves'
  const drawing = draw(board, moveMarks(moves))
  return `${drawing}\n(${moves.length} ${noun} in the list)`
}

/** One move drawn on the board, and its parts. */
const describeMoveOn = (board: Board) => (move: Move | null) => {
  if (typeof move !== 'object' || move === null) return String(move)
  return `${draw(board, moveMarks([move]))}\n${describeMove(move)}`
}

const describeCounts = (counts: PieceCounts) =>
  typeof counts === 'object' && counts !== null
    ? `{ yellow: ${counts.yellow}, blue: ${counts.blue} }`
    : String(counts)

const at = (col: number, row: number): Cell => ({ col, row })

const start = boardFrom(`
  . b . b . b . b
  b . b . b . b .
  . b . b . b . b
  . . . . . . . .
  . . . . . . . .
  y . y . y . y .
  . y . y . y . y
  y . y . y . y .
`)

/** A few pieces and kings, for looking things up. */
const scattered = boardFrom(`
  . b . . . . . .
  . . . . . . . .
  . . . y . B . .
  . . . . b . . .
  . . . . . y . .
  y . . . . . . .
  . . . . . . . y
  Y . . . . . . .
`)

/** Pieces with room to move, and pieces in the way. */
const crowded = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . b . b . .
  . . Y . . . . .
  . . . . . . . .
  y . . . y . . .
  . y . . . . . .
  . . y . . . . .
`)

/** Plain pieces that can jump, or almost. */
const jumpy = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . b . b . . .
  . . . y . . . .
  b . b . y . b .
  . y . . . y . .
  . . . . . . . .
`)

/** A blue piece and a blue king among yellow pieces. */
const kings = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . y . . . y .
  . . . b . B . .
  . . y . y . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Each player has pieces that can jump, and others that can't. */
const mustJump = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . b . . . b
  . . y . . . y .
  . . . . . . . .
  . . . . . . . .
`)

/** Blue has no pieces left. */
const onlyYellow = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . Y . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . y
  . . . . y . . .
`)

/** The yellow piece is stuck: blue pieces block both ways. */
const stuck = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . b . . .
  . . . . . b . b
  . . . . . . y .
`)

/** Blue can be jumped on { col: 2, row: 3 }, but not on { col: 0, row: 3 }. */
const careful = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . b . . . . . .
  . . . . . . . .
  . . . y . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Blue must jump. One jump is answered by the yellow king, the other isn't. */
const trade = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . b . . . .
  . . y . y . Y .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

const empty = boardFrom(Array(8).fill('. . . . . . . .').join('\n'))

const jump = (from: Cell, to: Cell, captured: Cell): Move => ({
  from,
  to,
  captured,
})
const step = (from: Cell, to: Cell): Move => ({ from, to, captured: null })

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'isDarkSquare',
    file: 'step01-isDarkSquare.ts',
    goal: 'Tell the dark squares from the light ones.',
    hint: 'col + row is odd on every dark square, and x % 2 is the remainder when you divide x by 2: 1 for odd numbers. The cell is on the board when col and row are both at least 0 and less than SIZE. Join the tests with &&.',
    tryIt:
      'The board turns into a checkerboard. The pieces come next: they go on the dark squares.',
    checks: ({ isDarkSquare }) =>
      (
        [
          [at(1, 0), true],
          [at(0, 0), false],
          [at(0, 7), true],
          [at(8, 1), false],
          [at(-1, 2), false],
        ] as const
      ).map(([cell, expected]) =>
        check(
          `isDarkSquare(${describeCell(cell)})`,
          () => isDarkSquare(cell),
          String(expected),
        ),
      ),
  },
  {
    name: 'startBoard',
    file: 'step02-startBoard.ts',
    goal: 'Put twelve pieces of each player on the board.',
    hint: "Inside the inner loop: if (!isDarkSquare({ col, row })) the square stays empty. Else, if row < 3, push { player: 'blue', isKing: false }, and if row >= 5, push a yellow one. if, else if and else pick exactly one of them.",
    tryIt:
      'Twelve pieces each appear: solid yellow ones at the bottom, blue rings at the top. You can’t pick any of them up yet.',
    checks: ({ startBoard }) => [
      check('startBoard()', () => draw(startBoard()), draw(start)),
      check(
        'startBoard()[0][1]',
        () => startBoard()[0]?.[1],
        describePiece(start[0][1]),
        describePiece,
      ),
      check(
        'startBoard()[7][0]',
        () => startBoard()[7]?.[0],
        describePiece(start[7][0]),
        describePiece,
      ),
      check(
        'startBoard()[5][1], a light square',
        () => startBoard()[5]?.[1],
        'null',
        describePiece,
      ),
    ],
  },
  {
    name: 'pieceAt',
    file: 'step03-pieceAt.ts',
    goal: 'Find out what stands on a square.',
    hint: 'board[row] is a row, and board[row][col] a square. Off the board, board[row] is undefined, and reading [col] from that crashes: write ?.[col] instead. Then ?? null turns undefined into null.',
    tryIt:
      'Click one of your yellow pieces: it lifts up, ringed in white. It can’t go anywhere yet. With the keyboard: Tab to the board, move with the arrow keys and press Enter.',
    checks: ({ pieceAt }) => {
      const find = (cell: Cell) =>
        check(
          `pieceAt(board, ${describeCell(cell)})`,
          () => pieceAt(copyBoard(scattered), cell),
          describePiece(scattered[cell.row]?.[cell.col] ?? null),
          describePiece,
          scattered,
        )
      return [
        find(at(1, 0)),
        find(at(0, 7)),
        find(at(2, 3)),
        find(at(8, 3)),
        find(at(2, -1)),
      ]
    },
  },
  {
    name: 'forwardDirections',
    file: 'step04-forwardDirections.ts',
    goal: 'List the directions in which a piece may move.',
    hint: "If piece.isKing, return all four directions. Otherwise, piece.player === 'yellow' tells you whether the piece goes up (row: -1) or down (row: 1).",
    tryIt:
      'Pick up one of your pieces: two small arrows point the way it may go. A king will get four.',
    checks: ({ forwardDirections }) => {
      const up = [at(-1, -1), at(1, -1)]
      const down = [at(-1, 1), at(1, 1)]
      return (
        [
          [{ player: 'yellow', isKing: false }, up],
          [{ player: 'blue', isKing: false }, down],
          [{ player: 'yellow', isKing: true }, [...up, ...down]],
          [{ player: 'blue', isKing: true }, [...up, ...down]],
        ] as const
      ).map(([piece, expected]) =>
        check(
          `forwardDirections(${describePiece(piece)})`,
          () => forwardDirections(piece),
          describeDirections(expected),
          describeDirections,
        ),
      )
    },
  },
  {
    name: 'simpleMoves',
    file: 'step05-simpleMoves.ts',
    goal: 'List the moves of a piece without a jump.',
    hint: 'for (const direction of forwardDirections(piece)) { … } goes through the directions. Inside, moves.push({ from: cell, to, captured: null }) adds a move, once you have checked isDarkSquare(to) && pieceAt(board, to) === null.',
    tryIt:
      'Pick up a piece: green rings mark where it can go. Click one, or drag the piece there. The computer moves too. Nobody can jump yet, so sooner or later the pieces get stuck.',
    checks: ({ simpleMoves }) => {
      const find = (cell: Cell, expected: Move[]) =>
        check(
          `simpleMoves(board, ${describeCell(cell)})`,
          () => simpleMoves(copyBoard(crowded), cell),
          describeMovesOn(crowded)(expected),
          describeMovesOn(crowded),
          crowded,
        )
      return [
        find(at(4, 5), [step(at(4, 5), at(3, 4)), step(at(4, 5), at(5, 4))]),
        find(at(0, 5), [step(at(0, 5), at(1, 4))]),
        find(at(2, 7), [step(at(2, 7), at(3, 6))]),
        find(at(5, 2), [step(at(5, 2), at(4, 3)), step(at(5, 2), at(6, 3))]),
        find(at(2, 3), [
          step(at(2, 3), at(1, 2)),
          step(at(2, 3), at(1, 4)),
          step(at(2, 3), at(3, 4)),
        ]),
      ]
    },
  },
  {
    name: 'jumpsFrom',
    file: 'step06-jumpsFrom.ts',
    goal: 'List the jumps of a piece.',
    hint: 'In each direction, over is { col: cell.col + direction.col, row: cell.row + direction.row }, and to is twice as far. pieceAt(board, over)?.player tells you whose piece stands on over, if any.',
    tryIt:
      'Move a piece next to one of the other player’s, with an empty square behind it, and jump! The piece you jump over stays on the board for now: the next step takes it off. Jumping isn’t a must yet either.',
    checks: ({ jumpsFrom }) => {
      const find = (board: Board, cell: Cell, expected: Move[]) =>
        check(
          `jumpsFrom(board, ${describeCell(cell)})`,
          () => jumpsFrom(copyBoard(board), cell),
          describeMovesOn(board)(expected),
          describeMovesOn(board),
          board,
        )
      return [
        find(jumpy, at(3, 4), [
          jump(at(3, 4), at(1, 2), at(2, 3)),
          jump(at(3, 4), at(5, 2), at(4, 3)),
        ]),
        find(jumpy, at(1, 6), []),
        find(jumpy, at(5, 6), [jump(at(5, 6), at(7, 4), at(6, 5))]),
        find(kings, at(3, 4), [
          jump(at(3, 4), at(1, 6), at(2, 5)),
          jump(at(3, 4), at(5, 6), at(4, 5)),
        ]),
        find(kings, at(5, 4), [
          jump(at(5, 4), at(7, 2), at(6, 3)),
          jump(at(5, 4), at(3, 6), at(4, 5)),
        ]),
      ]
    },
  },
  {
    name: 'applyMove',
    file: 'step07-applyMove.ts',
    goal: 'Take jumped pieces off the board, and crown kings.',
    hint: "if (captured !== null) next[captured.row][captured.col] = null. For the crown: the far row is 0 when piece.player is 'yellow', and SIZE - 1 when it's 'blue'.",
    tryIt:
      'Jump a piece: now it comes off the board. Get a piece to the far row: it’s crowned king, with a crown on top, and can move and jump backwards too.',
    checks: ({ applyMove }) => {
      const make = (drawing: string, move: Move, expected: string) => {
        const board = boardFrom(drawing)
        return check(
          'applyMove(board, move)',
          () => applyMove(copyBoard(board), move),
          expected,
          draw,
          board,
          [{ label: 'move', text: describeMove(move) }],
        )
      }
      const taking = boardFrom(`
        . . . .
        . . . .
        . b . .
        y . . .
      `)
      const taken = jump(at(0, 3), at(2, 1), at(1, 2))
      return [
        make(
          `
            . . . .
            . . . .
            . b . .
            y . . .
          `,
          taken,
          '. . . .\n. . y .\n. . . .\n. . . .',
        ),
        make(
          `
            . . . .
            . . y .
            . . . .
            . . . .
          `,
          step(at(2, 1), at(3, 0)),
          '. . . Y\n. . . .\n. . . .\n. . . .',
        ),
        make(
          `
            . . . .
            . . . .
            . . . .
            . . . .
            . . . .
            . . . .
            . b . .
            . . . .
          `,
          step(at(1, 6), at(0, 7)),
          '. . . .\n. . . .\n. . . .\n. . . .\n. . . .\n. . . .\n. . . .\nB . . .',
        ),
        make(
          `
            . Y . .
            . . . .
            . . . .
            . . . .
          `,
          step(at(1, 0), at(0, 1)),
          '. . . .\nY . . .\n. . . .\n. . . .',
        ),
        check(
          'board after applyMove(board, move)',
          () => {
            const board = copyBoard(taking)
            applyMove(board, taken)
            return board
          },
          draw(taking),
          draw,
          taking,
          [{ label: 'move', text: describeMove(taken) }],
        ),
      ]
    },
  },
  {
    name: 'legalMoves',
    file: 'step08-legalMoves.ts',
    goal: 'Allow only jumps when a piece can jump.',
    hint: 'Collect the jumps in a list of their own: const jumps: Move[] = []. After the loops, jumps.length > 0 tells you whether there are any.',
    tryIt:
      'When you can jump, only the pieces that can jump wear a ring, and the text under the board says you must. Leave a piece where the computer can jump it: it will.',
    checks: ({ legalMoves }) => {
      const find = (board: Board, player: Player, expected: Move[]) =>
        check(
          `legalMoves(board, ${describePlayer(player)})`,
          () => legalMoves(copyBoard(board), player),
          describeMovesOn(board)(expected),
          describeMovesOn(board),
          board,
        )
      return [
        find(start, 'yellow', [
          step(at(0, 5), at(1, 4)),
          step(at(2, 5), at(1, 4)),
          step(at(2, 5), at(3, 4)),
          step(at(4, 5), at(3, 4)),
          step(at(4, 5), at(5, 4)),
          step(at(6, 5), at(5, 4)),
          step(at(6, 5), at(7, 4)),
        ]),
        find(mustJump, 'yellow', [jump(at(2, 5), at(4, 3), at(3, 4))]),
        find(mustJump, 'blue', [
          jump(at(3, 4), at(1, 6), at(2, 5)),
          jump(at(7, 4), at(5, 6), at(6, 5)),
        ]),
        find(onlyYellow, 'blue', []),
      ]
    },
  },
  {
    name: 'winner',
    file: 'step09-winner.ts',
    goal: 'Find out whether the player to move has lost.',
    hint: "legalMoves(board, player).length tells you how many moves player has. The other player is player === 'yellow' ? 'blue' : 'yellow'.",
    tryIt:
      'Play a game to the end: when a player can’t move, the game says who won. Choose 2 under Players to play against a friend.',
    checks: ({ winner }) => {
      const find = (board: Board, player: Player, expected: Player | null) =>
        check(
          `winner(board, ${describePlayer(player)})`,
          () => winner(copyBoard(board), player),
          describePlayer(expected),
          describePlayer,
          board,
        )
      return [
        find(start, 'yellow', null),
        find(onlyYellow, 'blue', 'yellow'),
        find(stuck, 'yellow', 'blue'),
        find(stuck, 'blue', null),
      ]
    },
  },
  {
    name: 'countPieces',
    file: 'step10-countPieces.ts',
    goal: 'Count the pieces of each player.',
    hint: 'Start with const counts = { yellow: 0, blue: 0 }. Loop over every row, and over every square in it. For a piece, counts[square.player] += 1 counts one more for its player.',
    tryIt:
      'The numbers at the top count each player’s pieces. Watch them drop as pieces are taken.',
    checks: ({ countPieces }) => {
      const count = (board: Board, yellow: number, blue: number) =>
        check(
          'countPieces(board)',
          () => countPieces(copyBoard(board)),
          describeCounts({ yellow, blue }),
          describeCounts,
          board,
        )
      return [count(start, 12, 12), count(scattered, 5, 3), count(empty, 0, 0)]
    },
  },
  {
    name: 'chooseMove',
    file: 'step11-chooseMove.ts',
    goal: 'Pick the move that is best after the other player’s answer.',
    hint: 'Inside the loop over the replies: const counts = countPieces(applyMove(after, reply)), and the count for player is counts[player] - counts[other]. Math.min(score, count) is the lower of the two.',
    tryIt:
      'Choose 1 player and Medium. The computer no longer walks into your jumps, and it jumps where you can’t jump back. Can you still beat it?',
    checks: ({ chooseMove }) => {
      const choose = (board: Board, value: number, expected: Move | null) =>
        check(
          `chooseMove(board, 'blue', () => ${value})`,
          () => chooseMove(copyBoard(board), 'blue', () => value),
          describeMoveOn(board)(expected),
          describeMoveOn(board),
          board,
        )
      const safe = step(at(1, 2), at(0, 3))
      const free = jump(at(3, 2), at(1, 4), at(2, 3))
      return [
        choose(careful, 0, safe),
        choose(careful, 0.99, safe),
        choose(trade, 0, free),
        choose(trade, 0.99, free),
        choose(onlyYellow, 0.5, null),
      ]
    },
  },
]
