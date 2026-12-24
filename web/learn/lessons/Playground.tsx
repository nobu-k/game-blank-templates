import { useEffect, useState } from 'react'
import type { Outcome } from './run.ts'
import { runInWorker } from './runInWorker.ts'

/** Code to run. A new ticket runs it again, even if the code is the same. */
export interface RunRequest {
  code: string
  ticket: number
}

interface PlaygroundProps {
  code: string
  onChange: (code: string) => void
  request: RunRequest
  onRun: () => void
}

/** A box to change code in and run it, to see what it gives. */
export function Playground({ code, onChange, request, onRun }: PlaygroundProps) {
  const [result, setResult] = useState<{ ticket: number; outcome: Outcome }>()

  useEffect(() => {
    let isLatest = true
    void runInWorker(request.code).then((outcome) => {
      if (isLatest) setResult({ ticket: request.ticket, outcome })
    })
    return () => {
      isLatest = false
    }
  }, [request])

  const isRunning = result?.ticket !== request.ticket
  const outcome = result?.outcome

  return (
    <section className="playground">
      <h3>Try it</h3>
      <p className="muted">
        Change the code and press Run. You see the value of the last line, and
        whatever <code>console.log</code> prints.
      </p>
      <textarea
        className="code-input"
        aria-label="Code to run"
        value={code}
        rows={Math.max(3, code.split('\n').length + 1)}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
            event.preventDefault()
            onRun()
          }
        }}
      />
      <div className="playground-bar">
        <button type="button" className="primary" onClick={onRun}>
          Run
        </button>
        <span className="muted">or Ctrl+Enter</span>
      </div>
      <output className="outcome" aria-live="polite">
        {isRunning ? (
          <span className="muted">Running…</span>
        ) : (
          outcome && (
            <>
              {outcome.printed.length > 0 && (
                <span className="outcome-row">
                  <span className="outcome-label">printed</span>
                  <code>{outcome.printed.join('\n')}</code>
                </span>
              )}
              {outcome.error === undefined ? (
                <span className="outcome-row">
                  <span className="outcome-label">gives</span>
                  <code>{outcome.value}</code>
                </span>
              ) : (
                <span className="outcome-row is-error">
                  <span className="outcome-label">error</span>
                  <code>{outcome.error}</code>
                </span>
              )}
            </>
          )
        )}
      </output>
    </section>
  )
}
