import { canMove, topDisc } from './game.ts'
import { isMove, isOver, threePegs } from './gameState.ts'
import { PEG_NAMES } from './types.ts'
import type { GameState } from './types.ts'

const name = (peg: number) => `the ${PEG_NAMES[peg] ?? 'missing'} peg`

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** Such as "the middle peg", or "the middle or the right peg". */
function namePegs(pegs: readonly number[]): string {
  return `the ${pegs.map((peg) => PEG_NAMES[peg]).join(' or the ')} peg`
}

/** What Watch is doing, or how it ended. */
function describeWatch(state: GameState, isTouch: boolean): string {
  const { lifted, moves, last } = state
  const pegs = threePegs(state.pegs)
  const watch = state.watch!
  const total = watch.plan.length
  const planned = watch.plan[watch.done]

  switch (watch.ending) {
    case 'solved':
      return `The solver moved the whole tower in ${count(moves, 'move')}.`
    case 'unsolved':
      return total === 0
        ? 'The solver’s plan has no moves in it.'
        : `The solver’s plan ran out after ${count(total, 'move')}, before the whole tower was on the right peg.`
    case 'refused':
      if (!isMove(planned)) {
        return `Move ${watch.done + 1} of the solver’s plan isn’t a move from one peg to another, so Watch stops there.`
      }
      return `Move ${watch.done + 1} of the solver’s plan, from ${name(planned.from)} to ${name(planned.to)}, isn’t allowed, so Watch stops there.`
  }

  if (watch.isPaused) {
    const how = isTouch ? 'Resume' : 'Resume, or P,'
    return `Paused after move ${watch.done} of ${total}. Press ${how} to go on.`
  }
  if (lifted !== null && isMove(planned)) {
    const disc = topDisc(pegs[lifted])
    return `Move ${watch.done + 1} of ${total}: disc ${disc} from ${name(planned.from)} to ${name(planned.to)}.`
  }
  if (last?.type === 'moved') {
    const { from, to } = last.move
    return `Move ${watch.done} of ${total}: disc ${last.disc} from ${name(from)} to ${name(to)}.`
  }
  return `The solver’s plan has ${count(total, 'move')}. Watch!`
}

/** The line under the board: what just happened, or what to do. */
export function describeState(state: GameState, isTouch: boolean): string {
  const { lifted, moves, last, watch } = state
  const pegs = threePegs(state.pegs)
  if (last?.type === 'busy') {
    return 'That was the solver’s game. Press Restart to play your own.'
  }
  if (watch) return describeWatch(state, isTouch)
  if (isOver(state)) {
    return `The whole tower is on the right peg, after ${count(moves, 'move')}.`
  }

  switch (last?.type) {
    case 'refused': {
      const disc = topDisc(pegs[last.move.from])
      const below = topDisc(pegs[last.move.to])
      return below > 0
        ? `Disc ${disc} can’t go on disc ${below}: only on a larger disc, or on an empty peg.`
        : `Disc ${disc} can’t go on ${name(last.move.to)}.`
    }
    case 'lifted': {
      if (lifted === null) break
      const disc = topDisc(pegs[lifted])
      const targets = [0, 1, 2].filter(
        (peg) => peg !== lifted && canMove(pegs, lifted, peg),
      )
      return targets.length === 0
        ? `Disc ${disc} is up, but it can’t go anywhere. Put it back on ${name(lifted)}.`
        : `Disc ${disc} is up. It can go on ${namePegs(targets)}.`
    }
    case 'moved':
      return `Disc ${last.disc} went from ${name(last.move.from)} to ${name(last.move.to)}.`
    case 'putBack':
      return `Disc ${topDisc(pegs[last.peg])} is back down on ${name(last.peg)}.`
    case 'empty':
      return `${capitalize(name(last.peg))} is empty: there’s no disc to lift.`
  }
  const how = isTouch
    ? 'Tap a peg to lift its top disc.'
    : 'Click a peg, or press 1, 2 or 3, to lift its top disc.'
  return `Move the tower to the right peg, never a disc on a smaller one. ${how}`
}
