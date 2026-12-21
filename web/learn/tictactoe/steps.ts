import { boardFrom, draw } from '../../src/games/tictactoe/testBoards.ts'
import type { Board, Line, Mark } from '../../src/games/tictactoe/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/tictactoe/game.ts')

/** A check that can show the board it's about, and whose turn it is there. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
  turn?: Mark,
): Check {
  const context = board && [{ label: 'board', text: draw(board) }]
  if (context && turn) context.push({ label: 'whose turn', text: turn })
  return baseCheck(call, run, expected, describe, context)
}

/** Marks in quotes, as they are written in the code. */
const describeMark = (mark: Mark | null) =>
  typeof mark === 'string' ? `'${mark}'` : String(mark)

/** Sorted, because their order doesn't matter. */
const describeSquares = (squares: readonly number[]) =>
  `[${[...squares].sort((a, b) => a - b).join(', ')}]`

const describeLine = (line: Line) => `[${line.join(', ')}]`

const empty = boardFrom('. . . / . . . / . . .')
const center = boardFrom('. . . / . X . / . . .')
const opening = boardFrom('X . . / . O . / . . X')
const mixed = boardFrom('X . O / . X . / O . .')
const xTop = boardFrom('X X X / O O . / . . .')
const oDiagonal = boardFrom('O X X / . O . / X . O')
const oColumn = boardFrom('X . O / X . O / . X O')
const full = boardFrom('X O X / X O O / O X X')
const almostFull = boardFrom('X O X / X O O / O X .')
const twoPairs = boardFrom('X X . / O O . / . . .')
const blocked = boardFrom('X X O / . O . / . . .')
const fork = boardFrom('X . X / . O . / O . X')

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'placeMark',
    file: 'step01-placeMark.ts',
    goal: 'Put a mark on an empty square.',
    hint: 'Make a copy of the board with [...board], put the mark into the copy with copy[square] = mark, and return the copy. Before that, check whether board[square] is null.',
    tryIt:
      'Click a square, tap it, or press a key from 1 to 9: an X appears. They’re all X’s for now.',
    checks: ({ placeMark }) => [
      check(
        "placeMark(board, 4, 'X')",
        () => placeMark(empty, 4, 'X'),
        draw(center),
        draw,
        empty,
      ),
      check(
        "placeMark(board, 8, 'O')",
        () => placeMark(center, 8, 'O'),
        '. . .\n. X .\n. . O',
        draw,
        center,
      ),
      check(
        "placeMark(board, 4, 'O'), where square 4 is taken",
        () => placeMark(center, 4, 'O'),
        draw(center),
        draw,
        center,
      ),
      check(
        "board after placeMark(board, 0, 'O')",
        () => {
          const board = [...center]
          placeMark(board, 0, 'O')
          return board
        },
        draw(center),
        draw,
        center,
      ),
    ],
  },
  {
    name: 'nextMark',
    file: 'step02-nextMark.ts',
    goal: 'Find out whose turn it is.',
    hint: "board.filter((mark) => mark === 'X') makes a list of just the X's. Its length is how many there are.",
    tryIt:
      'X and O take turns now. Choose 2 players and play both sides: the computer can’t find a free square yet. Click a taken square too: nothing happens.',
    checks: ({ nextMark }) => {
      const cases: [Board, Mark][] = [
        [empty, 'X'],
        [center, 'O'],
        [boardFrom('X . . / . O . / . . .'), 'X'],
        [opening, 'O'],
      ]
      return cases.map(([board, expected]) =>
        check(
          'nextMark(board)',
          () => nextMark(board),
          describeMark(expected),
          describeMark,
          board,
        ),
      )
    },
  },
  {
    name: 'emptySquares',
    file: 'step03-emptySquares.ts',
    goal: 'List the numbers of the empty squares.',
    hint: 'board.forEach((mark, square) => { … }) runs your code for every square, with its mark and its number. Make an empty list first, and push the numbers of the empty squares into it.',
    tryIt:
      'Choose 1 player: the computer answers each move with an O on a random free square. Nobody wins yet, not even with three in a row.',
    checks: ({ emptySquares }) => [
      check(
        'emptySquares(board)',
        () => emptySquares(empty),
        '[0, 1, 2, 3, 4, 5, 6, 7, 8]',
        describeSquares,
        empty,
      ),
      check(
        'emptySquares(board)',
        () => emptySquares(mixed),
        '[1, 3, 5, 7, 8]',
        describeSquares,
        mixed,
      ),
      check(
        'emptySquares(board)',
        () => emptySquares(full),
        '[]',
        describeSquares,
        full,
      ),
    ],
  },
  {
    name: 'threeInARow',
    file: 'step04-threeInARow.ts',
    goal: 'Tell whether a line has three of the same mark.',
    hint: 'const [a, b, c] = line gives the three numbers names. Then compare board[a], board[b] and board[c] with ===, and join the tests with &&.',
    tryIt:
      'Get three in a row: the line lights up. The game still goes on, though.',
    checks: ({ threeInARow }) => {
      const on = (board: Board, line: Line, expected: boolean) =>
        check(
          `threeInARow(board, ${describeLine(line)})`,
          () => threeInARow(board, line),
          String(expected),
          String,
          board,
        )
      return [
        on(xTop, [0, 1, 2], true),
        on(xTop, [3, 4, 5], false),
        on(oDiagonal, [0, 4, 8], true),
        on(oDiagonal, [2, 4, 6], false),
        on(empty, [0, 1, 2], false),
      ]
    },
  },
  {
    name: 'winner',
    file: 'step05-winner.ts',
    goal: 'Find the mark with three in a row, if there is one.',
    hint: 'Loop over the lines with for (const line of LINES). As soon as threeInARow(board, line) is true, return the mark on one of its squares, such as board[line[0]]. After the loop, return null.',
    tryIt:
      'Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.',
    checks: ({ winner }) => {
      const cases: [Board, Mark | null][] = [
        [xTop, 'X'],
        [oColumn, 'O'],
        [oDiagonal, 'O'],
        [full, null],
        [empty, null],
      ]
      return cases.map(([board, expected]) =>
        check(
          'winner(board)',
          () => winner(board),
          describeMark(expected),
          describeMark,
          board,
        ),
      )
    },
  },
  {
    name: 'isFull',
    file: 'step06-isFull.ts',
    goal: 'Tell whether every square has a mark.',
    hint: 'You already have a function that lists the empty squares. How long is that list when the board is full?',
    tryIt:
      'Fill the board without three in a row: the game ends in a draw, and the Draws number counts it.',
    checks: ({ isFull }) => [
      check('isFull(board)', () => isFull(empty), 'false', String, empty),
      check('isFull(board)', () => isFull(full), 'true', String, full),
      check(
        'isFull(board)',
        () => isFull(almostFull),
        'false',
        String,
        almostFull,
      ),
    ],
  },
  {
    name: 'winningMove',
    file: 'step07-winningMove.ts',
    goal: 'Find a square that wins at once.',
    hint: 'for (const square of emptySquares(board)) loops over the free squares. placeMark(board, square, mark) makes the board after that move and leaves board as it is, so you can try them all.',
    tryIt:
      'Choose Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.',
    checks: ({ winningMove }) => {
      const find = (board: Board, mark: Mark, expected: number) =>
        check(
          `winningMove(board, ${describeMark(mark)})`,
          () => winningMove(board, mark),
          String(expected),
          String,
          board,
        )
      return [
        find(twoPairs, 'X', 2),
        find(twoPairs, 'O', 5),
        find(blocked, 'O', 6),
        find(blocked, 'X', -1),
        find(empty, 'X', -1),
      ]
    },
  },
  {
    name: 'minimax',
    file: 'step08-minimax.ts',
    goal: 'Work out how the game ends if both players play perfectly.',
    hint: 'Use map on emptySquares(board) to turn each square into a result. Math.max(...results) and Math.min(...results) give the highest and the lowest. If you see “Maximum call stack size exceeded”, the function never stops calling itself: check points 1 and 2.',
    tryIt:
      'Choose Hard and try to beat it. You can’t: a draw is the best you can get.',
    checks: ({ minimax }) => {
      const value = (board: Board, mark: Mark, expected: number, turn?: Mark) =>
        check(
          `minimax(board, ${describeMark(mark)})`,
          () => minimax(board, mark),
          String(expected),
          String,
          board,
          turn,
        )
      return [
        value(xTop, 'X', 1),
        value(full, 'O', 0),
        value(twoPairs, 'X', 1, 'X'),
        value(fork, 'O', -1, 'O'),
        value(opening, 'O', 0, 'O'),
      ]
    },
  },
]
