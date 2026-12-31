// The gamepad of the home page: where each part is while it becomes another one.
import { cross, keys, place, sticks } from "./forms.js";
import { glyphOf } from "./glyphs.js";
import { lens } from "./painter.js";

const mix = (a, b, t) => a + (b - a) * t;
const smooth = (from, to, x) => {
  const t = Math.min(1, Math.max(0, (x - from) / (to - from)));
  return t * t * (3 - 2 * t);
};

/// The rows of a turn to the sides and then up or down.
export function turn(yaw, pitch, roll) {
  const [cy, sy, cp, sp, cr, sr] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch), Math.cos(roll), Math.sin(roll)];
  return [
    [cy * cr + sy * sp * sr, sy * sp * cr - cy * sr, sy * cp],
    [cp * sr, cp * cr, -sp],
    [cy * sp * sr - sy * cr, sy * sr + cy * sp * cr, cy * cp],
  ];
}

/// Where a point of the gamepad is on the canvas, from 0 to 1.
export function project(pose, point, ratio) {
  const [x, y, z] = pose.map((row) => row[0] * point[0] + row[1] * point[1] + row[2] * point[2]);
  const near = lens.away / (lens.away - z) / lens.half;
  return [(x * near + 1) / 2, (1 - y * near * ratio) / 2];
}

const shoulders = ["L", "R", "ZL", "ZR"];

export class Gamepad {
  constructor() {
    /// Moves over the gamepad. What is to its right is the gamepad that games see.
    this.line = 0;
    /// 0 is a PS5 one and 1 an Xbox one.
    this.family = 0;
    /// How far each button is pressed, from 0 to 1.
    this.pressed = Object.fromEntries([...Object.keys(keys), ...shoulders, "L3", "R3", "↑", "↓", "←", "→"].map((k) => [k, 0]));
    this.leans = { L3: [0, 0], R3: [0, 0] };
  }

  /// A part goes to its new place when the line passes over its old one.
  part([before, ps5, xbox]) {
    const from = place(before);
    const to = place(ps5).map((v, i) => mix(v, place(xbox)[i], this.family));
    const turned = smooth(-0.5, 0.5, (from[0] + to[0]) / 2 - this.line);
    const radius = mix(before[2] ?? 0, mix(ps5[2] ?? 0, xbox[2] ?? 0, this.family), turned) / 100;
    return { x: mix(from[0], to[0], turned), y: mix(from[1], to[1], turned), radius, turned };
  }

  /// What the shader draws, and where things are for those who click.
  now() {
    const target = Math.round(this.family) + 1;
    const spots = {};
    const names = Object.keys(keys);
    const buttons = names.map((name) => {
      const { x, y, radius, turned } = this.part(keys[name]);
      const small = radius < 0.22;
      spots[name] = [x, y, 0.75, Math.max(radius, 0.01)];
      return [x, y, radius, (small ? 0.65 : 0.78) - this.pressed[name] * (small ? 0.04 : 0.1), turned];
    });
    const cap = (name) => {
      const { x, y } = this.part(sticks[name]);
      spots[name] = [x, y, 1.05, 0.55];
      return [x, y, ...this.leans[name]];
    };
    const caps = [cap("L3"), cap("R3")];
    // It hides on its way, because the stick comes across.
    const { x, y, turned } = this.part(cross);
    const wide = Math.abs(1 - 2 * turned);
    const { "↑": up, "↓": down, "←": left, "→": right } = this.pressed;
    for (const [name, dx, dy] of [["↑", 0, 1], ["↓", 0, -1], ["←", -1, 0], ["→", 1, 0]]) {
      spots[name] = [x + dx * 0.33, y + dy * 0.33, 0.9, 0.16 * wide];
    }
    for (const [i, name] of shoulders.entries()) {
      const side = i % 2 ? 1 : -1;
      spots[name] = i < 2 ? [side * 2.5, 2.98, 0.2, 0.5] : [side * 2.35, 3.4, -0.4, 0.45];
    }
    return {
      spots,
      still: {
        line: this.line,
        family: this.family,
        keys: buttons.map((b) => b.slice(0, 4)),
        marks: names.map((name, i) => [glyphOf(name, 0), glyphOf(name, target), buttons[i][4], this.pressed[name]]),
        sticks: caps,
        stickGlow: [this.pressed.L3, this.pressed.R3],
        cross_: [x, y, wide, Math.max(up, down, left, right)],
        crossLean: [right - left, up - down],
        shoulders: shoulders.map((name) => this.pressed[name]),
      },
    };
  }
}
