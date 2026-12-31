// Shows the same movement as Linux reads it on its own, and as Padguin does.
const section = document.querySelector("[data-pace]");
const lanes = [
  { canvas: section.querySelector(".before canvas"), every: 1 / 21, color: "--coral" },
  { canvas: section.querySelector(".after canvas"), every: 1 / 133, color: "--blue" },
];
/// How much of the past fits, in seconds.
const SPAN = 1.25;
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const caption = section.querySelector("figcaption");
const readings = [];
let pointer = null;
let frame = 0;
let isSeen = false;

/// Someone flicking a stick, for when nobody moves the pointer.
const flick = (t) => {
  const quick = Math.sin(t * 9.4) * Math.sin(t * 1.3) ** 2;
  return 0.5 - 0.33 * quick - 0.12 * Math.sin(t * 3.1);
};

/// Where the stick was at some moment.
function at(moment) {
  let last = readings.length - 1;
  while (last > 0 && readings[last - 1].time > moment) last--;
  const [a, b] = [readings[Math.max(0, last - 1)], readings[last]];
  const part = b.time === a.time ? 1 : (moment - a.time) / (b.time - a.time);
  return a.value + (b.value - a.value) * Math.min(1, Math.max(0, part));
}

function draw({ canvas, every }, now) {
  const scale = Math.min(devicePixelRatio, 2);
  const { clientWidth: width, clientHeight: height } = canvas;
  if (canvas.width !== Math.round(width * scale)) Object.assign(canvas, { width: Math.round(width * scale), height: Math.round(height * scale) });
  const c = canvas.getContext("2d");
  if (!c) return;
  c.setTransform(scale, 0, 0, scale, 0, 0);
  c.clearRect(0, 0, width, height);
  const x = (moment) => width - 12 - ((now - moment) / SPAN) * width;
  const y = (value) => 10 + value * (height - 20);

  c.beginPath();
  for (const { time, value } of readings) c.lineTo(x(time), y(value));
  c.strokeStyle = getComputedStyle(caption).color;
  c.globalAlpha = 0.45;
  c.lineWidth = 1.5;
  c.stroke();
  c.globalAlpha = 1;

  c.beginPath();
  let value = 0;
  for (let k = Math.ceil((now - SPAN) / every); k * every <= now; k++) {
    value = at(k * every);
    c.lineTo(x(k * every), y(value));
    c.lineTo(x(Math.min(now, (k + 1) * every)), y(value));
  }
  const fade = c.createLinearGradient(0, 0, width, 0);
  fade.addColorStop(0, "transparent");
  fade.addColorStop(0.25, getComputedStyle(canvas).color);
  c.strokeStyle = fade;
  c.lineWidth = 2.2;
  c.lineJoin = "round";
  c.stroke();
  c.beginPath();
  c.arc(x(now), y(value), 4.5, 0, 7);
  c.fillStyle = getComputedStyle(canvas).color;
  c.fill();
}

function tick(milliseconds) {
  const now = milliseconds / 1000;
  const wanted = pointer ?? flick(now);
  const before = readings.at(-1)?.value ?? wanted;
  readings.push({ time: now, value: pointer === null ? wanted : before + (wanted - before) * 0.6 });
  while (readings[1]?.time < now - SPAN) readings.shift();
  for (const lane of lanes) draw(lane, now);
  frame = isSeen && !calm.matches ? requestAnimationFrame(tick) : 0;
}

for (const { canvas, color } of lanes) canvas.style.color = `var(${color})`;
if (calm.matches) {
  for (let t = 0; t < SPAN; t += 1 / 240) readings.push({ time: t, value: flick(t + 1) });
}
const hint = section.querySelector(".try");
hint.hidden = !matchMedia("(hover: hover)").matches || calm.matches;
const figure = section.querySelector("figure");
figure.addEventListener("pointermove", (event) => {
  const box = figure.getBoundingClientRect();
  pointer = Math.min(1, Math.max(0, ((event.clientY - box.top) / box.height - 0.15) / 0.7));
});
figure.addEventListener("pointerleave", () => (pointer = null));
new IntersectionObserver(([entry]) => {
  isSeen = entry.isIntersecting;
  if (isSeen && !frame) {
    if (calm.matches) for (const lane of lanes) draw(lane, SPAN);
    else frame = requestAnimationFrame(tick);
  }
}).observe(section);
