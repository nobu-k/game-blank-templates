/** Small drawings shared by the board and the buttons. */

/** The X on a square that is crossed out. */
export function CrossShape() {
  return (
    <svg className="shape cross" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M6.5 6.5 17.5 17.5M17.5 6.5 6.5 17.5" />
    </svg>
  )
}

/** A filled square, for the Fill button. */
export function FillShape() {
  return (
    <svg className="shape fill" viewBox="0 0 24 24" aria-hidden="true">
      <rect x="4.5" y="4.5" width="15" height="15" rx="2.5" />
    </svg>
  )
}
