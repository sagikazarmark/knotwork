// Pure contracts shared by the target5 replay and its build-free tests.
export const DEFAULT_BUDGETS = {
  editTaskMs: 100,
  panFps: 30, // 200×200 pan/zoom at LOD
  // Default acceptance thresholds for workflow tests.
  adoptionReadyMs: 1000,
  adoptionCompleteMs: 5000,
  vertexReadyMs: 500,
  vertexCompleteMs: 2000,
  dialogReadyMs: 500,
  dialogCompleteMs: 2000,
  frameP95Ms: 100,
  jsTailGrowthBytes: 16 * 1024 ** 2,
  jsSlopeBytesPerCycle: 1024 ** 2,
  wasmTailGrowthBytes: 64 * 1024 ** 2,
  wasmSlopeBytesPerCycle: 4 * 1024 ** 2,
};
export type Budgets = typeof DEFAULT_BUDGETS;

export function budgetsFrom(value: unknown): Budgets {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('budgets must be an object');
  const out = { ...DEFAULT_BUDGETS };
  for (const [key, n] of Object.entries(value)) {
    if (!(key in out) || typeof n !== 'number' || !Number.isFinite(n) || n <= 0)
      throw new Error(`invalid budget ${key}: ${n}`);
    out[key as keyof Budgets] = n;
  }
  return out;
}

export function parseArgs(args: string[]) {
  const out = { dir: '', json: '', label: '', budgets: '', strict: false, cpu: 4, runs: 5, cycles: 9, warmup: 3, side: 40, gestureMs: 3000 };
  const strings = new Map([['--json', 'json'], ['--label', 'label'], ['--budgets', 'budgets']] as const);
  const numbers = new Map([['--cpu', 'cpu'], ['--runs', 'runs'], ['--cycles', 'cycles'], ['--warmup', 'warmup'], ['--free-side', 'side'], ['--gesture-ms', 'gestureMs']] as const);
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg === '--strict') { out.strict = true; continue; }
    if (strings.has(arg as any) || numbers.has(arg as any)) {
      const value = args[++i];
      if (!value || value.startsWith('--')) throw new Error(`missing value for ${arg}`);
      const s = strings.get(arg as any);
      if (s) out[s] = value;
      else {
        const n = Number(value);
        if (!Number.isInteger(n) || n < 1) throw new Error(`${arg} must be a positive integer`);
        out[numbers.get(arg as any)!] = n;
      }
    } else if (arg.startsWith('-') || out.dir) throw new Error(`unexpected argument: ${arg}`);
    else out.dir = arg;
  }
  if (out.cycles - out.warmup < 6) throw new Error('memory plateau needs at least six post-warmup cycles');
  if (out.side < 20 || out.side > 100) throw new Error('--free-side must be 20..100');
  if (out.gestureMs < 2000) throw new Error('--gesture-ms must be at least 2000');
  return out;
}

/** A connected planar rectangular Free graph; 10 mm edges, no coincident vertices. */
export function freeDocument(base: any, side: number, title: string) {
  if (!Number.isInteger(side) || side < 2) throw new Error('invalid Free graph side');
  const vertices = [], edges = [];
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) {
    const n = y * side + x;
    vertices.push({ id: `v${n}`, at: [25 + x * 10, 25 + y * 10] });
    for (const to of [x + 1 < side ? n + 1 : null, y + 1 < side ? n + side : null])
      if (to !== null) edges.push({ id: `e${edges.length}`, from: `v${n}`, to: `v${to}`, state: 'cross' });
  }
  return { ...structuredClone(base), meta: { title }, design: { source: { kind: 'free', units: 'mm', vertices, edges } } };
}

export function gridDocument(base: any, side: number, title: string) {
  return { ...structuredClone(base), meta: { title }, design: { source: { kind: 'grid', cols: side, rows: side, border: 'closed', breaks: [] } } };
}

export interface WorkflowSample {
  name: string;
  firstReadyMs: number;
  finalPaintMs: number;
  completionMs: number;
  longestTaskMs: number;
  longtasks: number;
  mutations: number;
  frames: number[];
  timeout: boolean;
  idle: boolean;
  changed: boolean;
}

export function sampleErrors(samples: WorkflowSample[], expected: number): string[] {
  const errors = [];
  if (samples.length !== expected) errors.push(`missing samples: expected ${expected}, got ${samples.length}`);
  for (const [i, s] of samples.entries()) {
    const bad = (text: string) => errors.push(`${s?.name ?? i}: ${text}`);
    if (!s) { bad('missing sample'); continue; }
    for (const key of ['firstReadyMs', 'finalPaintMs', 'completionMs', 'longestTaskMs', 'longtasks', 'mutations'] as const)
      if (!Number.isFinite(s[key]) || s[key] < 0) bad(`invalid ${key}`);
    if (s.timeout !== false || s.idle !== true) bad('timeout or incomplete work');
    if (s.changed !== true || !(s.mutations > 0)) bad('no real mutation');
    if (!(s.firstReadyMs > 0 && s.finalPaintMs >= s.firstReadyMs && s.completionMs >= s.finalPaintMs)) bad('invalid timing order');
    if (!Array.isArray(s.frames) || s.frames.length < 2 || s.frames.some(n => !Number.isFinite(n) || n <= 0)) bad('missing/invalid frame samples');
  }
  return errors;
}

export function frameStats(frames: number[]) {
  if (frames.length < 2 || frames.some(n => !Number.isFinite(n) || n <= 0)) throw new Error('missing/invalid frames');
  const sorted = [...frames].sort((a, b) => a - b);
  return { n: frames.length, fps: 1000 * frames.length / frames.reduce((a, b) => a + b, 0), p95Ms: sorted[Math.ceil(sorted.length * .95) - 1], maxMs: sorted.at(-1)! };
}

/** Retained post-GC snapshots at equal workload boundaries, never peak memory. */
export function plateau(values: number[], warmup: number, growthLimit: number, slopeLimit: number) {
  if (!Number.isInteger(warmup) || warmup < 0 || values.length - warmup < 6 || values.some(n => !Number.isFinite(n) || n < 0))
    throw new Error('missing/invalid memory plateau samples');
  const tail = values.slice(warmup), n = tail.length;
  const x = (n - 1) / 2, mean = tail.reduce((a, b) => a + b, 0) / n;
  const slope = tail.reduce((s, y, i) => s + (i - x) * (y - mean), 0) / tail.reduce((s, _, i) => s + (i - x) ** 2, 0);
  const growth = Math.max(...tail) - Math.min(...tail);
  return { tail, growth, slopeBytesPerCycle: slope, growthLimit, slopeLimit, pass: growth <= growthLimit && slope <= slopeLimit };
}

export async function deadline<T>(work: Promise<T>, ms: number, label: string): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([work, new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error(`timeout: ${label}`)), ms); })]);
  } finally { clearTimeout(timer); }
}
