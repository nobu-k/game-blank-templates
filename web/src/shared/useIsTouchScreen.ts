import { useSyncExternalStore } from 'react'

const touchQuery = matchMedia('(pointer: coarse)')

function subscribe(onChange: () => void) {
  touchQuery.addEventListener('change', onChange)
  return () => touchQuery.removeEventListener('change', onChange)
}

const isTouchScreen = () => touchQuery.matches

/**
 * Whether the main pointer is a finger, so the page can say "tap" rather than
 * "click" and show touch controls. Updates when that changes, as when a tablet
 * is docked to a keyboard and touchpad.
 */
export function useIsTouchScreen(): boolean {
  return useSyncExternalStore(subscribe, isTouchScreen)
}
