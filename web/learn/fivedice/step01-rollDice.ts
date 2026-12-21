/**
 * Step 1: roll the dice
 *
 * Each turn you roll five dice up to three times. This function gets the
 * dice as they are, such as [2, 3, 4, 5, 6], and for each die whether you
 * keep it, such as [true, false, true, false, false].
 *
 * Return new dice in the same order. A die you keep shows the same face.
 * Every other die gets a random face from 1 to 6:
 *
 *     dice      [2,    3,     4,    5,     6    ]
 *     kept      [true, false, true, false, false]
 *     result    [2,    ?,     4,    ?,     ?    ]
 *
 * Right now the dice come back as they were: they tumble, then land on five
 * 1s every time.
 *
 * Call `random()` to get a random number. It works just like
 * `Math.random()`: the number is at least 0 and always less than 1, such as
 * 0.7316. Call it once for each die you roll.
 */
import type { Dice, Kept } from '../../src/games/fivedice/types.ts'

export function rollDice(
  dice: Dice,
  kept: Kept,
  random: () => number = Math.random,
): Dice {
  // TODO: replace this line.
  return dice
}
