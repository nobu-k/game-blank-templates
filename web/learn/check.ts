/** The pieces every game's steps.ts is made of. */

export interface Check {
  /** The call to show to the learner, such as `tileAt(board, { col: 1, row: 0 })`. */
  call: string
  /** What the call is about, such as a drawing of the board it gets. */
  context?: { label: string; text: string }[]
  expected: string
  /** Makes the call and describes the result in the same way as `expected`. */
  run: () => string
}

export interface Step<Game> {
  /** The function the learner writes, as named in src/games/<game>/game.ts. */
  name: keyof Game & string
  /** The file to open, in the game's folder in learn/. */
  file: string
  /** What to do, in one sentence. */
  goal: string
  hint: string
  /** What is new in the game once this step works. */
  tryIt: string
  checks: (game: Game) => Check[]
}

/** A check that calls `run` and compares `describe(result)` with `expected`. */
export function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  context?: Check['context'],
): Check {
  return {
    call,
    context,
    expected,
    run: () => {
      const result = run()
      if (result === undefined) return 'undefined'
      if (result === null) return 'null'
      return describe(result)
    },
  }
}
