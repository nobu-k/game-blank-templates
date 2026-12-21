import { useEffect, useId, useReducer, useState } from 'react'
import { Board } from './Board.tsx'
import { Palette } from './Palette.tsx'
import './flood.css'
import { loadBestMoves, saveBestMoves } from './bestMoves.ts'
import {
  colorAt,
  isOneColor,
  movesLeft,
  region,
  regionSizeAfter,
} from './game.ts'
import { createBoard, gameReducer, isOnBoard, startGame } from './gameState.ts'
import { capitalName, colorName } from './look.ts'
import {
  COLORS,
  CORNER,
  DEFAULT_SIZE,
  MOVE_LIMITS,
  SIZE_NAMES,
  SIZES,
} from './types.ts'
import type { Board as BoardData, Cell, Size } from './types.ts'

/** What the player points at: a square, or a color button. */
type Pointer =
  | { cell: Cell; source: 'mouse' | 'keyboard' }
  | { color: number }

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** The region's cells, each once and all on the board, whatever `region` returns. */
function regionOf(board: BoardData): Cell[] {
  const seen = new Set<string>()
  return region(board).filter((cell) => {
    const key = `${cell.col},${cell.row}`
    if (!isOnBoard(board, cell) || seen.has(key)) return false
    seen.add(key)
    return true
  })
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startGame(DEFAULT_SIZE, createBoard(DEFAULT_SIZE), loadBestMoves()),
  )
  const [pointer, setPointer] = useState<Pointer | null>(null)
  const readoutId = useId()
  const { size, best, board, moves, hint, last, isRecord } = state

  useEffect(() => saveBestMoves(best), [best])

  // Keys 1 to 6 pick a color wherever the focus is.
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.ctrlKey || event.metaKey || event.altKey) return
      const color = '123456'.indexOf(event.key)
      if (event.key.length !== 1 || color < 0 || color >= COLORS) return
      event.preventDefault()
      dispatch({ type: 'pick', color })
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [])

  const limit = MOVE_LIMITS[size]
  const total = board.length * board.length
  const cells = regionOf(board)
  const current = colorAt(board, CORNER)
  const isWon = isOneColor(board)
  const left = movesLeft(moves, limit)
  const isLost = !isWon && left <= 0
  const isOver = isWon || isLost

  // A new game can be smaller, so keep the keyboard cursor on the board.
  const highest = board.length - 1
  const pointedCell =
    pointer && 'cell' in pointer
      ? {
          col: Math.max(0, Math.min(pointer.cell.col, highest)),
          row: Math.max(0, Math.min(pointer.cell.row, highest)),
        }
      : null
  const cursor =
    pointer && 'cell' in pointer && pointer.source === 'keyboard'
      ? pointedCell
      : null
  const pointed = isOver
    ? null
    : pointedCell
      ? colorAt(board, pointedCell)
      : pointer && 'color' in pointer
        ? pointer.color
        : null

  const regionText = `Your region has ${cells.length} of ${total} squares.`
  let readout = `Fill the board with one color in ${limit} moves. ${regionText}`
  if (isWon) {
    readout = `The whole board is ${colorName(current)}, after ${count(moves, 'move')}.`
  } else if (isLost) {
    readout = `No moves left. ${regionText}`
  } else if (pointed !== null && pointed === current && last?.color !== current) {
    readout = `${capitalName(pointed)} is your color already. Pick another one.`
  } else if (pointed !== null && pointed !== current) {
    const after = regionSizeAfter(board, pointed)
    readout =
      after > cells.length
        ? `${capitalName(pointed)}: your region would grow to ${after} of ${total} squares (+${after - cells.length}).`
        : `${capitalName(pointed)}: no squares would join your region.`
  } else if (hint !== null) {
    readout = `Hint: ${colorName(hint)} grows your region the most, to ${regionSizeAfter(board, hint)} squares.`
  } else if (last) {
    const joined =
      last.gained > 0
        ? `${count(last.gained, 'square')} joined.`
        : 'no squares joined.'
    readout = `${capitalName(last.color)}: ${joined} ${regionText}`
  }

  const newGame = (nextSize: Size) =>
    dispatch({ type: 'new', size: nextSize, board: createBoard(nextSize) })
  const restart = () => dispatch({ type: 'restart' })

  return (
    <main className="game flood">
      <header className="game-top">
        <h1>Flood</h1>
        <dl className="stats">
          <div className="stat">
            <dt>Moves</dt>
            <dd>{moves}</dd>
          </div>
          <div className="stat">
            <dt>Left</dt>
            <dd>{left}</dd>
          </div>
          <div className="stat">
            <dt>Best</dt>
            <dd>{best[size] ?? '–'}</dd>
          </div>
        </dl>
      </header>

      <div className="play-area">
        <Board
          board={board}
          region={cells}
          cursor={isOver ? null : cursor}
          describedBy={readoutId}
          onPoint={(cell, source) =>
            setPointer((now) => {
              if (!cell) {
                const isSame = now && 'cell' in now && now.source === source
                return isSame ? null : now
              }
              const same =
                now &&
                'cell' in now &&
                now.source === source &&
                now.cell.col === cell.col &&
                now.cell.row === cell.row
              return same ? now : { cell, source }
            })
          }
          onPick={(cell) => dispatch({ type: 'pickAt', cell })}
        >
          {isWon && (
            <div className="result" role="status">
              <h2>Flooded!</h2>
              <p>The whole board is {colorName(current)}.</p>
              <p className="result-score">
                {moves} <small>{moves === 1 ? 'move' : 'moves'}</small>
                {isRecord && <span className="record">New best</span>}
              </p>
              <button
                type="button"
                className="primary"
                onClick={() => newGame(size)}
              >
                New game
              </button>
            </div>
          )}
          {isLost && (
            <div className="result" role="status">
              <h2>Out of moves</h2>
              <p>
                {count(total - cells.length, 'square')} still to flood.
              </p>
              <div className="result-actions">
                <button type="button" onClick={restart}>
                  Try again
                </button>
                <button
                  type="button"
                  className="primary"
                  onClick={() => newGame(size)}
                >
                  New game
                </button>
              </div>
            </div>
          )}
        </Board>
        <p className="readout" id={readoutId} role="status">
          {readout}
        </p>
      </div>

      <Palette
        current={current}
        hint={isOver ? null : hint}
        pointed={pointedCell && !isOver ? pointed : null}
        isOver={isOver}
        onPick={(color) => dispatch({ type: 'pick', color })}
        onPoint={(color) =>
          setPointer((now) =>
            color !== null
              ? { color }
              : now && 'color' in now
                ? null
                : now,
          )
        }
      />

      <div className="controls">
        <fieldset className="segmented">
          <legend>Size</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="size"
                checked={each === size}
                onChange={() => newGame(each)}
              />
              <span title={`${each} × ${each} squares, ${MOVE_LIMITS[each]} moves`}>
                {SIZE_NAMES[each]}
              </span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            onClick={() => dispatch({ type: 'hint' })}
            disabled={isOver}
          >
            Hint
          </button>
          <button type="button" onClick={restart} disabled={moves === 0}>
            Restart
          </button>
          <button type="button" onClick={() => newGame(size)}>
            New game
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
