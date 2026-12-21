/**
 * The numbers come in bands of two, such as 8 and 16. Each band has its own
 * color and mark, and the higher number of the two shows its mark twice, so
 * color is never the only cue.
 */
const BANDS = [
  { name: 'blue', mark: 'M12 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 0 0 0-13z' },
  { name: 'green', mark: 'M12 3.5 20.5 12 12 20.5 3.5 12z' },
  { name: 'yellow', mark: 'M12 4.5 20.5 19H3.5z' },
  { name: 'red', mark: 'M5.5 5.5h13v13h-13z' },
  { name: 'purple', mark: 'M9.5 4h5v5.5H20v5h-5.5V20h-5v-5.5H4v-5h5.5z' },
  {
    name: 'white',
    mark: 'M12 2.8l2.8 6 6.5.7-4.9 4.4 1.4 6.4L12 17l-5.8 3.3 1.4-6.4-4.9-4.4 6.5-.7z',
  },
]

function styleOf(value: number) {
  const power = Math.round(Math.log2(value))
  const isPower = Number.isFinite(power) && power >= 1
  return {
    band: BANDS[isPower ? Math.min(BANDS.length - 1, Math.floor((power - 1) / 2)) : 0],
    marks: isPower && power % 2 === 0 ? 2 : 1,
    digits: Math.min(String(value).length, 6),
  }
}

/** A tile's number with its color and marks. */
export function TileFace({ value }: { value: number }) {
  const { band, marks, digits } = styleOf(value)
  return (
    <span
      className={`tile-face tile-${band.name}${marks === 2 ? ' is-second' : ''}`}
      data-digits={digits}
    >
      <span className="marks" aria-hidden="true">
        {Array.from({ length: marks }, (_, index) => (
          <svg key={index} viewBox="0 0 24 24">
            <path d={band.mark} />
          </svg>
        ))}
      </span>
      <span className="value">{value}</span>
    </span>
  )
}
