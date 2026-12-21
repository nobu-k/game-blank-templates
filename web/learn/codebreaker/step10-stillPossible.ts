/**
 * Step 10: keep the codes that fit every answer
 *
 * Return the codes that could still be the hidden one: those that would have
 * given the same answers as the real code to every guess so far. The Possible
 * number at the top counts them.
 *
 * `history` has a turn for every guess so far: the guess, and the answer it
 * got.
 *
 *     { guess: [0, 0, 1, 1], answer: { rightPlace: 1, wrongPlace: 0 } }
 *
 * For each code in `codes`, pretend it's the hidden one: your
 * `answer(code, turn.guess)` is what the game would have said. Keep the code
 * if that has the same `rightPlace` and the same `wrongPlace` as
 * `turn.answer`, for every turn.
 *
 * Right now this keeps every code, so the Possible number never goes down.
 *
 * `codes.filter(…)` gives a new list of the codes for which a test is true.
 * `history.every(…)` is true when a test is true for every turn.
 */
import type { Code, Turn } from '../../src/games/codebreaker/types.ts'
import { answer } from './step07-answer.ts'

export function stillPossible(
  codes: readonly Code[],
  history: readonly Turn[],
): readonly Code[] {
  // TODO: replace this line.
  return codes
}
