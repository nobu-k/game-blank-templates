/**
 * The logic of Dots and Boxes as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Box, GameState, Line, Owners, Point, Scores } from './types.ts'

/**
 * The line closest to `point`. The page keeps the point on the board: x and
 * y are 0 or more, and less than the number of boxes in a row.
 */
export function nearestLine({ x, y }: Point): Line {
  const across: Line = { dir: 'across', col: Math.floor(x), row: Math.round(y) }
  const down: Line = { dir: 'down', col: Math.round(x), row: Math.floor(y) }
  return Math.abs(y - across.row) <= Math.abs(x - down.col) ? across : down
}

/** Every line on a board of `size` × `size` boxes. */
export function allLines(size: number): Line[] {
  const lines: Line[] = []
  for (let row = 0; row <= size; row++) {
    for (let col = 0; col <= size; col++) {
      if (col < size) lines.push({ dir: 'across', col, row })
      if (row < size) lines.push({ dir: 'down', col, row })
    }
  }
  return lines
}

/** Whether `lines` has a line with the same direction, column and row. */
export function isDrawn(lines: readonly Line[], line: Line): boolean {
  return lines.some(
    (drawn) =>
      drawn.dir === line.dir && drawn.col === line.col && drawn.row === line.row,
  )
}

/** How many of the four sides of `box` are drawn. */
export function sidesDrawn(lines: readonly Line[], { col, row }: Box): number {
  const sides: Line[] = [
    { dir: 'across', col, row },
    { dir: 'across', col, row: row + 1 },
    { dir: 'down', col, row },
    { dir: 'down', col: col + 1, row },
  ]
  return sides.filter((side) => isDrawn(lines, side)).length
}

/** The one or two boxes that `line` is a side of. */
export function boxesOf({ dir, col, row }: Line, size: number): Box[] {
  const boxes: Box[] =
    dir === 'across'
      ? [
          { col, row: row - 1 },
          { col, row },
        ]
      : [
          { col: col - 1, row },
          { col, row },
        ]
  return boxes.filter(
    (box) => box.col >= 0 && box.col < size && box.row >= 0 && box.row < size,
  )
}

/** The boxes that `line` completes: those with three sides drawn already. */
export function completedBy(
  lines: readonly Line[],
  line: Line,
  size: number,
): Box[] {
  return boxesOf(line, size).filter((box) => sidesDrawn(lines, box) === 3)
}

/**
 * The game after the player whose turn it is draws `line`. They get every
 * box the line completes, and if there is one, they draw again. Otherwise it's
 * the other player's turn.
 */
export function drawLine(state: GameState, line: Line): GameState {
  const boxes = completedBy(state.lines, line, state.size)
  const owners = state.owners.map((row) => [...row])
  for (const box of boxes) owners[box.row][box.col] = state.turn
  const other = state.turn === 'blue' ? 'red' : 'blue'
  return {
    ...state,
    lines: [...state.lines, line],
    owners,
    turn: boxes.length > 0 ? state.turn : other,
  }
}

/** How many boxes each player owns. */
export function scores(owners: Owners): Scores {
  const all = owners.flat()
  return {
    blue: all.filter((owner) => owner === 'blue').length,
    red: all.filter((owner) => owner === 'red').length,
  }
}

/** Whether the game is over: every line is drawn. */
export function isOver(state: GameState): boolean {
  return state.lines.length === allLines(state.size).length
}

/** The lines that are free and don't draw the third side of any box. */
export function safeLines(lines: readonly Line[], size: number): Line[] {
  return allLines(size).filter(
    (line) =>
      !isDrawn(lines, line) &&
      boxesOf(line, size).every((box) => sidesDrawn(lines, box) < 2),
  )
}

/**
 * The computer's line on Medium, picked at random from the lines that take a
 * box. If there are none, from the safe lines, and if there are none of those
 * either, from all free lines. undefined once every line is drawn.
 */
export function chooseLine(
  state: GameState,
  random: () => number = Math.random,
): Line | undefined {
  const { lines, size } = state
  const free = allLines(size).filter((line) => !isDrawn(lines, line))
  const taking = free.filter((line) => completedBy(lines, line, size).length > 0)
  const safe = safeLines(lines, size)
  const choices = taking.length > 0 ? taking : safe.length > 0 ? safe : free
  return choices[Math.floor(random() * choices.length)]
}
