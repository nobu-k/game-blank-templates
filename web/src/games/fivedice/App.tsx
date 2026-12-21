import { useEffect, useId, useReducer, useRef, useState } from 'react'
import type { MouseEvent, PointerEvent } from 'react'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import './fivedice.css'
import { loadBest, saveBest } from './best.ts'
import { scoreFor, totalScore } from './game.ts'
import {
  canKeep,
  canRoll,
  canScore,
  gameReducer,
  isOver,
  startGame,
  turnNumber,
} from './gameState.ts'
import { madeOf } from './made.ts'
import { ScoreSheet } from './ScoreSheet.tsx'
import { Tray } from './Tray.tsx'
import { CATEGORY_NAMES, ROLLS_PER_TURN, TURNS } from './types.ts'
import type { Category, GameState } from './types.ts'

/** Keys typed into these mean something else. */
const TYPING =
  'textarea, select, [contenteditable], input:not([type="radio"], [type="checkbox"])'
/** Space and Enter on these press them instead. */
const PRESSABLE = 'button, a, summary'

const points = (amount: number) =>
  amount === 1 ? '1 point' : `${amount} points`

/** What is going on, for the line under the table. */
function describe(state: GameState, pending: Category | null): string {
  const { dice, rolls, sheet, last } = state

  if (isOver(state)) {
    const total = totalScore(sheet)
    const isRecord = total > state.bestBefore
    return `Game over with ${points(total)}.${isRecord ? ' A new best!' : ''}`
  }

  if (rolls === 0) {
    const scored =
      last === null
        ? ''
        : `${CATEGORY_NAMES[last]}: ${points(Number(sheet[last]))}. `
    return `${scored}Turn ${turnNumber(sheet)} of ${TURNS}: roll the dice.`
  }

  if (pending !== null) {
    const score = scoreFor(pending, dice)
    return `${CATEGORY_NAMES[pending]} scores ${points(score)}. Tap it again to write it down.`
  }

  const made = madeOf(dice)
  const rolled = `Roll ${rolls} of ${ROLLS_PER_TURN}: ${dice.join(' ')}${
    made.length > 0 ? ` (${made.join(', ').toLowerCase()})` : ''
  }.`
  return rolls < ROLLS_PER_TURN
    ? `${rolled} Keep dice and roll again, or pick a row.`
    : `${rolled} Pick a row to score.`
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const isTouch = useIsTouchScreen()
  const tableRef = useRef<HTMLDivElement>(null)
  const lastPointer = useRef('mouse')
  const readoutId = useId()
  // On a touch screen the first tap on a row shows what it scores, the second
  // one scores it: a slip of the finger would cost a whole turn.
  const [tapped, setTapped] = useState<{
    category: Category
    rollCount: number
  } | null>(null)

  const { best, bestBefore, sheet, rolls } = state
  const over = isOver(state)
  const total = totalScore(sheet)
  const pending =
    tapped !== null &&
    tapped.rollCount === state.rollCount &&
    canScore(state, tapped.category)
      ? tapped.category
      : null

  useEffect(() => saveBest(best), [best])

  // 1 to 5 keep dice, Space or R rolls and Enter starts a new game once this
  // one is over, wherever the focus is, unless it's somewhere that needs those
  // keys itself.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.ctrlKey || event.metaKey || event.altKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest(TYPING)) return
      const isPressable = Boolean(target?.closest(PRESSABLE))
      if (/^[1-5]$/.test(event.key)) {
        dispatch({ type: 'keep', index: Number(event.key) - 1 })
      } else if (
        event.key.toLowerCase() === 'r' ||
        (event.key === ' ' && !isPressable)
      ) {
        if (!event.repeat) dispatch({ type: 'roll', seed: Math.random() })
      } else if (event.key === 'Enter' && over && !isPressable) {
        dispatch({ type: 'new' })
      } else {
        return
      }
      event.preventDefault()
    }
    addEventListener('keydown', handleKeyDown)
    return () => removeEventListener('keydown', handleKeyDown)
  }, [over])

  /** After a button, so that Space rolls instead of pressing it again. */
  const focusTable = () => tableRef.current?.focus()

  const roll = () => {
    dispatch({ type: 'roll', seed: Math.random() })
    focusTable()
  }

  const keep = (index: number, event: MouseEvent<HTMLButtonElement>) => {
    dispatch({ type: 'keep', index })
    // A keyboard click (detail 0) stays on the die, to keep another one.
    if (event.detail > 0) focusTable()
  }

  const pick = (category: Category, event: MouseEvent<HTMLButtonElement>) => {
    const isTap = event.detail > 0 && lastPointer.current === 'touch'
    if (isTap && pending !== category) {
      setTapped({ category, rollCount: state.rollCount })
      return
    }
    setTapped(null)
    dispatch({ type: 'score', category })
    focusTable()
  }

  const newGame = () => {
    setTapped(null)
    dispatch({ type: 'new' })
    focusTable()
  }

  return (
    <main className="game fivedice">
      <header className="game-top">
        <h1>Five Dice</h1>
        <dl className="stats">
          <div className="stat stat-turn">
            <dt>Turn</dt>
            <dd>
              {turnNumber(sheet)}
              <span className="stat-of">/{TURNS}</span>
            </dd>
          </div>
          <div className="stat stat-score">
            <dt>Score</dt>
            <dd>{total}</dd>
          </div>
          <div className="stat stat-score">
            <dt>Best</dt>
            <dd>{best}</dd>
          </div>
        </dl>
      </header>

      <div className="play-area">
        <div className="board-frame">
          <div
            ref={tableRef}
            className="table"
            role="group"
            tabIndex={-1}
            aria-label="Dice table. Press 1 to 5 to keep dice, and Space or R to roll."
            aria-describedby={readoutId}
          >
            <Tray
              dice={state.dice}
              kept={state.kept}
              rolls={rolls}
              rollCount={state.rollCount}
              rolledAt={state.rolledAt}
              canKeep={canKeep(state)}
              canRoll={canRoll(state)}
              onKeep={keep}
              onRoll={roll}
            />
            <ScoreSheet
              sheet={sheet}
              dice={state.dice}
              isRolled={rolls > 0}
              rollCount={state.rollCount}
              last={state.last}
              pending={pending}
              onPick={pick}
              onPointerDown={(event: PointerEvent<HTMLDivElement>) => {
                lastPointer.current = event.pointerType
              }}
            />
          </div>
          {over && (
            <div className="result">
              <h2>Game over</h2>
              <p>Your total</p>
              <p className="result-score">
                {total}
                {total > bestBefore && <span className="record">New best</span>}
              </p>
              <button type="button" className="primary" onClick={newGame}>
                New game
              </button>
            </div>
          )}
        </div>
        <p className="readout" id={readoutId} role="status">
          {describe(state, pending)}
        </p>
      </div>

      <div className="controls">
        {!isTouch && (
          <p className="keys">
            <kbd>1</kbd>–<kbd>5</kbd> keep a die · <kbd>Space</kbd> or{' '}
            <kbd>R</kbd> roll · <kbd>Tab</kbd> to the sheet
          </p>
        )}
        <div className="actions">
          <button type="button" onClick={newGame}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
