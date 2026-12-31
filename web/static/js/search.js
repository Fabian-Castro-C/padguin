// Finds pages by their words. Ignores accents and capital letters.
const dialog = document.querySelector("dialog.search");
const input = dialog.querySelector("input");
const list = dialog.querySelector("ol");
let pages;

const simplify = (text) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

async function load() {
  const answer = await fetch(dialog.dataset.index);
  const all = await answer.json();
  return all
    .filter((page) => page.title && page.body)
    .map(({ title, description, body, url }) => {
      // Without the marks of the links to each section.
      const text = body.replace(/#(?=\s)/g, ".").replace(/\s+/g, " ");
      return { title, description: description || "", text, url, name: simplify(title), about: simplify(description || ""), words: simplify(text) };
    });
}

/// How well a page matches, or 0 if it lacks any of the words.
function score(page, words) {
  let total = 0;
  for (const word of words) {
    const times = page.words.split(word).length - 1;
    const points = (page.name.includes(word) ? 20 : 0) + (page.about.includes(word) ? 6 : 0) + Math.min(times, 5);
    if (!points) return 0;
    total += points;
  }
  return total;
}

/// The text around the first place where a word reads well. The index has the cells
/// of tables one after another without a space, "likeThis".
function readable(page, word) {
  // Accents change the length only if they were written as separate letters.
  if (page.text.length !== page.words.length) return "";
  for (let at = page.words.indexOf(word); at >= 0; at = page.words.indexOf(word, at + 1)) {
    const from = Math.max(0, page.text.lastIndexOf(" ", Math.max(0, at - 40)));
    const piece = page.text.slice(from, at + 110);
    if (!/\p{Ll}\p{Lu}/u.test(piece)) return piece;
  }
  return "";
}

/// The part of the page around the first word, with the words marked.
function excerpt(page, words) {
  const piece = readable(page, words[0]);
  if (!piece) return document.createTextNode(page.description);
  const plain = simplify(piece);
  const result = document.createDocumentFragment();
  let done = 0;
  while (done < piece.length) {
    const next = words.map((w) => [plain.indexOf(w, done), w.length]).filter(([i]) => i >= 0).sort((a, b) => a[0] - b[0])[0];
    if (!next || plain.length !== piece.length) break;
    result.append(piece.slice(done, next[0]));
    const mark = document.createElement("mark");
    mark.textContent = piece.slice(next[0], next[0] + next[1]);
    result.append(mark);
    done = next[0] + next[1];
  }
  result.append(piece.slice(done), "…");
  return result;
}

function show() {
  const words = simplify(input.value).split(/\s+/).filter(Boolean);
  list.replaceChildren();
  if (!words.length || !pages) return;
  const found = pages
    .map((page) => [score(page, words), page])
    .filter(([points]) => points)
    .sort((a, b) => b[0] - a[0])
    .slice(0, 8);
  for (const [, page] of found) {
    const item = document.createElement("li");
    const link = document.createElement("a");
    const title = document.createElement("strong");
    const text = document.createElement("span");
    link.href = page.url;
    title.textContent = page.title;
    text.append(excerpt(page, words));
    link.append(title, text);
    item.append(link);
    list.append(item);
  }
  if (!found.length) {
    const item = document.createElement("li");
    item.className = "none";
    item.textContent = dialog.dataset.none;
    list.append(item);
  }
}

async function open() {
  if (dialog.open) return;
  dialog.showModal();
  input.select();
  pages ??= await load();
  show();
}

/// Moves between the box and the results with the arrows.
function step(by) {
  const stops = [input, ...list.querySelectorAll("a")];
  const at = Math.max(0, stops.indexOf(document.activeElement));
  stops[(at + by + stops.length) % stops.length].focus();
}

for (const button of document.querySelectorAll("[data-search]")) {
  button.hidden = false;
  button.addEventListener("click", open);
}
input.addEventListener("input", show);
dialog.querySelector("[data-close]").addEventListener("click", () => dialog.close());
dialog.addEventListener("click", (event) => {
  if (event.target === dialog) dialog.close();
});
dialog.addEventListener("keydown", (event) => {
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    step(event.key === "ArrowDown" ? 1 : -1);
  } else if (event.key === "Enter" && document.activeElement === input) {
    list.querySelector("a")?.click();
  }
});
addEventListener("keydown", (event) => {
  const typing = event.target.closest?.("input, textarea, select, [contenteditable]");
  if (event.key === "/" && !typing && !event.ctrlKey && !event.metaKey && !event.altKey) {
    event.preventDefault();
    open();
  }
});
