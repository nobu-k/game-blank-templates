import { describe, expect, it } from 'vitest'
import { canMove, highestTile } from './game.ts'
import {
  EMPTY_BOARD,
  createBoard,
  gameReducer,
  isOver,
  isRecord,
  isWaiting,
  seededRandom,
  startGame,
} from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import { DIRECTIONS_FOR_TESTS } from './testBoards.ts'
import { SIZE, TARGET } from './types.ts'
import type { Board, GameState } from './types.ts'

const tiles = (board: Board) => board.flat().filter((value) => value > 0)
const total = (board: Board) => tiles(board).reduce((sum, value) => sum + value, 0)

const start = (drawing: string, best = 0) => startGame(boardFrom(drawing), best)

describe('seededRandom', () => {
  it('gives the same numbers for the same seed, all from 0 up to 1', () => {
    const a = seededRandom(0.25)
    const b = seededRandom(0.25)
    const numbers = Array.from({ length: 200 }, () => a())
    expect(numbers).toEqual(Array.from({ length: 200 }, () => b()))
    expect(numbers.every((n) => n >= 0 && n < 1)).toBe(true)
    expect(new Set(numbers).size).toBe(200)
  })
})

describe('createBoard', () => {
  it('puts two tiles of 2 or 4 on an empty board', () => {
    for (const seed of [0, 0.1, 0.5, 0.9]) {
      const board = createBoard(seededRandom(seed))
      expect(board).toHaveLength(SIZE)
      expect(tiles(board)).toHaveLength(2)
      expect(tiles(board).every((value) => value === 2 || value === 4)).toBe(true)
    }
    expect(tiles(EMPTY_BOARD)).toEqual([])
  })
})

describe('gameReducer', () => {
  it('slides, scores and adds one new tile after a move that changes the board', () => {
    const state = start(`
      2 2 . .
      . . . .
      . . . 4
      . . . .
    `)
    const next = gameReducer(state, { type: 'move', direction: 'left', seed: 0.3 })
    expect(next.present.score).toBe(4)
    expect(next.best).toBe(4)
    expect(next.previous).toBe(state.present)
    expect(next.present.direction).toBe('left')
    expect(tiles(next.present.board)).toHaveLength(3)
    const { row, col } = next.present.added!
    expect([2, 4]).toContain(next.present.board[row][col])
    expect(total(next.present.board)).toBe(8 + next.present.board[row][col])
  })

  it('adds no tile when the move changes nothing, and says so', () => {
    const state = start('2 . . .\n4 . . .\n. . . .\n. . . .')
    const next = gameReducer(state, { type: 'move', direction: 'left', seed: 0.3 })
    expect(next.present).toBe(state.present)
    expect(next.previous).toBe(null)
    expect(next.blocked).toEqual({ direction: 'left', turn: state.present })
    const moved = gameReducer(next, { type: 'move', direction: 'right', seed: 0.3 })
    expect(moved.blocked).toBe(null)
  })

  it('takes back one move, and only one', () => {
    const state = start('2 2 . .\n. . . .\n. . . .\n. . . .', 10)
    const once = gameReducer(state, { type: 'move', direction: 'left', seed: 0.3 })
    const twice = gameReducer(once, { type: 'move', direction: 'down', seed: 0.6 })
    const undone = gameReducer(twice, { type: 'undo' })
    expect(undone.present).toBe(once.present)
    expect(undone.previous).toBe(null)
    expect(undone.undone).toBe(true)
    expect(gameReducer(undone, { type: 'undo' })).toBe(undone)
    expect(undone.best).toBe(twice.best)
    const again = DIRECTIONS_FOR_TESTS.map((direction) =>
      gameReducer(undone, { type: 'move', direction, seed: 0.2 }),
    ).find((next) => next.present !== undone.present)!
    expect(again.undone).toBe(false)
  })

  it('waits at the target until the player keeps going', () => {
    const state = start(`
      512 512 . .
      . . . .
      . . . .
      . . . 2
    `)
    const made = gameReducer(state, { type: 'move', direction: 'left', seed: 0.3 })
    expect(highestTile(made.present.board)).toBe(TARGET)
    expect(isWaiting(made)).toBe(true)
    expect(gameReducer(made, { type: 'move', direction: 'right', seed: 0.3 })).toBe(made)

    const going = gameReducer(made, { type: 'keepGoing' })
    expect(isWaiting(going)).toBe(false)
    const moved = gameReducer(going, { type: 'move', direction: 'right', seed: 0.3 })
    expect(moved.present).not.toBe(going.present)
  })

  it('ends when nothing can move, and tells a new best score', () => {
    const state = start(
      `
      2 4 2 4
      4 2 4 2
      8 4 2 4
      16 8 2 .
    `,
      0,
    )
    const last = gameReducer(state, { type: 'move', direction: 'right', seed: 0 })
    expect(last.present.added).toEqual({ row: 3, col: 0 })
    expect(draw(last.present.board).split('\n')[3].slice(2)).toBe(' 16  8  2')
    expect(isOver(last)).toBe(true)
    expect(gameReducer(last, { type: 'move', direction: 'up', seed: 0 })).toBe(last)
    expect(isRecord(last)).toBe(false)

    const scored = { ...last, present: { ...last.present, score: 20 } }
    expect(isRecord(scored)).toBe(true)
  })

  it('starts a new game and keeps the best score', () => {
    const state: GameState = { ...start('2 2 . .\n. . . .\n. . . .\n. . . .'), best: 300 }
    const next = gameReducer(state, { type: 'new', seed: 0.5 })
    expect(next.best).toBe(300)
    expect(next.bestBefore).toBe(300)
    expect(next.round).toBe(state.round + 1)
    expect(tiles(next.present.board)).toHaveLength(2)
  })

  it('keeps every point accounted for through whole random games', () => {
    for (const seed of [0.11, 0.42, 0.77]) {
      const random = seededRandom(seed)
      let state = startGame(createBoard(random), 0)
      let moves = 0
      while (!isOver(state) && moves < 5000) {
        const direction = DIRECTIONS_FOR_TESTS[Math.floor(random() * 4)]
        const next = gameReducer(state, { type: 'move', direction, seed: random() })
        if (next.present !== state.present) {
          const { added } = next.present
          const newTile = next.present.board[added!.row][added!.col]
          expect(total(next.present.board)).toBe(total(state.present.board) + newTile)
          expect(next.present.score).toBeGreaterThanOrEqual(state.present.score)
          moves++
        }
        state = next
      }
      expect(canMove(state.present.board)).toBe(false)
      expect(tiles(state.present.board)).toHaveLength(SIZE * SIZE)
      expect(moves).toBeGreaterThan(20)
    }
  })
})
