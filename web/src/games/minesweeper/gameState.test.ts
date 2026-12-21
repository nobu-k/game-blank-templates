import { describe, expect, it } from 'vitest'
import { countMinesAround, neighborsOf } from './game.ts'
import {
  createBoard,
  gameReducer,
  layMines,
  secondsBetween,
  startGame,
} from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import type { Board, GameState, Square } from './types.ts'

const center = { col: 4, row: 4 }

/** A game in progress on a board drawn as in testBoards.ts. */
function playing(drawing: string, best = {}): GameState {
  return {
    ...startGame('beginner', 1, best),
    board: boardFrom(drawing),
    phase: 'playing',
    startedAt: 0,
  }
}

const count = (board: Board, test: (square: Square) => boolean) =>
  board.flat().filter(test).length

describe('createBoard', () => {
  it('makes a square board of covered squares without mines', () => {
    const board = createBoard(9)
    expect(board).toHaveLength(9)
    expect(board.every((squares) => squares.length === 9)).toBe(true)
    const marked = count(
      board,
      (square) => square.isMine || square.isRevealed || square.isFlagged,
    )
    expect(marked).toBe(0)
  })
})

describe('layMines', () => {
  it('puts mines on the given cells only', () => {
    const board = layMines(createBoard(3), [
      { col: 2, row: 0 },
      { col: 0, row: 1 },
    ])
    expect(draw(board)).toBe('. . *\n* . .\n. . .')
  })
})

describe('the first reveal', () => {
  it('places the mines away from the square, and opens an area there', () => {
    for (let seed = 0; seed < 50; seed++) {
      for (const level of ['beginner', 'intermediate'] as const) {
        const start = startGame(level, seed, {})
        const size = start.board.length
        const cell = { col: seed % size, row: (seed * 7) % size }
        const next = gameReducer(start, { type: 'reveal', cell, now: 1000 })

        expect(next.phase).toBe('playing')
        expect(next.startedAt).toBe(1000)
        const mines = count(next.board, (square) => square.isMine)
        expect(mines).toBe(level === 'beginner' ? 10 : 40)
        for (const near of [cell, ...neighborsOf(cell, size)]) {
          expect(next.board[near.row][near.col].isMine).toBe(false)
        }
        expect(countMinesAround(next.board, cell)).toBe(0)
        const revealed = count(next.board, (square) => square.isRevealed)
        expect(revealed).toBeGreaterThan(1)
      }
    }
  })

  it('places the same mines for the same seed', () => {
    const play = () =>
      gameReducer(startGame('beginner', 42, {}), {
        type: 'reveal',
        cell: center,
        now: 0,
      })
    expect(draw(play().board)).toBe(draw(play().board))
  })

  it('does nothing on a flagged square', () => {
    const flagged = gameReducer(startGame('beginner', 1, {}), {
      type: 'flag',
      cell: center,
    })
    const next = gameReducer(flagged, { type: 'reveal', cell: center, now: 0 })
    expect(next).toBe(flagged)
  })
})

describe('gameReducer', () => {
  it('reveals more of the board', () => {
    const start = playing('* . .\n. . .\n. . .')
    const next = gameReducer(start, {
      type: 'reveal',
      cell: { col: 1, row: 0 },
      now: 500,
    })
    expect(draw(next.board)).toBe('* 1 .\n. . .\n. . .')
    expect(next.phase).toBe('playing')
  })

  it('loses on a mine, shows the other mines and ignores further moves', () => {
    const start = playing('* . F\n. . f\n* . .')
    const next = gameReducer(start, {
      type: 'reveal',
      cell: { col: 0, row: 2 },
      now: 3500,
    })
    expect(next.phase).toBe('lost')
    expect(next.exploded).toEqual([{ col: 0, row: 2 }])
    expect(draw(next.board)).toBe('X . F\n. . f\nX . .')
    expect(next.endedAt).toBe(3500)
    const middle = { col: 1, row: 1 }
    const later = gameReducer(next, { type: 'reveal', cell: middle, now: 4000 })
    expect(later).toBe(next)
    expect(gameReducer(next, { type: 'flag', cell: middle })).toBe(next)
  })

  it('wins once every safe square is revealed, and keeps the best time', () => {
    const last = { col: 0, row: 2 }
    const start = playing('* 1 0\n1 1 0\n. 0 0')
    const won = gameReducer(start, { type: 'reveal', cell: last, now: 12_900 })
    expect(won.phase).toBe('won')
    expect(draw(won.board)).toBe('F 1 0\n1 1 0\n0 0 0')
    expect(won.best).toEqual({ beginner: 12 })
    expect(won.isRecord).toBe(true)

    const faster = playing('* 1 0\n1 1 0\n. 0 0', { beginner: 10 })
    const slower = gameReducer(faster, {
      type: 'reveal',
      cell: last,
      now: 12_900,
    })
    expect(slower.best).toEqual({ beginner: 10 })
    expect(slower.isRecord).toBe(false)
  })

  it('chords on a revealed number, and loses on a wrong flag', () => {
    const right = gameReducer(playing('. . .\n. 1 .\n. . F'), {
      type: 'reveal',
      cell: { col: 1, row: 1 },
      now: 0,
    })
    expect(right.phase).toBe('won')

    const wrong = gameReducer(playing('f . .\n. 1 .\n. . *'), {
      type: 'reveal',
      cell: { col: 1, row: 1 },
      now: 0,
    })
    expect(wrong.phase).toBe('lost')
    expect(wrong.exploded).toEqual([{ col: 2, row: 2 }])
  })

  it('ignores a click on a number without enough flags', () => {
    const start = playing('. . .\n. 1 .\n. . *')
    const middle = { col: 1, row: 1 }
    const next = gameReducer(start, { type: 'reveal', cell: middle, now: 0 })
    expect(next).toBe(start)
  })

  it('flags and unflags covered squares', () => {
    const start = playing('* 1\n. .')
    const flagged = gameReducer(start, {
      type: 'flag',
      cell: { col: 0, row: 0 },
    })
    expect(draw(flagged.board)).toBe('F 1\n. .')
    const unflagged = gameReducer(flagged, {
      type: 'flag',
      cell: { col: 0, row: 0 },
    })
    expect(draw(unflagged.board)).toBe('* 1\n. .')
    expect(gameReducer(start, { type: 'flag', cell: { col: 1, row: 0 } })).toBe(
      start,
    )
  })

  it('starts a new game on any level without losing best times', () => {
    const start = playing('* 1\n. .', { beginner: 30 })
    const next = gameReducer(start, {
      type: 'new',
      level: 'intermediate',
      seed: 7,
    })
    expect(next.board).toHaveLength(16)
    expect(next.phase).toBe('ready')
    expect(next.best).toEqual({ beginner: 30 })
  })

  it('wins a whole game by revealing every safe square', () => {
    let state = gameReducer(startGame('intermediate', 3, {}), {
      type: 'reveal',
      cell: center,
      now: 0,
    })
    for (let row = 0; row < 16; row++) {
      for (let col = 0; col < 16; col++) {
        if (!state.board[row][col].isMine) {
          const cell = { col, row }
          state = gameReducer(state, { type: 'reveal', cell, now: 61_000 })
        }
      }
    }
    expect(state.phase).toBe('won')
    expect(state.best).toEqual({ intermediate: 61 })
    expect(count(state.board, (square) => square.isFlagged)).toBe(40)
  })
})

describe('secondsBetween', () => {
  it('counts whole seconds, from 0 up to 999', () => {
    expect(secondsBetween(null, 5000)).toBe(0)
    expect(secondsBetween(1000, 2999)).toBe(1)
    expect(secondsBetween(1000, 500)).toBe(0)
    expect(secondsBetween(0, 5_000_000)).toBe(999)
  })
})
