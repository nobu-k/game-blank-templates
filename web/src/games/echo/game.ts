/**
 * The logic of Echo as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { LIT_PART, PAD_COUNT } from './types.ts'
import type { Pad, Sequence } from './types.ts'

/** The pad a key presses: 1 to 4 or an arrow, and null for any other key. */
export function padForKey(key: string): Pad | null {
  if (key === '1' || key === 'ArrowUp') return 0
  if (key === '2' || key === 'ArrowRight') return 1
  if (key === '3' || key === 'ArrowLeft') return 2
  if (key === '4' || key === 'ArrowDown') return 3
  return null
}

/** Whether as many pads were pressed as the sequence has. */
export function isRoundComplete(
  sequence: Sequence,
  presses: Sequence,
): boolean {
  return presses.length === sequence.length
}

/** A new sequence: the same pads, and one random pad at the end. */
export function extendSequence(
  sequence: Sequence,
  random: () => number = Math.random,
): Sequence {
  return [...sequence, Math.floor(random() * PAD_COUNT)]
}

/** Whether every press so far is the pad at the same place in the sequence. */
export function isCorrectSoFar(sequence: Sequence, presses: Sequence): boolean {
  for (let i = 0; i < presses.length; i++) {
    if (presses[i] !== sequence[i]) return false
  }
  return true
}

/**
 * The pad lit `seconds` after the playback began, at `speed` pads a second,
 * or null when none is: between two pads, and after the last.
 */
export function litPadAt(
  sequence: Sequence,
  seconds: number,
  speed: number,
): Pad | null {
  const turns = seconds * speed
  const place = Math.floor(turns)
  if (place >= sequence.length) return null
  if (turns - place >= LIT_PART) return null
  return sequence[place]
}

/** How many pads a second the playback shows in round `round`. */
export function speedFor(round: number): number {
  return Math.min(2 + (round - 1) * 0.25, 4)
}

/** The best score after a game that scored `score`: the higher one. */
export function bestAfter(best: number, score: number): number {
  return Math.max(best, score)
}
