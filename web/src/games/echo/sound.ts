/**
 * The tones of the pads, made by the browser's Web Audio API: no sound files.
 * Browsers only let a page make sounds after a click or a key press, so the
 * page calls wakeAudio() on each one.
 */

let context: AudioContext | null = null

/** Gets the audio ready, or null where there is none. Never throws. */
export function wakeAudio(): AudioContext | null {
  try {
    if (typeof AudioContext === 'undefined') return null
    context ??= new AudioContext()
    if (context.state === 'suspended') context.resume().catch(() => {})
    return context
  } catch {
    return null
  }
}

/** Starts a soft tone. It plays until the function it returns is called. */
export function startTone(frequency: number): () => void {
  const audio = wakeAudio()
  if (!audio) return () => {}
  const now = audio.currentTime
  const oscillator = audio.createOscillator()
  const gain = audio.createGain()
  oscillator.type = 'triangle'
  oscillator.frequency.value = frequency
  gain.gain.setValueAtTime(0.0001, now)
  gain.gain.exponentialRampToValueAtTime(0.22, now + 0.015)
  oscillator.connect(gain).connect(audio.destination)
  oscillator.start(now)
  return () => {
    const end = audio.currentTime
    gain.gain.cancelScheduledValues(end)
    gain.gain.setTargetAtTime(0, end, 0.02)
    oscillator.stop(end + 0.15)
  }
}

/** A short, low buzz for a wrong pad. */
export function playBuzz(): void {
  const audio = wakeAudio()
  if (!audio) return
  const now = audio.currentTime
  const oscillator = audio.createOscillator()
  const gain = audio.createGain()
  oscillator.type = 'sawtooth'
  oscillator.frequency.setValueAtTime(150, now)
  oscillator.frequency.exponentialRampToValueAtTime(70, now + 0.5)
  gain.gain.setValueAtTime(0.0001, now)
  gain.gain.exponentialRampToValueAtTime(0.12, now + 0.02)
  gain.gain.setTargetAtTime(0, now + 0.3, 0.08)
  oscillator.connect(gain).connect(audio.destination)
  oscillator.start(now)
  oscillator.stop(now + 0.7)
}
