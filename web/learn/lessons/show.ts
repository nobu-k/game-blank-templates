/**
 * Writes a value the way the quizzes and the playground show it: strings in
 * quotes, lists in [ ], objects in { }, so that 3 and '3' look different.
 */
export function show(value: unknown): string {
  return describe(value, [])
}

const identifier = /^[A-Za-z_$][\w$]*$/

function describe(value: unknown, parents: object[]): string {
  if (typeof value === 'string') {
    return `'${value.replace(/\\/g, '\\\\').replace(/'/g, "\\'").replace(/\n/g, '\\n')}'`
  }
  if (typeof value === 'number') return Object.is(value, -0) ? '0' : String(value)
  if (typeof value === 'bigint') return `${value}n`
  if (typeof value === 'function') return 'a function'
  if (typeof value === 'symbol') return String(value)
  if (value === null || value === undefined || typeof value !== 'object') {
    return String(value)
  }
  // The same list may show up twice, but not inside itself.
  if (parents.includes(value)) return '…'
  const inner = (each: unknown) => describe(each, [...parents, value])

  if (Array.isArray(value)) {
    const items = Array.from({ length: value.length }, (_, i) =>
      i in value ? inner(value[i]) : '<empty>',
    )
    return `[${items.join(', ')}]`
  }
  if (value instanceof Set) {
    return value.size === 0 ? 'Set {}' : `Set { ${[...value].map(inner).join(', ')} }`
  }
  if (value instanceof Map) {
    const entries = [...value].map(([key, each]) => `${inner(key)} => ${inner(each)}`)
    return value.size === 0 ? 'Map {}' : `Map { ${entries.join(', ')} }`
  }
  if (value instanceof Error) return `${value.name}: ${value.message}`
  const entries = Object.entries(value).map(
    ([key, each]) =>
      `${identifier.test(key) ? key : describe(key, parents)}: ${inner(each)}`,
  )
  return entries.length === 0 ? '{}' : `{ ${entries.join(', ')} }`
}
