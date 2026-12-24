import type { Lesson } from './lessons.ts'
import { openLesson, useDoneLessons } from './store.ts'

/** Buttons that open the lessons about what a step needs. */
export function LessonChips({ lessons }: { lessons: Lesson[] }) {
  const done = useDoneLessons()
  if (lessons.length === 0) return null

  return (
    <div className="lesson-chips">
      <p>
        <strong>Useful here.</strong> New to any of these? Each one has a short
        lesson and quiz, if you like.
      </p>
      <ul>
        {lessons.map((lesson) => (
          <li key={lesson.id}>
            <button
              type="button"
              className={done.has(lesson.id) ? 'chip is-done' : 'chip'}
              title={lesson.title}
              onClick={() => openLesson(lesson.id)}
            >
              {done.has(lesson.id) && (
                <span className="chip-mark" aria-label="done">
                  ✓
                </span>
              )}
              {lesson.label}
            </button>
          </li>
        ))}
      </ul>
    </div>
  )
}
