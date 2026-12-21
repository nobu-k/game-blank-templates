/** The hand-made puzzles. Each has one solution that line logic alone finds. */
import { gridFrom } from './grids.ts'
import type { Picture, PictureColor, Size } from './types.ts'

function picture(name: string, color: PictureColor, drawing: string): Picture {
  return { name, color, grid: gridFrom(drawing) }
}

export const PICTURES: Readonly<Record<Size, readonly Picture[]>> = {
  5: [
    picture(
      'a heart',
      'red',
      `
        . # . # .
        # # # # #
        # # # # #
        . # # # .
        . . # . .
      `,
    ),
    picture(
      'a house',
      'yellow',
      `
        . . # . .
        . # # # .
        # # # # #
        . # . # .
        . # . # .
      `,
    ),
    picture(
      'a tree',
      'green',
      `
        . . # . .
        . # # # .
        # # # # #
        . . # . .
        . . # . .
      `,
    ),
    picture(
      'a bell',
      'yellow',
      `
        . . # . .
        . # # # .
        . # # # .
        # # # # #
        . . # . .
      `,
    ),
    picture(
      'a sailboat',
      'blue',
      `
        . . # . .
        . . # # .
        . . # . .
        # # # # #
        . # # # .
      `,
    ),
    picture(
      'a cat',
      'purple',
      `
        # . . . #
        # # . # #
        # # # # #
        # . # . #
        . # # # .
      `,
    ),
  ],
  10: [
    picture(
      'a cat',
      'purple',
      `
        . # . . . . . . # .
        . # # . . . . # # .
        . # # # # # # # # .
        # # # # # # # # # #
        # # . # # # # . # #
        # # # # # # # # # #
        # # # . # # . # # #
        . # # # . . # # # .
        . . # # # # # # . .
        . . . # # # # . . .
      `,
    ),
    picture(
      'a sailboat',
      'blue',
      `
        . . . . # . . . . .
        . . . . # # . . . .
        . . . . # # # . . .
        . . . . # # # # . .
        . . . . # # # # # .
        . . . . # . . . . .
        # # # # # # # # # #
        . # # # # # # # # .
        . . # # # # # # . .
        # . # # . # # . # #
      `,
    ),
    picture(
      'a mushroom',
      'red',
      `
        . . . # # # # . . .
        . # # # # # # # # .
        # # . . # # . . # #
        # # # # # # # # # #
        # . # # . . # # . #
        . # # # # # # # # .
        . . . # . . # . . .
        . . . # . . # . . .
        . . . # . . # . . .
        . . . # # # # . . .
      `,
    ),
    picture(
      'a pine tree',
      'green',
      `
        . . . . # # . . . .
        . . . # # # # . . .
        . . # # # # # # . .
        . . . . # # . . . .
        . . # # # # # # . .
        . # # # # # # # # .
        . . . # # # # . . .
        . # # # # # # # # .
        # # # # # # # # # #
        . . . . # # . . . .
      `,
    ),
    picture(
      'an umbrella',
      'purple',
      `
        . . . . # # . . . .
        . . # # # # # # . .
        . # # # # # # # # .
        # # # # # # # # # #
        # . # . # # . # . #
        . . . . # # . . . .
        . . . . # # . . . .
        . . . . # # . . . .
        . # # . # # . . . .
        . . # # # . . . . .
      `,
    ),
    picture(
      'a fish',
      'yellow',
      `
        . . . . . . . . . .
        . . . . # # # # . .
        # . . # # # # # # .
        # # . # # # . # # #
        . # # # # # # # # #
        . # # # # # # # # #
        # # . # # # # # # #
        # . . # # # # # # .
        . . . . # # # # . .
        . . . . . . . . . .
      `,
    ),
  ],
}
