// Runs before the page is painted, so that nothing flashes or jumps.
(() => {
  const root = document.documentElement;
  root.dataset.scripts = "";
  const wanted = localStorage.getItem("theme");
  if (wanted === "light" || wanted === "dark") root.dataset.theme = wanted;

  addEventListener("DOMContentLoaded", () => {
    const button = document.querySelector("[data-theme-switch]");
    button.hidden = false;
    button.addEventListener("click", () => {
      const system = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
      const next = (root.dataset.theme || system) === "dark" ? "light" : "dark";
      root.dataset.theme = next;
      localStorage.setItem("theme", next);
    });

    // In narrow windows the list of pages opens with a button.
    const pages = document.querySelector("[data-pages]");
    pages?.addEventListener("click", () => {
      pages.setAttribute("aria-expanded", pages.getAttribute("aria-expanded") !== "true");
    });
  });
})();
