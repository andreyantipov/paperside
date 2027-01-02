/** Safari on an iPhone only gets the app onto the Home Screen. It would not keep any books for it. */
export const isInSafari =
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false
