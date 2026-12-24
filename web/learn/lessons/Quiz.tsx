import { useEffect, useState } from 'react'
import type { Question } from './lessons.ts'
import { Prose } from './Prose.tsx'
import { CRASH } from './run.ts'

interface QuizProps {
  questions: Question[]
  /** Puts code in the playground and runs it. */
  onTry: (code: string) => void
  /** Called once every question has its right answer. */
  onDone: () => void
}

export function Quiz({ questions, onTry, onDone }: QuizProps) {
  const [right, setRight] = useState<ReadonlySet<number>>(new Set())
  const isDone = right.size === questions.length

  useEffect(() => {
    if (isDone) onDone()
  }, [isDone, onDone])

  return (
    <section className="quiz">
      <h3>Quiz</h3>
      <p className="muted">
        Pick an answer. Not sure? Guess, or try the code above first.
      </p>
      <ol className="questions">
        {questions.map((question, index) => (
          <QuestionView
            key={index}
            question={question}
            onTry={onTry}
            onRight={() => setRight((before) => new Set(before).add(index))}
          />
        ))}
      </ol>
      <p className="quiz-score" aria-live="polite">
        {isDone
          ? 'All right! You know this one now.'
          : `${right.size} of ${questions.length} answered`}
      </p>
    </section>
  )
}

interface QuestionViewProps {
  question: Question
  onTry: (code: string) => void
  onRight: () => void
}

function QuestionView({ question, onTry, onRight }: QuestionViewProps) {
  const [picked, setPicked] = useState<number[]>([])
  const order = mixedUp(question.choices.length, question.choices.join())
  const isRight = picked.includes(0)
  const isCode = 'code' in question

  const choose = (choice: number) => {
    setPicked((before) => [...before, choice])
    if (choice === 0) onRight()
  }

  return (
    <li className="question">
      {isCode ? (
        <>
          <p className="question-ask">What does this give?</p>
          <pre className="code">{question.code}</pre>
        </>
      ) : (
        <p className="question-ask">
          Which one gives <code>{question.target}</code>?
        </p>
      )}
      <div className={isCode ? 'choices' : 'choices is-code'}>
        {order.map((choice) => {
          const wasPicked = picked.includes(choice)
          const mark = wasPicked ? (choice === 0 ? 'is-right' : 'is-wrong') : ''
          return (
            <button
              key={choice}
              type="button"
              className={`choice ${mark}`}
              disabled={isRight || wasPicked}
              onClick={() => choose(choice)}
            >
              {wasPicked && (
                <span className="choice-mark" aria-label={choice === 0 ? 'right' : 'wrong'}>
                  {choice === 0 ? '✓' : '✗'}
                </span>
              )}
              {question.choices[choice] === CRASH ? (
                <span className="crash">it crashes with an error</span>
              ) : (
                <code>{question.choices[choice]}</code>
              )}
            </button>
          )
        })}
      </div>
      {isRight ? (
        <p className="why is-right">
          <strong>Right!</strong> <Prose text={question.why} />
        </p>
      ) : (
        picked.length > 0 && (
          <p className="why is-wrong">
            <strong>Not quite.</strong> Try another answer
            {isCode ? (
              <>
                , or{' '}
                <button type="button" className="link" onClick={() => onTry(question.code)}>
                  run this code in the playground
                </button>{' '}
                to see.
              </>
            ) : (
              '.'
            )}
          </p>
        )
      )}
    </li>
  )
}

/** The numbers 0 to count - 1 in a mixed-up order, always the same for a seed. */
function mixedUp(count: number, seed: string): number[] {
  let hash = 7
  for (const char of seed) hash = (hash * 31 + char.charCodeAt(0)) >>> 0
  const order = Array.from({ length: count }, (_, i) => i)
  for (let i = count - 1; i > 0; i--) {
    hash = (hash * 1103515245 + 12345) >>> 0
    const j = hash % (i + 1)
    ;[order[i], order[j]] = [order[j], order[i]]
  }
  return order
}
