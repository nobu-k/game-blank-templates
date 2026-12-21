import type { Entry, Streak } from '../../src/games/wordguess/types.ts'
import { check } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/wordguess/game.ts')

/** A string as it is written in the code, such as 'CAT'. */
const quote = (value: unknown) =>
  typeof value === 'string' ? `'${value}'` : String(value)

/** A list as it is written in the code, such as ['A', 'B']. */
const describeList = (list: unknown) =>
  Array.isArray(list) ? `[${list.map(quote).join(', ')}]` : String(list)

const describeEntry = (entry: Entry) =>
  typeof entry === 'object' && entry !== null
    ? `{ word: ${quote(entry.word)}, category: ${quote(entry.category)} }`
    : String(entry)

const describeStreak = (streak: Streak) =>
  typeof streak === 'object' && streak !== null
    ? `{ current: ${streak.current}, best: ${streak.best} }`
    : String(streak)

const someWords: Entry[] = [
  { word: 'CAT', category: 'Animals' },
  { word: 'APPLE', category: 'Food' },
  { word: 'PARK', category: 'Places' },
  { word: 'KITE', category: 'Toys' },
]

const wordsContext = [
  {
    label: 'words',
    text: someWords
      .map(({ word, category }, index) => `${index}  ${word} (${category})`)
      .join('\n'),
  },
]

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'maskedWord',
    file: 'step01-maskedWord.ts',
    goal: 'Show the letters that were guessed, and a blank for every other letter of the word.',
    hint: "Start with let shown = ''. Then for (const letter of word), add the letter to shown if guessed.includes(letter), and BLANK if not. Return shown after the loop.",
    tryIt:
      'Click letters under the board: the ones in the word show up on its tiles, in every place they are. The line under the board says yes to every letter, even wrong ones. You’ll fix that in step 3.',
    checks: ({ maskedWord }) => {
      const mask = (word: string, guessed: string[], expected: string) =>
        check(
          `maskedWord('${word}', ${describeList(guessed)})`,
          () => maskedWord(word, [...guessed]),
          quote(expected),
          quote,
        )
      return [
        mask('BANANA', [], '______'),
        mask('BANANA', ['A'], '_A_A_A'),
        mask('PUPPY', ['P', 'E', 'Y'], 'P_PPY'),
        mask('CAT', ['T', 'C', 'A'], 'CAT'),
      ]
    },
  },
  {
    name: 'letterForKey',
    file: 'step02-letterForKey.ts',
    goal: 'Turn the name of a key into a capital letter, or null if it isn’t a letter key.',
    hint: 'Put key.toUpperCase() in a variable, letter. If key.length === 1 && ALPHABET.includes(letter), return letter. Otherwise, return null.',
    tryIt:
      'Type letters on your keyboard: they work like clicking the keys under the board.',
    checks: ({ letterForKey }) =>
      (
        [
          ['a', 'A'],
          ['Q', 'Q'],
          ['Enter', null],
          ['7', null],
        ] as const
      ).map(([key, expected]) =>
        check(
          `letterForKey('${key}')`,
          () => letterForKey(key),
          quote(expected),
          quote,
        ),
      ),
  },
  {
    name: 'isMiss',
    file: 'step03-isMiss.ts',
    goal: 'Find out whether a letter is not in the word.',
    hint: 'word.includes(letter) is true when the letter is in the word. You want the opposite: put ! in front of it.',
    tryIt:
      'Guess a letter that isn’t in the word: the line under the board says so, and the letter is listed beside the balloons. No balloon pops yet.',
    checks: ({ isMiss }) =>
      (
        [
          ['CAT', 'B', true],
          ['CAT', 'A', false],
          ['BANANA', 'N', false],
        ] as const
      ).map(([word, letter, expected]) =>
        check(
          `isMiss('${word}', '${letter}')`,
          () => isMiss(word, letter),
          String(expected),
        ),
      ),
  },
  {
    name: 'missesLeft',
    file: 'step04-missesLeft.ts',
    goal: 'Count the balloons left: one less for every wrong letter.',
    hint: 'Start with let left = chances. Loop with for (const letter of guessed), and take 1 off left when isMiss(word, letter). Return left after the loop.',
    tryIt:
      'Guess wrong letters: a balloon pops for each one. Lose them all, and the game shows the word. Now press a wrong letter twice: two balloons pop! You’ll fix that next.',
    checks: ({ missesLeft }) => {
      const count = (
        word: string,
        guessed: string[],
        chances: number,
        expected: number,
      ) =>
        check(
          `missesLeft('${word}', ${describeList(guessed)}, ${chances})`,
          () => missesLeft(word, [...guessed], chances),
          String(expected),
        )
      return [
        count('CAT', [], 7, 7),
        count('CAT', ['A', 'B'], 7, 6),
        count('CAT', ['X', 'C', 'Y', 'Z'], 7, 4),
        count('BANANA', ['A', 'N', 'B'], 7, 7),
        count('CAT', ['B', 'D', 'E'], 3, 0),
      ]
    },
  },
  {
    name: 'addGuess',
    file: 'step05-addGuess.ts',
    goal: 'Add the letter to the guessed letters, unless it is there already.',
    hint: 'Check guessed.includes(letter) first. If it’s true, return guessed. If not, return [...guessed, letter].',
    tryIt:
      'Press a letter you tried before: the line under the board says so, and no balloon pops.',
    checks: ({ addGuess }) => {
      const add = (guessed: string[], letter: string, expected: string[]) =>
        check(
          `addGuess(${describeList(guessed)}, '${letter}')`,
          () => addGuess([...guessed], letter),
          describeList(expected),
          describeList,
        )
      return [
        add([], 'A', ['A']),
        add(['A', 'B'], 'C', ['A', 'B', 'C']),
        add(['A', 'B'], 'A', ['A', 'B']),
        add(['A', 'B'], 'B', ['A', 'B']),
        check(
          "guessed after addGuess(guessed, 'C'), where guessed is ['A', 'B']",
          () => {
            const guessed = ['A', 'B']
            addGuess(guessed, 'C')
            return guessed
          },
          describeList(['A', 'B']),
          describeList,
        ),
      ]
    },
  },
  {
    name: 'letterState',
    file: 'step06-letterState.ts',
    goal: "Tell a key whether its letter is 'unused', 'right' or 'wrong'.",
    hint: "First return 'unused' if !guessed.includes(letter). After that, the letter was guessed: return 'wrong' if isMiss(word, letter), and 'right' if not.",
    tryIt:
      'Guess some letters: their keys turn green or get crossed out, and you can’t press them again.',
    checks: ({ letterState }) =>
      (
        [
          ['A', 'right'],
          ['B', 'wrong'],
          ['T', 'unused'],
          ['Z', 'unused'],
        ] as const
      ).map(([letter, expected]) =>
        check(
          `letterState('CAT', ['A', 'B'], '${letter}')`,
          () => letterState('CAT', ['A', 'B'], letter),
          quote(expected),
          quote,
        ),
      ),
  },
  {
    name: 'isWon',
    file: 'step07-isWon.ts',
    goal: 'Find out whether every letter of the word has been guessed.',
    hint: 'maskedWord(word, guessed) has no BLANK in it once every letter is found. Strings have includes, so you can check with !shown.includes(BLANK).',
    tryIt:
      'Find every letter of the word: you win! Then press Next word, or Enter. It’s BANANA again, every time. You’ll fix that next.',
    checks: ({ isWon }) => {
      const won = (word: string, guessed: string[], expected: boolean) =>
        check(
          `isWon('${word}', ${describeList(guessed)})`,
          () => isWon(word, [...guessed]),
          String(expected),
        )
      return [
        won('CAT', ['C', 'A', 'T'], true),
        won('CAT', ['T', 'X', 'A', 'C'], true),
        won('CAT', ['C', 'A'], false),
        won('BANANA', ['N', 'A', 'B'], true),
        won('CAT', [], false),
      ]
    },
  },
  {
    name: 'pickWord',
    file: 'step08-pickWord.ts',
    goal: 'Pick a random word, with its clue, from the list.',
    hint: 'Math.floor(random() * words.length) is a whole number from 0 up to, but not including, words.length. Use it as the position: words[position].',
    tryIt:
      'Press New word a few times: a different word every time, and the clue tells you what kind of thing it is.',
    checks: ({ pickWord }) =>
      (
        [
          ['() => 0', () => 0, 0],
          ['() => 0.5', () => 0.5, 2],
          ['() => 0.3', () => 0.3, 1],
          ['() => 0.99', () => 0.99, 3],
        ] as const
      ).map(([call, random, expected]) =>
        check(
          `pickWord(words, ${call})`,
          () => pickWord([...someWords], random),
          describeEntry(someWords[expected]),
          describeEntry,
          wordsContext,
        ),
      ),
  },
  {
    name: 'streakAfter',
    file: 'step09-streakAfter.ts',
    goal: 'Count the wins in a row, and keep the longest run as the best.',
    hint: 'const current = won ? streak.current + 1 : 0 picks one of two values. Then return { current, best: … }, with Math.max for the best.',
    tryIt:
      'Win a few words in a row: Streak goes up, and Best keeps your longest run, even after a reload. Lose, or ask for a new word halfway, and Streak starts again from 0.',
    checks: ({ streakAfter }) => {
      const after = (streak: Streak, won: boolean, expected: Streak) =>
        check(
          `streakAfter(${describeStreak(streak)}, ${won})`,
          () => streakAfter({ ...streak }, won),
          describeStreak(expected),
          describeStreak,
        )
      return [
        after({ current: 2, best: 5 }, true, { current: 3, best: 5 }),
        after({ current: 5, best: 5 }, true, { current: 6, best: 6 }),
        after({ current: 3, best: 5 }, false, { current: 0, best: 5 }),
        after({ current: 0, best: 0 }, true, { current: 1, best: 1 }),
        check(
          'streak after streakAfter(streak, true), where streak is { current: 2, best: 5 }',
          () => {
            const streak = { current: 2, best: 5 }
            streakAfter(streak, true)
            return streak
          },
          describeStreak({ current: 2, best: 5 }),
          describeStreak,
        ),
      ]
    },
  },
]
