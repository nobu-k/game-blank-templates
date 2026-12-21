/**
 * Step 1: keys for the pads
 *
 * The four pads are numbered from 0 to 3, starting at the top left. Each one
 * has a number key and an arrow key:
 *
 *     pad 0          pad 1
 *     key 1 or ↑     key 2 or →
 *
 *     pad 2          pad 3
 *     key 3 or ←     key 4 or ↓
 *
 * When a key goes down, the page asks this function which pad it presses.
 * `key` is the name of the key: '1', '2', '3' and '4' for the number keys,
 * and 'ArrowUp', 'ArrowRight', 'ArrowLeft' and 'ArrowDown' for the arrows.
 *
 * Return the number of the pad that `key` presses, or `null` for any other
 * key: `null` means "no pad".
 *
 * Right now no key presses a pad, so you can only click or tap them. Try
 * that first: each pad lights up and plays its own note.
 */
import type { Pad } from '../../src/games/echo/types.ts'

export function padForKey(key: string): Pad | null {
  // TODO: replace this line.
  return null
}
