/**
 * The logic of Code Breaker as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { CODE_LENGTH, COLORS } from './types.ts'
import type { Answer, Code, Turn } from './types.ts'

/** The guess with one more peg of `color` at the end, unless it is full. */
export function addPeg(guess: Code, color: number): Code {
  return guess.length < CODE_LENGTH ? [...guess, color] : guess
}

/** The guess without its last peg. */
export function removePeg(guess: Code): Code {
  return guess.slice(0, -1)
}

/** Whether the guess has all its pegs, so it can be checked. */
export function isComplete(guess: Code): boolean {
  return guess.length === CODE_LENGTH
}

/** A code of `length` random colors from 0 up to, but not including, `colors`. */
export function randomCode(
  length: number,
  colors: number,
  random: () => number = Math.random,
): Code {
  const code: number[] = []
  for (let i = 0; i < length; i++) {
    code.push(Math.floor(random() * colors))
  }
  return code
}

/** How many places have the same color in the code and in the guess. */
export function exactMatches(code: Code, guess: Code): number {
  let count = 0
  for (let i = 0; i < code.length; i++) {
    if (code[i] === guess[i]) count++
  }
  return count
}

/** How many times each color is in the list: `counts[color]`. */
export function colorCounts(list: Code): number[] {
  const counts = new Array<number>(COLORS).fill(0)
  for (const color of list) counts[color]++
  return counts
}

/**
 * The answer to a guess: pegs of a right color in the right place, and pegs
 * of a right color in the wrong place. A color counts only as often as it is
 * in the code.
 */
export function answer(code: Code, guess: Code): Answer {
  const rightPlace = exactMatches(code, guess)
  const inCode = colorCounts(code)
  const inGuess = colorCounts(guess)
  let rightColor = 0
  for (let color = 0; color < COLORS; color++) {
    rightColor += Math.min(inCode[color], inGuess[color])
  }
  return { rightPlace, wrongPlace: rightColor - rightPlace }
}

/** Whether the answer means the code is cracked. */
export function isSolved(answer: Answer): boolean {
  return answer.rightPlace === CODE_LENGTH
}

/** Every code of `length` pegs with colors from 0 up to `colors`, each once. */
export function allCodes(length: number, colors: number): Code[] {
  let codes: Code[] = [[]]
  for (let peg = 0; peg < length; peg++) {
    const longer: Code[] = []
    for (const code of codes) {
      for (let color = 0; color < colors; color++) longer.push([...code, color])
    }
    codes = longer
  }
  return codes
}

/**
 * The codes that could still be the hidden one: those that would have given
 * the same answer to every guess so far.
 */
export function stillPossible(
  codes: readonly Code[],
  history: readonly Turn[],
): readonly Code[] {
  return codes.filter((code) =>
    history.every((turn) => {
      const result = answer(code, turn.guess)
      return (
        result.rightPlace === turn.answer.rightPlace &&
        result.wrongPlace === turn.answer.wrongPlace
      )
    }),
  )
}
