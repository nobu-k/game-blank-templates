/**
 * What the picture numbers look like: each one a shape drawn in a 24 × 24
 * box, and a color. No two pictures have the same shape, so color is never
 * the only cue.
 */
export type PictureColor = 'red' | 'yellow' | 'blue' | 'green' | 'purple'

export interface Picture {
  readonly name: string
  readonly color: PictureColor
  /** SVG path data. Holes are drawn the other way around, so they stay empty. */
  readonly path: string
}

export const PICTURES: readonly Picture[] = [
  {
    name: 'circle',
    color: 'red',
    path: 'M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 1 0 0-17z',
  },
  { name: 'diamond', color: 'yellow', path: 'M12 2.5 21.5 12 12 21.5 2.5 12z' },
  { name: 'square', color: 'blue', path: 'M4.5 4.5h15v15h-15z' },
  { name: 'triangle', color: 'green', path: 'M12 3.5 21.5 19.5h-19z' },
  {
    name: 'plus',
    color: 'purple',
    path: 'M9.5 3.5h5v6h6v5h-6v6h-5v-6h-6v-5h6z',
  },
  {
    name: 'star',
    color: 'yellow',
    path: 'M12 3.3 14.29 9.74 21.13 9.93 15.71 14.11 17.64 20.67 12 16.8 6.36 20.67 8.29 14.11 2.87 9.93 9.71 9.74z',
  },
  {
    name: 'heart',
    color: 'red',
    path: 'M12 20.5C9 18.2 3.5 14.2 3.5 9.2a4.3 4.3 0 0 1 8.5-1a4.3 4.3 0 0 1 8.5 1c0 5-5.5 9-8.5 11.3z',
  },
  {
    name: 'moon',
    color: 'blue',
    path: 'M10.4 4.07A8.5 8.5 0 1 0 19.69 14.78A7.2 7.2 0 0 1 10.4 4.07z',
  },
  {
    name: 'hexagon',
    color: 'purple',
    path: 'M12 2.8 19.97 7.4 19.97 16.6 12 21.2 4.03 16.6 4.03 7.4z',
  },
  {
    name: 'ring',
    color: 'green',
    path: 'M12 3.5a8.5 8.5 0 1 1 0 17a8.5 8.5 0 1 1 0-17zM12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8z',
  },
  {
    name: 'drop',
    color: 'blue',
    path: 'M12 2.8C9.8 6.4 5.2 10.6 5.2 14.6a6.8 6.8 0 0 0 13.6 0C18.8 10.6 14.2 6.4 12 2.8z',
  },
  {
    name: 'lightning bolt',
    color: 'yellow',
    path: 'M14 2.5 5 13.5h6.2l-1.7 8 9.5-11.5h-6.3z',
  },
  {
    name: 'cross',
    color: 'red',
    path: 'M7.05 3.5 12 8.45l4.95-4.95 3.55 3.55L15.55 12l4.95 4.95-3.55 3.55L12 15.55 7.05 20.5 3.5 16.95 8.45 12 3.5 7.05z',
  },
  {
    name: 'clover',
    color: 'green',
    path: 'M7.6 7.8a4.4 4.4 0 1 0 8.8 0a4.4 4.4 0 1 0-8.8 0zM11.8 12a4.4 4.4 0 1 0 8.8 0a4.4 4.4 0 1 0-8.8 0zM7.6 16.2a4.4 4.4 0 1 0 8.8 0a4.4 4.4 0 1 0-8.8 0zM3.4 12a4.4 4.4 0 1 0 8.8 0a4.4 4.4 0 1 0-8.8 0z',
  },
  {
    name: 'arrow',
    color: 'purple',
    path: 'M12 2.5 20.5 11h-5.25v10.5h-6.5V11H3.5z',
  },
  {
    name: 'leaf',
    color: 'green',
    path: 'M4 20C4 10.5 9.5 4 20 4c0 10.5-6.5 16-16 16z',
  },
  {
    name: 'crown',
    color: 'yellow',
    path: 'M3 19V7.5l4.75 4.25L12 4.5l4.25 7.25L21 7.5V19z',
  },
  {
    name: 'house',
    color: 'red',
    path: 'M12 3 21.5 11.5H19V20.5H5V11.5H2.5zM14 20.5v-5h-4v5z',
  },
]

/** The picture for a number, or the first one for a number that has none. */
export function pictureOf(picture: number): Picture {
  return PICTURES[picture] ?? PICTURES[0]
}
