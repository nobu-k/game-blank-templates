import type { Progress } from './progress.ts'

interface GuideProps {
  id: string
  progress: Progress
}

/** Shows the step to work on now, and what the previous one added. */
export function Guide({ id, progress }: GuideProps) {
  const { steps, finished: finishedCount } = progress
  const finished = steps[finishedCount - 1]
  const current = steps[finishedCount]
  const failed = current?.checks.find((check) => !check.passed)

  return (
    <aside className="guide">
      <div
        className="progress"
        style={{ gridTemplateColumns: `repeat(${steps.length}, 1fr)` }}
        aria-hidden="true"
      >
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
            Open{' '}
            <code className="file">
              learn/{id}/{current.file}
            </code>
            . It explains what to do. Write the function, then save.
          </p>

          <h3>Checks</h3>
          <ul className="checks">
            {current.checks.map((check, index) => (
              <li key={index} className={check.passed ? 'passed' : 'failed'}>
                <span className="mark">{check.passed ? 'Pass' : 'Fail'}</span>
                <code>{check.call}</code>
                {check === failed && (
                  <dl>
                    {check.context?.map(({ label, text }) => (
                      <div key={label}>
                        <dt>{label}</dt>
                        <dd>{text}</dd>
                      </div>
                    ))}
                    <div>
                      <dt>should be</dt>
                      <dd>{check.expected}</dd>
                    </div>
                    <div>
                      <dt>your result</dt>
                      <dd>
                        {check.got}
                        {check.got === 'undefined' && (
                          <span className="forgot-return">
                            Did the function forget to <code>return</code>{' '}
                            its result, or read something that isn't there?
                          </span>
                        )}
                      </dd>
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
          <h2>You built it!</h2>
          <p>
            The rules of this game now run on your code. Go back to all games
            and pick the next one.
          </p>
        </>
      )}
    </aside>
  )
}
