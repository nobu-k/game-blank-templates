/** How each pad looks and sounds, from pad 0 at the top left to pad 3. */

export interface PadLook {
  /** As the page names it, such as "red circle". */
  name: string
  /** CSS colors: the pad, and a darker ink for its symbol when lit. */
  color: string
  ink: string
  /** The symbol on the pad, as an SVG path in a 24 × 24 view box. */
  symbol: string
  /** The arrow key that presses the pad, as shown on it. */
  arrow: string
  /** The pad's tone, in hertz. Together the four make a major chord. */
  frequency: number
}

export const PADS: readonly PadLook[] = [
  {
    name: 'red circle',
    color: 'var(--red)',
    ink: 'var(--red-ink)',
    symbol: 'M12 5.4a6.6 6.6 0 1 1 0 13.2a6.6 6.6 0 1 1 0-13.2z',
    arrow: '↑',
    frequency: 392, // G4
  },
  {
    name: 'blue triangle',
    color: 'var(--blue)',
    ink: 'var(--blue-ink)',
    symbol: 'M12 4.8l7.6 13.2h-15.2z',
    arrow: '→',
    frequency: 523.25, // C5
  },
  {
    name: 'yellow diamond',
    color: 'var(--yellow)',
    ink: 'var(--yellow-ink)',
    symbol: 'M12 4.2l7.4 7.8l-7.4 7.8l-7.4-7.8z',
    arrow: '←',
    frequency: 659.25, // E5
  },
  {
    name: 'purple star',
    color: 'var(--purple)',
    ink: 'var(--purple-ink)',
    symbol:
      'M12 4.6L14 9.85L19.61 10.13L15.23 13.65L16.7 19.07L12 16L7.3 19.07L8.77 13.65L4.39 10.13L10 9.85Z',
    arrow: '↓',
    frequency: 783.99, // G5
  },
]

/** The name of a pad, even one that doesn't exist. */
export function padName(pad: number | undefined): string {
  return (pad !== undefined && PADS[pad]?.name) || `pad ${pad}`
}
