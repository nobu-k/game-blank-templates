import { describe, expect, it } from 'vitest'
import { freshLayout, matchLayout, moveLayout } from './sprites.ts'
import type { Layout, Sprite } from './sprites.ts'
import { boardFrom } from './testBoards.ts'

/** The tiles as "kind value@row,col", sorted, to compare easily. */
const summary = ({ sprites }: Layout) =>
  sprites.map(({ kind, value, row, col }) => `${kind} ${value}@${row},${col}`).sort()

const keyOf = (layout: Layout, row: number, col: number, kind?: Sprite['kind']) =>
  layout.sprites.find(
    (sprite) => sprite.row === row && sprite.col === col && (!kind || sprite.kind === kind),
  )?.key

describe('freshLayout', () => {
  it('makes a new tile for every number on the board', () => {
    const layout = freshLayout(boardFrom('2 . . 4\n. . . .\n. . . .\n. . 8 .'))
    expect(summary(layout)).toEqual(['added 2@0,0', 'added 4@0,3', 'added 8@3,2'])
    expect(new Set(layout.sprites.map((sprite) => sprite.key)).size).toBe(3)
    expect(layout.nextKey).toBe(3)
  })
})

describe('moveLayout', () => {
  const before = freshLayout(boardFrom(`
    2 2 4 .
    . . . 8
    4 . 4 .
    . . . .
  `))

  it('slides, merges and adds tiles, keeping the keys of tiles that slid', () => {
    const after = moveLayout(
      before,
      boardFrom(`
        4 4 . .
        8 . . .
        8 . . .
        . . 2 .
      `),
      'left',
      { row: 3, col: 2 },
    )
    expect(summary(after)).toEqual([
      'added 2@3,2',
      'gone 2@0,0',
      'gone 2@0,0',
      'gone 4@2,0',
      'gone 4@2,0',
      'merged 4@0,0',
      'merged 8@2,0',
      'slid 4@0,1',
      'slid 8@1,0',
    ])
    expect(keyOf(after, 0, 1)).toBe(keyOf(before, 0, 2))
    expect(keyOf(after, 1, 0)).toBe(keyOf(before, 1, 3))
  })

  it('reads the lines from the edge the tiles slide to', () => {
    const after = moveLayout(
      before,
      boardFrom(`
        . . . .
        . 2 . .
        2 . . .
        4 2 8 8
      `),
      'down',
      { row: 1, col: 1 },
    )
    expect(summary(after)).toEqual([
      'added 2@1,1',
      'gone 4@3,2',
      'gone 4@3,2',
      'merged 8@3,2',
      'slid 2@2,0',
      'slid 2@3,1',
      'slid 4@3,0',
      'slid 8@3,3',
    ])
  })

  it('merges a tile only once, from the leading edge', () => {
    const row = freshLayout(boardFrom('2 2 2 2\n. . . .\n. . . .\n. . . .'))
    const after = moveLayout(row, boardFrom('. . 4 4\n. . . .\n. . . .\n. . . .'), 'right', null)
    expect(summary(after).filter((each) => each.startsWith('merged'))).toEqual([
      'merged 4@0,2',
      'merged 4@0,3',
    ])
  })

  it('falls back to matching squares when the boards do not fit a move', () => {
    const after = moveLayout(
      before,
      boardFrom(`
        2 2 4 .
        . . 8 .
        4 . 4 .
        . . . .
      `),
      'left',
      null,
    )
    expect(summary(after)).toEqual([
      'added 8@1,2',
      'still 2@0,0',
      'still 2@0,1',
      'still 4@0,2',
      'still 4@2,0',
      'still 4@2,2',
    ])
    expect(keyOf(after, 0, 0)).toBe(keyOf(before, 0, 0))
  })
})

describe('matchLayout', () => {
  it('leaves out the tiles that are gone', () => {
    const merged = moveLayout(
      freshLayout(boardFrom('2 2 . .\n. . . .\n. . . .\n. . . .')),
      boardFrom('4 . . .\n. . . .\n. . . .\n. . . .'),
      'left',
      null,
    )
    const same = matchLayout(merged, boardFrom('4 . . .\n. . . .\n. . . .\n. . . .'))
    expect(summary(same)).toEqual(['still 4@0,0'])
  })
})
