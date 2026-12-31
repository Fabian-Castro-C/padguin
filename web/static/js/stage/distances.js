// Turns drawings into tables of distances to their edge, which the shader makes solid.
import { forms, place } from "./forms.js";

export const size = { width: 192, height: 150 };
/// How far the tables reach from the middle.
export const reach = { x: 5.6, y: 4.4 };

/// Points along the edge of a drawing.
function outline(path) {
  if (!path) return null;
  const shape = document.createElementNS("http://www.w3.org/2000/svg", "path");
  shape.setAttribute("d", path);
  const length = shape.getTotalLength();
  const count = Math.ceil(length / 14);
  const points = new Float32Array(count * 2);
  for (let i = 0; i < count; i++) {
    const { x, y } = shape.getPointAtLength((i / count) * length);
    points.set(place([x, y]), i * 2);
  }
  return points;
}

/// The distance from a point to a closed line. Below zero inside.
function distance(points, x, y) {
  let nearest = Infinity;
  let inside = false;
  let ax = points[points.length - 2];
  let ay = points[points.length - 1];
  for (let i = 0; i < points.length; i += 2) {
    const bx = points[i];
    const by = points[i + 1];
    const ex = bx - ax;
    const ey = by - ay;
    const along = Math.min(1, Math.max(0, ((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey || 1)));
    const dx = x - ax - ex * along;
    const dy = y - ay - ey * along;
    const far = dx * dx + dy * dy;
    if (far < nearest) nearest = far;
    if (ay > y !== by > y && x < ax + (ex * (y - ay)) / ey) inside = !inside;
    ax = bx;
    ay = by;
  }
  return inside ? -Math.sqrt(nearest) : Math.sqrt(nearest);
}

/// Up to four drawings, one in each channel.
function table(paths) {
  const { width, height } = size;
  const values = new Float32Array(width * height * 4).fill(9);
  paths.map(outline).forEach((points, channel) => {
    if (!points) return;
    for (let row = 0; row < height; row++) {
      const y = ((row + 0.5) / height) * 2 * reach.y - reach.y;
      for (let column = 0; column < width / 2; column++) {
        const x = ((column + 0.5) / width) * 2 * reach.x - reach.x;
        const value = distance(points, x, y);
        values[(row * width + column) * 4 + channel] = value;
        values[(row * width + width - 1 - column) * 4 + channel] = value;
      }
    }
  });
  return values;
}

const [pro, ps5, xbox] = forms;
const drawings = {
  bodies: [pro.body, ps5.body, xbox.body],
  bumpers: [pro.bumper, ps5.bumper, xbox.bumper],
  triggers: [pro.trigger, ps5.trigger, xbox.trigger],
  panels: [pro.panel, ps5.panel, xbox.panel, ps5.touch],
};
export const names = Object.keys(drawings);
export const tableOf = (name) => table(drawings[name]);
