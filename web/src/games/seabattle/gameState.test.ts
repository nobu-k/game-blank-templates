import { describe, expect, it } from 'vitest'
import { fleetSunk, hasCell, isSunk, shipsLeft } from './game.ts'
import {
  ALL_CELLS,
  computerTarget,
  gameReducer,
  shotResult,
  startGame,
  whoseTurn,
  winnerOf,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { randomFrom } from './random.ts'
import { cellsOf, drawSea, fleetProblems, ship } from './testFleets.ts'
import { FLEET } from './types.ts'
import type { Cell, Fleet, GameState, Level } from './types.ts'

const noScores = { easy: { wins: 0, losses: 0 }, hard: { wins: 0, losses: 0 } }

/** Five ships down the left half of the grid, a column apart. */
const leftFleet: Fleet = FLEET.map((length, index) =>
  ship(index * 2, 0, length, 'down'),
)

const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

const placeAll = (state: GameState) =>
  play(
    state,
    ...leftFleet.map((each): GameAction => ({
      type: 'place',
      cell: each.start,
    })),
  )

/** A game in battle, with you holding leftFleet and the computer `theirs`. */
function battle(theirs: Fleet = leftFleet, level: Level = 'hard'): GameState {
  const placing = {
    ...startGame(level, noScores, 1),
    direction: 'down' as const,
  }
  return {
    ...play(placeAll(placing), { type: 'start' }),
    computerFleet: theirs,
  }
}

describe('startGame', () => {
  it('hides a whole fleet for the computer, different for each seed', () => {
    const drawings = new Set<string>()
    for (let seed = 0; seed < 200; seed++) {
      const { computerFleet } = startGame('hard', noScores, seed)
      expect(computerFleet.map((each) => each.length)).toEqual(FLEET)
      expect(fleetProblems(computerFleet)).toEqual([])
      drawings.add(drawSea(computerFleet))
    }
    expect(drawings.size).toBe(200)
  })
})

describe('placing your fleet', () => {
  const start = startGame('easy', noScores, 2)

  it('places the ships in order, turned the way you chose', () => {
    const state = play(
      start,
      { type: 'place', cell: { col: 0, row: 0 } },
      { type: 'turn' },
      { type: 'place', cell: { col: 9, row: 0 } },
    )
    expect(state.playerFleet).toEqual([
      ship(0, 0, 5, 'across'),
      ship(9, 0, 4, 'down'),
    ])
  })

  it('refuses ships off the grid or next to another', () => {
    const one = play(start, { type: 'place', cell: { col: 0, row: 0 } })
    expect(play(one, { type: 'place', cell: { col: 7, row: 5 } })).toBe(one)
    expect(play(one, { type: 'place', cell: { col: 5, row: 1 } })).toBe(one)
    expect(play(one, { type: 'place', cell: { col: 6, row: 1 } })).not.toBe(one)
  })

  it('takes back the last ship, makes a random fleet and starts when complete', () => {
    const one = play(start, { type: 'place', cell: { col: 0, row: 0 } })
    expect(play(one, { type: 'undo' }).playerFleet).toEqual([])
    expect(play(one, { type: 'start' })).toBe(one)

    const random = play(one, { type: 'random', seed: 5 })
    expect(random.playerFleet.map((each) => each.length)).toEqual(FLEET)
    expect(fleetProblems(random.playerFleet)).toEqual([])
    expect(play(random, { type: 'random', seed: 5 }).playerFleet).toEqual(
      random.playerFleet,
    )

    const started = play(random, { type: 'start' })
    expect(started.phase).toBe('battle')
    expect(whoseTurn(started)).toBe('player')
    expect(play(started, { type: 'place', cell: { col: 0, row: 0 } })).toBe(
      started,
    )
    expect(play(started, { type: 'undo' })).toBe(started)
  })
})

describe('the battle', () => {
  it('takes turns, starting with you, and ignores shots out of turn', () => {
    const state = battle()
    expect(play(state, { type: 'computer', cell: { col: 0, row: 0 } })).toBe(
      state,
    )
    const fired = play(state, { type: 'fire', cell: { col: 0, row: 0 } })
    expect(whoseTurn(fired)).toBe('computer')
    expect(play(fired, { type: 'fire', cell: { col: 1, row: 0 } })).toBe(fired)
    const answered = play(fired, { type: 'computer', cell: { col: 9, row: 9 } })
    expect(whoseTurn(answered)).toBe('player')
  })

  it('never lets you fire twice at the same square', () => {
    const state = play(
      battle(),
      { type: 'fire', cell: { col: 3, row: 3 } },
      { type: 'computer', cell: { col: 9, row: 9 } },
    )
    expect(play(state, { type: 'fire', cell: { col: 3, row: 3 } })).toBe(state)
    expect(play(state, { type: 'fire', cell: { col: 10, row: 3 } })).toBe(state)
  })

  it('tells a miss from a hit and a sunk ship', () => {
    const fleet = [ship(2, 2, 2)]
    expect(shotResult(fleet, [{ col: 2, row: 3 }], { col: 2, row: 3 })).toBe(
      'miss',
    )
    expect(shotResult(fleet, [{ col: 2, row: 2 }], { col: 2, row: 2 })).toBe(
      'hit',
    )
    const both = [
      { col: 3, row: 2 },
      { col: 2, row: 2 },
    ]
    expect(shotResult(fleet, both, { col: 2, row: 2 })).toBe('sunk')
  })

  it('ends when one side has sunk the whole fleet, and counts it', () => {
    const theirs = [ship(5, 5, 2)]
    let state = battle(theirs)
    state = play(
      state,
      { type: 'fire', cell: { col: 5, row: 5 } },
      { type: 'computer', cell: { col: 9, row: 9 } },
      { type: 'fire', cell: { col: 6, row: 5 } },
    )
    expect(winnerOf(state)).toBe('player')
    expect(whoseTurn(state)).toBe(null)
    expect(state.tally.hard).toEqual({ wins: 1, losses: 0 })
    expect(play(state, { type: 'computer', cell: { col: 8, row: 8 } })).toBe(
      state,
    )
  })

  it('counts a loss when the computer sinks your fleet first', () => {
    let state = battle(leftFleet, 'easy')
    const misses = ALL_CELLS.filter((cell) => cell.row > 5)
    leftFleet.flatMap(cellsOf).forEach((cell, index) => {
      state = play(
        state,
        { type: 'fire', cell: misses[index] },
        { type: 'computer', cell },
      )
    })
    expect(winnerOf(state)).toBe('computer')
    expect(state.tally.easy).toEqual({ wins: 0, losses: 1 })
  })

  it('keeps the level during a battle but lets you change it before and after', () => {
    const placing = startGame('easy', noScores, 3)
    expect(play(placing, { type: 'level', level: 'hard' }).level).toBe('hard')
    const state = battle()
    expect(play(state, { type: 'level', level: 'easy' })).toBe(state)
    const won = play(battle([ship(0, 9, 1)]), {
      type: 'fire',
      cell: { col: 0, row: 9 },
    })
    expect(play(won, { type: 'level', level: 'easy' }).level).toBe('easy')
  })

  it('starts a new game with the same tally and level', () => {
    const won = play(battle([ship(0, 9, 1)]), {
      type: 'fire',
      cell: { col: 0, row: 9 },
    })
    const next = play(won, { type: 'new', seed: 9 })
    expect(next.phase).toBe('placing')
    expect(next.playerFleet).toEqual([])
    expect(next.playerShots).toEqual([])
    expect(next.tally).toEqual(won.tally)
    expect(next.level).toBe('hard')
  })
})

describe('computerTarget', () => {
  const fleet = [ship(3, 3, 4), ship(0, 8, 2)]
  const sure = () => 0.5

  it('fires at random on Easy, but never twice at a square', () => {
    const shots = ALL_CELLS.filter((cell) => cell.row < 9)
    for (let seed = 0; seed < 20; seed++) {
      const cell = computerTarget(fleet, shots, 'easy', randomFrom(seed))
      expect(cell?.row).toBe(9)
    }
    expect(computerTarget(fleet, ALL_CELLS, 'easy')).toBe(undefined)
  })

  it('hunts next to a hit on Hard', () => {
    const shots = [{ col: 4, row: 3 }]
    for (let seed = 0; seed < 20; seed++) {
      const cell = computerTarget(fleet, shots, 'hard', randomFrom(seed))!
      expect(Math.abs(cell.col - 4) + Math.abs(cell.row - 3)).toBe(1)
    }
  })

  it('carries on in line once two hits touch', () => {
    const shots = [
      { col: 4, row: 3 },
      { col: 5, row: 3 },
      { col: 6, row: 3 },
    ]
    const seen = new Set<string>()
    for (let seed = 0; seed < 30; seed++) {
      const cell = computerTarget(fleet, shots, 'hard', randomFrom(seed))!
      seen.add(`${cell.col},${cell.row}`)
    }
    expect([...seen].sort()).toEqual(['3,3', '7,3'])
  })

  it('leaves the squares around a sunk ship alone, and fires at every other square', () => {
    const sunk = cellsOf(fleet[0])
    for (let seed = 0; seed < 50; seed++) {
      const cell = computerTarget(fleet, sunk, 'hard', randomFrom(seed))!
      expect((cell.col + cell.row) % 2).toBe(0)
      expect(
        cell.row >= 2 && cell.row <= 4 && cell.col >= 2 && cell.col <= 7,
      ).toBe(false)
    }
    // Once every other square is gone, the rest are next.
    const even = ALL_CELLS.filter(({ col, row }) => (col + row) % 2 === 0)
    const cell = computerTarget([], even, 'hard', sure)!
    expect((cell.col + cell.row) % 2).toBe(1)
  })

  it('sinks a whole random fleet on either level without wasting a shot', () => {
    const average = (level: Level) => {
      let total = 0
      for (let seed = 1; seed <= 40; seed++) {
        const random = randomFrom(seed)
        const fleet = startGame(level, noScores, seed * 31).computerFleet
        const shots: Cell[] = []
        while (!fleetSunk(fleet, shots)) {
          const cell = computerTarget(fleet, shots, level, random)!
          expect(hasCell(shots, cell)).toBe(false)
          shots.push(cell)
        }
        expect(shipsLeft(fleet, shots)).toBe(0)
        expect(fleet.every((each) => isSunk(each, shots))).toBe(true)
        total += shots.length
      }
      return total / 40
    }
    const easy = average('easy')
    const hard = average('hard')
    expect(hard).toBeLessThan(easy - 20)
    expect(hard).toBeLessThan(60)
  })
})
