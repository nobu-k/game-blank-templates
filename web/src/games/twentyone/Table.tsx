import { useId } from 'react'
import type { CSSProperties, ReactNode, Ref, RefObject } from 'react'
import { cardName } from './cards.ts'
import { CardView } from './CardView.tsx'
import { handValue, isBust, isNatural } from './game.ts'
import { visibleDealerCards } from './gameState.ts'
import { DEAL_GAP } from './types.ts'
import type { GameState, Hand } from './types.ts'

interface HandViewProps {
  who: 'dealer' | 'player'
  cards: Hand
  /** How many cards from the start everybody can see. */
  shown: number
  round: number
  deck: RefObject<HTMLElement | null>
}

/** A hand with its total, and a tag when it's bust or a natural. */
function HandView({ who, cards, shown, round, deck }: HandViewProps) {
  const visible = cards.slice(0, shown)
  const name = who === 'dealer' ? 'Dealer' : 'You'
  const total = handValue(visible)
  const tag = isBust(visible)
    ? { text: 'Bust', kind: 'bust' }
    : isNatural(visible)
      ? { text: 'Twenty-one', kind: 'natural' }
      : null
  // The deal goes you, dealer, you, dealer: the first two cards of each
  // hand wait their turn. Later cards come one at a time.
  const delayOf = (index: number) =>
    index < 2 ? (index * 2 + (who === 'dealer' ? 1 : 0)) * DEAL_GAP : 0

  return (
    <div className={`hand hand-${who}`}>
      <p className="hand-label">
        <span>{name}</span>
        {visible.length > 0 && <span className="total">{total}</span>}
        {tag && <span className={`tag tag-${tag.kind}`}>{tag.text}</span>}
      </p>
      <div
        key={round}
        className="cards"
        role="list"
        aria-label={who === 'dealer' ? 'The dealer’s cards' : 'Your cards'}
        style={{ '--count': cards.length } as CSSProperties}
      >
        {cards.map((card, index) => (
          <CardView
            key={index}
            card={card}
            isFaceDown={index >= shown}
            index={index}
            delay={delayOf(index)}
            deck={deck}
            name={cardName(card)}
          />
        ))}
      </div>
    </div>
  )
}

const TITLES: Record<string, string> = {
  natural: 'Twenty-one!',
  win: 'You win',
  push: 'Push',
  lose: 'Dealer wins',
}

/** The big line in the middle of the table once a round is over. */
function Banner({ state }: { state: GameState }) {
  const { result, won, player, dealer } = state
  let title = TITLES[String(result)] ?? String(result)
  if (result === 'win' && isBust(dealer)) title = 'Dealer busts'
  if (result === 'lose' && isBust(player)) title = 'Bust'
  // A natural ends the round before the deal has landed: wait a little longer.
  const delay = player.length === 2 && dealer.length === 2 ? 1000 : 650
  return (
    <p
      className="banner"
      aria-hidden="true"
      style={{ '--banner-delay': `${delay}ms` } as CSSProperties}
    >
      <span>{title}</span>
      {won !== 0 && (
        <span className={won > 0 ? 'delta delta-up' : 'delta delta-down'}>
          {won > 0 ? `+${won}` : `−${-won}`}
        </span>
      )}
    </p>
  )
}

interface TableProps {
  state: GameState
  /** What just happened, in words. */
  readout: string
  ref: Ref<HTMLDivElement>
  deck: RefObject<HTMLDivElement | null>
  /** Shown on top of the table. */
  children?: ReactNode
}

export function Table({ state, readout, ref, deck, children }: TableProps) {
  const readoutId = useId()
  const { player, dealer, round, bet, result, phase } = state
  const layers = Math.min(3, Math.ceil(state.deck.length / 12))

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className="table"
          role="group"
          tabIndex={-1}
          aria-label="Card table. Press H to hit, S to stand and Enter to deal."
          aria-describedby={readoutId}
        >
          <HandView
            who="dealer"
            cards={dealer}
            shown={visibleDealerCards(state).length}
            round={round}
            deck={deck}
          />

          <div className="deck">
            <p className="hand-label">
              <span>Deck</span>
              <span className="total">{state.deck.length}</span>
            </p>
            <div ref={deck} className="deck-stack" aria-hidden="true">
              {Array.from({ length: layers }, (_, layer) => (
                <div
                  key={layer}
                  className="card-back"
                  style={{ '--layer': layers - 1 - layer } as CSSProperties}
                />
              ))}
            </div>
          </div>

          <div className="middle">
            {result !== null && phase === 'ready' ? (
              <Banner key={round} state={state} />
            ) : (
              <p className="felt">Twenty-one pays 3 to 2 · Dealer stands on 17</p>
            )}
          </div>

          <HandView
            who="player"
            cards={player}
            shown={player.length}
            round={round}
            deck={deck}
          />

          <div className="bet">
            <div className="bet-spot">
              <svg className="chip" viewBox="0 0 40 40" aria-hidden="true">
                <circle className="chip-edge" cx="20" cy="20" r="19" />
                <circle className="chip-stripes" cx="20" cy="20" r="15.5" />
                <circle className="chip-middle" cx="20" cy="20" r="12" />
                <text x="20" y="25">
                  {bet}
                </text>
              </svg>
            </div>
            <p className="hand-label">
              <span>Bet</span>
            </p>
          </div>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
