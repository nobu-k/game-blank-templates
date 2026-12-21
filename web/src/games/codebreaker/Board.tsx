import type { CSSProperties, ReactNode } from 'react'
import { isComplete } from './game.ts'
import { Peg } from './Peg.tsx'
import { describeCode } from './pegs.ts'
import { CODE_LENGTH, MAX_GUESSES } from './types.ts'
import type { Answer, Code, Status, Turn } from './types.ts'

const slots = Array.from({ length: CODE_LENGTH }, (_, index) => index)

/** A count the page can draw: a whole number from 0 to CODE_LENGTH. */
function markerCount(value: unknown): number {
  return typeof value === 'number' && Number.isFinite(value)
    ? Math.max(0, Math.min(Math.floor(value), CODE_LENGTH))
    : 0
}

const guesses = (amount: number) =>
  amount === 1 ? '1 guess' : `${amount} guesses`

/** A dot for the right place, a ring for the wrong place. */
export function Marker({ kind }: { kind: 'right' | 'wrong' | 'none' }) {
  return <span className={`marker marker-${kind}`} aria-hidden="true" />
}

function Markers({ answer }: { answer?: Answer }) {
  const right = markerCount(answer?.rightPlace)
  const wrong = Math.min(markerCount(answer?.wrongPlace), CODE_LENGTH - right)
  return (
    <span className="markers">
      {slots.map((index) => (
        <Marker
          key={index}
          kind={
            index < right ? 'right' : index < right + wrong ? 'wrong' : 'none'
          }
        />
      ))}
    </span>
  )
}

function describeAnswer(answer: Answer): string {
  const right = markerCount(answer.rightPlace)
  const wrong = markerCount(answer.wrongPlace)
  if (right + wrong === 0) return 'none of these colors is in the code'
  return `${right} in the right place, ${wrong} in the wrong place`
}

/** The line under the board: what just happened, or what to do next. */
function Readout({
  history,
  guess,
  status,
}: Pick<BoardProps, 'history' | 'guess' | 'status'>) {
  const last = history.at(-1)
  if (status === 'won') return <>Cracked in {guesses(history.length)}!</>
  if (status === 'lost') return <>Out of guesses. That was the code.</>
  if (status === 'gaveUp') return <>That was the code. Try another one!</>

  if (guess.length > 0) {
    const names = describeCode(guess)
    const picked = names[0].toUpperCase() + names.slice(1)
    if (isComplete(guess)) return <>{picked}: press Check.</>
    const left = CODE_LENGTH - guess.length
    return left > 0 ? (
      <>
        {picked}: {left} more to pick.
      </>
    ) : (
      <>{picked}.</>
    )
  }
  if (!last) return <>Pick {CODE_LENGTH} colors, then press Check.</>

  const right = markerCount(last.answer.rightPlace)
  const wrong = markerCount(last.answer.wrongPlace)
  if (right + wrong === 0) {
    return <>Guess {history.length}: none of these colors is in the code.</>
  }
  return (
    <>
      Guess {history.length}: <Marker kind="right" /> {right} right place,{' '}
      <Marker kind="wrong" /> {wrong} wrong place
    </>
  )
}

interface BoardProps {
  code: Code
  history: readonly Turn[]
  /** The pegs picked for the next guess. */
  guess: Code
  status: Status
  /** Changes with every new game, so its rows start afresh. */
  round: number
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  code,
  history,
  guess,
  status,
  round,
  children,
}: BoardProps) {
  const isRevealed = status !== 'playing'

  return (
    <div className="play-area">
      <div className="board-frame">
        <div className="board">
          <div
            key={`secret-${round}`}
            className={isRevealed ? 'secret is-revealed' : 'secret'}
            role="img"
            aria-label={
              isRevealed ? `The code: ${describeCode(code)}` : 'The hidden code'
            }
          >
            <svg className="lock" viewBox="0 0 24 24" aria-hidden="true">
              <path
                d={
                  isRevealed
                    ? 'M8 11V7.5a4 4 0 0 1 7.6-1.7'
                    : 'M8 11V7.5a4 4 0 0 1 8 0V11'
                }
              />
              <rect x="5.5" y="11" width="13" height="9" rx="2" />
            </svg>
            {slots.map((index) => (
              <span
                key={index}
                className="slot"
                style={{ '--i': index } as CSSProperties}
              >
                {isRevealed && code[index] !== undefined ? (
                  <Peg color={code[index]} />
                ) : (
                  <span className="cover">?</span>
                )}
              </span>
            ))}
            <span className="secret-end" />
          </div>

          <ol key={`rows-${round}`} className="rows">
            {Array.from({ length: MAX_GUESSES }, (_, row) => {
              const turn = history[row]
              const isCurrent = status === 'playing' && row === history.length
              const pegs = turn ? turn.guess : isCurrent ? guess : []
              const classes = ['row']
              if (isCurrent) classes.push('is-current')
              return (
                <li key={row} className={classes.join(' ')}>
                  <span className="row-number" aria-hidden="true">
                    {row + 1}
                  </span>
                  {slots.map((index) => (
                    <span
                      key={index}
                      className={
                        isCurrent && index === guess.length
                          ? 'hole is-next'
                          : 'hole'
                      }
                    >
                      {pegs[index] !== undefined && (
                        <Peg key={pegs[index]} color={pegs[index]} />
                      )}
                    </span>
                  ))}
                  <Markers answer={turn?.answer} />
                  {turn && (
                    <span className="visually-hidden">
                      Guess {row + 1}: {describeCode(turn.guess)}.{' '}
                      {describeAnswer(turn.answer)}.
                    </span>
                  )}
                </li>
              )
            })}
          </ol>
        </div>
        {children}
      </div>
      <p className="readout" role="status">
        <Readout history={history} guess={guess} status={status} />
      </p>
    </div>
  )
}
