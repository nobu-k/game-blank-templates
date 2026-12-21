import { afterEach, describe, expect, it, vi } from 'vitest'
import { countPieces, legalMoves, winner } from './game.ts'
import {
  computerMove,
  currentMoves,
  gameReducer,
  hasPieces,
  isDraw,
  isOver,
  squareAt,
  startGame,
  winnerOf,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { boardFrom, draw } from './testBoards.ts'
import { DRAW_TURNS } from './types.ts'
import type {
  Board,
  Cell,
  GameState,
  Level,
  Move,
  Options,
  Player,
} from './types.ts'

const twoPlayers = { players: 2, level: 'easy' } as const

const at = (col: number, row: number): Cell => ({ col, row })

function withBoard(
  board: Board,
  turn: Player = 'yellow',
  options: Options = twoPlayers,
): GameState {
  return { ...startGame(options), board, turn }
}

/** Picks the piece on `from` and then the square `to`, like two clicks. */
function move(state: GameState, from: Cell, to: Cell): GameState {
  const picked = gameReducer(state, { type: 'pick', cell: from })
  return gameReducer(picked, { type: 'pick', cell: to })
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
): GameState {
  let state = startGame({ players: 2, level: 'easy' })
  for (let moves = 0; !isOver(state); moves++) {
    if (moves > 1000) throw new Error('the game never ends')
    const found = computerMove({ ...state, level: levels[state.turn] }, random)
    if (found === null) throw new Error(`${state.turn} found no move`)
    const legal = currentMoves(state)
    expect(legal).toContainEqual(found)
    state = gameReducer(state, { type: 'drop', from: found.from, to: found.to })
  }
  return state
}

/** Yellow can jump twice in a row from { col: 2, row: 7 }. */
const doubleJump = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . b . . . . . .
  . . . . . . . .
  . b . . . . . b
  . . y . . . y .
`)

describe('startGame', () => {
  it('sets up twelve pieces each, yellow to move', () => {
    const state = startGame(twoPlayers)
    expect(draw(state.board)).toBe(
      [
        '. b . b . b . b',
        'b . b . b . b .',
        '. b . b . b . b',
        '. . . . . . . .',
        '. . . . . . . .',
        'y . y . y . y .',
        '. y . y . y . y',
        'y . y . y . y .',
      ].join('\n'),
    )
    expect(countPieces(state.board)).toEqual({ yellow: 12, blue: 12 })
    expect(state.turn).toBe('yellow')
    expect(currentMoves(state)).toHaveLength(7)
  })
})

describe('gameReducer', () => {
  it('picks up a piece of the player to move, and moves it', () => {
    const start = startGame(twoPlayers)
    const picked = gameReducer(start, { type: 'pick', cell: at(2, 5) })
    expect(picked.picked).toEqual(at(2, 5))
    expect(gameReducer(start, { type: 'pick', cell: at(1, 2) })).toBe(start)

    const moved = gameReducer(picked, { type: 'pick', cell: at(3, 4) })
    expect(draw(moved.board).split('\n').slice(4, 6)).toEqual([
      '. . . y . . . .',
      'y . . . y . y .',
    ])
    expect(moved.turn).toBe('blue')
    expect(moved.picked).toBeNull()
    expect(moved.lastMove).toMatchObject({
      player: 'yellow',
      move: { from: at(2, 5), to: at(3, 4), captured: null },
      taken: null,
      crowned: false,
      count: 1,
    })
  })

  it('puts the piece down on a square it can’t move to, or picks another', () => {
    const picked = gameReducer(startGame(twoPlayers), {
      type: 'pick',
      cell: at(2, 5),
    })
    const other = gameReducer(picked, { type: 'pick', cell: at(4, 5) })
    expect(other.picked).toEqual(at(4, 5))
    const away = gameReducer(picked, { type: 'pick', cell: at(2, 3) })
    expect(away.picked).toBeNull()
    expect(gameReducer(picked, { type: 'letGo' }).picked).toBeNull()
  })

  it('makes a jump, and the same piece jumps on while it can', () => {
    const state = withBoard(doubleJump)
    // Jumping is a must: the piece that can't jump has no move.
    expect(currentMoves(state)).toEqual([
      { from: at(2, 7), to: at(0, 5), captured: at(1, 6) },
    ])

    const first = move(state, at(2, 7), at(0, 5))
    expect(draw(first.board).split('\n').slice(4)).toEqual([
      '. b . . . . . .',
      'y . . . . . . .',
      '. . . . . . . b',
      '. . . . . . y .',
    ])
    expect(first.turn).toBe('yellow')
    expect(first.chain).toEqual(at(0, 5))
    expect(first.picked).toEqual(at(0, 5))
    expect(first.lastMove?.taken).toEqual({ player: 'blue', isKing: false })

    // In the middle of a jump, no other piece may move.
    expect(gameReducer(first, { type: 'pick', cell: at(6, 7) })).toBe(first)
    expect(gameReducer(first, { type: 'letGo' })).toBe(first)

    const second = gameReducer(first, { type: 'pick', cell: at(2, 3) })
    expect(second.turn).toBe('blue')
    expect(second.chain).toBeNull()
    expect(countPieces(second.board)).toEqual({ yellow: 2, blue: 1 })
  })

  it('crowns a piece on the far row, which ends its turn', () => {
    // As a king, it could jump on over { col: 2, row: 1 }, but not now.
    const board = boardFrom(`
      . . . . . . . .
      . . b . b . . .
      . . . . . y . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      b . . . . . . .
    `)
    const crowned = move(withBoard(board), at(5, 2), at(3, 0))
    expect(draw(crowned.board).split('\n')[0]).toBe('. . . Y . . . .')
    expect(crowned.lastMove?.crowned).toBe(true)
    expect(crowned.turn).toBe('blue')
    expect(crowned.chain).toBeNull()
  })

  it('takes drops of a dragged piece, and ignores drops where it can’t go', () => {
    const start = startGame(twoPlayers)
    const drop = (to: Cell) =>
      gameReducer(start, { type: 'drop', from: at(0, 5), to })
    expect(drop(at(1, 4)).turn).toBe('blue')
    const missed = drop(at(0, 4))
    expect(missed.board).toBe(start.board)
    expect(missed.picked).toEqual(at(0, 5))
  })

  it('lets only the computer move for blue with 1 player', () => {
    const start = startGame({ players: 1, level: 'easy' })
    const blueTurn = move(start, at(2, 5), at(3, 4))
    const click: GameAction = { type: 'pick', cell: at(1, 2) }
    expect(gameReducer(blueTurn, click)).toBe(blueTurn)
    const reply: Move = { from: at(1, 2), to: at(0, 3), captured: null }
    const after = gameReducer(blueTurn, { type: 'computer', move: reply })
    expect(after.turn).toBe('yellow')
    expect(gameReducer(after, { type: 'computer', move: reply })).toBe(after)
    const nonsense: Move = { from: at(1, 2), to: at(5, 5), captured: null }
    const wrong: GameAction = { type: 'computer', move: nonsense }
    expect(gameReducer(blueTurn, wrong)).toBe(blueTurn)
  })

  it('ends when the player to move has no piece or no move', () => {
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . b . . .
      . . . y . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
    `)
    const over = move(withBoard(board), at(3, 4), at(5, 2))
    expect(hasPieces(over.board, 'blue')).toBe(false)
    expect(winnerOf(over)).toBe('yellow')
    expect(isOver(over)).toBe(true)
    expect(currentMoves(over)).toEqual([])
    expect(gameReducer(over, { type: 'pick', cell: at(5, 2) })).toBe(over)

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
    expect(winner(stuck, 'yellow')).toBe('blue')
    expect(winnerOf(withBoard(stuck))).toBe('blue')
  })

  it('calls a draw after many turns with only kings moving and no capture', () => {
    const board = boardFrom(`
      . . . . . . . B
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      Y . . . . . . .
    `)
    let state = withBoard(board)
    const yellow = [at(0, 7), at(1, 6)]
    const blue = [at(7, 0), at(6, 1)]
    for (let turn = 0; turn < DRAW_TURNS; turn++) {
      expect(isDraw(state)).toBe(false)
      const [a, b] = turn % 4 < 2 ? [0, 1] : [1, 0]
      const pieces = state.turn === 'yellow' ? yellow : blue
      state = move(state, pieces[a], pieces[b])
    }
    expect(state.quietTurns).toBe(DRAW_TURNS)
    expect(isDraw(state)).toBe(true)
    expect(winnerOf(state)).toBeNull()
    expect(isOver(state)).toBe(true)
  })

  it('starts over on a new game or new options', () => {
    const played = move(startGame(twoPlayers), at(2, 5), at(3, 4))
    const actions: GameAction[] = [
      { type: 'new' },
      { type: 'players', players: 1 },
      { type: 'level', level: 'medium' },
    ]
    for (const action of actions) {
      const next = gameReducer(played, action)
      expect(next.board).toEqual(startGame(twoPlayers).board)
      expect(next.turn).toBe('yellow')
      expect(next.lastMove).toBeNull()
    }
    const one = gameReducer(played, { type: 'players', players: 1 })
    expect(one.players).toBe(1)
    const medium = gameReducer(played, { type: 'level', level: 'medium' })
    expect(medium.level).toBe('medium')
  })
})

describe('computerMove', () => {
  const always = (value: number) => () => value
  const computer = (board: Board, level: Level): GameState =>
    withBoard(board, 'blue', { players: 1, level })

  it('plays any legal move on Easy', () => {
    const board = startGame(twoPlayers).board
    const state = computer(board, 'easy')
    const moves = legalMoves(board, 'blue')
    expect(computerMove(state, always(0))).toEqual(moves[0])
    expect(computerMove(state, always(0.99))).toEqual(moves[6])
  })

  it('keeps its pieces out of reach on Medium', () => {
    // Moving to { col: 2, row: 3 } would let yellow jump it.
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . b . . . . . .
      . . . . . . . .
      . . . y . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
    `)
    expect(computerMove(computer(board, 'medium'), always(0.99))).toEqual({
      from: at(1, 2),
      to: at(0, 3),
      captured: null,
    })
    expect(computerMove(computer(board, 'easy'), always(0.99))).toEqual({
      from: at(1, 2),
      to: at(2, 3),
      captured: null,
    })
  })

  it('goes on jumping in the middle of a jump, on to more jumps on Medium', () => {
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . . . b . . . .
      . . y . y . . .
      . . . . . . . .
      . . . . . . y .
      . . . . . . . .
      . . . . . . . .
    `)
    const state = { ...computer(board, 'medium'), chain: at(3, 2) }
    for (const value of [0, 0.99]) {
      expect(computerMove(state, always(value))?.to).toEqual(at(5, 4))
    }
  })

  it('finds no move when there is none', () => {
    const board = boardFrom(`
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . .
      . . . . . . . y
      . . . . y . y .
    `)
    for (const level of ['easy', 'medium'] as const) {
      expect(computerMove(computer(board, level))).toBeNull()
    }
  })

  it('plays whole games to the end, and Medium beats Easy most of the time', () => {
    const random = seeded(7)
    let mediumWins = 0
    for (let game = 0; game < 20; game++) {
      const end = playOut({ yellow: 'medium', blue: 'easy' }, random)
      if (winnerOf(end) === 'yellow') mediumWins++
    }
    expect(mediumWins).toBeGreaterThanOrEqual(15)

    const even = playOut({ yellow: 'easy', blue: 'easy' }, random)
    expect(isOver(even)).toBe(true)
  })
})

describe('squareAt', () => {
  it('reads pieces, and anything else as an empty square', () => {
    const board = boardFrom('. y B')
    expect(squareAt(board, at(1, 0))).toEqual({
      player: 'yellow',
      isKing: false,
    })
    expect(squareAt(board, at(2, 0))).toEqual({ player: 'blue', isKing: true })
    expect(squareAt(board, at(0, 0))).toBeNull()
    expect(squareAt(board, at(9, 9))).toBeNull()
    const odd = [['y', 3, { player: 'red' }, undefined]] as unknown as Board
    for (let col = 0; col < 4; col++) {
      expect(squareAt(odd, at(col, 0))).toBeNull()
    }
    expect(squareAt(undefined as unknown as Board, at(0, 0))).toBeNull()
  })
})

describe('testBoards', () => {
  it('draws boards the way it reads them, with marks', () => {
    const drawing = '. y\nB .'
    expect(draw(boardFrom(drawing))).toBe(drawing)
    expect(draw(boardFrom(drawing), [['*', [at(0, 0)]]])).toBe('* y\nB .')
    expect(draw([[undefined, 'y']] as unknown as Board)).toBe('? ?')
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

  it('starts with 1 player on Easy when nothing is stored', () => {
    expect(loadOptions()).toEqual({ players: 1, level: 'easy' })
  })

  it('keeps what makes sense and drops the rest', () => {
    stubStorage({
      'classic-games.checkers.options': JSON.stringify({
        players: 2,
        level: 'impossible',
      }),
    })
    expect(loadOptions()).toEqual({ players: 2, level: 'easy' })
  })

  it('reads back what it saved', () => {
    stubStorage({})
    saveOptions({ players: 1, level: 'medium' })
    expect(loadOptions()).toEqual({ players: 1, level: 'medium' })
  })
})
