// Gives the shader what it needs and asks the graphics card to draw.
import { names, reach, size, tableOf } from "./distances.js";
import { picture } from "./glyphs.js";
import { fragment, vertex } from "./shader.js";

/// The camera: how far it is, and half of the width that it sees there.
export const lens = { away: 15, half: 5.9 };

function compile(gl, kind, source) {
  const shader = gl.createShader(kind);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return shader;
}

export class Painter {
  /// Fails if this browser cannot draw it.
  constructor(canvas) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, powerPreference: "high-performance" });
    if (!gl) throw new Error("no WebGL 2");
    this.gl = gl;
    this.canvas = canvas;
    this.program = gl.createProgram();
    gl.attachShader(this.program, compile(gl, gl.VERTEX_SHADER, vertex));
    gl.attachShader(this.program, compile(gl, gl.FRAGMENT_SHADER, fragment));
    gl.linkProgram(this.program);
    this.places = new Map();
  }

  /// Whether the program is ready, so that the page does not wait for it.
  isReady() {
    const { gl, program } = this;
    const later = gl.getExtension("KHR_parallel_shader_compile");
    if (later && !gl.getProgramParameter(program, later.COMPLETION_STATUS_KHR)) return false;
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      const why = gl.getAttachedShaders(program).map((s) => gl.getShaderInfoLog(s));
      throw new Error(why.join("\n") || "the program does not link");
    }
    return true;
  }

  /// Takes a moment, so it lets the page breathe between tables.
  async prepare() {
    const { gl } = this;
    gl.useProgram(this.program);
    gl.bindVertexArray(gl.createVertexArray());
    for (const [unit, name] of names.entries()) {
      await new Promise((r) => setTimeout(r));
      const values = tableOf(name);
      this.texture(name, unit);
      // Halves, because every card can blend them.
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, size.width, size.height, 0, gl.RGBA, gl.FLOAT, values);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    }
    this.letters();
    this.set("reach", reach.x, reach.y);
    this.set("lens", lens.away, lens.half);
  }

  letters() {
    const { gl } = this;
    this.texture("glyphs", names.length);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, picture());
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  }

  texture(name, unit) {
    const { gl } = this;
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.uniform1i(this.place(name), unit);
  }

  place(name) {
    if (!this.places.has(name)) this.places.set(name, this.gl.getUniformLocation(this.program, name));
    return this.places.get(name);
  }
  set(name, ...values) {
    this.gl[`uniform${values.length}f`](this.place(name), ...values);
  }
  setAll(name, values) {
    this.gl.uniform4fv(this.place(name), values.flat());
  }

  /// `pose` has the rows of how the gamepad is turned.
  draw(pose, still) {
    const { gl, canvas } = this;
    gl.viewport(0, 0, canvas.width, canvas.height);
    this.set("screen", canvas.width, canvas.height);
    gl.uniformMatrix3fv(this.place("pose"), true, pose.flat());
    for (const [name, value] of Object.entries(still)) {
      if (Array.isArray(value[0])) this.setAll(name, value);
      else this.set(name, ...[value].flat());
    }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /// Waits until the card is done, to know how long it takes.
  finish() {
    const { gl } = this;
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
  }
}
