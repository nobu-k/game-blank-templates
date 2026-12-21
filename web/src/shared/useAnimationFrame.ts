import { useEffect, useRef } from 'react'

/**
 * Calls `onFrame` before every frame the screen draws, with the seconds since
 * the frame before, while `running` is true. For games that move by
 * themselves. Long gaps, such as a tab in the background, count as 0.1 s.
 * The first frame's time can lie just before the effect started: it counts
 * as 0, never less.
 */
export function useAnimationFrame(
  onFrame: (seconds: number) => void,
  running: boolean,
): void {
  const latest = useRef(onFrame)
  useEffect(() => {
    latest.current = onFrame
  })

  useEffect(() => {
    if (!running) return
    let frame = 0
    let last = performance.now()
    const loop = (now: number) => {
      latest.current(Math.max(0, Math.min((now - last) / 1000, 0.1)))
      last = now
      frame = requestAnimationFrame(loop)
    }
    frame = requestAnimationFrame(loop)
    return () => cancelAnimationFrame(frame)
  }, [running])
}
