// Adds a button to copy each block of commands.
const { copy, copied } = document.querySelector("script[data-copy]").dataset;

// Drawings made of text are not commands.
for (const block of document.querySelectorAll("pre:not(.terminal, :has([data-lang=plain]))")) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "copy";
  button.textContent = copy;
  button.addEventListener("click", async () => {
    await navigator.clipboard.writeText(block.querySelector("code").innerText.trimEnd());
    button.textContent = copied;
    setTimeout(() => (button.textContent = copy), 1500);
  });
  const frame = document.createElement("div");
  frame.className = "code";
  block.replaceWith(frame);
  frame.append(block, button);
}
