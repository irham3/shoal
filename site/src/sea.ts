import * as THREE from "three";
import data from "virtual:reports";
import { ABSENT, COLUMN_HEADS } from "./words";

export const ROWS = 11;
export const FISH = data.slots.length;
const GROUPS = COLUMN_HEADS.length;
const COLUMNS = GROUPS * 4;

type Slot = { row: number; col: number };
const SLOTS: Slot[] = data.slots.map(([row, col]) => ({ row, col }));

export type PoolId = number;
export const PASS = 0;
export const FAIL = 1;
export const KNOWN = 2;

export function verdictOf(pool: PoolId, fish: number): number {
  return data.pools[pool].odd[fish]?.[0] ?? PASS;
}

/** The four invariants of one sequence swim as a squad of two by two. Fractions of the grid. */
function place({ row, col }: Slot) {
  const group = Math.floor(col / 4);
  const rank = Math.floor((col % 4) / 2);
  return {
    x: (group + 0.27 + (col % 2) * 0.43 + rank * 0.05) / GROUPS,
    y: (row + 0.28 + rank * 0.44) / ROWS,
  };
}
const PLACES = SLOTS.map(place);

const WATER = /* glsl */ `
  uniform sampler2D uNoise;
  float hash(vec2 p){ return texture2D(uNoise, (floor(p) + .5) / 256.0).b; }
  vec2 hash2(vec2 p){ return texture2D(uNoise, (p + .5) / 256.0).rg; }
  float noise(vec2 p){
    vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    return texture2D(uNoise, (i + f + .5) / 256.0).a;
  }
  float fbm(vec2 p){ return noise(p) * .55 + noise(p * 2.03 + 9.2) * .28 + noise(p * 4.1 + 3.7) * .17; }
  // Light refracted by the surface gathers along the borders of moving cells.
  float web(vec2 p, float t){
    vec2 cell = floor(p), f = fract(p); float a = 8.0, b = 8.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
      vec2 g = vec2(float(x), float(y));
      vec2 o = hash2(cell + g); o = .5 + .42 * sin(t + 6.2831 * o);
      float d = length(g + o - f);
      if (d < a) { b = a; a = d; } else if (d < b) b = d;
    }
    return b - a;
  }
  float caustic(vec2 p, float t){
    vec2 w = vec2(noise(p * .013 + t * .11), noise(p * .013 + 40.0 - t * .09)) * 46.0;
    float a = web((p + w) / 118.0, t * .55);
    float b = web((p * 1.02 - w * .8 + 200.0) / 71.0, -t * .7);
    float focus = .25 + 1.15 * smoothstep(.3, .75, noise(p * .0075 + vec2(t * .07, -t * .05)));
    return (pow(1.0 - smoothstep(0.0, .30, a), 4.0) * .8 + pow(1.0 - smoothstep(0.0, .32, b), 4.0) * .5) * focus;
  }`;

const BED_FRAGMENT = /* glsl */ `
  precision highp float;
  uniform vec2 uSize; uniform float uTime, uScroll, uDeep, uShore, uDrop, uDpr;
  uniform vec4 uWord; uniform sampler2D uLetters; uniform vec3 uRings[4]; uniform vec4 uCalm[8];
  ${WATER}
  void main(){
    vec2 p = vec2(gl_FragCoord.x, uSize.y * uDpr - gl_FragCoord.y) / uDpr;
    vec2 world = p + vec2(0.0, uScroll);

    vec2 bend = vec2(noise(world * .012 + uTime * .35), noise(world * .012 + 31.0 - uTime * .3)) - .5;
    for (int i = 0; i < 4; i++) {
      vec2 d = p - uRings[i].xy; float r = length(d) + .001, age = uRings[i].z;
      float wave = sin((r - age * 150.0) * .11) * exp(-abs(r - age * 150.0) * .035) * exp(-age * 2.1);
      bend += d / r * wave * .9;
    }
    vec2 seen = world + bend * 13.0;

    float bars = fbm(seen * .0022 + 4.0);
    float ripples = sin(seen.y * .21 + fbm(seen * .012) * 13.0 + seen.x * .035);
    float grain = hash(floor(world * 1.5));
    vec3 sand = mix(vec3(.95,.91,.80), vec3(.80,.76,.66), bars);
    sand += ripples * .022 + (grain - .5) * .035;

    float depth = uDeep + (bars - .5) * .34 + smoothstep(-190.0, 10.0, world.y - uDrop + (bars - .5) * 210.0) * .82;
    float toShore = uShore - p.y + (fbm(vec2(world.x * .004, 2.0)) - .5) * 190.0;
    depth *= smoothstep(-20.0, 400.0, toShore);
    depth = clamp(depth, 0.0, 1.0);

    // Water behind text stays dark and flat so the words are easy to read.
    float calm = 0.0;
    for (int i = 0; i < 8; i++) {
      vec2 away = max(abs(p - uCalm[i].xy) - uCalm[i].zw, 0.0);
      calm = max(calm, 1.0 - smoothstep(6.0, 170.0, length(away) + (bars - .5) * 90.0));
    }
    depth = max(depth, calm * .80 * smoothstep(20.0, 160.0, toShore));

    // The word is laid on the seabed, so it bends and catches light like the sand.
    vec2 uv = (seen - uWord.xy) / uWord.zw;
    vec2 lift = vec2(9.0, 13.0) / uWord.zw;
    float word = 0.0, under = 0.0;
    if (uv.x > -.05 && uv.x < 1.05 && uv.y > -.05 && uv.y < 1.05) {
      word = texture2D(uLetters, uv).r;
      under = texture2D(uLetters, uv - lift).g;
    }
    sand = mix(sand * (1.0 - under * .5), vec3(1.0,.985,.94), word);

    vec3 shallow = vec3(.07,.72,.78), mid = vec3(.0,.43,.53), deep = vec3(.0,.17,.25);
    vec3 tint = mix(mix(shallow, mid, smoothstep(0.0,.55,depth)), deep, smoothstep(.5,1.0,depth));
    float murk = mix(.60, .985, smoothstep(0.0, .7, depth));
    murk -= word * .50 * (1.0 - depth * .4);
    vec3 color = mix(sand, tint, murk);
    color += caustic(world + bend * 8.0, uTime) * mix(.42, .05, smoothstep(.1,.85,depth)) * (1.0 - calm * .94) * vec3(.93,1.0,.92);

    float lap = sin(uTime * .55) * 15.0 + sin(uTime * .31 + world.x * .006) * 11.0;
    float edge = toShore + lap + (noise(vec2(world.x * .028, uTime * .16)) - .5) * 26.0;
    vec3 dry = mix(vec3(.945,.885,.745), vec3(.90,.82,.655), bars) + (grain - .5) * .05 + ripples * .008;
    vec3 wet = dry * vec3(.77,.73,.68);
    vec3 beach = mix(wet, dry, smoothstep(10.0, 130.0, -toShore + 12.0));
    color = mix(beach, color, smoothstep(-3.0, 24.0, edge));
    float froth = noise(world * .13 + uTime * .3) * .6 + noise(world * .31) * .4;
    float foam = smoothstep(30.0, 3.0, abs(edge - 9.0)) * smoothstep(.18,.62,froth)
      + smoothstep(16.0, 0.0, abs(edge - 74.0 - lap)) * smoothstep(.46,.72,froth) * .75
      + smoothstep(12.0, 0.0, abs(edge - 150.0 + lap)) * smoothstep(.52,.78,froth) * .45;
    color = mix(color, vec3(1.0,.995,.97), clamp(foam, 0.0, 1.0));
    gl_FragColor = vec4(color, 1.0);
  }`;

const FISH_VERTEX = /* glsl */ `
  attribute vec4 aPose;   // x, y, angle, length in px
  attribute vec4 aLook;   // swim phase, height above the bed, verdict mix, known mix
  uniform vec2 uSize; uniform float uShadow;
  varying vec3 vNormal; varying vec3 vBody; varying vec4 vLook; varying vec2 vScreen;
  void main(){
    vec3 b = position;
    float back = .5 - b.x;
    b.y += sin(b.x * 5.2 + aLook.x) * .085 * back * back + sin(aLook.x) * .012;
    float c = cos(aPose.z), s = sin(aPose.z);
    vec2 q = mat2(c, s, -s, c) * b.xy * aPose.w + aPose.xy;
    q += uShadow * vec2(9.0, 15.0) * (.45 + aLook.y * 1.7) * (aPose.w / 46.0);
    vNormal = vec3(mat2(c, s, -s, c) * normal.xy, normal.z);
    vBody = position; vLook = aLook; vScreen = q;
    gl_Position = vec4(q.x / uSize.x * 2.0 - 1.0, 1.0 - q.y / uSize.y * 2.0, .5 - b.z * .1 - aLook.y * .2, 1.0);
  }`;

const FISH_FRAGMENT = /* glsl */ `
  precision highp float;
  uniform float uShadow, uTime, uScroll, uPale, uFar;
  varying vec3 vNormal; varying vec3 vBody; varying vec4 vLook; varying vec2 vScreen;
  ${WATER}
  void main(){
    if (uShadow > .5) { gl_FragColor = vec4(.0,.10,.15, .30 * (1.0 - uFar * .8)); return; }
    vec3 n = normalize(vNormal);
    float side = abs(vBody.y);
    float fin = step(vBody.z, .001);
    vec3 ink = mix(vec3(.03,.17,.23), vec3(.12,.38,.43), smoothstep(.02,.11,side));
    vec3 pearl = mix(vec3(.42,.68,.72), vec3(.97,1.0,.97), smoothstep(.012,.06,side));
    vec3 normalFish = mix(ink, pearl, uPale);
    vec3 coral = mix(vec3(.86,.20,.12), vec3(1.0,.50,.36), smoothstep(.015,.085,side));
    vec3 amber = mix(vec3(.74,.42,.03), vec3(1.0,.79,.27), smoothstep(.015,.085,side));
    vec3 color = mix(mix(normalFish, coral, vLook.z), amber, vLook.w);
    float light = .74 + .42 * max(dot(n, normalize(vec3(-.45,-.6,.75))), 0.0);
    float gleam = pow(max(dot(n, normalize(vec3(-.3,-.5,1.0))), 0.0), 18.0);
    color = color * light + gleam * .22;
    color += caustic(vScreen + vec2(0.0, uScroll), uTime) * .16;
    color = mix(color, color * .82, fin);
    float eye = smoothstep(.026,.016, length(vec2(vBody.x - .335, side - .062)));
    color = mix(color, vec3(.01,.05,.08), eye);
    color = mix(color, vec3(.03,.32,.39), uFar);
    gl_FragColor = vec4(color, 1.0);
  }`;

function fishGeometry(): THREE.BufferGeometry {
  const points: number[] = [];
  const index: number[] = [];
  const RINGS = 18;
  const SIDES = 10;
  const halfWidth = (u: number) => 0.128 * Math.pow(Math.sin(Math.PI * Math.pow(u, 0.62)), 0.82) + 0.012 * (1 - u);
  for (let r = 0; r <= RINGS; r++) {
    const u = r / RINGS;
    const w = r === RINGS ? 0 : halfWidth(u);
    for (let s = 0; s < SIDES; s++) {
      const a = (s / SIDES) * Math.PI * 2;
      points.push(-0.32 + u * 0.82, Math.cos(a) * w, Math.sin(a) * w * 1.15);
    }
  }
  for (let r = 0; r < RINGS; r++)
    for (let s = 0; s < SIDES; s++) {
      const a = r * SIDES + s;
      const b = r * SIDES + ((s + 1) % SIDES);
      index.push(a, a + SIDES, b, b, a + SIDES, b + SIDES);
    }
  const fin = (...corners: [number, number][]) => {
    const start = points.length / 3;
    corners.forEach(([x, y]) => points.push(x, y, 0));
    for (let i = 1; i < corners.length - 1; i++) index.push(start, start + i, start + i + 1);
  };
  fin([-0.29, 0], [-0.4, 0.075], [-0.53, 0.15], [-0.47, 0.045], [-0.44, 0]);
  fin([-0.29, 0], [-0.44, 0], [-0.47, -0.045], [-0.53, -0.15], [-0.4, -0.075]);
  fin([0.2, 0.09], [0.13, 0.2], [0.02, 0.235], [0.06, 0.1]);
  fin([0.2, -0.09], [0.06, -0.1], [0.02, -0.235], [0.13, -0.2]);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(points, 3));
  geometry.setIndex(index);
  geometry.computeVertexNormals();
  return geometry;
}

/** Random texels; the GPU's own filtering turns them into smooth noise for a single fetch. */
function noiseTexture(): THREE.DataTexture {
  const bytes = new Uint8Array(256 * 256 * 4).map(() => Math.random() * 256);
  const texture = new THREE.DataTexture(bytes, 256, 256);
  texture.wrapS = texture.wrapT = THREE.RepeatWrapping;
  texture.minFilter = texture.magFilter = THREE.LinearFilter;
  texture.needsUpdate = true;
  return texture;
}

function lettersTexture(): THREE.CanvasTexture {
  const canvas = document.createElement("canvas");
  canvas.width = 2048;
  canvas.height = 620;
  const g = canvas.getContext("2d");
  if (!g) throw new Error("2D canvas is unavailable");
  const draw = (color: string, blur: number) => {
    g.save();
    g.globalCompositeOperation = "lighter";
    g.filter = blur ? `blur(${blur}px)` : "none";
    g.fillStyle = color;
    g.font = "400 668px 'Dela Gothic One'";
    g.textBaseline = "alphabetic";
    const measured = g.measureText("shoal").width;
    g.translate(24, 556);
    g.scale(2000 / measured, 1);
    g.fillText("shoal", 0, 0);
    g.restore();
  };
  g.fillStyle = "#000";
  g.fillRect(0, 0, canvas.width, canvas.height);
  draw("#f00", 0);
  draw("#0f0", 9);
  const texture = new THREE.CanvasTexture(canvas);
  texture.flipY = false;
  texture.generateMipmaps = false;
  texture.minFilter = THREE.LinearFilter;
  return texture;
}

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const ease = (t: number) => t * t * (3 - 2 * t);
const turn = (from: number, to: number) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

export interface SeaAnchors {
  word: HTMLElement;
  /** The sandbar falls away into deep water above this element. */
  drop: HTMLElement;
  grid: HTMLElement;
  shore: HTMLElement;
  /** Blocks of text that need still, empty water behind them. */
  text: () => Iterable<HTMLElement>;
}

/** The page's one WebGL scene. Scroll timelines write the public fields, the frame loop reads them. */
export class Sea {
  /** 0 while the school swims freely, 1 when every fish holds its place in the grid. */
  formation = 0;
  deep = 0;
  far = 0;
  pale = 0;
  still = false;
  onRogue: (x: number, y: number) => void = () => {};

  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.Camera();
  private bed: THREE.ShaderMaterial;
  private school: THREE.ShaderMaterial;
  private shade: THREE.ShaderMaterial;
  private geometry: THREE.InstancedBufferGeometry;
  private pose: THREE.InstancedBufferAttribute;
  private look: THREE.InstancedBufferAttribute;
  private x = new Float32Array(FISH);
  private y = new Float32Array(FISH);
  private vx = new Float32Array(FISH);
  private vy = new Float32Array(FISH);
  private shownX = new Float32Array(FISH);
  private shownY = new Float32Array(FISH);
  private angle = new Float32Array(FISH);
  private scale = new Float32Array(FISH).fill(1);
  private fail = new Float32Array(FISH);
  private known = new Float32Array(FISH);
  /** 1 in the grid, 0 for a check the current pool has no function for. */
  private present = new Float32Array(FISH).fill(1);
  private delay = new Float32Array(FISH);
  private swim = new Float32Array(FISH);
  private pool: PoolId = 0;
  private poolSince = -10;
  private judged = false;
  private selected = -1;
  private pointer = { x: -9999, y: -9999 };
  private noise = noiseTexture();
  private rings = Array.from({ length: 4 }, () => new THREE.Vector3(-9999, -9999, 9));
  private calm = Array.from({ length: 8 }, () => new THREE.Vector4(-9999, -9999, 0, 0));
  private nextRing = 0;
  private lastRing = { x: 0, y: 0 };
  private sharpness = 1.5;
  private frameSum = 0;
  private frameCount = 0;
  private meanBefore = 0;
  private paceSettled = false;
  private width = 1;
  private height = 1;
  private time = 20;
  private clock = 0;
  /** The fish that swims against the school in the opening scene. */
  private rogue = SLOTS.findIndex((s) => s.row === 1 && s.col === 4);

  constructor(canvas: HTMLCanvasElement, private anchors: SeaAnchors) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
    this.renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
    const size = { value: new THREE.Vector2(1, 1) };
    const shared = { uSize: size, uTime: { value: 0 }, uScroll: { value: 0 }, uNoise: { value: this.noise } };
    this.bed = new THREE.ShaderMaterial({
      depthTest: false,
      depthWrite: false,
      uniforms: {
        ...shared,
        uDeep: { value: 0 },
        uDrop: { value: 0 },
        uShore: { value: 99999 },
        uDpr: { value: 1 },
        uWord: { value: new THREE.Vector4(0, 0, 1, 1) },
        uLetters: { value: lettersTexture() },
        uRings: { value: this.rings },
        uCalm: { value: this.calm },
      },
      vertexShader: "void main(){ gl_Position = vec4(position.xy, 1.0, 1.0); }",
      fragmentShader: BED_FRAGMENT,
    });
    const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.bed);
    quad.frustumCulled = false;
    quad.renderOrder = 0;

    const body = fishGeometry();
    this.geometry = new THREE.InstancedBufferGeometry();
    this.geometry.index = body.index;
    this.geometry.setAttribute("position", body.getAttribute("position"));
    this.geometry.setAttribute("normal", body.getAttribute("normal"));
    this.geometry.instanceCount = FISH;
    this.pose = new THREE.InstancedBufferAttribute(new Float32Array(FISH * 4), 4).setUsage(THREE.DynamicDrawUsage);
    this.look = new THREE.InstancedBufferAttribute(new Float32Array(FISH * 4), 4).setUsage(THREE.DynamicDrawUsage);
    this.geometry.setAttribute("aPose", this.pose);
    this.geometry.setAttribute("aLook", this.look);
    const tone = { uPale: { value: 0 }, uFar: { value: 0 } };
    const fish = (shadow: number, options: THREE.ShaderMaterialParameters) =>
      new THREE.ShaderMaterial({
        uniforms: { ...shared, ...tone, uShadow: { value: shadow } },
        vertexShader: FISH_VERTEX,
        fragmentShader: FISH_FRAGMENT,
        side: THREE.DoubleSide,
        ...options,
      });
    this.shade = fish(1, { transparent: true, depthTest: false, depthWrite: false });
    this.school = fish(0, {});
    for (const [material, order] of [[this.shade, 1], [this.school, 2]] as const) {
      const mesh = new THREE.Mesh(this.geometry, material);
      mesh.frustumCulled = false;
      mesh.renderOrder = order;
      this.scene.add(mesh);
    }
    this.scene.add(quad);

    this.resize();
    for (let i = 0; i < FISH; i++) {
      this.x[i] = Math.random() * (this.width + 200) - 100;
      this.y[i] = this.stream(this.x[i]) + (Math.random() + Math.random() - 1) * this.band();
      this.vx[i] = i === this.rogue ? -40 : 55;
      this.delay[i] = Math.random() * 0.55 + (SLOTS[i].col / COLUMNS) * 0.45;
      this.swim[i] = Math.random() * 6.28;
    }
    this.x[this.rogue] = this.width * 0.72;
    this.y[this.rogue] = this.stream(this.x[this.rogue]);
  }

  resize() {
    const canvas = this.renderer.domElement;
    this.width = canvas.clientWidth;
    this.height = canvas.clientHeight;
    const dpr = Math.min(window.devicePixelRatio, this.sharpness);
    this.renderer.setPixelRatio(dpr);
    this.renderer.setSize(this.width, this.height, false);
    this.bed.uniforms.uSize.value.set(this.width, this.height);
    this.bed.uniforms.uDpr.value = dpr;
  }

  /** Lowers sharpness on slow devices, and takes it back when that did not make frames faster. */
  private pace(delta: number) {
    if (delta <= 0 || delta > 0.2 || this.paceSettled) return;
    this.frameSum += delta;
    if (++this.frameCount < 45) return;
    const mean = this.frameSum / this.frameCount;
    this.frameSum = this.frameCount = 0;
    if (this.meanBefore && mean > this.meanBefore * 0.85) {
      this.sharpness /= 0.75;
      this.paceSettled = true;
      this.resize();
      return;
    }
    this.meanBefore = 0;
    if (mean < 0.024 || this.sharpness <= 0.7) return;
    this.meanBefore = mean;
    this.sharpness *= 0.75;
    this.resize();
  }

  setPool(pool: PoolId, judged: boolean) {
    if (pool === this.pool && judged === this.judged) return;
    this.pool = pool;
    this.judged = judged;
    this.poolSince = this.clock;
  }

  select(fish: number) {
    this.selected = fish;
  }

  movePointer(x: number, y: number) {
    this.pointer.x = x;
    this.pointer.y = y;
    if (Math.hypot(x - this.lastRing.x, y - this.lastRing.y) > 110) this.ring(x, y);
  }

  ring(x: number, y: number) {
    this.lastRing = { x, y };
    this.rings[this.nextRing].set(x, y, 0);
    this.nextRing = (this.nextRing + 1) % this.rings.length;
  }

  /** 0 in the hero, 1 once the school has the whole screen to itself. */
  private open() {
    return clamp(window.scrollY / this.height - 1);
  }

  private band() {
    const narrow = Math.min(this.height * 0.3, 230);
    return narrow + (this.height * 0.42 - narrow) * this.open();
  }

  private stream(x: number) {
    const word = this.anchors.word.offsetHeight;
    const bar = 70 + word * 0.62;
    const middle = bar + (this.height * 0.52 - bar) * this.open();
    return middle + Math.sin(x * 0.0042 + 1.1) * Math.min(80, this.height * 0.1);
  }

  /** Centre and half size of every text block on screen. */
  private readCalm() {
    let used = 0;
    for (const element of this.anchors.text()) {
      if (used === this.calm.length) break;
      const box = element.getBoundingClientRect();
      if (!box.width || box.bottom < -90 || box.top > this.height + 90) continue;
      this.calm[used++].set(box.left + box.width / 2, box.top + box.height / 2, box.width / 2, box.height / 2);
    }
    for (; used < this.calm.length; used++) this.calm[used].set(-9999, -9999, 0, 0);
  }

  /** 0 over text, 1 in open water. */
  private clearance(x: number, y: number, reach: number) {
    let open = 1;
    for (const c of this.calm) {
      const dx = Math.max(0, Math.abs(x - c.x) - c.z);
      const dy = Math.max(0, Math.abs(y - c.y) - c.w);
      open = Math.min(open, clamp((Math.hypot(dx, dy) - reach * 0.55) / 45));
    }
    return open;
  }

  /** Sends a fish over or under a block of text that lies ahead of it. */
  private detour(x: number, y: number, margin: number) {
    let lane = y;
    for (const c of this.calm) {
      if (Math.abs(x - c.x) > c.z + margin * 2) continue;
      const top = c.y - c.w - margin;
      const bottom = c.y + c.w + margin;
      if (lane > top && lane < bottom) lane = lane - top < bottom - lane ? top - (lane - top) * 0.25 : bottom + (bottom - lane) * 0.25;
    }
    return lane;
  }

  private step(dt: number) {
    const roomy = clamp(this.width / 1280, 0.62, 1.1);
    for (let i = 0; i < FISH; i++) {
      const contrary = i === this.rogue ? -1 : 1;
      let ax = (contrary * (52 + (i % 7) * 5) * roomy - this.vx[i]) * 0.9;
      const lane = i === this.rogue ? 0.1 : ((i * 61) % 100) / 50 - 1;
      const home = Math.max(118, this.detour(this.x[i], this.stream(this.x[i]) + lane * this.band() * 1.15, 70 * roomy));
      let ay = (home - this.y[i]) * 0.5 - this.vy[i] * 0.9 + Math.sin(this.time * 0.5 + i) * 9;
      const near = 34 * roomy;
      for (let j = 0; j < FISH; j++) {
        if (j === i) continue;
        const dx = this.x[i] - this.x[j];
        const dy = this.y[i] - this.y[j];
        const reach = j === this.rogue || i === this.rogue ? near * 2 : near;
        if (Math.abs(dx) > reach || Math.abs(dy) > reach) continue;
        const d = Math.hypot(dx, dy) + 0.01;
        if (d < reach) {
          const push = (1 - d / reach) * 130;
          ax += (dx / d) * push * 0.5;
          ay += (dy / d) * push;
        }
      }
      const px = this.x[i] - this.pointer.x;
      const py = this.y[i] - this.pointer.y;
      const pd = Math.hypot(px, py) + 0.01;
      if (pd < 150) {
        const flee = (1 - pd / 150) * 1500;
        ax += (px / pd) * flee;
        ay += (py / pd) * flee;
      }
      this.vx[i] += ax * dt;
      this.vy[i] += ay * dt;
      const speed = Math.hypot(this.vx[i], this.vy[i]);
      if (speed > 340) {
        this.vx[i] *= 340 / speed;
        this.vy[i] *= 340 / speed;
      }
      this.x[i] += this.vx[i] * dt;
      this.y[i] += this.vy[i] * dt;
      const margin = 90;
      if (this.x[i] > this.width + margin) this.x[i] = -margin;
      if (this.x[i] < -margin) this.x[i] = this.width + margin;
    }
  }

  /** Nearest fish to a point inside the grid, or -1 when the slot is empty. */
  pick(clientX: number, clientY: number): number {
    const box = this.anchors.grid.getBoundingClientRect();
    let best = -1;
    let gap = Infinity;
    for (let i = 0; i < FISH; i++) {
      const d = Math.hypot(box.left + PLACES[i].x * box.width - clientX, (box.top + PLACES[i].y * box.height - clientY) * 1.6);
      if (d < gap) {
        gap = d;
        best = i;
      }
    }
    return gap < box.width / GROUPS / 2 ? best : -1;
  }

  frame(delta: number) {
    this.pace(delta);
    const dt = Math.min(delta, 0.04);
    this.clock += dt;
    if (!this.still) {
      this.time += dt;
      if (this.formation < 1) this.step(dt);
    }
    for (const ring of this.rings) ring.z += dt;

    const scroll = window.scrollY;
    const word = this.anchors.word.getBoundingClientRect();
    const grid = this.anchors.grid.getBoundingClientRect();
    const shore = this.anchors.shore.getBoundingClientRect();

    this.readCalm();

    const cell = grid.width / GROUPS / 2;
    const rowHeight = grid.height / ROWS;
    const roomy = clamp(this.width / 1280, 0.62, 1.1);
    const inGrid = Math.min(cell * 0.86, rowHeight * 1.7);
    const since = this.clock - this.poolSince;

    for (let i = 0; i < FISH; i++) {
      const slot = SLOTS[i];
      const raw = clamp((this.formation * 1.7 - this.delay[i]) / 0.7);
      const p = this.still ? Math.round(this.formation) : ease(raw);
      const height = ((i * 37) % 100) / 100;
      let tx = grid.left + PLACES[i].x * grid.width;
      let ty = grid.top + PLACES[i].y * grid.height;
      const dx = tx - this.pointer.x;
      const dy = ty - this.pointer.y;
      const near = Math.hypot(dx, dy) + 0.01;
      if (near < cell * 1.3 && i !== this.selected && !this.still) {
        const shove = (1 - near / (cell * 1.3)) * cell * 0.22;
        tx += (dx / near) * shove;
        ty += (dy / near) * shove;
      }
      const px = this.x[i] + (tx - this.x[i]) * p;
      const py = this.y[i] + (ty - this.y[i]) * p;

      const verdict = this.judged ? verdictOf(this.pool, i) : PASS;
      const arrived = since > 0.12 + slot.row * 0.055;
      const lone = this.judged ? 0 : i === this.rogue ? 1 - p : 0;
      const wantFail = arrived ? Number(verdict === FAIL) : this.fail[i];
      const quick = 1 - Math.exp(-dt * 7);
      this.fail[i] += (Math.max(wantFail, lone) - this.fail[i]) * quick;
      this.known[i] += ((arrived ? Number(verdict === KNOWN) : this.known[i]) - this.known[i]) * quick;

      if (arrived) this.present[i] += (Number(verdict !== ABSENT) - this.present[i]) * quick;

      let heading: number;
      if (p >= 0.995) {
        heading = arrived ? (verdict === FAIL ? Math.PI : verdict === KNOWN ? -0.95 : 0) : this.angle[i];
      } else if (p > 0.02) {
        heading = Math.atan2(py - this.shownY[i], px - this.shownX[i]);
      } else {
        heading = Math.atan2(this.vy[i], this.vx[i]);
      }
      this.angle[i] += turn(this.angle[i], heading) * (1 - Math.exp(-dt * (p >= 0.995 ? 6 : 5)));
      this.shownX[i] = px;
      this.shownY[i] = py;

      // Nothing swims up the beach.
      const afloat = p > 0.5 ? 1 : clamp((shore.top - 70 - py) / 130) * this.clearance(px, py, 60 * roomy) * clamp((py - 74) / 34);
      const free = (34 + height * 26 + (i === this.rogue ? 22 : 0)) * roomy;
      this.scale[i] += ((i === this.selected && p > 0.9 ? 1.45 : 1) - this.scale[i]) * quick;
      if (!this.still) {
        const effort = p > 0.99 ? 3.2 + this.fail[i] * 5 : 5 + Math.hypot(this.vx[i], this.vy[i]) * 0.045;
        this.swim[i] += dt * effort;
      }
      this.pose.setXYZW(i, px, py, this.angle[i], (free + (inGrid - free) * p) * this.scale[i] * this.present[i] * afloat);
      this.look.setXYZW(i, this.swim[i], height * (1 - p) + 0.12, this.fail[i], this.known[i]);
    }
    this.pose.needsUpdate = true;
    this.look.needsUpdate = true;
    this.onRogue(this.shownX[this.rogue], this.shownY[this.rogue]);

    const bed = this.bed.uniforms;
    bed.uTime.value = this.time;
    bed.uScroll.value = scroll;
    bed.uDeep.value = this.deep;
    bed.uDrop.value = this.anchors.drop.offsetTop;
    bed.uShore.value = shore.top;
    bed.uWord.value.set(word.left, word.top + scroll, word.width, word.height);
    this.school.uniforms.uPale.value = this.pale;
    this.school.uniforms.uFar.value = this.far;
    this.renderer.render(this.scene, this.camera);
  }

  dispose() {
    this.geometry.dispose();
    this.noise.dispose();
    this.bed.uniforms.uLetters.value.dispose();
    for (const material of [this.bed, this.school, this.shade]) material.dispose();
    this.renderer.dispose();
  }
}
