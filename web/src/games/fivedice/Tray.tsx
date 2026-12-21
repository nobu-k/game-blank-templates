import type { CSSProperties, MouseEvent } from 'react'
import { DieFace } from './Die.tsx'
import { madeOf } from './made.ts'
import { ROLLS_PER_TURN } from './types.ts'
import type { Dice, Kept } from './types.ts'

interface TrayProps {
  dice: Dice
  kept: Kept
  /** How often the dice were rolled this turn. */
  rolls: number
  rollCount: number
  rolledAt: readonly number[]
  canKeep: boolean
  canRoll: boolean
  onKeep: (index: number, event: MouseEvent<HTMLButtonElement>) => void
  onRoll: () => void
}

/** The five dice, the Roll button, and the combinations the dice make. */
export function Tray({
  dice,
  kept,
  rolls,
  rollCount,
  rolledAt,
  canKeep,
  canRoll,
  onKeep,
  onRoll,
}: TrayProps) {
  const isRolled = rolls > 0
  const made = isRolled ? madeOf(dice) : []
  const rollsLeft = canRoll ? ROLLS_PER_TURN - rolls : 0

  return (
    <div className="tray">
      <div className="dice" role="group" aria-label="Dice">
        {dice.map((face, index) => {
          const isKept = isRolled && Boolean(kept[index])
          return (
            <button
              key={index}
              type="button"
              className={isKept ? 'die is-kept' : 'die'}
              aria-pressed={isKept}
              aria-label={
                isRolled
                  ? `Keep die ${index + 1}, showing ${face}`
                  : `Die ${index + 1}, not rolled yet`
              }
              aria-keyshortcuts={String(index + 1)}
              disabled={!canKeep}
              onClick={(event) => onKeep(index, event)}
            >
              <DieFace
                // A new roll draws a new face, which tumbles in. Kept dice stay put.
                key={isRolled ? rolledAt[index] : 'waiting'}
                face={isRolled ? face : null}
                className={isRolled ? 'is-rolled' : 'is-waiting'}
                style={
                  {
                    '--i': index,
                    '--spin': (rolledAt[index] + index) % 2 === 0 ? 1 : -1,
                  } as CSSProperties
                }
              />
              <span className="die-label" aria-hidden="true">
                {isKept ? 'Kept' : <kbd>{index + 1}</kbd>}
              </span>
            </button>
          )
        })}
      </div>

      <button
        type="button"
        className="primary roll"
        disabled={!canRoll}
        onClick={onRoll}
        aria-keyshortcuts="Space R"
        aria-label={
          canRoll
            ? `Roll, ${rollsLeft} ${rollsLeft === 1 ? 'roll' : 'rolls'} left`
            : 'Roll, no rolls left'
        }
      >
        <span>Roll</span>
        <span className="rolls-left" aria-hidden="true">
          {Array.from({ length: ROLLS_PER_TURN }, (_, index) => (
            <span
              key={index}
              className={index < rollsLeft ? 'is-left' : undefined}
            />
          ))}
        </span>
        <kbd aria-hidden="true">Space</kbd>
      </button>

      <p className="made" aria-hidden="true">
        {made.map((name) => (
          <span key={`${rollCount} ${name}`} className="tag">
            {name}
          </span>
        ))}
      </p>
    </div>
  )
}
