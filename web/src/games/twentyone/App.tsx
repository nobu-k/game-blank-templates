import { useEffect, useReducer, useRef } from 'react'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import './twentyone.css'
import { loadBest, saveBest } from './best.ts'
import { SUIT_SYMBOLS } from './cards.ts'
import { cardLabel, handValue, isBust, isNatural } from './game.ts'
import { gameReducer, isOver, startGame } from './gameState.ts'
import { Table } from './Table.tsx'
import { BETS, DEALER_PAUSE } from './types.ts'
import type { Card, GameState } from './types.ts'

/** Keys typed into these mean something else. */
const TYPING =
  'textarea, select, [contenteditable], input:not([type="radio"], [type="checkbox"])'
/** Enter on these presses them instead of dealing. */
const PRESSABLE = 'button, a, summary'

/** A card as the readout says it, such as "Q♥". */
const short = (card: Card | undefined) =>
  card ? `${cardLabel(card)}${SUIT_SYMBOLS[card.suit] ?? ''}` : 'nothing'

/** What just happened, for the line under the table. */
function describe(state: GameState, isTouch: boolean): string {
  const { phase, player, dealer, result, won } = state
  const key = (word: string, letter: string) =>
    isTouch ? word : `${word} (${letter})`

  if (phase === 'player') {
    const ask = `${key('Hit', 'H')} or ${key('stand', 'S')}?`
    const you = handValue(player)
    if (player.length <= 2) {
      const shows = handValue(dealer.slice(0, 1))
      return `You have ${you}, the dealer shows ${shows}. ${ask}`
    }
    return `You drew ${short(player.at(-1))}: ${you}. ${ask}`
  }

  if (phase === 'dealer') {
    const total = handValue(dealer)
    return dealer.length <= 2
      ? `The dealer turns over ${short(dealer[1])}: ${total}.`
      : `The dealer drew ${short(dealer.at(-1))}: ${total}.`
  }

  if (result === null) {
    return isTouch
      ? 'Pick a bet, then tap Deal.'
      : 'Pick a bet, then press Enter to deal.'
  }

  const you = handValue(player)
  const them = handValue(dealer)
  const lines: Record<string, string> = {
    natural: 'Twenty-one with your first two cards!',
    win: isBust(dealer)
      ? `The dealer busts with ${them}.`
      : `You win, ${you} against ${them}.`,
    push: `A push, ${you} against ${them}.`,
    lose: isBust(player)
      ? `Bust with ${you}.`
      : isNatural(dealer)
        ? 'The dealer has twenty-one.'
        : `The dealer wins, ${them} against ${you}.`,
  }
  const line = lines[String(result)] ?? `${String(result)}.`
  const chips =
    won > 0 ? ` +${won} chips.` : won < 0 ? ` −${-won} chips.` : ''
  return line + chips
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(loadBest()),
  )
  const { chips, bet, best, peak, bestBefore, phase, dealer } = state
  const isTouch = useIsTouchScreen()
  const tableRef = useRef<HTMLDivElement>(null)
  const deckRef = useRef<HTMLDivElement>(null)

  useEffect(() => saveBest(best), [best])

  // The dealer takes one card at a time, with a pause to watch each one.
  useEffect(() => {
    if (phase !== 'dealer') return
    const timer = setTimeout(
      () => dispatch({ type: 'dealerDraws' }),
      DEALER_PAUSE,
    )
    return () => clearTimeout(timer)
  }, [phase, dealer])

  const over = isOver(state)
  const canDeal = phase === 'ready' && !over
  const canHit = phase === 'player' && state.deck.length > 0
  const canStand = phase === 'player'

  const deal = () => dispatch({ type: 'deal', seed: Math.random() })
  const newGame = () => dispatch({ type: 'new' })

  // H hits, S stands and Enter deals, wherever the focus is, unless it's
  // somewhere that needs those keys itself.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.ctrlKey || event.metaKey || event.altKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest(TYPING)) return
      const key = event.key.toLowerCase()
      if (key === 'h') {
        if (!event.repeat) dispatch({ type: 'hit' })
      } else if (key === 's') {
        if (!event.repeat) dispatch({ type: 'stand' })
      } else if (event.key === 'Enter' && !target?.closest(PRESSABLE)) {
        if (!event.repeat) {
          dispatch(over ? { type: 'new' } : { type: 'deal', seed: Math.random() })
        }
      } else {
        return
      }
      event.preventDefault()
    }
    addEventListener('keydown', handleKeyDown)
    return () => removeEventListener('keydown', handleKeyDown)
  }, [over])

  /** After a click, so that Space doesn't press the same button again. */
  const andFocusTable = (action: () => void) => () => {
    action()
    tableRef.current?.focus()
  }

  return (
    <main className="game twentyone">
      <header className="game-top">
        <h1>Twenty-One</h1>
        <dl className="stats">
          <div className="stat stat-chips">
            <dt>Chips</dt>
            <dd>{chips}</dd>
          </div>
          <div className="stat">
            <dt>Bet</dt>
            <dd>{bet}</dd>
          </div>
          <div className="stat stat-chips">
            <dt>Best</dt>
            <dd>{best}</dd>
          </div>
        </dl>
      </header>

      <Table
        ref={tableRef}
        deck={deckRef}
        state={state}
        readout={over ? `${describe(state, isTouch)} Out of chips.` : describe(state, isTouch)}
      >
        {over && (
          <div className="result" role="status">
            <h2>Out of chips</h2>
            <p>The most chips you had in this game:</p>
            <p className="result-score">
              {peak}
              {peak > bestBefore && <span className="record">New best</span>}
            </p>
            <button
              type="button"
              className="primary"
              onClick={andFocusTable(newGame)}
            >
              New game
            </button>
          </div>
        )}
      </Table>

      <div className="controls">
        <fieldset className="segmented" disabled={phase !== 'ready' || over}>
          <legend>Bet</legend>
          {BETS.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="bet"
                checked={each === bet}
                disabled={each > chips}
                onChange={() => dispatch({ type: 'bet', bet: each })}
              />
              <span>{each}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onClick={andFocusTable(() => dispatch({ type: 'hit' }))}
            disabled={!canHit}
            aria-keyshortcuts="H"
          >
            Hit<kbd aria-hidden="true">H</kbd>
          </button>
          <button
            type="button"
            onClick={andFocusTable(() => dispatch({ type: 'stand' }))}
            disabled={!canStand}
            aria-keyshortcuts="S"
          >
            Stand<kbd aria-hidden="true">S</kbd>
          </button>
          <button
            type="button"
            className="primary"
            onClick={andFocusTable(deal)}
            disabled={!canDeal}
            aria-keyshortcuts="Enter"
          >
            Deal<kbd aria-hidden="true">↵</kbd>
          </button>
          <button type="button" onClick={andFocusTable(newGame)}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
