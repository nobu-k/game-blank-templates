/**
 * The logic of Mancala as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 *
 * The board is a list of 14 numbers: the stones in each pit and store.
 *
 *         12  11  10   9   8   7      purple's pits
 *     13                           6
 *          0   1   2   3   4   5      green's pits
 */
import { PLAYERS } from './types.ts'
import type { Board, Player, Sowing } from './types.ts'

/** The numbers of `player`'s six pits: 0 to 5 for green, 7 to 12 for purple. */
export function pitsOf(player: Player): number[] {
  const first = player === 'green' ? 0 : 7
  const pits: number[] = []
  for (let pit = first; pit < first + 6; pit++) pits.push(pit)
  return pits
}

/** The number of `player`'s store: 6 for green, 13 for purple. */
export function storeOf(player: Player): number {
  return player === 'green' ? 6 : 13
}

/**
 * Where `player`'s next stone goes after `pit`: one further on, 0 after 13,
 * but never into the other player's store.
 */
export function nextPit(pit: number, player: Player): number {
  const other = player === 'green' ? 'purple' : 'green'
  let next = (pit + 1) % 14
  if (next === storeOf(other)) next = (next + 1) % 14
  return next
}

/**
 * `player` picks up the stones in `pit` and drops them one at a time into
 * the pits after it. The new board, and where the last stone landed.
 */
export function sow(board: Board, pit: number, player: Player): Sowing {
  const next = [...board]
  const stones = next[pit]
  next[pit] = 0
  let last = pit
  for (let stone = 0; stone < stones; stone++) {
    last = nextPit(last, player)
    next[last] += 1
  }
  return { board: next, last }
}

/** Whether `player` goes again: their last stone landed in their own store. */
export function isExtraTurn(last: number, player: Player): boolean {
  return last === storeOf(player)
}

/** The pit across the board from `pit`: 0 and 12, 1 and 11, … 5 and 7. */
export function oppositePit(pit: number): number {
  return 12 - pit
}

/**
 * The board after `player`'s last stone landed in `last`. If that is one of
 * their own pits and it was empty, so it holds only that stone now, the
 * stone and the stones across from it go into their store.
 */
export function capture(board: Board, last: number, player: Player): Board {
  if (!pitsOf(player).includes(last) || board[last] !== 1) return board
  const across = oppositePit(last)
  const next = [...board]
  next[storeOf(player)] += next[last] + next[across]
  next[last] = 0
  next[across] = 0
  return next
}

/** Whether the game is over: all the pits on one side are empty. */
export function isOver(board: Board): boolean {
  return PLAYERS.some((player) =>
    pitsOf(player).every((pit) => board[pit] === 0),
  )
}

/** The board after each player puts the stones left in their pits into their store. */
export function sweep(board: Board): Board {
  const next = [...board]
  for (const player of PLAYERS) {
    for (const pit of pitsOf(player)) {
      next[storeOf(player)] += next[pit]
      next[pit] = 0
    }
  }
  return next
}

/** The player with more stones in their store, or null for a draw. */
export function winner(board: Board): Player | null {
  const green = board[storeOf('green')]
  const purple = board[storeOf('purple')]
  if (green === purple) return null
  return green > purple ? 'green' : 'purple'
}

/**
 * The computer's pit on Medium, picked at random from the pits whose last
 * stone lands in its store. If there are none, from the pits that capture,
 * and if there are none of those either, from all pits with stones.
 * undefined when `player` has no stones left to sow.
 */
export function chooseMove(
  board: Board,
  player: Player,
  random: () => number = Math.random,
): number | undefined {
  const pits = pitsOf(player).filter((pit) => board[pit] > 0)
  const store = storeOf(player)
  const again = pits.filter((pit) =>
    isExtraTurn(sow(board, pit, player).last, player),
  )
  const captures = pits.filter((pit) => {
    const { board: sown, last } = sow(board, pit, player)
    return capture(sown, last, player)[store] > sown[store]
  })
  const choices =
    again.length > 0 ? again : captures.length > 0 ? captures : pits
  return choices[Math.floor(random() * choices.length)]
}
