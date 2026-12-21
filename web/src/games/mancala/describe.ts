/** Words for players, pits and stones, for the text on the page. */
import type { Player } from './types.ts'

export function playerName(player: Player): string {
  return player === 'green' ? 'Green' : 'Purple'
}

/** Such as "1 stone" or "4 stones". */
export function stoneCount(count: number): string {
  return `${count} ${count === 1 ? 'stone' : 'stones'}`
}

/**
 * Pits are numbered 1 to 6 on each side, in the order the stones go round,
 * so pit 6 is the one next to its player's store.
 */
export function pitNumber(pit: number): number {
  return pit < 7 ? pit + 1 : pit - 6
}
