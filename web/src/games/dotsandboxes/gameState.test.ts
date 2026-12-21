import { afterEach, describe, expect, it, vi } from 'vitest'
import { allLines, completedBy, isDrawn, isOver, safeLines, scores } from './game.ts'
import {
  computerLine,
  countTaken,
  lastTurn,
  matchReducer,
  newGame,
  startMatch,
  winnerOf,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { boxCount, dotName, lineName } from './describe.ts'
import { endsOf, lineAfterKey, onBoard } from './geometry.ts'
import { loadOptions, saveOptions } from './saved.ts'
import { draw, gameFrom } from './testBoards.ts'
import type { Line, Match, Options } from './types.ts'

const across = (col: number, row: number): Line => ({ dir: 'across', col, row })
const down = (col: number, row: number): Line => ({ dir: 'down', col, row })

const twoPlayers: Options = { players: 2, level: 'medium', size: 3 }

function play(match: Match, ...lines: Line[]): Match {
  return lines.reduce(
    (current, line) => matchReducer(current, { type: 'draw', line }),
    match,
  )
}

describe('matchReducer', () => {
  it('draws lines and passes the turn when no box is taken', () => {
    const start = startMatch(twoPlayers)
    const next = play(start, across(0, 0), down(0, 0))
    expect(next.game.lines).toEqual([across(0, 0), down(0, 0)])
    expect(next.game.turn).toBe('blue')
    expect(next.moves.map((move) => move.player)).toEqual(['blue', 'red'])
  })

  it('ignores lines that are drawn or off the board', () => {
    const start = play(startMatch(twoPlayers), across(0, 0))
    for (const line of [across(0, 0), across(3, 0), down(0, 3), down(-1, 0)]) {
      expect(matchReducer(start, { type: 'draw', line })).toBe(start)
    }
    const odd = { dir: 'sideways', col: 0, row: 0 } as unknown as Line
    expect(matchReducer(start, { type: 'draw', line: odd })).toBe(start)
  })

  it('gives completed boxes to the player, who then draws again', () => {
    const start = startMatch(twoPlayers)
    const next = play(start, across(0, 0), down(0, 0), across(0, 1), down(1, 0))
    expect(next.game.owners[0][0]).toBe('red')
    expect(next.game.turn).toBe('red')
    expect(next.moves.at(-1)).toEqual({ line: down(1, 0), player: 'red', taken: 1 })
  })

  it('stops when every line is drawn', () => {
    let match = startMatch({ ...twoPlayers, size: 3 })
    for (const line of allLines(3)) match = play(match, line)
    expect(isOver(match.game)).toBe(true)
    expect(match.moves).toHaveLength(24)
    const { blue, red } = scores(match.game.owners)
    expect(blue + red).toBe(9)
    expect(matchReducer(match, { type: 'draw', line: across(0, 0) })).toBe(match)
  })

  it('starts a new game for New game and for every option', () => {
    const played = play(startMatch(twoPlayers), across(0, 0))
    const actions: GameAction[] = [
      { type: 'new' },
      { type: 'options', options: { players: 1 } },
      { type: 'options', options: { level: 'easy' } },
      { type: 'options', options: { size: 5 } },
    ]
    for (const action of actions) {
      const next = matchReducer(played, action)
      expect(next.game.lines).toEqual([])
      expect(next.moves).toEqual([])
      expect(next.game.turn).toBe('blue')
    }
    const bigger = matchReducer(played, { type: 'options', options: { size: 5 } })
    expect(bigger.size).toBe(5)
    expect(bigger.game).toEqual(newGame(5))
  })
})

describe('newGame', () => {
  it('has no lines and no owners, and blue begins', () => {
    const game = newGame(4)
    expect(game.owners).toHaveLength(4)
    expect(game.owners.every((row) => row.length === 4)).toBe(true)
    expect(game.owners.flat().every((owner) => owner === null)).toBe(true)
    expect(game.turn).toBe('blue')
  })
})

describe('computerLine', () => {
  const always = (value: number) => () => value
  const offer = gameFrom(
    `
    ·───·   ·
    │   │
    ·   ·   ·

    ·   ·   ·`,
    'red',
  )

  it('draws any free line on Easy', () => {
    const lines = allLines(2).filter((line) => !isDrawn(offer.lines, line))
    expect(computerLine(offer, 'easy', always(0))).toEqual(lines[0])
    expect(computerLine(offer, 'easy', always(0.99))).toEqual(lines.at(-1))
  })

  it('takes a box on Medium', () => {
    expect(computerLine(offer, 'medium', always(0.5))).toEqual(across(0, 1))
  })

  it('finds no line once every line is drawn', () => {
    let game = newGame(3)
    for (const line of allLines(3)) game = { ...game, lines: [...game.lines, line] }
    expect(computerLine(game, 'easy')).toBeUndefined()
    expect(computerLine(game, 'medium')).toBeUndefined()
  })

  it('plays whole games on both levels, and Medium only gives boxes away when it must', () => {
    for (const level of ['easy', 'medium'] as const) {
      for (let round = 0; round < 20; round++) {
        let match = startMatch({ players: 1, level, size: 4 })
        while (!isOver(match.game)) {
          const { game } = match
          const line = computerLine(game, level)
          expect(line).toBeDefined()
          if (level === 'medium' && line) {
            const takes = completedBy(game.lines, line, game.size).length > 0
            const safe = safeLines(game.lines, game.size)
            expect(takes || safe.length === 0 || isDrawn(safe, line)).toBe(true)
          }
          match = matchReducer(match, { type: 'draw', line: line! })
        }
        const { blue, red } = scores(match.game.owners)
        expect(blue + red).toBe(16)
        expect(match.moves).toHaveLength(40)
      }
    }
  })
})

describe('helpers', () => {
  it('counts the boxes a move took', () => {
    const before = newGame(2).owners
    expect(countTaken(before, [['blue', null], [null, 'blue']])).toBe(2)
    expect(countTaken(before, before)).toBe(0)
  })

  it('finds the moves of the last turn', () => {
    const move = (player: 'blue' | 'red') => ({ line: across(0, 0), player, taken: 0 })
    expect(lastTurn([])).toEqual([])
    const moves = [move('blue'), move('red'), move('red')]
    expect(lastTurn(moves)).toEqual(moves.slice(1))
  })

  it('names the winner, or null for a draw', () => {
    const won = gameFrom(`
      ·───·───·
      │ B │ R │
      ·───·───·
      │ B │ B │
      ·───·───·`)
    expect(winnerOf(won)).toBe('blue')
    const drawn = gameFrom(`
      ·───·───·
      │ B │ R │
      ·───·───·
      │ R │ B │
      ·───·───·`)
    expect(winnerOf(drawn)).toBeNull()
  })

  it('knows which lines are on the board', () => {
    expect(allLines(3).every((line) => onBoard(line, 3))).toBe(true)
    expect(onBoard(across(2, 3), 3)).toBe(true)
    expect(onBoard(across(3, 0), 3)).toBe(false)
    expect(onBoard(down(3, 2), 3)).toBe(true)
    expect(onBoard(down(0, 3), 3)).toBe(false)
    expect(onBoard(across(0.5, 0), 3)).toBe(false)
  })

  it('moves the keyboard cursor between lines', () => {
    expect(lineAfterKey(across(0, 0), 'ArrowRight', 3)).toEqual(across(1, 0))
    expect(lineAfterKey(across(2, 0), 'ArrowRight', 3)).toEqual(across(2, 0))
    expect(lineAfterKey(across(0, 0), 'ArrowLeft', 3)).toEqual(across(0, 0))
    expect(lineAfterKey(across(1, 0), 'ArrowUp', 3)).toEqual(across(1, 0))
    expect(lineAfterKey(across(1, 0), 'ArrowDown', 3)).toEqual(down(1, 0))
    expect(lineAfterKey(down(1, 0), 'ArrowDown', 3)).toEqual(across(1, 1))
    expect(lineAfterKey(down(1, 0), 'ArrowUp', 3)).toEqual(across(1, 0))
    expect(lineAfterKey(down(3, 2), 'ArrowDown', 3)).toEqual(across(2, 3))
    expect(lineAfterKey(across(2, 3), 'ArrowDown', 3)).toEqual(across(2, 3))
    expect(lineAfterKey(down(3, 1), 'ArrowRight', 3)).toEqual(down(3, 1))
  })

  it('reaches every line with the arrow keys', () => {
    const seen = new Set<string>()
    const todo = [across(0, 0)]
    while (todo.length > 0) {
      const line = todo.pop()!
      const key = JSON.stringify(line)
      if (seen.has(key)) continue
      seen.add(key)
      for (const arrow of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'] as const) {
        todo.push(lineAfterKey(line, arrow, 4))
      }
    }
    expect(seen.size).toBe(allLines(4).length)
  })
})

describe('describe', () => {
  it('names dots and lines like a map', () => {
    expect(dotName({ x: 0, y: 0 })).toBe('A1')
    expect(lineName(across(1, 0))).toBe('B1 to C1')
    expect(lineName(down(3, 2))).toBe('D3 to D4')
    expect(endsOf(down(3, 2))).toEqual([{ x: 3, y: 2 }, { x: 3, y: 3 }])
    expect(boxCount(1)).toBe('1 box')
    expect(boxCount(3)).toBe('3 boxes')
  })
})

describe('testBoards', () => {
  it('reads back what it draws', () => {
    const drawing = [
      '·───·───·───·',
      '│ B │       │',
      '·───·   ·───·',
      '        │ R',
      '·   ·   ·   ·',
      '',
      '·───·───·   ·',
    ].join('\n')
    const game = gameFrom(drawing, 'red')
    expect(game.size).toBe(3)
    expect(game.owners[0][0]).toBe('blue')
    expect(game.owners[1][2]).toBe('red')
    expect(game.lines).toHaveLength(11)
    expect(draw(game)).toBe(drawing)
    expect(draw(game, { line: down(1, 0), box: { col: 2, row: 2 } })).toBe(
      drawing
        .replace('│ B │       │', '│ B ║       │')
        .replace(/\n\n/, '\n          ?\n'),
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

  it('starts with 1 player on Medium, 4 × 4, when nothing is stored', () => {
    expect(loadOptions()).toEqual({ players: 1, level: 'medium', size: 4 })
  })

  it('keeps what makes sense and drops the rest', () => {
    stubStorage({
      'classic-games.dotsandboxes.options': JSON.stringify({
        players: 2,
        level: 'hard',
        size: 9,
      }),
    })
    expect(loadOptions()).toEqual({ players: 2, level: 'medium', size: 4 })
  })

  it('reads back what it saved', () => {
    stubStorage({})
    saveOptions({ players: 2, level: 'easy', size: 5 })
    expect(loadOptions()).toEqual({ players: 2, level: 'easy', size: 5 })
  })
})
