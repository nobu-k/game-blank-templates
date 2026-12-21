import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  emptySquares,
  isFull,
  nextMark,
  placeMark,
  winner,
  winningMove,
} from './game.ts'
import {
  bestSquares,
  computerMove,
  gameReducer,
  isOver,
  litLines,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { lineName, squareName } from './describe.ts'
import { loadOptions, loadTally, saveTally } from './saved.ts'
import { boardFrom, draw } from './testBoards.ts'
import { EMPTY_BOARD, LINES } from './types.ts'
import type { Board, GameState, Options, Tally } from './types.ts'

const zero = { X: 0, O: 0, draws: 0 }
const noTally: Tally = { easy: zero, medium: zero, hard: zero, friend: zero }
const twoPlayers: Options = { players: 2, level: 'medium' }

function play(state: GameState, ...squares: number[]): GameState {
  return squares.reduce(
    (current, square) => gameReducer(current, { type: 'place', square }),
    state,
  )
}

describe('gameReducer', () => {
  it('lets X and O take turns, on empty squares only', () => {
    const start = startGame(twoPlayers, noTally)
    const next = play(start, 4, 0)
    expect(draw(next.board)).toBe('O . .\n. X .\n. . .')
    expect(next.lastMove).toBe(0)
    expect(gameReducer(next, { type: 'place', square: 4 })).toBe(next)
  })

  it('counts a win for the opponent being played, and then stops', () => {
    const start = startGame(twoPlayers, noTally)
    const won = play(start, 0, 3, 1, 4, 2)
    expect(winner(won.board)).toBe('X')
    expect(won.tally.friend).toEqual({ X: 1, O: 0, draws: 0 })
    expect(won.tally.medium).toEqual(zero)
    expect(gameReducer(won, { type: 'place', square: 8 })).toBe(won)
  })

  it('counts draws and losses against the computer by level', () => {
    const hard = startGame({ players: 1, level: 'hard' }, noTally)
    const drawn = play(hard, 0, 4, 8, 1, 7, 6, 2, 5, 3)
    expect(isFull(drawn.board)).toBe(true)
    expect(drawn.tally.hard).toEqual({ X: 0, O: 0, draws: 1 })

    const easy = startGame({ players: 1, level: 'easy' }, noTally)
    const lost = play(easy, 0, 4, 1, 2, 8, 6)
    expect(lost.tally.easy).toEqual({ X: 0, O: 1, draws: 0 })
  })

  it('starts new games with the tally kept', () => {
    const start = startGame(twoPlayers, noTally)
    const won = play(start, 0, 3, 1, 4, 2)
    const actions: GameAction[] = [
      { type: 'new' },
      { type: 'players', players: 1 },
      { type: 'level', level: 'easy' },
    ]
    for (const action of actions) {
      const next = gameReducer(won, action)
      expect(next.board).toEqual(EMPTY_BOARD)
      expect(next.lastMove).toBeNull()
      expect(next.tally).toBe(won.tally)
    }
    expect(gameReducer(won, { type: 'players', players: 1 }).players).toBe(1)
    const easy = gameReducer(won, { type: 'level', level: 'easy' })
    expect(easy.level).toBe('easy')
  })
})

describe('litLines', () => {
  it('finds every line with three in a row', () => {
    expect(litLines(boardFrom('X X X / O O . / . . .'))).toEqual([[0, 1, 2]])
    expect(litLines(boardFrom('X X X / O X O / O O X'))).toEqual([
      [0, 1, 2],
      [0, 4, 8],
    ])
    expect(litLines(EMPTY_BOARD)).toEqual([])
  })
})

describe('computerMove', () => {
  const always = (value: number) => () => value

  it('plays any free square on Easy', () => {
    const board = boardFrom('X X . / O O . / . . .')
    expect(computerMove(board, 'easy', always(0))).toBe(2)
    expect(computerMove(board, 'easy', always(0.99))).toBe(8)
  })

  it('takes a win before it blocks on Medium', () => {
    const board = boardFrom('X X . / O O . / X . .')
    expect(computerMove(board, 'medium', always(0))).toBe(5)
  })

  it('blocks on Medium, but not on Easy', () => {
    const board = boardFrom('X X . / . O . / . . .')
    expect(computerMove(board, 'medium', always(0.99))).toBe(2)
    expect(computerMove(board, 'easy', always(0.99))).toBe(8)
  })

  it('answers a corner with the center on Hard', () => {
    const board = boardFrom('X . . / . . . / . . .')
    expect(bestSquares(board, 'O')).toEqual([4])
    expect(computerMove(board, 'hard', Math.random)).toBe(4)
  })

  it('finds no move on a full board', () => {
    const board = boardFrom('X O X / X O O / O X X')
    for (const level of ['easy', 'medium', 'hard'] as const) {
      expect(computerMove(board, level)).toBe(-1)
    }
  })

  it('never loses on Hard, whatever X does', () => {
    const results = new Set<string>()
    const seen = new Set<string>()

    function explore(board: Board) {
      const key = board.join()
      if (seen.has(key)) return
      seen.add(key)
      if (isOver(board)) {
        results.add(winner(board) ?? 'draw')
        return
      }
      const mark = nextMark(board)
      if (mark === 'X') {
        for (const square of emptySquares(board)) {
          explore(placeMark(board, square, 'X'))
        }
      } else {
        const win = winningMove(board, 'O')
        const choices = win === -1 ? bestSquares(board, 'O') : [win]
        for (const square of choices) explore(placeMark(board, square, 'O'))
      }
    }

    explore(EMPTY_BOARD)
    expect(results.has('X')).toBe(false)
    expect(results).toEqual(new Set(['O', 'draw']))
  })
})

describe('describe', () => {
  it('names squares and lines', () => {
    expect(squareName(0)).toBe('top left')
    expect(squareName(4)).toBe('center')
    expect(LINES.map(lineName)).toEqual([
      'across the top row',
      'across the middle row',
      'across the bottom row',
      'down the left column',
      'down the middle column',
      'down the right column',
      'diagonally from the top left',
      'diagonally from the top right',
    ])
  })
})

describe('saved', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  function stubStorage(values: Record<string, string>) {
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => values[key] ?? null,
      setItem: (key: string, value: string) => {
        values[key] = value
      },
    })
  }

  it('starts from zero when nothing is stored or storage is blocked', () => {
    expect(loadTally()).toEqual(noTally)
    expect(loadOptions()).toEqual({ players: 1, level: 'medium' })
  })

  it('keeps what makes sense and drops the rest', () => {
    stubStorage({
      'classic-games.tictactoe.tally': JSON.stringify({
        hard: { X: 0, O: 2, draws: 7 },
        easy: { X: -1, O: 'many', draws: 1.5 },
        friend: 'lots',
      }),
      'classic-games.tictactoe.options': JSON.stringify({
        players: 2,
        level: 'impossible',
      }),
    })
    expect(loadTally()).toEqual({ ...noTally, hard: { X: 0, O: 2, draws: 7 } })
    expect(loadOptions()).toEqual({ players: 2, level: 'medium' })
  })

  it('reads back what it saved', () => {
    stubStorage({})
    const tally = { ...noTally, medium: { X: 3, O: 1, draws: 2 } }
    saveTally(tally)
    expect(loadTally()).toEqual(tally)
  })
})
