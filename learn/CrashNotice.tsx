import { Component } from 'react'
import type { ReactNode } from 'react'

interface Props {
  children: ReactNode
}

/** Shows an error thrown by a step instead of a blank page. */
export class CrashNotice extends Component<Props, { error: unknown }> {
  state = { error: null }

  static getDerivedStateFromError(error: unknown) {
    return { error }
  }

  render() {
    if (this.state.error === null) return this.props.children
    return (
      <main className="crash" role="alert">
        <h1>The game crashed</h1>
        <pre>{String(this.state.error)}</pre>
        <p>
          That happens to everyone. Fix the function you’re working on and save
          it: the game starts again by itself.
        </p>
      </main>
    )
  }
}
