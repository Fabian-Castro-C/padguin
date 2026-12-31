// Counts visits with GoatCounter, without cookies and without its script.
// Only sends the page, its title, the site that linked here and the width of the
// screen. Nothing at all to those who ask not to be tracked.
const { endpoint } = document.querySelector("script[data-endpoint]").dataset;
const asksNotTo = navigator.globalPrivacyControl || navigator.doNotTrack === "1";
const isLocal = ["localhost", "127.0.0.1"].includes(location.hostname);

if (!asksNotTo && !isLocal && !navigator.webdriver) {
  const visit = new URLSearchParams({ p: location.pathname, t: document.title, s: screen.width });
  if (document.referrer) visit.set("r", document.referrer);
  navigator.sendBeacon(`${endpoint}/count?${visit}`);
}
