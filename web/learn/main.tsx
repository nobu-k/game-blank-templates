import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '../src/shared/base.css'
import './learn.css'
import { Home } from '../src/Home.tsx'
import { Shell } from '../src/Shell.tsx'
import { CrashNotice } from './CrashNotice.tsx'
import { Guide } from './Guide.tsx'
import { LessonDialog } from './lessons/LessonDialog.tsx'
import { openAllLessons } from './lessons/store.ts'
import { progress } from './progress.ts'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Shell
      siteTitle="Build Classic Games"
      home={
        <Home
          title="Build classic games"
          intro={
            <>
              <p>
                Pick a game. You write its rules one small function at a time,
                and after each one the game can do something new. Games near
                the top are the easiest.
              </p>
              <p className="home-lessons">
                <button type="button" onClick={openAllLessons}>
                  Quizzes on the basics
                </button>
                <span>
                  New to <code>map</code>, <code>filter</code> or loops? Short
                  lessons with a quiz, whenever you like.
                </span>
              </p>
            </>
          }
          renderExtra={({ id }) => {
            const { finished, steps } = progress[id] ?? { finished: 0, steps: [] }
            return (
              <span className="card-progress">
                <progress max={steps.length} value={finished} />
                {finished === steps.length
                  ? `All ${steps.length} steps done`
                  : `${finished} of ${steps.length} steps done`}
              </span>
            )
          }}
        />
      }
      renderGame={(game) => (
        <div className="learn">
          <CrashNotice key={game.id}>
            <game.Component />
          </CrashNotice>
          {progress[game.id] ? (
            <Guide id={game.id} progress={progress[game.id]} />
          ) : (
            <aside className="guide">
              <p>This game has no steps yet.</p>
            </aside>
          )}
        </div>
      )}
    />
    <LessonDialog />
  </StrictMode>,
)
