/** On the Home Screen it is standalone. Safari on a Mac says no as well, and has nothing to install. */
export const isInSafari = () =>
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false
