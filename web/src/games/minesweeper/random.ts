/**
 * Random numbers from 0 up to 1, like Math.random(), but the same ones in the
 * same order every time for the same seed. That way a game can be played
 * again, and a test knows what it gets. (This is mulberry32.)
 */
export function randomFrom(seed: number): () => number {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), state | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32
  }
}

/** A seed for `randomFrom`, different every time. */
export function newSeed(): number {
  return Math.floor(Math.random() * 2 ** 32)
}
