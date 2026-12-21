import { useLayoutEffect, useRef } from 'react'
import type { CSSProperties, RefObject } from 'react'
import { SUIT_PATHS } from './cards.ts'
import { cardLabel } from './game.ts'
import type { Card } from './types.ts'

const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)')

/** How a card flies from the deck to its place in a hand, in milliseconds. */
const FLIGHT = 420

/** One corner: the label, and the suit under it. */
function Corner({ label, suit }: { label: string; suit: string }) {
  return (
    <>
      <text className="corner-label" x="4.6" y="13.6">
        {label}
      </text>
      <path className="corner-suit" d={suit} transform="translate(4 16.2) scale(0.36)" />
    </>
  )
}

/** The middle of the card: a big suit, or a frame with the letter for J, Q and K. */
function Middle({ rank, label, suit }: { rank: number; label: string; suit: string }) {
  if (rank >= 11 && rank <= 13) {
    return (
      <>
        <rect className="face-frame" x="13.5" y="11.5" width="23" height="47" rx="3" />
        <path className="pip" d={suit} transform="translate(20.5 14.5) scale(0.375)" />
        <text className="face-letter" x="25" y="41.8">
          {label}
        </text>
        <path
          className="pip"
          d={suit}
          transform="rotate(180 25 35) translate(20.5 14.5) scale(0.375)"
        />
      </>
    )
  }
  const scale = rank === 1 ? 1.45 : 1.05
  const offset = 25 - 12 * scale
  return (
    <path
      className="pip"
      d={suit}
      transform={`translate(${offset} ${35 - 12 * scale}) scale(${scale})`}
    />
  )
}

/** The front of a card, drawn in a 50 × 70 box. */
function CardFace({ card }: { card: Card }) {
  const label = cardLabel(card)
  const suit = SUIT_PATHS[card.suit] ?? ''
  return (
    <svg className="card-face" viewBox="0 0 50 70" aria-hidden="true">
      <Corner label={label} suit={suit} />
      <Middle rank={card.rank} label={label} suit={suit} />
      <g transform="rotate(180 25 35)">
        <Corner label={label} suit={suit} />
      </g>
    </svg>
  )
}

interface CardViewProps {
  card: Card
  isFaceDown: boolean
  /** Its place in the hand, from 0. */
  index: number
  /** Waits this long before it is dealt, in milliseconds. */
  delay: number
  /** Where the card flies in from. */
  deck: RefObject<HTMLElement | null>
  name: string
}

/** A card in a hand. It flies in from the deck when it first appears. */
export function CardView({ card, isFaceDown, index, delay, deck, name }: CardViewProps) {
  const ref = useRef<HTMLDivElement>(null)
  // How the card was dealt. It is dealt once, so later values don't matter.
  const dealt = useRef({ delay, isFaceDown, deck })

  useLayoutEffect(() => {
    const { delay, isFaceDown, deck } = dealt.current
    const element = ref.current
    const from = deck.current?.getBoundingClientRect()
    if (!element || !from || reducedMotion.matches) return
    const to = element.getBoundingClientRect()
    const timing = { duration: FLIGHT, delay, fill: 'backwards' } as const
    const flight = element.animate(
      [
        { translate: `${from.left - to.left}px ${from.top - to.top}px` },
        { translate: '0 0' },
      ],
      { ...timing, easing: 'cubic-bezier(0.2, 0.7, 0.25, 1)' },
    )
    // Turned face up on the way, unless it's the dealer's hidden card.
    const inner = element.firstElementChild
    const turn = isFaceDown
      ? null
      : inner?.animate(
          [{ transform: 'rotateY(-180deg)' }, { transform: 'rotateY(0deg)' }],
          { ...timing, easing: 'ease-in-out' },
        )
    return () => {
      flight.cancel()
      turn?.cancel()
    }
  }, [])

  const classes = ['card', `suit-${card.suit}`]
  if (isFaceDown) classes.push('is-face-down')
  return (
    <div
      ref={ref}
      className={classes.join(' ')}
      style={{ '--i': index } as CSSProperties}
      role="listitem"
      aria-label={isFaceDown ? 'a face-down card' : name}
    >
      <div className="card-inner">
        <CardFace card={card} />
        <div className="card-back" />
      </div>
    </div>
  )
}
