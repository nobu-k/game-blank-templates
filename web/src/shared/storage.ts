/**
 * Reads and writes small values in the browser's storage. Storage can be
 * blocked or full, so neither of these ever throws.
 */
export function load<T>(key: string, fallback: T): T {
  try {
    const stored = localStorage.getItem(key)
    return stored === null ? fallback : (JSON.parse(stored) as T)
  } catch {
    return fallback
  }
}

export function save(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value))
  } catch {
    // Nothing to do: the value lasts until the page closes.
  }
}
