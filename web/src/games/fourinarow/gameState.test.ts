import { afterEach, describe, expect, it, vi } from 'vitest'
import { dropDisc, isFull, nextDisc, winner } from './game.ts'
import {
  bestColumns,
  computerMove,
  gameReducer,
  isOver,
  litCells,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { lineName } from './describe.ts'
import { loadOptions, loadTally, saveTally } from './saved.ts'
import { boardFrom, draw } from './testBoards.ts'
import { EMPTY_BOARD } from './types.ts'
import type { Board, GameState, Level, Options, Tally } from './types.ts'

const zero = { red: 0, yellow: 0, draws: 0 }
const noTally: Tally = { easy: zero, medium: zero, hard: zero, friend: zero }
const twoPlayers: Options = { players: 2, level: 'medium' }

function play(state: GameState, ...cols: number[]): GameState {
  return cols.reduce(
    (current, col) => gameReducer(current, { type: 'drop', col }),
    state,
  )
}

/** Fills the board without four in a row: 1 3 2 4 5 7 6, six times. */
const DRAWN_GAME = Array<number[]>(6).fill([0, 2, 1, 3, 4, 6, 5]).flat()

const always = (value: number) => () => value

describe('gameReducer', () => {
  it('lets red and yellow take turns, stacking up from the bottom', () => {
    const start = startGame(twoPlayers, noTally)
    const next = play(start, 3, 3, 4)
    expect(draw(next.board)).toBe(
      draw(boardFrom('. . . Y . . . / . . . R R . .')),
    )
    expect(next.lastMove).toEqual({ col: 4, disc: 'red' })
  })

  it('ignores a full column', () => {
    const full = play(startGame(twoPlayers, noTally), 0, 0, 0, 0, 0, 0)
    expect(gameReducer(full, { type: 'drop', col: 0 })).toBe(full)
  })

  it('counts a win for the opponent being played, and then stops', () => {
    const start = startGame(twoPlayers, noTally)
    const won = play(start, 0, 0, 1, 1, 2, 2, 3)
    expect(winner(won.board)?.disc).toBe('red')
    expect(won.tally.friend).toEqual({ red: 1, yellow: 0, draws: 0 })
    expect(won.tally.medium).toEqual(zero)
    expect(gameReducer(won, { type: 'drop', col: 5 })).toBe(won)
  })

  it('counts draws and losses against the computer by level', () => {
    const hard = startGame({ players: 1, level: 'hard' }, noTally)
    const drawn = play(hard, ...DRAWN_GAME)
    expect(isFull(drawn.board)).toBe(true)
    expect(winner(drawn.board)).toBeNull()
    expect(drawn.tally.hard).toEqual({ red: 0, yellow: 0, draws: 1 })

    const easy = startGame({ players: 1, level: 'easy' }, noTally)
    const lost = play(easy, 0, 6, 1, 6, 0, 6, 1, 6)
    expect(lost.tally.easy).toEqual({ red: 0, yellow: 1, draws: 0 })
  })

  it('starts new games with the tally kept', () => {
    const start = startGame(twoPlayers, noTally)
    const won = play(start, 0, 0, 1, 1, 2, 2, 3)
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
    expect(gameReducer(won, { type: 'level', level: 'easy' }).level).toBe(
      'easy',
    )
  })
})

describe('litCells', () => {
  it('finds every cell of every four in a row', () => {
    expect([...litCells(EMPTY_BOARD)]).toEqual([])
    const five = boardFrom('. Y Y Y Y . . / R R R R R . .')
    // Five across are two fours, and the yellow four is lit too.
    expect([...litCells(five)].sort((a, b) => a - b)).toEqual([
      29, 30, 31, 32, 35, 36, 37, 38, 39,
    ])
  })
})

describe('computerMove', () => {
  // Red threatens to win in column 4, but only once column 4 holds a disc.
  const trap = boardFrom(`
    Y R R R . . .
    R Y R Y . . Y
  `)

  it('drops into any column with room on Easy', () => {
    const board = boardFrom(`
      R . . . . . .
      Y . . . . . .
      R . . . . . .
      Y . . . . . .
      R . . . . . .
      Y . . . . . R
    `)
    expect(computerMove(board, 'easy', always(0))).toBe(1)
    expect(computerMove(board, 'easy', always(0.99))).toBe(6)
  })

  it('takes a win before it blocks, on Medium and Hard', () => {
    const board = boardFrom('. . . . . . . / Y Y Y . . . . / R R R . . . R')
    for (const level of ['medium', 'hard'] as const) {
      expect(computerMove(board, level, always(0))).toBe(3)
    }
  })

  it('blocks on Medium and Hard, but not on Easy', () => {
    const board = boardFrom('Y . . . . . . / R R R . . . Y')
    expect(computerMove(board, 'medium', always(0))).toBe(3)
    expect(computerMove(board, 'hard', always(0))).toBe(3)
    expect(computerMove(board, 'easy', always(0))).toBe(0)
  })

  it('never drops right under your win on Hard', () => {
    expect(nextDisc(trap)).toBe('yellow')
    expect(bestColumns(trap, 'yellow').columns).not.toContain(4)
    const medium = [0, 0.3, 0.5, 0.7, 0.99].map((value) =>
      computerMove(trap, 'medium', always(value)),
    )
    expect(medium).toContain(4)
    for (const value of [0, 0.3, 0.5, 0.7, 0.99]) {
      expect(computerMove(trap, 'hard', always(value))).not.toBe(4)
    }
  })

  it('opens in the middle on Hard', () => {
    expect(computerMove(boardFrom('R . . . . . .'), 'hard')).toBe(3)
  })

  it('finds no move on a full board', () => {
    const full = play(startGame(twoPlayers, noTally), ...DRAWN_GAME).board
    for (const level of ['easy', 'medium', 'hard'] as const) {
      expect(computerMove(full, level)).toBe(-1)
    }
  })

  it('beats Easy on Hard', () => {
    let seed = 1
    const random = () => {
      seed = (seed * 16807) % 2147483647
      return seed / 2147483647
    }
    for (let game = 0; game < 2; game++) {
      let board: Board = EMPTY_BOARD
      while (!isOver(board)) {
        const disc = nextDisc(board)
        const level: Level = disc === 'red' ? 'easy' : 'hard'
        board = dropDisc(board, computerMove(board, level, random), disc)
      }
      expect(winner(board)?.disc).toBe('yellow')
    }
  })
})

describe('describe', () => {
  it('names lines of four', () => {
    const cells = (...pairs: [number, number][]) =>
      pairs.map(([col, row]) => ({ col, row }))
    expect(lineName(cells([1, 5], [2, 5], [3, 5], [4, 5]))).toBe(
      'across the bottom row',
    )
    expect(lineName(cells([0, 0], [1, 0], [2, 0], [3, 0]))).toBe(
      'across the top row',
    )
    expect(lineName(cells([4, 2], [4, 3], [4, 4], [4, 5]))).toBe(
      'stacked in column 5',
    )
    expect(lineName(cells([0, 5], [1, 4], [2, 3], [3, 2]))).toBe(
      'diagonally, up to the right',
    )
    expect(lineName(cells([3, 2], [2, 3], [1, 4], [0, 5]))).toBe(
      'diagonally, up to the right',
    )
    expect(lineName(cells([0, 0], [1, 1], [2, 2], [3, 3]))).toBe(
      'diagonally, down to the right',
    )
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
      'classic-games.fourinarow.tally': JSON.stringify({
        hard: { red: 0, yellow: 2, draws: 7 },
        easy: { red: -1, yellow: 'many', draws: 1.5 },
        friend: 'lots',
      }),
      'classic-games.fourinarow.options': JSON.stringify({
        players: 2,
        level: 'impossible',
      }),
    })
    expect(loadTally()).toEqual({
      ...noTally,
      hard: { red: 0, yellow: 2, draws: 7 },
    })
    expect(loadOptions()).toEqual({ players: 2, level: 'medium' })
  })

  it('reads back what it saved', () => {
    stubStorage({})
    const tally = { ...noTally, medium: { red: 3, yellow: 1, draws: 2 } }
    saveTally(tally)
    expect(loadTally()).toEqual(tally)
  })
})
