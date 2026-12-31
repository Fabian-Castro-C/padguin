// Draws the gamepad: finds where the light of each pixel comes from, and what is there.
export const vertex = `#version 300 es
void main() {
  vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}`;

export const fragment = `#version 300 es
precision highp float;
out vec4 result;

uniform vec2 screen;      // In pixels.
uniform mat3 pose;        // How the gamepad is turned.
uniform vec2 lens;        // Distance to the camera, and half of the width that it sees.
uniform vec2 reach;
uniform float line;       // To its right, the gamepad is the one that games see.
uniform float family;     // 0 is a PS5 one and 1 an Xbox one.
uniform float day;        // 1 in the light theme.
uniform float flash;
uniform sampler2D bodies, bumpers, triggers, panels, glyphs;
uniform vec4 keys[9];     // Place, radius and height.
uniform vec4 marks[9];    // Glyph before and after, how much of the second, and glow.
uniform vec4 sticks[2];   // Place and lean.
uniform vec2 stickGlow;
uniform vec4 cross_;      // Place, size and glow.
uniform vec2 crossLean;
uniform vec4 shoulders;   // Glow of L, R, ZL and ZR.

const float FACE = 0.6;
int what;                 // 1 body, 2 bumpers, 3 keys, 4 sticks, 5 cross, 6 rings.
int which;

float changed(float x) { return smoothstep(-0.3, 0.3, x - line); }

vec4 look(sampler2D table, vec2 p) {
  vec2 inside = clamp(p, -reach + 0.05, reach - 0.05);
  return texture(table, inside / reach * 0.5 + 0.5) + length(p - inside);
}
// The same without corners between the points of the table, for smooth reflections.
vec4 lookSmooth(sampler2D table, vec2 p) {
  vec2 inside = clamp(p, -reach + 0.1, reach - 0.1);
  vec2 cells = vec2(textureSize(table, 0));
  vec2 at = (inside / reach * 0.5 + 0.5) * cells - 0.5;
  vec2 f = fract(at), i = floor(at);
  vec2 w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0, w3 = f * f * f / 6.0;
  vec2 w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, w2 = 1.0 - w0 - w1 - w3;
  vec2 g0 = w0 + w1, g1 = w2 + w3;
  vec2 a = (i - 0.5 + w1 / g0) / cells, b = (i + 1.5 + w3 / g1) / cells;
  vec4 d = g0.y * (g0.x * texture(table, vec2(a.x, a.y)) + g1.x * texture(table, vec2(b.x, a.y)))
         + g1.y * (g0.x * texture(table, vec2(a.x, b.y)) + g1.x * texture(table, vec2(b.x, b.y)));
  return d + length(p - inside);
}
float blend(vec4 d, float m) { return mix(d.r, mix(d.g, d.b, family), m); }

float slab(float edge, float z, float high, float round_) {
  vec2 q = vec2(edge + round_, abs(z) - high + round_);
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - round_;
}
float smoothMax(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return max(a, b) + h * h * k * 0.25;
}
float box(vec2 p, vec2 half_) { vec2 q = abs(p) - half_; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0); }

float scene(vec3 p, bool fine) {
  float m = changed(p.x);
  // The grips go away from whoever looks.
  float low = max(0.0, -p.y - 0.2);
  p.z += 0.06 * low * low;

  float edge = blend(fine ? lookSmooth(bodies, p.xy) : look(bodies, p.xy), m);
  float high = 0.5 + 0.1 * smoothstep(0.0, 1.5, -edge);
  if (fine && p.z > 0.0) {
    vec4 panel = lookSmooth(panels, p.xy);
    float seam = min(mix(abs(panel.r), 1.0, m), mix(1.0, mix(abs(panel.g), abs(panel.b), family), m));
    high -= 0.035 * exp(-seam * seam * 1400.0);
    high += 0.045 * m * (1.0 - family) * smoothstep(0.03, -0.03, panel.a);
  }
  float d = slab(edge, p.z, high, 0.46);
  what = 1;

  float bumper = slab(blend(look(bumpers, p.xy), m), p.z + 0.08, 0.34, 0.2);
  float trigger = slab(blend(look(triggers, p.xy), m), p.z + 0.62, 0.42, 0.26);
  if (bumper < d) { d = bumper; what = 2; which = p.x < 0.0 ? 0 : 1; }
  if (trigger < d) { d = trigger; what = 2; which = p.x < 0.0 ? 2 : 3; }

  if (p.z < 0.1) return min(d, 0.4);

  for (int i = 0; i < 2; i++) {
    vec2 at = p.xy - sticks[i].xy;
    float far = length(at);
    if (far > 1.3) continue;
    float well = max(far - 0.655, 0.16 - p.z);
    float cut = smoothMax(d, -well, 0.06);
    if (what == 1 || cut > d) d = cut;
    float ring = length(vec2(far - 0.69, p.z - FACE + 0.005)) - 0.032;
    if (ring < d) { d = ring; what = 6; }
    vec2 lean = sticks[i].zw;
    vec3 q = p - vec3(lean * 0.17, 1.0) - vec3(sticks[i].xy, 0.0);
    q.z += dot(q.xy, lean) * 0.3;
    float wide = length(q.xy);
    float cap = slab(wide - 0.55, q.z, 0.12, 0.1);
    cap = smoothMax(cap, 1.42 - length(q - vec3(0.0, 0.0, 1.47)), 0.05);
    if (fine) cap += 0.006 * sin(atan(q.y, q.x) * 90.0) * smoothstep(0.44, 0.5, wide);
    float shaft = max(wide - 0.27 - 0.25 * q.z * q.z, q.z);
    cap = min(cap, shaft);
    if (cap < d) { d = cap; what = 4; which = i; }
  }

  for (int i = 0; i < 9; i++) {
    vec4 key = keys[i];
    if (key.z < 0.02) continue;
    float cap = slab(length(p.xy - key.xy) - key.z, p.z - key.w + 0.25, 0.25, min(0.05, key.z * 0.5));
    if (cap < d) { d = cap; what = 3; which = i; }
  }

  if (cross_.z > 0.02) {
    vec3 q = p - vec3(cross_.xy, 0.72);
    q.z += dot(q.xy, crossLean) * 0.12;
    vec2 arm = abs(q.xy); if (arm.y > arm.x) arm = arm.yx;
    float shape = box(arm, vec2(0.47, 0.155) * cross_.z);
    float pad = slab(shape - 0.02, q.z, 0.17, 0.05);
    pad = smoothMax(pad, 0.5 - length(q - vec3(0.0, 0.0, 0.62)), 0.04);
    if (pad < d) { d = pad; what = 5; }
  }
  return d;
}

vec3 normalAt(vec3 p) {
  const vec2 e = vec2(1.0, -1.0) * 0.006;
  return normalize(e.xyy * scene(p + e.xyy, true) + e.yyx * scene(p + e.yyx, true)
                 + e.yxy * scene(p + e.yxy, true) + e.xxx * scene(p + e.xxx, true));
}

// A lamp with a square shade. The rougher the surface, the softer its edges.
float lamp(vec3 d, vec3 to, vec2 half_, float soft) {
  float t = dot(d, to);
  if (t <= 0.02) return 0.0;
  vec3 side = normalize(cross(vec3(0.0, 1.0, 0.001), to));
  vec2 q = half_ - abs(vec2(dot(d, side), dot(d, cross(to, side))) / t);
  vec2 lit = smoothstep(-soft, soft, q);
  return lit.x * lit.y;
}

const vec3 BLUE = vec3(0.10, 0.55, 1.0);
const vec3 CORAL = vec3(1.0, 0.20, 0.09);

vec3 studio(vec3 d, float rough) {
  float soft = mix(0.04, 0.7, rough);
  vec3 light = mix(vec3(0.02, 0.022, 0.028), vec3(0.55, 0.58, 0.62), day) * (0.7 + 0.5 * d.y);
  light += vec3(1.0, 0.98, 0.95) * 2.6 * lamp(d, normalize(vec3(-0.15, 0.93, 0.42)), vec2(1.5, 0.22), soft);
  light += vec3(0.9, 0.95, 1.0) * 0.12 * lamp(d, normalize(vec3(0.5, -0.1, 0.9)), vec2(0.5, 0.9), soft);
  light += BLUE * mix(7.0, 3.0, day) * lamp(d, normalize(vec3(-0.95, 0.12, -0.12)), vec2(0.42, 1.3), soft);
  light += CORAL * mix(7.0, 3.0, day) * lamp(d, normalize(vec3(0.95, 0.06, -0.16)), vec2(0.42, 1.3), soft);
  return light;
}
vec3 around(vec3 n) {
  vec3 light = mix(vec3(0.05, 0.055, 0.07), vec3(0.5, 0.52, 0.56), day) * (0.75 + 0.35 * n.y);
  light += vec3(1.0, 0.98, 0.95) * 0.72 * max(0.0, dot(n, normalize(vec3(-0.15, 0.7, 0.75))));
  float left = max(0.0, dot(n, normalize(vec3(-0.95, 0.12, 0.05))));
  float right = max(0.0, dot(n, normalize(vec3(0.95, 0.06, 0.0))));
  return light + mix(1.5, 0.35, day) * (BLUE * left * left + CORAL * right * right);
}

float hidden(vec3 p, vec3 n) {
  float sum = 0.0, weight = 1.0;
  for (int i = 1; i <= 4; i++) {
    float h = 0.07 * float(i);
    sum += (h - scene(p + n * h, false)) * weight;
    weight *= 0.7;
  }
  return clamp(1.0 - 1.7 * sum, 0.0, 1.0);
}

vec4 glyph(float index, vec2 uv) {
  if (index < 0.0 || max(abs(uv.x), abs(uv.y)) > 1.0) return vec4(0.0);
  vec2 cell = vec2(mod(index, 4.0), floor(index / 4.0));
  return texture(glyphs, (cell + vec2(uv.x, -uv.y) * 0.5 + 0.5) / 4.0);
}

vec3 paint(vec3 p, vec3 toEye) {
  scene(p, true);
  int thing = what, index = which;
  vec3 n = normalAt(p);
  float m = changed(p.x);
  vec3 color = vec3(0.03);
  float rough = 0.42, shine = 1.0;
  vec3 glow = vec3(0.0);
  if (thing == 1) {
    vec4 panel = look(panels, p.xy);
    float front = step(0.0, p.z);
    vec3 before = mix(vec3(0.016), vec3(0.034, 0.036, 0.042), smoothstep(0.01, -0.01, panel.r) * front);
    float roughBefore = mix(0.62, 0.36, smoothstep(0.01, -0.01, panel.r) * front);
    vec3 white = vec3(0.80, 0.81, 0.83);
    vec3 ps5 = mix(white, vec3(0.018), smoothstep(0.01, -0.01, panel.g) * front);
    ps5 = mix(ps5, white, smoothstep(0.01, -0.01, panel.a) * front);
    vec3 xbox = mix(vec3(0.76, 0.77, 0.78), vec3(0.02), smoothstep(0.01, -0.01, panel.b) * front);
    color = mix(before, mix(ps5, xbox, family), m);
    rough = mix(roughBefore, 0.44, m);
    // The sticks come out of a dark hole.
    float hole = min(length(p.xy - sticks[0].xy), length(p.xy - sticks[1].xy));
    color = mix(color, vec3(0.008), smoothstep(0.72, 0.68, hole) * smoothstep(0.62, 0.5, p.z));
  } else if (thing == 2) {
    color = mix(vec3(0.02), mix(vec3(0.03), vec3(0.03), family), m);
    rough = 0.3;
    glow = vec3(0.12, 0.62, 1.0) * shoulders[index];
  } else if (thing == 3) {
    vec4 mark = marks[index];
    // Those in the middle are black on every gamepad.
    vec3 after = index < 6 ? mix(vec3(0.62, 0.64, 0.67), vec3(0.02), family) : vec3(0.02);
    color = mix(vec3(0.022), after, mark.z);
    rough = 0.22;
    vec2 uv = (p.xy - keys[index].xy) / keys[index].z;
    vec4 drawn = mix(glyph(mark.x, uv), glyph(mark.y, uv), mark.z);
    vec3 ink = pow(drawn.rgb, vec3(2.2));
    color = mix(color, ink, drawn.a);
    glow = ink * drawn.a * 0.18 * step(0.3, max(ink.r, max(ink.g, ink.b)));
    glow += vec3(0.12, 0.62, 1.0) * mark.w * (0.55 + 2.4 * drawn.a);
  } else if (thing == 4) {
    color = vec3(0.022); rough = 0.5;
    glow = vec3(0.12, 0.62, 1.0) * stickGlow[index] * 0.8;
  } else if (thing == 5) {
    color = mix(vec3(0.024), mix(vec3(0.62, 0.64, 0.67), vec3(0.03), family), changed(cross_.x));
    rough = 0.34;
    glow = vec3(0.12, 0.62, 1.0) * cross_.w * 0.8 * smoothstep(0.1, 0.45, dot(p.xy - cross_.xy, crossLean));
  } else if (thing == 6) {
    color = vec3(0.10); rough = 0.2;
  }
  float open = hidden(p, n);
  vec3 out_ = pose * n;
  vec3 eye = pose * toEye;
  float facing = clamp(dot(out_, eye), 0.0, 1.0);
  float mirror = 0.045 + 0.955 * pow(1.0 - facing, 5.0) * (1.0 - 0.5 * rough);
  vec3 light = color * around(out_) * open;
  light += mirror * studio(reflect(-eye, out_), rough) * mix(0.35, 1.0, open) * shine;
  light += glow;
  // The line runs over the surface.
  float near = abs(p.x - line);
  light += vec3(0.55, 0.85, 1.0) * (exp(-near * near * 2200.0) * 2.6 + exp(-near * 7.0) * (0.10 + 0.5 * flash));
  return light;
}

vec3 film(vec3 x) {
  x = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
  return pow(clamp(x, 0.0, 1.0), vec3(1.0 / 2.2));
}

void main() {
  vec2 at = (gl_FragCoord.xy * 2.0 - screen) / screen.x * lens.y;
  vec3 from = transpose(pose) * vec3(0.0, 0.0, lens.x);
  vec3 ray = transpose(pose) * normalize(vec3(at, -lens.x));
  float pixel = lens.y * 2.0 / screen.x / lens.x;

  vec4 color = vec4(0.0);
  vec3 limit = vec3(5.1, 3.75, 1.45);
  vec3 a = (-limit - from) / ray, b = (limit - from) / ray;
  vec3 first = min(a, b), last = max(a, b);
  float t = max(max(first.x, first.y), first.z), end = min(min(last.x, last.y), last.z);
  if (t < end) {
    float closest = 1e3, best = t;
    bool hit = false;
    for (int i = 0; i < 88 && t < end; i++) {
      float d = scene(from + ray * t, false);
      float ratio = d / (t * pixel);
      if (ratio < closest) { closest = ratio; best = t; }
      if (ratio < 0.35) { hit = true; break; }
      t += d * 0.86;
    }
    // Pixels that the edge only touches get a part of the color.
    float cover = hit ? 1.0 : clamp(1.0 - closest, 0.0, 1.0);
    if (cover > 0.0) color = vec4(film(paint(from + ray * best, -ray)), 1.0) * cover;
  }

  // The beam of the line, in front of what is behind the gamepad.
  vec3 middle = from + ray * ((0.4 - from.z) / ray.z);
  float away = abs(middle.x - line);
  float tall = smoothstep(3.7, 2.2, abs(middle.y + 0.1));
  float beam = (exp(-away * 46.0) * 0.9 + exp(-away * 3.2) * (0.13 + 0.3 * flash)) * tall * (1.0 - color.a);
  vec3 tint = mix(vec3(0.62, 0.88, 1.0), vec3(0.05, 0.5, 0.75), day);
  color += vec4(tint, 1.0) * clamp(beam, 0.0, 1.0);
  result = color;
}`;
