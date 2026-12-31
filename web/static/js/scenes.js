// Scenes move only while someone can see them.
const watcher = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) target.classList.toggle("live", isIntersecting);
});
for (const scene of document.querySelectorAll("[data-scene]")) watcher.observe(scene);
