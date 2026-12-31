// Marks where the reader is in the list of sections of the page.
const links = [...document.querySelectorAll(".toc a")];
const titles = links.map((link) => document.getElementById(decodeURIComponent(link.hash.slice(1))));

function mark() {
  const passed = titles.filter((title) => title.getBoundingClientRect().top < innerHeight * 0.3).length;
  const isEnd = innerHeight + scrollY >= document.documentElement.scrollHeight - 4;
  const here = isEnd && scrollY > 0 ? links.length - 1 : Math.max(0, passed - 1);
  links.forEach((link, i) => link.classList.toggle("here", i === here));
}

if (links.length) {
  addEventListener("scroll", mark, { passive: true });
  mark();
}
