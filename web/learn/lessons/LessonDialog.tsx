import { useCallback, useEffect, useRef, useState } from 'react'
import { lessons } from './lessons.ts'
import type { Lesson } from './lessons.ts'
import { Playground } from './Playground.tsx'
import type { RunRequest } from './Playground.tsx'
import { Prose } from './Prose.tsx'
import { Quiz } from './Quiz.tsx'
import {
  closeLessons,
  markLessonDone,
  openAllLessons,
  openLesson,
  useDoneLessons,
  useLessonView,
} from './store.ts'

/** The window with the lessons. Put one on the page; store.ts opens it. */
export function LessonDialog() {
  const view = useLessonView()
  const dialog = useRef<HTMLDialogElement>(null)

  useEffect(() => {
    const element = dialog.current
    if (!element) return
    if (view.kind === 'closed') {
      if (element.open) element.close()
      return
    }
    if (!element.open) element.showModal()
    element.scrollTop = 0
  }, [view])

  const lesson =
    view.kind === 'lesson'
      ? lessons.find((each) => each.id === view.id)
      : undefined

  return (
    <dialog
      ref={dialog}
      className="lessons"
      aria-label={lesson ? lesson.title : 'Quizzes on the basics'}
      onClose={closeLessons}
      onClick={(event) => {
        // A click on the dark backdrop around the window closes it.
        if (event.target === event.currentTarget) closeLessons()
      }}
    >
      <div className="lessons-inside">
        {view.kind === 'all' && <AllLessons />}
        {lesson && <LessonView key={lesson.id} lesson={lesson} />}
      </div>
    </dialog>
  )
}

function CloseButton() {
  return (
    <button
      type="button"
      className="lessons-close"
      aria-label="Close"
      onClick={closeLessons}
    >
      ✕
    </button>
  )
}

function AllLessons() {
  const done = useDoneLessons()
  const groups = [...new Set(lessons.map((lesson) => lesson.group))]

  return (
    <>
      <div className="lessons-top">
        <span />
        <CloseButton />
      </div>
      <h2>Quizzes on the basics</h2>
      <p>
        Short lessons on the parts of JavaScript that the steps use, each with
        a quiz. They are all optional: take any of them, in any order, whenever
        you like.
      </p>
      <p className="muted">
        {done.size} of {lessons.length} done
      </p>
      {groups.map((group) => (
        <section key={group}>
          <h3>{group}</h3>
          <ul className="lesson-list">
            {lessons
              .filter((lesson) => lesson.group === group)
              .map((lesson) => (
                <li key={lesson.id}>
                  <button
                    type="button"
                    className="lesson-card"
                    onClick={() => openLesson(lesson.id)}
                  >
                    <span>{lesson.title}</span>
                    {done.has(lesson.id) && (
                      <span className="done-badge">✓ Done</span>
                    )}
                  </button>
                </li>
              ))}
          </ul>
        </section>
      ))}
    </>
  )
}

function LessonView({ lesson }: { lesson: Lesson }) {
  const done = useDoneLessons()
  const [code, setCode] = useState(lesson.example)
  const [request, setRequest] = useState<RunRequest>({
    code: lesson.example,
    ticket: 0,
  })
  const playground = useRef<HTMLDivElement>(null)
  const before = lessons.filter((each) => lesson.before?.includes(each.id))
  const onDone = useCallback(() => markLessonDone(lesson.id), [lesson.id])

  const run = (source: string) =>
    setRequest((before) => ({ code: source, ticket: before.ticket + 1 }))

  const tryCode = (source: string) => {
    setCode(source)
    run(source)
    playground.current?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  }

  return (
    <article className="lesson">
      <div className="lessons-top">
        <button type="button" className="link" onClick={openAllLessons}>
          ← All quizzes
        </button>
        <CloseButton />
      </div>
      <p className="lesson-group">{lesson.group}</p>
      <h2>
        {lesson.title}
        {done.has(lesson.id) && <span className="done-badge">✓ Done</span>}
      </h2>
      {before.length > 0 && (
        <p className="lesson-before">
          It helps to know{' '}
          {before.map((each, index) => (
            <span key={each.id}>
              {index > 0 && ' and '}
              <button
                type="button"
                className="link"
                onClick={() => openLesson(each.id)}
              >
                {each.label}
              </button>
            </span>
          ))}{' '}
          first.
        </p>
      )}
      {lesson.explain.map((paragraph) => (
        <p key={paragraph}>
          <Prose text={paragraph} />
        </p>
      ))}
      <div ref={playground}>
        <Playground
          code={code}
          onChange={setCode}
          request={request}
          onRun={() => run(code)}
        />
      </div>
      <Quiz questions={lesson.questions} onTry={tryCode} onDone={onDone} />
      <div className="lesson-end">
        <button type="button" className="primary" onClick={closeLessons}>
          Close
        </button>
        <button type="button" onClick={openAllLessons}>
          More quizzes
        </button>
      </div>
    </article>
  )
}
