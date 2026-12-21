/** How each color looks, and the words for colors and codes on the page. */
import type { Code } from './types.ts'

/** Each color also has its own symbol, so color is never the only cue. */
const PEG_STYLES = [
  { name: 'red', symbol: 'M12 6.5a5.5 5.5 0 1 0 0 11a5.5 5.5 0 0 0 0-11z' },
  { name: 'yellow', symbol: 'M12 4.8 19.2 12 12 19.2 4.8 12z' },
  { name: 'blue', symbol: 'M7.2 7.2h9.6v9.6H7.2z' },
  { name: 'green', symbol: 'M12 4.6 18.6 16.2H5.4z' },
  {
    name: 'purple',
    symbol: 'M10.2 5.2h3.6v5h5v3.6h-5v5h-3.6v-5h-5v-3.6h5z',
  },
  {
    name: 'white',
    symbol:
      'M12 5.2 13.82 10.09 19.04 10.31 14.95 13.56 16.35 18.59 12 15.7 7.65 18.59 9.05 13.56 4.96 10.31 10.18 10.09z',
  },
]

/** The look of a color, or a blank one for a number that isn't a color. */
export function styleOf(color: number) {
  return PEG_STYLES[color] ?? { name: 'unknown', symbol: '' }
}

export function colorName(color: number): string {
  const { name } = styleOf(color)
  return name === 'unknown' ? `color ${color}` : name
}

/** Such as "red, blue, blue, white". */
export function describeCode(code: Code): string {
  return code.map(colorName).join(', ')
}
