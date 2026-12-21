import type { GameMeta } from '../../shared/types.ts'

/** Two dice, a white one showing 5 and a kept yellow one showing 3. */
export const meta: GameMeta = {
  title: 'Five Dice',
  blurb: 'Roll five dice up to three times a turn, then score them in one of 13 rows.',
  order: 68,
  icon: (
    <>
      <g transform="rotate(-12 24 24)">
        <rect x="8" y="8" width="32" height="32" rx="7" fill="var(--white)" />
        {[
          [16, 16],
          [32, 16],
          [24, 24],
          [16, 32],
          [32, 32],
        ].map(([cx, cy]) => (
          <circle key={`${cx} ${cy}`} cx={cx} cy={cy} r="3.3" fill="#16242f" />
        ))}
      </g>
      <g transform="rotate(14 42 42)">
        <rect
          x="27"
          y="27"
          width="30"
          height="30"
          rx="7"
          fill="var(--yellow)"
          stroke="var(--board)"
          strokeWidth="2.5"
        />
        {[
          [34.5, 34.5],
          [42, 42],
          [49.5, 49.5],
        ].map(([cx, cy]) => (
          <circle key={`${cx} ${cy}`} cx={cx} cy={cy} r="3.1" fill="#16242f" />
        ))}
      </g>
    </>
  ),
  load: () => import('./App.tsx'),
}
