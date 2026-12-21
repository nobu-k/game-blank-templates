import { afterEach, describe, expect, it, vi } from 'vitest'
import { isSolved, solve } from './game.ts'
import {
  advanceWatch,
  gameReducer,
  isOver,
  startGame,
  startWatch,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { loadBest, loadSize, saveBest, saveSize } from './saved.ts'
import { describePegs, drawPegs } from './testPegs.ts'
import { WATCH_SECONDS } from './types.ts'
import type { GameState, Move } from './types.ts'

const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

/** Clicks the two pegs of each move. */
const clickMoves = (state: GameState, moves: readonly Move[]) =>
  moves.reduce(
    (next, { from, to }) =>
      play(next, { type: 'pick', peg: from }, { type: 'pick', peg: to }),
    state,
  )

/** Runs Watch in frames of 1/20 s until it ends, or for at most a minute. */
function watchToTheEnd(state: GameState): GameState {
  let next = state
  for (let frame = 0; frame < 1200 && next.watch?.ending === null; frame++) {
    next = advanceWatch(next, 0.05)
  }
  return next
}

describe('startGame', () => {
  it('stacks every disc on the left peg', () => {
    const state = startGame(4, {})
    expect(describePegs(state.pegs)).toBe('[[4, 3, 2, 1], [], []]')
    expect(state).toMatchObject({ moves: 0, lifted: null, watch: null })
  })
})

describe('picking pegs', () => {
  const start = startGame(3, {})

  it('lifts the top disc, and puts it back when its peg is picked again', () => {
    const lifted = play(start, { type: 'pick', peg: 0 })
    expect(lifted.lifted).toBe(0)
    const back = play(lifted, { type: 'pick', peg: 0 })
    expect(back.lifted).toBeNull()
    expect(back.last).toEqual({ type: 'putBack', peg: 0 })
    expect(back.pegs).toBe(start.pegs)
  })

  it('lifts nothing from an empty peg', () => {
    const next = play(start, { type: 'pick', peg: 1 })
    expect(next.lifted).toBeNull()
    expect(next.last).toEqual({ type: 'empty', peg: 1 })
  })

  it('moves the lifted disc to another peg and counts the move', () => {
    const next = play(start, { type: 'pick', peg: 0 }, { type: 'pick', peg: 2 })
    expect(describePegs(next.pegs)).toBe('[[3, 2], [], [1]]')
    expect(next.moves).toBe(1)
    expect(next.lifted).toBeNull()
  })

  it('keeps a clicked disc up when it may not go there', () => {
    const next = play(
      start,
      { type: 'pick', peg: 0 },
      { type: 'pick', peg: 2 },
      { type: 'pick', peg: 0 },
      { type: 'pick', peg: 2 },
    )
    expect(drawPegs(next.pegs)).toBe(' 2   |   |\n 3   |   1\n--- --- ---')
    expect(next.moves).toBe(1)
    expect(next.lifted).toBe(0)
    expect(next.last).toEqual({ type: 'refused', move: { from: 0, to: 2 } })
  })

  it('drops a dragged disc back on its peg when it may not go there', () => {
    const one = play(start, { type: 'drop', from: 0, to: 1 })
    expect(describePegs(one.pegs)).toBe('[[3, 2], [1], []]')
    const refused = play(
      one,
      { type: 'pick', peg: 0 },
      { type: 'drop', from: 0, to: 1 },
    )
    expect(refused.pegs).toBe(one.pegs)
    expect(refused.lifted).toBeNull()
  })

  it('puts the disc back with letGo', () => {
    const next = play(start, { type: 'pick', peg: 0 }, { type: 'letGo' })
    expect(next.lifted).toBeNull()
    expect(play(start, { type: 'letGo' })).toBe(start)
  })
})

describe('finishing a game', () => {
  it('ends when the tower is on the right peg, and keeps the fewest moves', () => {
    const solved = clickMoves(startGame(3, {}), solve(3, 0, 2))
    expect(isOver(solved)).toBe(true)
    expect(solved.moves).toBe(7)
    expect(solved.isRecord).toBe(true)
    expect(solved.best).toEqual({ 3: 7 })
    expect(play(solved, { type: 'pick', peg: 2 })).toBe(solved)
  })

  it('keeps a best that took fewer moves', () => {
    // Up and back once, then the shortest way: 9 moves.
    const detour = [{ from: 0, to: 1 }, { from: 1, to: 0 }, ...solve(3, 0, 2)]
    const solved = clickMoves(startGame(3, { 3: 7, 5: 40 }), detour)
    expect(isOver(solved)).toBe(true)
    expect(solved.moves).toBe(9)
    expect(solved.isRecord).toBe(false)
    expect(solved.best).toEqual({ 3: 7, 5: 40 })
  })

  it('starts again with the same or another number of discs, keeping the best', () => {
    const solved = clickMoves(startGame(3, {}), solve(3, 0, 2))
    const restarted = play(solved, { type: 'restart' })
    expect(restarted).toMatchObject({ size: 3, moves: 0, best: { 3: 7 } })
    expect(restarted.round).toBe(solved.round + 1)
    const bigger = play(solved, { type: 'new', size: 6 })
    expect(bigger.size).toBe(6)
    expect(bigger.pegs[0]).toHaveLength(6)
    expect(bigger.best).toEqual({ 3: 7 })
  })
})

describe('watch', () => {
  it('plays the solver’s plan from the start, without touching the best', () => {
    const played = play(startGame(4, { 4: 20 }), { type: 'pick', peg: 0 })
    const watching = play(played, { type: 'watch' })
    expect(watching.lifted).toBeNull()
    expect(watching.moves).toBe(0)
    expect(watching.watch?.plan).toHaveLength(15)

    const done = watchToTheEnd(watching)
    expect(done.watch?.ending).toBe('solved')
    expect(done.moves).toBe(15)
    expect(isSolved(done.pegs, 4)).toBe(true)
    expect(isOver(done)).toBe(true)
    expect(done.best).toEqual({ 4: 20 })
    expect(done.isRecord).toBe(false)
  })

  it('lifts a disc, and brings it down a moment later', () => {
    const watching = startWatch(startGame(3, {}), [{ from: 0, to: 2 }])
    const period = WATCH_SECONDS[3]
    const resting = advanceWatch(watching, period * 0.9)
    expect(resting.lifted).toBeNull()
    const up = advanceWatch(resting, period * 0.2)
    expect(up.lifted).toBe(0)
    expect(up.moves).toBe(0)
    const down = advanceWatch(up, period * 0.5)
    expect(down.lifted).toBeNull()
    expect(describePegs(down.pegs)).toBe('[[3, 2], [], [1]]')
    expect(down.watch?.ending).toBe('unsolved')
  })

  it('stops at a move that isn’t allowed', () => {
    const plan = [
      { from: 0, to: 1 },
      { from: 0, to: 1 },
    ]
    const done = watchToTheEnd(startWatch(startGame(3, {}), plan))
    expect(done.watch).toMatchObject({ ending: 'refused', done: 1 })
    expect(describePegs(done.pegs)).toBe('[[3, 2], [1], []]')
  })

  it('stops at something that isn’t a move', () => {
    const plan = [{ from: 0, to: 2 }, { from: 0 }, 'left']
    const done = watchToTheEnd(startWatch(startGame(3, {}), plan))
    expect(done.watch).toMatchObject({ ending: 'refused', done: 1 })
  })

  it('ends at once when the plan is empty, or not a list', () => {
    expect(startWatch(startGame(3, {}), []).watch?.ending).toBe('unsolved')
    expect(startWatch(startGame(3, {}), undefined).watch?.ending).toBe(
      'unsolved',
    )
  })

  it('pauses, and takes no picks while it plays', () => {
    const watching = play(startGame(3, {}), { type: 'watch' })
    const paused = play(watching, { type: 'togglePause' })
    expect(paused.watch?.isPaused).toBe(true)
    expect(advanceWatch(paused, 5)).toBe(paused)
    expect(play(paused, { type: 'pause' })).toBe(paused)
    expect(play(paused, { type: 'togglePause' }).watch?.isPaused).toBe(false)
    expect(play(watching, { type: 'pick', peg: 0 })).toBe(watching)
  })

  it('says whose game it is when a peg is picked after the end', () => {
    const done = watchToTheEnd(play(startGame(3, {}), { type: 'watch' }))
    expect(play(done, { type: 'pick', peg: 1 }).last).toEqual({ type: 'busy' })
    const own = play(done, { type: 'restart' })
    expect(own.watch).toBeNull()
    expect(describePegs(own.pegs)).toBe('[[3, 2, 1], [], []]')
  })
})

describe('saved values', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('loads only whole numbers above 0, and sizes there are', () => {
    const stored = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
    })
    stored.set(
      'classic-games.towers.best',
      JSON.stringify({ 3: 7, 4: 'many', 5: 2.5, 6: -1 }),
    )
    expect(loadBest()).toEqual({ 3: 7 })
    saveBest({ 7: 130 })
    expect(loadBest()).toEqual({ 7: 130 })

    expect(loadSize()).toBe(4)
    saveSize(6)
    expect(loadSize()).toBe(6)
    stored.set('classic-games.towers.size', '12')
    expect(loadSize()).toBe(4)
  })

  it('starts afresh when storage is blocked', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('blocked')
      },
    })
    expect(loadBest()).toEqual({})
    expect(loadSize()).toBe(4)
  })
})
