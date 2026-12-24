import { useSyncExternalStore } from 'react'
import { load, save } from '../../src/shared/storage.ts'

/** What the lesson window shows: nothing, the list of lessons, or one lesson. */
export type LessonView =
  | { kind: 'closed' }
  | { kind: 'all' }
  | { kind: 'lesson'; id: string }

const DONE_KEY = 'learn-lessons-done'

function loadDone(): ReadonlySet<string> {
  const stored = load<unknown>(DONE_KEY, [])
  return new Set(
    Array.isArray(stored)
      ? stored.filter((id): id is string => typeof id === 'string')
      : [],
  )
}

let view: LessonView = { kind: 'closed' }
let done = loadDone()
const listeners = new Set<() => void>()

function subscribe(listener: () => void) {
  listeners.add(listener)
  return () => {
    listeners.delete(listener)
  }
}

function setView(next: LessonView) {
  view = next
  for (const listener of listeners) listener()
}

export const openLesson = (id: string) => setView({ kind: 'lesson', id })
export const openAllLessons = () => setView({ kind: 'all' })

export function closeLessons() {
  if (view.kind !== 'closed') setView({ kind: 'closed' })
}

/** Remembers, in the browser, that every question of a lesson was answered. */
export function markLessonDone(id: string) {
  if (done.has(id)) return
  done = new Set([...done, id])
  save(DONE_KEY, [...done])
  for (const listener of listeners) listener()
}

export const useLessonView = () => useSyncExternalStore(subscribe, () => view)
export const useDoneLessons = () => useSyncExternalStore(subscribe, () => done)
