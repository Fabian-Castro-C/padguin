// The letters and symbols on the buttons, in one picture of four by four.
const CELL = 128;

const letter = (text, color = "#e9ecf1") => (c) => {
  c.fillStyle = color;
  c.font = '600 74px "Mona Sans", system-ui, sans-serif';
  c.textAlign = "center";
  c.textBaseline = "middle";
  const { actualBoundingBoxAscent: up, actualBoundingBoxDescent: down } = c.measureText(text);
  c.fillText(text, 0, (up - down) / 2);
};
const line = (path, color = "#4a4f59", width = 12) => (c) => {
  c.strokeStyle = color;
  c.lineWidth = width;
  c.lineCap = c.lineJoin = "round";
  c.stroke(new Path2D(path));
};

const drawings = {
  A: letter("A"),
  B: letter("B"),
  X: letter("X"),
  Y: letter("Y"),
  triangle: line("M0-27L27 20H-27Z"),
  circle: line("M27 0A27 27 0 1 1-27 0A27 27 0 1 1 27 0"),
  cross: line("M-21-21L21 21M21-21L-21 21"),
  square: line("M-22-22H22V22H-22Z"),
  green: letter("A", "#5fd35f"),
  red: letter("B", "#ff5c4d"),
  blue: letter("X", "#4aa8ff"),
  yellow: letter("Y", "#ffc83d"),
  minus: line("M-26 0H26", "#e9ecf1", 15),
  plus: line("M-26 0H26M0-26V26", "#e9ecf1", 15),
  home: line("M-30 4L0-26L30 4M-20-2V26H20V-2", "#e9ecf1", 9),
  dots: line("M-24-14H24M-24 14H24", "#8d939e", 12),
};
const names = Object.keys(drawings);

/// What each button says on each gamepad.
export const says = {
  X: ["X", "triangle", "yellow"],
  Y: ["Y", "square", "blue"],
  A: ["A", "circle", "red"],
  B: ["B", "cross", "green"],
  "−": ["minus", "", "dots"],
  "+": ["plus", "", "dots"],
  Home: ["home", "", ""],
  Capture: ["", "", ""],
  C: ["", "", ""],
};
export const glyphOf = (key, kind) => names.indexOf(says[key][kind]);

export function picture() {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = CELL * 4;
  const c = canvas.getContext("2d");
  names.forEach((name, i) => {
    c.setTransform(1, 0, 0, 1, ((i % 4) + 0.5) * CELL, (Math.floor(i / 4) + 0.5) * CELL);
    drawings[name](c);
  });
  return canvas;
}
