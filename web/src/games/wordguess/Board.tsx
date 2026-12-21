import type { CSSProperties, ReactNode } from 'react'
import { Balloons } from './Balloons.tsx'
import { isMiss, maskedWord } from './game.ts'
import { BLANK } from './types.ts'
import type { Entry, News, Status } from './types.ts'

const balloons = (amount: number) =>
  amount === 1 ? '1 balloon' : `${amount} balloons`

/** The line under the board: what just happened, or what to do next. */
function readout(news: News, status: Status, word: string, left: number) {
  if (status === 'won') return `You found ${word} with ${balloons(left)} left!`
  if (status === 'lost') return `Out of balloons. The word was ${word}.`
  switch (news.kind) {
    case 'start':
      return 'Guess the word, one letter at a time.'
    case 'skipped':
      return 'A new word, and your streak starts again.'
    case 'right':
      return `Yes, ${news.letter} is in the word!`
    case 'wrong':
      return `No ${news.letter} in this word.`
    case 'again':
      return `You tried ${news.letter} already.`
  }
}

interface BoardProps {
  entry: Entry
  guessed: readonly string[]
  status: Status
  /** Balloons left, from 0 to CHANCES. */
  left: number
  news: News
  /** Changes with every new game, so its pictures start afresh. */
  round: number
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  entry,
  guessed,
  status,
  left,
  news,
  round,
  children,
}: BoardProps) {
  const { word, category } = entry
  const shown = [...maskedWord(word, guessed)]
  const misses = guessed.filter((letter) => isMiss(word, letter))
  const spoken = shown
    .map((letter) => (letter === BLANK ? 'blank' : letter))
    .join(', ')

  return (
    <div className="play-area">
      <div className="board-frame">
        <div className="board">
          <p className="clue">
            Clue: <strong>{category}</strong>
          </p>
          <Balloons key={round} left={left} status={status} />
          <p
            key={`word-${round}`}
            className="word"
            style={{ '--letters': Math.max(shown.length, 4) } as CSSProperties}
            role="img"
            aria-label={`The word, ${shown.length} letters: ${spoken}`}
          >
            {shown.map((letter, index) => {
              const isHidden = letter === BLANK
              const isRevealed = isHidden && status === 'lost'
              const classes = ['tile']
              if (isHidden && !isRevealed) classes.push('is-blank')
              if (isRevealed) classes.push('is-revealed')
              const text = isRevealed ? word[index] : isHidden ? '' : letter
              return (
                <span key={index} className={classes.join(' ')}>
                  {text && <span key={text}>{text}</span>}
                </span>
              )
            })}
          </p>
          <p className="misses">
            <span className="misses-label">Not in the word:</span>{' '}
            {misses.length === 0 ? (
              <span className="misses-none">none yet</span>
            ) : (
              misses.map((letter, index) => (
                <span key={index} className="miss">
                  {letter}
                </span>
              ))
            )}
          </p>
        </div>
        {children}
      </div>
      <p className="readout" role="status">
        {readout(news, status, word, left)}
      </p>
    </div>
  )
}
