import { describe, expect, it } from 'vitest'
import { isOver, winner } from './game.ts'
import {
  computerMove,
  frameDuration,
  matchReducer,
  newGame,
  playMove,
  startBoard,
  startMatch,
} from './gameState.ts'
import { boardFrom, drawBoard } from './testBoards.ts'
import type { GameState, Match } from './types.ts'

const total = (board: readonly number[]) => board.reduce((sum, n) => sum + n, 0)

/** A match on `board`, with `turn` to play and nothing being shown. */
function matchOn(board: number[], turn: GameState['turn'] = 'green'): Match {
  return { ...startMatch({ players: 2, level: 'easy' }), game: { board, turn } }
}

/** The same numbers every time, from a seed. */
function seeded(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1103515245 + 12345) % 2147483648
    return state / 2147483648
  }
}

describe('startBoard', () => {
  it('has 4 stones in every pit and empty stores', () => {
    expect(drawBoard(startBoard())).toBe(
      drawBoard(
        boardFrom(`
          4 4 4 4 4 4
          0 0
          4 4 4 4 4 4`),
      ),
    )
    expect(total(startBoard())).toBe(48)
    expect(newGame().turn).toBe('green')
  })
})

describe('matchReducer', () => {
  it('sows a pit, and gives another turn when the last stone lands in the store', () => {
    const match = matchReducer(matchOn(startBoard()), {
      type: 'sow',
      pit: 2,
      animate: false,
    })
    expect(drawBoard(match.game.board)).toBe(
      drawBoard(
        boardFrom(`
          4 4 4 4 4 4
          0 1
          4 4 0 5 5 5`),
      ),
    )
    expect(match.game.turn).toBe('green')
    expect(match.lastMove).toEqual({
      player: 'green',
      pit: 2,
      stones: 4,
      last: 6,
      again: true,
      captured: 0,
      swept: 0,
    })
    expect(match.frames).toEqual([])
  })

  it('passes the turn otherwise', () => {
    const match = matchReducer(matchOn(startBoard()), {
      type: 'sow',
      pit: 0,
      animate: false,
    })
    expect(match.game.turn).toBe('purple')
    expect(match.lastMove?.last).toBe(4)
  })

  it('shows the stones picked up, then dropped one at a time', () => {
    const match = matchReducer(matchOn(startBoard()), {
      type: 'sow',
      pit: 3,
      animate: true,
    })
    expect(match.frames.map((frame) => frame.kind)).toEqual([
      'pick',
      'drop',
      'drop',
      'drop',
      'drop',
    ])
    expect(match.frames.map((frame) => frame.hand)).toEqual([3, 4, 5, 6, 7])
    expect(match.frames.map((frame) => frame.holding)).toEqual([4, 3, 2, 1, 0])
    expect(match.frames[0].board[3]).toBe(0)
    expect(match.frames.at(-1)?.board).toEqual(match.game.board)
    expect(match.frame).toBe(0)
  })

  it('waits for a move to be shown before the next one', () => {
    let match = matchReducer(matchOn(startBoard()), {
      type: 'sow',
      pit: 2,
      animate: true,
    })
    expect(matchReducer(match, { type: 'sow', pit: 3, animate: true })).toBe(
      match,
    )
    for (let tick = 0; tick < match.frames.length; tick++) {
      match = matchReducer(match, { type: 'tick' })
    }
    expect(match.frame).toBe(match.frames.length)
    expect(matchReducer(match, { type: 'tick' })).toBe(match)
    const next = matchReducer(match, { type: 'sow', pit: 3, animate: true })
    expect(next).not.toBe(match)
    expect(next.frame).toBe(0)
  })

  it('ignores empty pits, the other player’s pits and stores', () => {
    const board = boardFrom(`
      4 4 4 4 4 4
      0 1
      4 4 0 5 5 5`)
    const match = matchOn(board)
    for (const pit of [2, 6, 7, 12, 13, -1, 14]) {
      expect(matchReducer(match, { type: 'sow', pit, animate: false })).toBe(
        match,
      )
    }
  })

  it('captures the stones across, and shows the capture', () => {
    const board = boardFrom(`
      3 1 5 2 4 4
      0 0
      2 0 4 4 4 3`)
    const match = matchReducer(matchOn(board), {
      type: 'sow',
      pit: 0,
      animate: true,
    })
    // 2 stones go to pits 1 and 2: pit 2 had 4, so no capture.
    expect(match.lastMove?.captured).toBe(0)

    const capturing = boardFrom(`
      3 1 5 2 4 4
      0 0
      1 0 4 4 4 3`)
    const after = matchReducer(matchOn(capturing), {
      type: 'sow',
      pit: 0,
      animate: true,
    })
    expect(drawBoard(after.game.board)).toBe(
      drawBoard(
        boardFrom(`
          3 0 5 2 4 4
          0 2
          0 0 4 4 4 3`),
      ),
    )
    expect(after.lastMove?.captured).toBe(2)
    expect(after.game.turn).toBe('purple')
    const capture = after.frames.at(-1)
    expect(capture?.kind).toBe('capture')
    expect(capture?.taken).toEqual([1, 11])
  })

  it('ends the game when a side is empty, and sweeps the rest into the stores', () => {
    const board = boardFrom(`
      1 0 2 0 3 0
      20 21
      0 0 0 0 0 1`)
    const match = matchReducer(matchOn(board), {
      type: 'sow',
      pit: 5,
      animate: true,
    })
    expect(drawBoard(match.game.board)).toBe(
      drawBoard(
        boardFrom(`
          0 0 0 0 0 0
          26 22
          0 0 0 0 0 0`),
      ),
    )
    expect(isOver(match.game.board)).toBe(true)
    expect(match.lastMove).toMatchObject({ again: false, swept: 6 })
    expect(match.frames.at(-1)?.kind).toBe('sweep')
    expect(winner(match.game.board)).toBe('purple')
  })

  it('starts again with new options', () => {
    const played = matchReducer(matchOn(startBoard()), {
      type: 'sow',
      pit: 0,
      animate: false,
    })
    const fresh = matchReducer(played, {
      type: 'options',
      options: { players: 1, level: 'medium' },
    })
    expect(fresh).toMatchObject({ players: 1, level: 'medium', lastMove: null })
    expect(fresh.game).toEqual(newGame())
    expect(matchReducer(played, { type: 'new' }).game).toEqual(newGame())
  })
})

describe('computerMove', () => {
  const board = boardFrom(`
    0 5 3 0 0 2
    9 11
    3 2 4 6 1 2`)

  it('picks any pit with stones on Easy', () => {
    const picks = new Set(
      [0, 0.2, 0.4, 0.6, 0.8, 0.99].map((random) =>
        computerMove(board, 'purple', 'easy', () => random),
      ),
    )
    expect([...picks].sort((a = 0, b = 0) => a - b)).toEqual([7, 10, 11])
  })

  it('goes for another turn on Medium', () => {
    for (const random of [0, 0.5, 0.99]) {
      expect(computerMove(board, 'purple', 'medium', () => random)).toBe(10)
    }
  })

  it('finds nothing on a side without stones', () => {
    const empty = boardFrom(`
      0 0 0 0 0 0
      20 20
      1 1 1 1 1 3`)
    expect(computerMove(empty, 'purple', 'easy')).toBeUndefined()
    expect(computerMove(empty, 'purple', 'medium')).toBeUndefined()
  })
})

describe('a whole game', () => {
  it.each([1, 2, 3, 4, 5])(
    'ends with every stone in a store (seed %i)',
    (seed) => {
      const random = seeded(seed)
      let game = newGame()
      let moves = 0
      while (!isOver(game.board) && moves < 500) {
        const level = game.turn === 'green' ? 'easy' : 'medium'
        const pit = computerMove(game.board, game.turn, level, random)
        expect(pit).toBeDefined()
        const played = playMove(game, pit!)
        expect(total(played.game.board)).toBe(48)
        expect(played.frames.at(-1)?.board).toEqual(played.game.board)
        game = played.game
        moves++
      }
      expect(isOver(game.board)).toBe(true)
      expect(game.board[6] + game.board[13]).toBe(48)
    },
  )
})

describe('frameDuration', () => {
  it('is quicker when there are many stones to sow', () => {
    const drop = {
      kind: 'drop',
      board: [],
      hand: 0,
      holding: 0,
      taken: [],
    } as const
    expect(frameDuration(drop, 4)).toBe(260)
    expect(frameDuration(drop, 20)).toBe(130)
    expect(frameDuration(drop, 48)).toBe(90)
  })
})
