import { useEffect, useState } from 'react'
import type { CSSProperties } from 'react'
import type { Feedback } from './feedback.ts'
import { LessonChips } from './lessons/LessonChips.tsx'
import { openAllLessons } from './lessons/store.ts'
import { lessonsForStep } from './lessons/uses.ts'
import { checkedAt, markTold, newsFor } from './progress.ts'
import type { Progress, StepResult } from './progress.ts'

interface GuideProps {
  id: string
  progress: Progress
}

/** Shows the step to work on now, what the last save changed, and the checks. */
export function Guide({ id, progress }: GuideProps) {
  const { steps, finished: finishedCount } = progress
  // What the save that reloaded the page changed. Shown until the next visit.
  const [news] = useState(() => newsFor(id))
  useEffect(() => markTold(id), [id])

  const finished = steps[finishedCount - 1]
  const current = steps[finishedCount]
  const failed = current?.checks.find((check) => !check.passed)
  const passedCount = current?.checks.filter((check) => check.passed).length ?? 0
  const isNew = (index: number) =>
    news?.kind === 'passed' && index >= news.from && index < news.to

  return (
    <aside className="guide">
      {news && <Toast news={news} steps={steps} current={current} />}
      <div
        className="progress"
        style={{ gridTemplateColumns: `repeat(${steps.length}, 1fr)` }}
        aria-hidden="true"
      >
        {steps.map((step, index) => (
          <span
            key={step.name}
            className={
              isNew(index) ? 'is-done is-new' : index < finishedCount ? 'is-done' : undefined
            }
            style={{ '--order': index - (news?.kind === 'passed' ? news.from : 0) } as CSSProperties}
          />
        ))}
      </div>
      <p className="progress-text">
        {finishedCount} of {steps.length} steps done
      </p>

      {news?.kind === 'passed' ? (
        <Celebration news={news} steps={steps} />
      ) : (
        <>
          {news && <Note news={news} id={id} steps={steps} current={current} />}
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
        </>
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

          <LessonChips lessons={lessonsForStep(id, current)} />

          <h3>Checks</h3>
          <div className="status">
            <p>
              <strong>
                {passedCount} of {current.checks.length}
              </strong>{' '}
              pass. The step is done when they all do.
            </p>
            <div
              className="status-bar"
              style={{ gridTemplateColumns: `repeat(${current.checks.length}, 1fr)` }}
              aria-hidden="true"
            >
              {current.checks.map((check, index) => (
                <span key={index} className={check.passed ? 'is-pass' : 'is-fail'} />
              ))}
            </div>
            <p className="status-time">Checked your code at {timeOf(checkedAt)}</p>
          </div>
          <ul className="checks">
            {current.checks.map((check, index) => (
              <li key={index} className={check.passed ? 'passed' : 'failed'}>
                <span
                  className="mark"
                  role="img"
                  aria-label={check.passed ? 'Pass' : 'Fail'}
                >
                  {check.passed ? '✓' : '✗'}
                </span>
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

      <p className="all-lessons">
        <button type="button" className="link" onClick={openAllLessons}>
          Quizzes on the basics
        </button>{' '}
        — map, filter, loops and more
      </p>
    </aside>
  )
}

const timeOf = (date: Date) =>
  date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })

/** The names of steps, written as a list: a, b and c. */
function names(steps: StepResult[]) {
  return steps.map((step, index) => (
    <span key={step.name}>
      {index > 0 && (index === steps.length - 1 ? ' and ' : ', ')}
      <code>{step.name}</code>
    </span>
  ))
}

type Passed = Extract<Feedback, { kind: 'passed' }>

/** The big, happy box when the last save made a step pass. */
function Celebration({ news, steps }: { news: Passed; steps: StepResult[] }) {
  const passed = steps.slice(news.from, news.to)
  const last = passed[passed.length - 1]
  const isAll = news.to === steps.length

  return (
    <div className="celebration">
      <span className="confetti" aria-hidden="true">
        {Array.from({ length: 16 }, (_, index) => (
          <i key={index} style={{ '--i': index } as CSSProperties} />
        ))}
      </span>
      <p className="celebration-title">
        <span className="celebration-mark" aria-hidden="true">
          ✓
        </span>
        {isAll
          ? 'You built the whole game!'
          : passed.length === 1
            ? `Step ${news.from + 1} passed!`
            : `Steps ${news.from + 1} to ${news.to} passed!`}
      </p>
      <p>
        Your {names(passed)} {passed.length === 1 ? 'works' : 'work'}. Every
        check passes.
      </p>
      <p>
        <strong>Try it in the game:</strong> {last.tryIt}
      </p>
      {!isAll && <p className="celebration-next">Then go on with step {news.to + 1} below.</p>}
    </div>
  )
}

interface NewsProps {
  news: Feedback
  steps: StepResult[]
  /** The step to work on now. */
  current: StepResult | undefined
}

/** A line about what the last save changed, when no step passed. */
function Note({ news, id, steps, current }: NewsProps & { id: string }) {
  if (news.kind === 'passed') return null
  if (news.kind === 'broke') {
    const step = steps[news.to]
    return (
      <div className="note is-bad">
        <p>
          <strong>Step {news.to + 1} stopped passing.</strong> It passed before
          your last save. Have a look at what changed in{' '}
          <code className="file">
            learn/{id}/{step.file}
          </code>
          .
        </p>
      </div>
    )
  }
  const checks = current?.checks.length ?? 0
  if (news.kind === 'closer') {
    return (
      <div className="note is-good">
        <p>
          <strong>Closer!</strong> {news.passed} of {checks} checks pass now, up
          from {news.before}.
        </p>
      </div>
    )
  }
  if (news.kind === 'further') {
    return (
      <div className="note is-warn">
        <p>
          <strong>
            {news.passed} of {checks} checks pass now, down from {news.before}.
          </strong>{' '}
          Something in your last change made a check fail.
        </p>
      </div>
    )
  }
  return (
    <div className="note">
      {news.changed ? (
        <p>
          <strong>Checked your new code.</strong> Your function gives different
          results now, but not the right ones yet.
        </p>
      ) : (
        <p>
          <strong>Checked again:</strong> the same results as before. Is your
          change saved in{' '}
          <code className="file">
            learn/{id}/{current?.file}
          </code>
          ?
        </p>
      )}
    </div>
  )
}

/** A short message over the game, so that it can't be missed. */
function Toast({ news, steps, current }: NewsProps) {
  const [isShown, setIsShown] = useState(true)

  useEffect(() => {
    const timer = setTimeout(() => setIsShown(false), news.kind === 'passed' ? 8000 : 5000)
    return () => clearTimeout(timer)
  }, [news])

  if (!isShown) return null
  const checks = current?.checks.length ?? 0
  const [tone, text] = (() => {
    switch (news.kind) {
      case 'passed':
        return news.to === steps.length
          ? ['good', 'You built the whole game!']
          : news.to - news.from === 1
            ? ['good', `Step ${news.from + 1} passed!`]
            : ['good', `Steps ${news.from + 1} to ${news.to} passed!`]
      case 'broke':
        return ['bad', `Step ${news.to + 1} stopped passing`]
      case 'closer':
        return ['good', `Closer: ${news.passed} of ${checks} checks pass`]
      case 'further':
        return ['warn', `${news.passed} of ${checks} checks pass now`]
      case 'same':
        return ['neutral', `Checked: ${news.passed} of ${checks} checks pass`]
    }
  })()

  return (
    <div className={`toast is-${tone}`} role="status">
      <button
        type="button"
        className="toast-text"
        onClick={() =>
          document.querySelector('aside.guide')?.scrollIntoView({ behavior: 'smooth' })
        }
      >
        <span className="toast-mark" aria-hidden="true">
          {tone === 'good' ? '✓' : tone === 'neutral' ? '↻' : '!'}
        </span>
        {text}
      </button>
      <button
        type="button"
        className="toast-close"
        aria-label="Close"
        onClick={() => setIsShown(false)}
      >
        ✕
      </button>
    </div>
  )
}
