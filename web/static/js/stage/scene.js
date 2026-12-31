// Shows the solid gamepad and moves it. Stops when there is nothing to see or to move.
import { Gamepad, project, turn } from "./gamepad.js";
import { lens, Painter } from "./painter.js";

/// Where the line rests, and where it leaves the gamepad whole.
const REST = 0.3;
const OUT = 7.5;
/// The last place where the pointer can leave it.
const EDGE = 5.6;
/// In seconds: the line goes over the gamepad, waits, and comes back with another one.
const TOUR = [[1.2, OUT], [6.5, REST], [2.6, -OUT], [0.2, OUT]];
/// Times that the tour goes around before it rests.
const ROUNDS = 6;
/// Milliseconds that the card may take for each picture, and the fewest pixels, as a part
/// of the side, that still look good.
const BUDGET = 13;
const COARSEST = 0.4;
/// More pixels than these only make the computer hot.
const MOST_PIXELS = 2.6e6;

const day = matchMedia("(prefers-color-scheme: light)");
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const ease = (value, target, speed, seconds) => target + (value - target) * Math.exp(-speed * seconds);

export class Scene {
  constructor(demo) {
    this.stage = demo.querySelector(".stage");
    this.canvas = demo.querySelector("canvas");
    this.handle = demo.querySelector(".handle");
    this.slide = demo.querySelector(".slide");
    this.tag = demo.querySelector(".tag");
    this.buttons = [...demo.querySelectorAll("[data-key]:not(.behind)")];
    this.gamepad = new Gamepad();
    this.gamepad.line = OUT;
    this.target = { line: calm.matches ? REST : OUT, family: 0, yaw: 0, pitch: 0 };
    this.held = new Set();
    this.view = { yaw: 0, pitch: 0, flash: 0, sway: 1 };
    /// The button under the pointer.
    this.hovered = null;
    this.step = 0;
    this.rounds = 0;
    this.speed = 0;
    this.left = TOUR[0][0];
    this.touring = !calm.matches;
    this.quality = 1;
    this.frames = [];
    /// Called when the tour brings another gamepad.
    this.onFamily = () => {};
  }

  /// Fails if this computer cannot draw it well. Starts as the picture that the page
  /// shows until then, so that nobody notices the change.
  async start() {
    const painter = new Painter(this.canvas);
    while (!painter.isReady()) await new Promise((r) => setTimeout(r, 30));
    await document.fonts.load('600 20px "Pad Sans"').catch(() => {});
    await painter.prepare();
    this.painter = painter;
    this.canvas.width = 590;
    this.canvas.height = 400;
    // The first one is always slow.
    this.draw(0);
    painter.finish();
    const before = performance.now();
    for (let i = 0; i < 3; i++) this.draw(0);
    painter.finish();
    this.pace = (performance.now() - before) / 3 / (590 * 400);
    this.resize();
    if (this.quality < COARSEST) throw new Error("it is too slow");
    this.begun = performance.now();
    this.listen();
  }

  listen() {
    new ResizeObserver(() => this.wake()).observe(this.stage);
    new IntersectionObserver(([entry]) => {
      this.isSeen = entry.isIntersecting;
      this.wake();
    }).observe(this.stage);
    for (const query of [day, calm]) query.addEventListener("change", () => this.wake());
    new MutationObserver(() => this.wake()).observe(document.documentElement, { attributeFilter: ["data-theme"] });
    this.canvas.addEventListener("webglcontextlost", () => (this.painter = null));

    addEventListener("pointermove", (event) => {
      if (event.pointerType === "touch" || calm.matches) return;
      // It looks at the pointer from afar, and stays still for whoever wants to press it.
      this.isOver = this.stage.contains(event.target);
      this.target.yaw = this.isOver ? 0 : (event.clientX / innerWidth - 0.5) * 0.5;
      this.target.pitch = this.isOver ? 0 : (event.clientY / innerHeight - 0.5) * 0.3;
      this.wake();
    });
    this.stage.addEventListener("pointerdown", (event) => {
      if (event.target.closest("button") || !this.isNearLine(event)) return;
      this.stage.setPointerCapture(event.pointerId);
      this.isDragged = true;
      this.follow(event);
    });
    this.stage.addEventListener("pointermove", (event) => {
      if (this.isDragged) this.follow(event);
      this.stage.classList.toggle("grab", this.isDragged || this.isNearLine(event));
    });
    for (const end of ["pointerup", "pointercancel"]) {
      this.stage.addEventListener(end, () => (this.isDragged = false));
    }
    this.slide.addEventListener("input", () => this.moveLine(this.slide.value / 10));
  }

  isNearLine(event) {
    const box = this.canvas.getBoundingClientRect();
    const down = (event.clientY - box.top) / box.height;
    const y = (0.5 - down) * 2 * lens.half * (box.height / box.width);
    const [across] = project(this.pose, [this.gamepad.line, y, 0.4], box.width / box.height);
    return Math.abs(event.clientX - box.left - across * box.width) < 24;
  }

  /// Puts the line under the pointer, as it looks from here.
  follow(event) {
    const box = this.canvas.getBoundingClientRect();
    const wanted = (event.clientX - box.left) / box.width;
    const down = (event.clientY - box.top) / box.height;
    const y = (0.5 - down) * 2 * lens.half * (box.height / box.width);
    let line = this.gamepad.line;
    for (let i = 0; i < 5; i++) {
      const [x] = project(this.pose, [line, y, 0.4], box.width / box.height);
      line += (wanted - x) * 2 * lens.half;
    }
    this.moveLine(Math.min(EDGE, Math.max(-EDGE, line)));
    this.slide.value = line * 10;
  }

  moveLine(line) {
    this.touring = false;
    this.target.line = line;
    this.wake();
  }

  /// `kind` is what games see: ps5, xbox or switch2.
  show(kind) {
    this.touring = false;
    if (kind === "switch2") {
      this.target.line = OUT;
    } else {
      this.target.family = kind === "xbox" ? 1 : 0;
      if (this.target.line > 3) this.target.line = REST;
    }
    this.wake();
  }

  hold(name, held) {
    if (held === this.held.has(name)) return;
    if (held) {
      this.held.add(name);
      this.view.flash = 1;
    } else {
      this.held.delete(name);
    }
    this.wake();
  }
  /// `says` is what the game gets for the button under the pointer.
  hover(name, says) {
    this.hovered = name;
    if (name) this.tag.textContent = says;
    this.wake();
  }
  lean(name, x, y) {
    this.gamepad.leans[name] = [x, -y];
  }

  wake() {
    this.awake = performance.now();
    if (!this.frame && this.painter && this.isSeen) {
      this.last = performance.now();
      this.frame = requestAnimationFrame((now) => this.tick(now));
    }
  }

  tick(now) {
    this.frame = 0;
    if (!this.painter || !this.isSeen) return;
    const seconds = Math.min(0.05, (now - this.last) / 1000);
    this.adapt(now - this.last);
    this.last = now;
    this.travel(seconds);
    this.move(seconds);
    this.resize();
    this.draw(now);
    if (this.touring || this.held.size || now - this.awake < 4000) {
      this.frame = requestAnimationFrame((next) => this.tick(next));
    }
  }

  travel(seconds) {
    // The line waits while someone is choosing a button.
    if (!this.touring || this.isOver) return;
    this.left -= seconds;
    if (this.left > 0) return;
    this.step = (this.step + 1) % TOUR.length;
    this.left = TOUR[this.step][0];
    this.target.line = TOUR[this.step][1];
    if (this.step === 1 && ++this.rounds > ROUNDS) this.touring = false;
    if (this.step === TOUR.length - 1) {
      // Nobody sees the change: the line waits out of sight.
      this.gamepad.line = OUT;
      this.target.family = this.gamepad.family = 1 - this.target.family;
      this.onFamily(this.target.family ? "xbox" : "ps5");
    }
  }

  move(seconds) {
    const { gamepad, target, view } = this;
    const speed = calm.matches ? 1000 : 1;
    if (this.isDragged || calm.matches) {
      gamepad.line = ease(gamepad.line, target.line, 22 * speed, seconds);
      this.speed = 0;
    } else {
      // A spring that does not bounce.
      this.speed += ((target.line - gamepad.line) * 12 - this.speed * 6.9) * seconds;
      gamepad.line += this.speed * seconds;
    }
    gamepad.family = ease(gamepad.family, target.family, 7 * speed, seconds);
    if (Math.abs(gamepad.family - target.family) < 0.002) gamepad.family = target.family;
    view.yaw = ease(view.yaw, target.yaw, 4, seconds);
    view.pitch = ease(view.pitch, target.pitch, 4, seconds);
    view.flash = ease(view.flash, 0, 5, seconds);
    view.sway = ease(view.sway, this.isOver ? 0 : 1, 6, seconds);
    for (const name of Object.keys(gamepad.pressed)) {
      const wanted = this.held.has(name) ? 1 : this.hovered === name ? 0.3 : 0;
      gamepad.pressed[name] = ease(gamepad.pressed[name], wanted, wanted === 1 ? 40 : 12, seconds);
    }
  }

  /// Uses fewer pixels if the card cannot keep up, and never more than the screen has.
  adapt(milliseconds) {
    this.frames.push(milliseconds);
    if (this.frames.length < 40) return;
    const usual = this.frames.sort((a, b) => a - b)[20];
    this.frames = [];
    if (usual > 24 && this.quality > COARSEST) this.pace *= 1.4;
  }
  resize() {
    const { clientWidth, clientHeight } = this.canvas;
    const width = clientWidth || this.stage.clientWidth;
    const height = clientHeight || width / 1.475;
    // Even on common screens, more pixels than it has make soft edges.
    const wanted = Math.min(Math.max(devicePixelRatio, 1.6), 2);
    const affordable = Math.sqrt(Math.min(MOST_PIXELS, BUDGET / this.pace) / (width * height));
    const scale = Math.min(wanted, affordable);
    this.quality = scale / Math.min(devicePixelRatio, 1.6);
    const [w, h] = [Math.round(width * scale), Math.round(height * scale)];
    if (this.canvas.width !== w || this.canvas.height !== h) Object.assign(this.canvas, { width: w, height: h });
  }

  draw(now) {
    const { canvas, gamepad, view } = this;
    const sway = calm.matches || !this.begun ? 0 : (now - this.begun) / 1000;
    this.pose = turn(-0.2 + view.yaw + 0.05 * view.sway * Math.sin(sway * 0.5), -0.4 + view.pitch + 0.03 * view.sway * Math.sin(sway * 0.7), 0.012 * view.sway * Math.sin(sway * 0.43));
    const { still, spots } = gamepad.now();
    const theme = document.documentElement.dataset.theme;
    const isDay = theme ? theme === "light" : day.matches;
    this.painter.draw(this.pose, { ...still, day: isDay ? 1 : 0, flash: view.flash });
    this.place(spots, canvas.width / canvas.height);
  }

  /// Keeps what the user can press over what the card draws.
  place(spots, ratio) {
    for (const button of this.buttons) {
      const [x, y, z, radius] = spots[button.dataset.key];
      const [across, down] = project(this.pose, [x, y, z], ratio);
      const wide = (radius / lens.half) * 1000;
      const tall = button.classList.contains("shoulder") ? wide * 0.42 : wide;
      button.style.cssText = `--x:${(across * 1000).toFixed(1)};--y:${((down * 1000) / ratio).toFixed(1)};--w:${wide.toFixed(1)};--h:${tall.toFixed(1)}`;
      button.hidden = radius < 0.05;
    }
    const spot = spots[this.hovered];
    this.tag.classList.toggle("shown", Boolean(spot));
    if (spot) {
      const [x, y] = project(this.pose, [spot[0], spot[1] + spot[3], spot[2]], ratio);
      this.tag.style.transform = `translate(${x * this.canvas.clientWidth}px, ${y * this.canvas.clientHeight - 12}px) translate(-50%, -100%)`;
    }
    const [across, down] = project(this.pose, [this.gamepad.line, -2.85, 0.4], ratio);
    this.handle.style.transform = `translate(${across * this.canvas.clientWidth}px, ${down * this.canvas.clientHeight}px)`;
    this.handle.style.opacity = across < 0.02 || across > 0.98 ? 0 : 1;
  }
}
