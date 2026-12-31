// The controller of the home page: says what the game gets for each button, and
// follows a real gamepad.
const demo = document.querySelector("[data-pad]");
const buttons = [...demo.querySelectorAll("[data-key]")];
const you = demo.querySelector("[data-you]");
const gets = demo.querySelector("[data-gets]");
const hint = demo.querySelector("[data-hint]");
const click = hint.textContent;
let chosen = buttons.find((button) => button.dataset.key === "B");
let frame = 0;

const mode = () => demo.querySelector("input[name=mode]:checked").value;

function choose(button) {
  chosen.classList.remove("chosen");
  chosen = button;
  chosen.classList.add("chosen");
  const name = chosen.dataset[mode()];
  you.textContent = chosen.dataset.key;
  gets.textContent = name || demo.dataset.nothing;
  gets.classList.toggle("nothing", !name);
}

function hold(button, held) {
  if (button.classList.contains("held") === held) return;
  button.classList.toggle("held", held);
  demo.querySelector(`[data-shape="${button.dataset.key}"]`)?.classList.toggle("held", held);
  if (held) choose(button);
}

/// The first gamepad that browsers understand.
const connected = () => navigator.getGamepads().find((pad) => pad?.mapping === "standard");

function follow() {
  const pad = connected();
  hint.textContent = pad ? demo.dataset.live : click;
  for (const button of buttons) {
    hold(button, Boolean(pad?.buttons[button.dataset.at]?.pressed));
    if (button.dataset.axis) {
      const axis = Number(button.dataset.axis);
      button.style.setProperty("--lean-x", (pad?.axes[axis] ?? 0).toFixed(3));
      button.style.setProperty("--lean-y", (pad?.axes[axis + 1] ?? 0).toFixed(3));
    }
  }
  frame = pad ? requestAnimationFrame(follow) : 0;
}

for (const button of buttons) button.addEventListener("click", () => choose(button));
demo.addEventListener("change", () => choose(chosen));
for (const event of ["gamepadconnected", "gamepaddisconnected"]) {
  addEventListener(event, () => {
    cancelAnimationFrame(frame);
    follow();
  });
}
choose(chosen);
