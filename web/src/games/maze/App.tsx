import {
  useCallback,
  useEffect,
  useMemo,
  useReducer,
  useRef,
} from 'react'
import { load, save } from '../../shared/storage.ts'
import { useAnimationFrame } from '../../shared/useAnimationFrame.ts'
import { useIsTouchScreen } from '../../shared/useIsTouchScreen.ts'
import { Board } from './Board.tsx'
import { loadBestTimes, saveBestTimes } from './bestTimes.ts'
import {
  canStep,
  directionTo,
  shortestWay,
  unvisitedNeighbors,
} from './game.ts'
import { gameReducer, isOnMaze, startRound } from './gameState.ts'
import './maze.css'
import { DIRECTIONS, SIZES, SQUARES, START } from './types.ts'
import type { Cell, Direction, GameState, Size } from './types.ts'

const SIZE_KEY = 'classic-games.maze.size'

const SIZE_NAMES: Record<Size, string> = {
  small: 'Small',
  medium: 'Medium',
  large: 'Large',
}

/** By the key's place on the keyboard, so W A S D work on any layout. */
const DIRECTION_KEYS: Record<string, Direction> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  KeyW: 'up',
  KeyS: 'down',
  KeyA: 'left',
  KeyD: 'right',
}

/** Whether to show the carving, or skip it for people who want less motion. */
const wantsMotion = () =>
  !matchMedia('(prefers-reduced-motion: reduce)').matches

const newSeed = () => Math.floor(Math.random() * 2 ** 32)

function loadSize(): Size {
  const stored = load<unknown>(SIZE_KEY, 'small')
  return SIZES.find((size) => size === stored) ?? 'small'
}

/** Seconds as minutes, seconds and tenths, such as 1:05.3. */
function formatTime(seconds: number): string {
  const tenths = Math.floor(seconds * 10 + 1e-6)
  const minutes = Math.floor(tenths / 600)
  const rest = ((tenths % 600) / 10).toFixed(1).padStart(4, '0')
  return `${minutes}:${rest}`
}

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

const sameCell = (a: Cell, b: Cell) => a.col === b.col && a.row === b.row

interface Situation {
  isTouch: boolean
  isOffMaze: boolean
  isDeadEnd: boolean
  way: readonly Cell[]
}

function describe(
  state: GameState,
  { isTouch, isOffMaze, isDeadEnd, way }: Situation,
): string {
  const { status, bump } = state
  if (status === 'carving') {
    return isTouch
      ? 'Carving a new maze… Tap it to skip.'
      : 'Carving a new maze… Press any arrow key or click it to skip.'
  }
  if (status === 'won') return `You made it in ${formatTime(state.seconds)}!`
  if (isOffMaze) return 'You’re outside the maze!'
  if (bump?.kind === 'wall') return 'A wall is in the way.'
  if (bump?.kind === 'edge') return 'That’s the edge of the maze.'
  if (bump?.kind === 'far') {
    return isTouch
      ? 'Tap a square right next to you.'
      : 'Click a square right next to you.'
  }
  if (state.showWay) {
    return way.length > 0
      ? `The exit is ${count(way.length - 1, 'step')} away.`
      : 'No way to the exit found.'
  }
  if (isDeadEnd) return 'A dead end. Turn back!'
  if (status === 'ready') {
    return isTouch
      ? 'Swipe, or tap a square next to you, to walk to the flag.'
      : 'Walk to the flag with the arrow keys or W A S D.'
  }
  return isTouch
    ? 'Swipe further to walk further.'
    : 'Hold an arrow key to keep walking.'
}

function App() {
  const [state, dispatch] = useReducer(gameReducer, null, () =>
    startRound(loadSize(), newSeed(), loadBestTimes(), wantsMotion()),
  )
  const { size, maze, player, trail, status, carving, showWay, best } = state
  const squares = SQUARES[size]
  const boardRef = useRef<HTMLDivElement>(null)
  const isTouch = useIsTouchScreen()

  useAnimationFrame(
    (seconds) => dispatch({ type: 'tick', seconds }),
    status === 'carving' || status === 'playing' || state.held.length > 0,
  )

  useEffect(() => saveBestTimes(best), [best])
  useEffect(() => save(SIZE_KEY, size), [size])

  const isWalking = status === 'ready' || status === 'playing'
  const isOffMaze = !isOnMaze(maze, player)

  const way = useMemo(
    () =>
      showWay && isWalking && !isOffMaze
        ? shortestWay(maze, player, { col: squares - 1, row: squares - 1 })
        : [],
    [showWay, isWalking, isOffMaze, maze, player, squares],
  )

  // The openings next to you that lead somewhere new.
  const openings = useMemo(() => {
    if (!isWalking || isOffMaze) return []
    return unvisitedNeighbors(player, trail, squares)
      .map((cell) => directionTo(player, cell))
      .filter(
        (direction): direction is Direction =>
          direction !== undefined && canStep(maze, player, direction),
      )
  }, [isWalking, isOffMaze, player, trail, squares, maze])

  const isDeadEnd =
    isWalking &&
    !isOffMaze &&
    !sameCell(player, START) &&
    DIRECTIONS.filter((direction) => canStep(maze, player, direction))
      .length === 1

  const readout = describe(state, { isTouch, isOffMaze, isDeadEnd, way })

  // Buttons keep the focus after a click, and Space would press them again.
  const focusBoard = () => boardRef.current?.focus({ preventScroll: true })
  useEffect(() => focusBoard(), [])

  const newRound = useCallback(
    (next: Size) =>
      dispatch({
        type: 'new',
        size: next,
        seed: newSeed(),
        animate: wantsMotion(),
      }),
    [],
  )
  const step = useCallback(
    (direction: Direction) => dispatch({ type: 'step', direction }),
    [],
  )
  const walkTo = useCallback(
    (cell: Cell) => dispatch({ type: 'walkTo', cell }),
    [],
  )
  const skip = useCallback(() => dispatch({ type: 'skip' }), [])

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const target = event.target instanceof Element ? event.target : null
      if (target?.closest('input, select, textarea, [contenteditable]')) return
      // Space and Enter belong to a button or link that has the focus.
      const isOnControl = target?.closest('button, a, summary') != null

      const direction = DIRECTION_KEYS[event.code]
      const isSkipKey = ['Space', 'Enter', 'Escape'].includes(event.code)
      if (direction) {
        // Holding a key walks on by itself, at its own pace.
        if (!event.repeat) dispatch({ type: 'press', direction })
      } else if (status === 'carving' && isSkipKey && !isOnControl) {
        dispatch({ type: 'skip' })
      } else if (status === 'won' && event.code === 'Enter' && !isOnControl) {
        newRound(size)
      } else {
        return
      }
      event.preventDefault()
    }

    function handleKeyUp(event: KeyboardEvent) {
      const direction = DIRECTION_KEYS[event.code]
      if (direction) dispatch({ type: 'release', direction })
    }

    const releaseAll = () => dispatch({ type: 'releaseAll' })

    addEventListener('keydown', handleKeyDown)
    addEventListener('keyup', handleKeyUp)
    addEventListener('blur', releaseAll)
    return () => {
      removeEventListener('keydown', handleKeyDown)
      removeEventListener('keyup', handleKeyUp)
      removeEventListener('blur', releaseAll)
    }
  }, [status, size, newRound])

  const bestTime = best[size]

  return (
    <main className="game maze">
      <header className="game-top">
        <h1>Maze</h1>
        <dl className="stats">
          <div className="stat stat-time">
            <dt>Time</dt>
            <dd>{formatTime(state.seconds)}</dd>
          </div>
          <div className="stat">
            <dt>Steps</dt>
            <dd>{state.steps}</dd>
          </div>
          <div className="stat stat-time">
            <dt>Best</dt>
            <dd>{bestTime === null ? '–' : formatTime(bestTime)}</dd>
          </div>
        </dl>
      </header>

      <Board
        squares={squares}
        maze={maze}
        carving={carving}
        player={player}
        trail={trail}
        way={way}
        openings={openings}
        bump={state.bump}
        isOver={status === 'won'}
        readout={readout}
        onStep={step}
        onWalkTo={walkTo}
        onSkip={skip}
        boardRef={boardRef}
      >
        {status === 'won' && (
          <div className="result" role="status">
            <h2>You made it!</h2>
            <p>{count(state.steps, 'step')}</p>
            <p className="result-score">
              {formatTime(state.seconds)}
              {state.isRecord && <span className="record">New best</span>}
            </p>
            {state.helped && (
              <p className="result-note">
                You used Show way, so this time doesn’t count for Best.
              </p>
            )}
            <button
              type="button"
              className="primary"
              onClick={() => {
                newRound(size)
                focusBoard()
              }}
            >
              New maze
            </button>
          </div>
        )}
      </Board>

      <div className="controls">
        <fieldset className="segmented">
          <legend>Size</legend>
          {SIZES.map((each) => (
            <label key={each}>
              <input
                type="radio"
                name="size"
                checked={each === size}
                onChange={() => newRound(each)}
                // After a click, the arrow keys go to the maze. Without one,
                // they're choosing a size, so they stay here.
                onClick={(event) => event.detail > 0 && focusBoard()}
              />
              <span>{SIZE_NAMES[each]}</span>
            </label>
          ))}
        </fieldset>
        <div className="actions">
          <button
            type="button"
            className="way-button"
            aria-pressed={showWay}
            disabled={!isWalking}
            onClick={() => {
              dispatch({ type: 'toggleWay' })
              focusBoard()
            }}
          >
            Show way
          </button>
          <button
            type="button"
            onClick={() => {
              newRound(size)
              focusBoard()
            }}
          >
            New maze
          </button>
        </div>
      </div>
    </main>
  )
}

export default App
