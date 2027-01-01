/** Opened from its icon, where it has a place of its own for the books. */
export const isOnHomeScreen = () => matchMedia("(display-mode: standalone)").matches

/** On the Home Screen it is standalone. Safari on a Mac says no as well, and has nothing to install. */
export const isInSafari = () =>
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false
