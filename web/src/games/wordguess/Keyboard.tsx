import type { MouseEvent } from 'react'
import { letterState } from './game.ts'
import { ALPHABET } from './types.ts'

/** Clicks and taps leave the focus where it is. */
const keepFocus = (event: MouseEvent) => event.preventDefault()

const said = { right: 'in the word', wrong: 'not in the word' }

interface KeyboardProps {
  word: string
  guessed: readonly string[]
  isPlaying: boolean
  onGuess: (letter: string) => void
}

/** A key for every letter. Typing the letters does the same. */
export function Keyboard({ word, guessed, isPlaying, onGuess }: KeyboardProps) {
  return (
    <div className="keyboard" role="group" aria-label="Letters">
      {[...ALPHABET].map((letter) => {
        const state = letterState(word, guessed, letter)
        const isUsed = state === 'right' || state === 'wrong'
        return (
          <button
            key={letter}
            type="button"
            className={isUsed ? `key is-${state}` : 'key'}
            aria-label={isUsed ? `${letter}, ${said[state]}` : letter}
            aria-keyshortcuts={letter}
            disabled={!isPlaying || isUsed}
            onMouseDown={keepFocus}
            onClick={() => onGuess(letter)}
          >
            {letter}
          </button>
        )
      })}
    </div>
  )
}
