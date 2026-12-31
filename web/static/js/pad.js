// The controller of the home page: says what the game gets for each button, and follows
// a real gamepad.
import { Scene } from "./stage/scene.js";

const demo = document.querySelector("[data-pad]");
const buttons = [...demo.querySelectorAll("[data-key]")];
const you = demo.querySelector("[data-you]");
const gets = demo.querySelector("[data-gets]");
const choices = [...demo.querySelectorAll("input[name=mode]")];
const scene = new Scene(demo);
let chosen = buttons.find((button) => button.dataset.key === "B");
let frame = 0;

const mode = () => choices.find((choice) => choice.checked).value;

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
  const { key } = button.dataset;
  button.classList.toggle("held", held);
  demo.querySelector(`[data-shape="${key}"]`)?.classList.toggle("held", held);
  scene.hold(key, held);
  if (held) choose(button);
}

/// The first gamepad that browsers understand.
const connected = () => navigator.getGamepads().find((pad) => pad?.mapping === "standard");

function follow() {
  const pad = connected();
  for (const button of buttons) {
    hold(button, Boolean(pad?.buttons[button.dataset.at]?.pressed));
    if (button.dataset.axis) {
      const axis = Number(button.dataset.axis);
      const [x, y] = [pad?.axes[axis] ?? 0, pad?.axes[axis + 1] ?? 0];
      button.style.setProperty("--lean-x", x.toFixed(3));
      button.style.setProperty("--lean-y", y.toFixed(3));
      scene.lean(button.dataset.key, x, y);
      if (Math.hypot(x, y) > 0.08) scene.wake();
    }
  }
  frame = pad ? requestAnimationFrame(follow) : 0;
}

for (const button of buttons) {
  button.addEventListener("pointerdown", () => hold(button, true));
  // Without pressing it, it already says what the game would get.
  button.addEventListener("pointerenter", () => {
    choose(button);
    scene.hover(button.dataset.key, gets.textContent);
  });
  button.addEventListener("pointerleave", () => scene.hover(null));
  // Also for those who press it with the keyboard.
  button.addEventListener("click", () => {
    hold(button, true);
    setTimeout(() => hold(button, false), 160);
  });
}
addEventListener("pointerup", () => setTimeout(() => buttons.forEach((b) => hold(b, false)), 160));
demo.addEventListener("change", (event) => {
  if (!choices.includes(event.target)) return;
  scene.show(mode());
  choose(chosen);
});
scene.onFamily = (kind) => {
  choices.forEach((choice) => (choice.checked = choice.value === kind));
  choose(chosen);
};
for (const event of ["gamepadconnected", "gamepaddisconnected"]) {
  addEventListener(event, () => {
    cancelAnimationFrame(frame);
    follow();
  });
}
choose(chosen);
scene.start().then(
  () => {
    demo.classList.add("solid");
    scene.wake();
  },
  () => demo.classList.add("flat"),
);
