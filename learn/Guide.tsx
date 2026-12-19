import { draw } from '../src/testBoards.ts'
import * as game from './game.ts'
import { steps } from './steps.ts'
import type { Check } from './steps.ts'

function runCheck(check: Check) {
  let got: string
  try {
    got = check.run()
  } catch (error) {
    got = String(error)
  }
  return { ...check, got, passed: got === check.expected }
}

// Saving a step reloads the page, so running the checks once is enough.
const results = steps.map((step) => ({
  ...step,
  checks: step.checks(game).map(runCheck),
}))
const firstUnfinished = results.findIndex((step) =>
  step.checks.some((check) => !check.passed),
)
const finishedCount = firstUnfinished === -1 ? steps.length : firstUnfinished

/** Shows the step to work on now, and what the previous one added. */
export function Guide() {
  const finished = results[finishedCount - 1]
  const current = results[finishedCount]
  const failed = current?.checks.find((check) => !check.passed)

  return (
    <aside className="guide">
      <div className="progress" aria-hidden="true">
        {steps.map((step, index) => (
          <span
            key={step.name}
            className={index < finishedCount ? 'is-done' : undefined}
          />
        ))}
      </div>
      <p className="progress-text">
        {finishedCount} of {steps.length} steps done
      </p>

      {finished && (
        <div className="finished">
          <p>
            <strong>
              <code>{finished.name}</code> works!
            </strong>{' '}
            {finished.tryIt}
          </p>
        </div>
      )}

      {current ? (
        <>
          <h2>
            Step {finishedCount + 1}: <code>{current.name}</code>
          </h2>
          <p>{current.goal}</p>
          <p>
            Open <code className="file">learn/{current.file}</code>. It explains
            what to do. Write the function, then save.
          </p>

          <h3>Checks</h3>
          <ul className="checks">
            {current.checks.map((check, index) => (
              <li key={index} className={check.passed ? 'passed' : 'failed'}>
                <span className="mark">{check.passed ? 'Pass' : 'Fail'}</span>
                <code>{check.call}</code>
                {check === failed && (
                  <dl>
                    {check.board && (
                      <div>
                        <dt>board (row 0 is the bottom row)</dt>
                        <dd>{draw(check.board)}</dd>
                      </div>
                    )}
                    <div>
                      <dt>should be</dt>
                      <dd>{check.expected}</dd>
                    </div>
                    <div>
                      <dt>your result</dt>
                      <dd>{check.got}</dd>
                    </div>
                  </dl>
                )}
              </li>
            ))}
          </ul>

          <details>
            <summary>Show a hint</summary>
            <p>{current.hint}</p>
          </details>
        </>
      ) : (
        <>
          <h2>You built SameGame</h2>
          <p>
            The rules of this game now run on your code. Can you clear the whole
            board for the 1,000 point bonus?
          </p>
        </>
      )}
    </aside>
  )
}
