import { afterEach, describe, expect, it, vi } from 'vitest'
import { countDiscs, legalMoves, nextPlayer } from './game.ts'
import {
  computerMove,
  gameReducer,
  isLegal,
  isOnBoard,
  play,
  positionScore,
  startBoard,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { boardFrom, draw } from './testBoards.ts'
import type { Board, Cell, GameState, Level, Player } from './types.ts'

const twoPlayers = { players: 2, level: 'medium' } as const

function playAll(state: GameState, ...cells: Cell[]): GameState {
  return cells.reduce(
    (current, cell) => gameReducer(current, { type: 'play', cell }),
    state,
  )
}

/** Random numbers that come out the same every time for the same seed. */
function seeded(seed: number): () => number {
  let state = seed >>> 0
  return () => {
    state = (state * 1664525 + 1013904223) >>> 0
    return state / 2 ** 32
  }
}

/** Plays a whole game between two computer levels, and returns the end. */
function playOut(
  levels: Record<Player, Level>,
  random: () => number,
): { board: Board; moves: number } {
  let board = startBoard()
  let turn: Player | null = 'yellow'
  let moves = 0
  while (turn !== null) {
    const move = computerMove(board, turn, levels[turn], random)
    if (move === null) throw new Error(`${turn} found no move`)
    expect(isLegal(board, move, turn)).toBe(true)
    board = play(board, move, turn)
    turn = nextPlayer(board, turn)
    moves++
    if (moves > 60) throw new Error('too many moves')
  }
  return { board, moves }
}

/** Yellow plays { col: 0, row: 0 }, and then purple has no move left. */
const beforePass = boardFrom(`
  . P Y . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . P
  . . . . . . . Y
`)

describe('startGame', () => {
  it('puts two discs of each player in the middle, yellow to move', () => {
    const state = startGame(twoPlayers)
    expect(draw(state.board).split('\n').slice(3, 5)).toEqual([
      '. . . P Y . . .',
      '. . . Y P . . .',
    ])
    expect(countDiscs(state.board)).toEqual({ yellow: 2, purple: 2 })
    expect(state.turn).toBe('yellow')
    expect(state.lastMove).toBeNull()
  })
})

describe('gameReducer', () => {
  it('places a disc, flips what it traps and hands over the turn', () => {
    const start = startGame(twoPlayers)
    const next = playAll(start, { col: 2, row: 3 })
    expect(draw(next.board).split('\n')[3]).toBe('. . Y Y Y . . .')
    expect(next.turn).toBe('purple')
    expect(next.lastMove).toEqual({
      player: 'yellow',
      cell: { col: 2, row: 3 },
      flipped: [{ col: 3, row: 3 }],
    })
    expect(next.passed).toBeNull()
  })

  it('refuses squares that are taken or flip nothing', () => {
    const start = startGame(twoPlayers)
    expect(gameReducer(start, { type: 'play', cell: { col: 3, row: 3 } })).toBe(start)
    expect(gameReducer(start, { type: 'play', cell: { col: 0, row: 0 } })).toBe(start)
    expect(gameReducer(start, { type: 'play', cell: { col: 9, row: 9 } })).toBe(start)
  })

  it('lets a player without a move pass, and ends when nobody can move', () => {
    const state: GameState = { ...startGame(twoPlayers), board: beforePass }
    const passed = playAll(state, { col: 0, row: 0 })
    expect(legalMoves(passed.board, 'purple')).toEqual([])
    expect(passed.turn).toBe('yellow')
    expect(passed.passed).toBe('purple')

    const over = playAll(passed, { col: 7, row: 5 })
    expect(over.turn).toBeNull()
    expect(countDiscs(over.board)).toEqual({ yellow: 6, purple: 0 })
    expect(gameReducer(over, { type: 'play', cell: { col: 4, row: 4 } })).toBe(over)
  })

  it('starts over on a new game or new options', () => {
    const played = playAll(startGame(twoPlayers), { col: 2, row: 3 })
    const actions: GameAction[] = [
      { type: 'new' },
      { type: 'players', players: 1 },
      { type: 'level', level: 'hard' },
    ]
    for (const action of actions) {
      const next = gameReducer(played, action)
      expect(next.board).toEqual(startBoard())
      expect(next.turn).toBe('yellow')
      expect(next.lastMove).toBeNull()
    }
    expect(gameReducer(played, { type: 'players', players: 1 }).players).toBe(1)
    expect(gameReducer(played, { type: 'level', level: 'hard' }).level).toBe('hard')
  })
})

describe('computerMove', () => {
  const always = (value: number) => () => value

  it('plays any legal move on Easy', () => {
    const board = startBoard()
    expect(computerMove(board, 'purple', 'easy', always(0))).toEqual({ col: 4, row: 2 })
    expect(computerMove(board, 'purple', 'easy', always(0.99))).toEqual({ col: 3, row: 5 })
  })

  it('flips the most discs on Medium', () => {
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . Y P . . . . .
      . . . . . . . .
      . . . . . . . .
      . P P P Y . . .
      . . . . . . . .
    `)
    expect(computerMove(board, 'yellow', 'medium')).toEqual({ col: 0, row: 6 })
  })

  it('takes a corner on Hard, where Medium flips more', () => {
    const board = boardFrom(`
      . P Y . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . P P P Y .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
    `)
    expect(computerMove(board, 'yellow', 'medium')).toEqual({ col: 2, row: 3 })
    expect(computerMove(board, 'yellow', 'hard')).toEqual({ col: 0, row: 0 })
  })

  it('stays off the squares next to a corner on Hard', () => {
    // Purple could take the corner right after a yellow disc on { col: 1, row: 1 }.
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . . P . . . . .
      . . . Y . . . .
      . . . . P P . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
    `)
    expect(computerMove(board, 'yellow', 'medium')).toEqual({ col: 1, row: 1 })
    expect(computerMove(board, 'yellow', 'hard')).toEqual({ col: 5, row: 5 })
  })

  it('finds no move when there is none', () => {
    const board = boardFrom(`
      Y Y Y . . . . .
      Y P Y . . . . .
      Y Y Y . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
    `)
    for (const level of ['easy', 'medium', 'hard'] as const) {
      expect(computerMove(board, 'yellow', level)).toBeNull()
    }
  })

  it('plays whole games to the end at every level', () => {
    const random = seeded(7)
    for (const yellow of ['easy', 'medium', 'hard'] as const) {
      for (const purple of ['easy', 'medium', 'hard'] as const) {
        const { board, moves } = playOut({ yellow, purple }, random)
        const { yellow: ys, purple: ps } = countDiscs(board)
        expect(ys + ps).toBeLessThanOrEqual(64)
        expect(ys + ps).toBe(4 + moves)
      }
    }
  })

  it('wins most games on Hard against Easy and Medium', () => {
    const random = seeded(42)
    for (const purple of ['easy', 'medium'] as const) {
      let wins = 0
      for (let game = 0; game < 20; game++) {
        const { board } = playOut({ yellow: 'hard', purple }, random)
        const counts = countDiscs(board)
        if (counts.yellow > counts.purple) wins++
      }
      expect(wins).toBeGreaterThanOrEqual(14)
    }
  })
})

describe('positionScore', () => {
  it('adds up the square values of one player and takes away the other’s', () => {
    const board = boardFrom(`
      Y P . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      P . . Y . . . .
    `)
    // Yellow: corner 10 and edge 1. Purple: next to a corner -2 and corner 10.
    expect(positionScore(board, 'yellow')).toBe(10 + 1 - (-2 + 10))
    expect(positionScore(board, 'purple')).toBe(-3)
  })
})

describe('isOnBoard', () => {
  it('knows the edges', () => {
    expect(isOnBoard({ col: 0, row: 7 })).toBe(true)
    expect(isOnBoard({ col: 8, row: 0 })).toBe(false)
    expect(isOnBoard({ col: 0, row: -1 })).toBe(false)
  })
})

describe('testBoards', () => {
  it('draws boards the way it reads them, with marks', () => {
    const drawing = '. Y\nP .'
    expect(draw(boardFrom(drawing))).toBe(drawing)
    expect(draw(boardFrom(drawing), [['*', [{ col: 0, row: 0 }]]])).toBe('* Y\nP .')
    expect(draw(undefined as unknown as Board)).toBe('undefined')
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

  it('starts with 1 player on Medium when nothing is stored', () => {
    expect(loadOptions()).toEqual({ players: 1, level: 'medium' })
  })

  it('keeps what makes sense and drops the rest', () => {
    stubStorage({
      'classic-games.reversi.options': JSON.stringify({
        players: 2,
        level: 'impossible',
      }),
    })
    expect(loadOptions()).toEqual({ players: 2, level: 'medium' })
  })

  it('reads back what it saved', () => {
    stubStorage({})
    saveOptions({ players: 1, level: 'hard' })
    expect(loadOptions()).toEqual({ players: 1, level: 'hard' })
  })
})
