// Shows the gamepad that the pointer is over in the list.
const section = document.querySelector("[data-modes]");
const links = [...section.querySelectorAll("[data-shows]")];

function show(link) {
  for (const other of links) other.classList.toggle("current", other === link);
  for (const picture of section.querySelectorAll("[data-picture]")) {
    picture.classList.toggle("shown", picture.dataset.picture === link.dataset.shows);
  }
}

for (const link of links) {
  link.addEventListener("pointerenter", () => show(link));
  link.addEventListener("focus", () => show(link));
}
show(links[0]);
