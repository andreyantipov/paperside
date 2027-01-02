/** Opened from its icon, where it has a place of its own for the books. */
export const isOnHomeScreen = () => matchMedia("(display-mode: standalone)").matches

/** On the Home Screen it is standalone. Safari on a Mac says no as well, and has nothing to install. */
export const isInSafari = () =>
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false

/**
 * The first page of the iPhone's settings, where a profile waits that was downloaded. iOS opens none of the others for a
 * site: `App-prefs:` is an invalid address in Safari.
 */
export const openSettings = () => location.assign("com.apple.preferences:")
