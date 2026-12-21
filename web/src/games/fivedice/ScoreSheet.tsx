import type { KeyboardEvent, MouseEvent, PointerEvent } from 'react'
import { DieFace } from './Die.tsx'
import { scoreFor, totalScore, upperBonus } from './game.ts'
import { isUpperDone, upperSum } from './gameState.ts'
import { BONUS_AT, CATEGORY_NAMES, LOWER, UPPER } from './types.ts'
import type { Category, Dice, Sheet } from './types.ts'

/** The face of one of Ones to Sixes, or 0 for the other categories. */
const faceOf = (category: Category) =>
  (UPPER as readonly Category[]).indexOf(category) + 1

/** Up and down go through the open rows; left and right jump to the other half. */
function moveFocus(event: KeyboardEvent<HTMLDivElement>) {
  const isVertical = event.key === 'ArrowUp' || event.key === 'ArrowDown'
  const isSideways = event.key === 'ArrowLeft' || event.key === 'ArrowRight'
  if (!isVertical && !isSideways) return
  const current = document.activeElement
  const open = (scope: Element) => [
    ...scope.querySelectorAll<HTMLButtonElement>('button.row:not(:disabled)'),
  ]
  const rows = open(event.currentTarget)
  const at = rows.findIndex((row) => row === current)
  if (at === -1) return
  event.preventDefault()

  if (isVertical) {
    rows[at + (event.key === 'ArrowUp' ? -1 : 1)]?.focus()
    return
  }
  const sections = [...event.currentTarget.querySelectorAll('.section')]
  const here = sections.findIndex((section) => section.contains(current))
  const there = sections[here + (event.key === 'ArrowLeft' ? -1 : 1)]
  if (!there || !current) return
  const top = current.getBoundingClientRect().top
  const distance = (row: Element) =>
    Math.abs(row.getBoundingClientRect().top - top)
  const closest = open(there).sort((a, b) => distance(a) - distance(b))[0]
  closest?.focus()
}

interface ScoreSheetProps {
  sheet: Sheet
  dice: Dice
  /** Whether the dice were rolled this turn, so that they can be scored. */
  isRolled: boolean
  rollCount: number
  last: Category | null
  /** A row tapped once on a touch screen, which a second tap scores. */
  pending: Category | null
  onPick: (category: Category, event: MouseEvent<HTMLButtonElement>) => void
  onPointerDown: (event: PointerEvent<HTMLDivElement>) => void
}

/** The score sheet: what each row has scored, or would score with these dice. */
export function ScoreSheet({
  sheet,
  dice,
  isRolled,
  rollCount,
  last,
  pending,
  onPick,
  onPointerDown,
}: ScoreSheetProps) {
  const upper = upperSum(sheet)
  const bonus = upperBonus(sheet)
  const total = totalScore(sheet)

  function row(category: Category) {
    const name = CATEGORY_NAMES[category]
    const face = faceOf(category)
    const label = (
      <span className="row-name">
        {face > 0 && <DieFace face={face} className="mini" />}
        <span>{name}</span>
      </span>
    )

    const score = sheet[category]
    if (score !== undefined) {
      return (
        <div
          key={category}
          className={
            category === last ? 'row is-scored is-last' : 'row is-scored'
          }
        >
          {label}
          <span className="row-score">{String(score)}</span>
        </div>
      )
    }

    const preview = isRolled ? scoreFor(category, dice) : null
    const classes = ['row', 'is-open']
    if (category === pending) classes.push('is-pending')
    return (
      <button
        key={category}
        type="button"
        className={classes.join(' ')}
        disabled={!isRolled}
        onClick={(event) => onPick(category, event)}
        aria-label={
          preview === null ? `${name}, open` : `${name}: score ${preview}`
        }
      >
        {label}
        {preview !== null && (
          <span
            key={rollCount}
            className={
              preview === 0 ? 'row-score preview is-zero' : 'row-score preview'
            }
          >
            {String(preview)}
          </span>
        )}
      </button>
    )
  }

  return (
    <div
      className="sheet"
      role="group"
      aria-label="Score sheet. Pick a row to score your dice in it."
      onKeyDown={moveFocus}
      onPointerDown={onPointerDown}
    >
      <section className="section" aria-label="Upper section">
        <h2 aria-hidden="true">Upper</h2>
        {UPPER.map(row)}
        <div className="row row-sum">
          <span className="row-name">
            <span>Bonus</span>
            <span className="bonus-progress">
              {upper} of {BONUS_AT}
            </span>
          </span>
          <span className="row-score">
            {bonus > 0 || isUpperDone(sheet) ? bonus : '–'}
          </span>
        </div>
      </section>
      <section className="section" aria-label="Lower section">
        <h2 aria-hidden="true">Lower</h2>
        {LOWER.map(row)}
        <div className="row row-total">
          <span className="row-name">Total</span>
          <span className="row-score">{total}</span>
        </div>
      </section>
    </div>
  )
}
