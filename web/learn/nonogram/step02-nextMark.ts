/**
 * Step 2: click again
 *
 * Each click on a square changes its mark to the next one, round and round:
 *
 *     'empty'  --->  'filled'  --->  'crossed'
 *        ^                               |
 *        +-------------------------------+
 *
 * Return the mark that comes after `mark`.
 *
 * Right now this always returns 'filled', so a click can fill a square, but
 * can't change it once it's filled.
 */
import type { Mark } from '../../src/games/nonogram/types.ts'

export function nextMark(mark: Mark): Mark {
  // TODO: replace this line.
  return 'filled'
}
