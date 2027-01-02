/** Who comes from the code on a Picco gets the app. What is after `#` says which Picco it is, and stays on the phone. */
const code = /^#[\w-]{55}$/.test(location.hash) ? location.hash : undefined
const app = `/app/${code ?? ""}`
const isStandalone = matchMedia("(display-mode: standalone)").matches

if (isStandalone) location.replace(app)
else if (code) {
  const isIphone = navigator.userAgent.includes("iPhone")
  document.documentElement.dataset["installs"] = isIphone ? "iphone" : "here"
  document.querySelector<HTMLAnchorElement>(".elsewhere")!.href = app
  const title = document.querySelector(".install h1")!
  if (!isIphone) title.textContent = "Your Picco is waiting"
  // The icon gets the address that is there when it is made.
  if (isIphone) history.replaceState(null, "", app)
}
