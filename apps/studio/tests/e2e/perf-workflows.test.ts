import { describe, expect, test } from 'bun:test';
import { budgetsFrom, deadline, DEFAULT_BUDGETS, frameStats, freeDocument, parseArgs, plateau, sampleErrors, type WorkflowSample } from './perf-workflows-model.ts';
import { PROBE } from './perf-workflows-probe.ts';
import { runInNewContext } from 'node:vm';

const valid = (): WorkflowSample => ({ name: 'move', firstReadyMs: 20, finalPaintMs: 30, completionMs: 450, longestTaskMs: 0,
  longtasks: 0, mutations: 3, frames: [16, 17, 16], timeout: false, idle: true, changed: true });

// Small deterministic DOM/CDP-free probe seam: exercise the injected state
// machine, particularly cleanup ordering and timeout/error outcomes.
function probeHarness(duplicateFrames = false) {
  const listeners = new Map<string, Set<() => void>>();
  const observers = new Set<any>();
  class Element {
    closest() { return this; }
    matches() { return true; }
  }
  class MutationObserver {
    constructor(public callback: (records: any[]) => void) {}
    observe() { observers.add(this); }
    disconnect() { observers.delete(this); }
  }
  class PerformanceObserver {
    static supportedEntryTypes = ['longtask'];
    observe() {}
    takeRecords() { return []; }
  }
  let frameCalls = 0, timestamp = performance.now();
  const context: any = { performance, Element, MutationObserver, PerformanceObserver,
    WebAssembly: { Memory: WebAssembly.Memory, instantiate: WebAssembly.instantiate, instantiateStreaming: WebAssembly.instantiateStreaming },
    setTimeout, clearTimeout, setInterval, clearInterval,
    requestAnimationFrame: (fn: (timestamp: number) => void) => setTimeout(() => {
      if (!duplicateFrames || frameCalls++ % 2 === 0) timestamp = performance.now();
      fn(timestamp);
    }, 5), cancelAnimationFrame: clearTimeout,
    document: { documentElement: new Element(), querySelector: () => null },
    addEventListener: (name: string, fn: () => void) => { if (!listeners.has(name)) listeners.set(name, new Set()); listeners.get(name)!.add(fn); },
    removeEventListener: (name: string, fn: () => void) => listeners.get(name)?.delete(fn),
  };
  context.window = context;
  runInNewContext(PROBE, context);
  const arm = (o: any) => runInNewContext(`__workflows.arm({...${JSON.stringify(o)},ready:()=>(${o.ready}),done:()=>(${o.done})})`, context);
  return {
    p: context.__workflows,
    arm,
    start() { for (const fn of listeners.get('keydown') ?? []) fn(); },
    mutate() { for (const o of observers) o.callback([{ target: new Element(), addedNodes: [], type: 'attributes', attributeName: 'd' }]); },
    listenerCount: () => listeners.get('keydown')?.size ?? 0,
  };
}

describe('injected measurement lifecycle (no browser)', () => {
  test('duplicate presentation ticks are diagnostic, not extra zero-time frames', async () => {
    const h = probeHarness(true);
    h.arm({ name: 'duplicate', root: 'canvas', ready: 'true', done: 'true', quiet: 60, timeout: 500 });
    h.start(); h.mutate();
    const s = await h.p.result;
    expect(s.duplicateFrameCallbacks).toBeGreaterThan(0);
    expect(s.frames.every((n: number) => n > 0)).toBe(true);
    expect(sampleErrors([{ ...s, changed: true }], 1)).toEqual([]);
  });
  test('completion predicates can inspect the active sample before cleanup', async () => {
    const h = probeHarness();
    h.arm({ name: 'move', root: 'canvas', ready: '__workflows.active.geometryMutations > 0', done: '__workflows.active.geometryMutations > 0', quiet: 30, timeout: 500 });
    h.start(); h.mutate();
    const s = await h.p.result;
    expect(sampleErrors([{ ...s, changed: true }], 1)).toEqual([]);
    expect(h.p.active).toBeNull();
    expect(h.listenerCount()).toBe(0);
  });
  test('missing readiness produces a timeout, never a successful zero sample', async () => {
    const h = probeHarness();
    h.arm({ name: 'missing', root: 'canvas', ready: 'false', done: 'false', quiet: 10, timeout: 30 });
    h.start(); h.mutate();
    const s = await h.p.result;
    expect(s.timeout).toBe(true);
    expect(s.firstReadyMs).toBeNull();
    expect(sampleErrors([{ ...s, changed: true }], 1).length).toBeGreaterThan(0);
  });
  test('predicate runtime errors reject and remove input listeners', async () => {
    const h = probeHarness();
    h.arm({ name: 'broken', root: 'canvas', ready: 'missingFunction()', done: 'false', quiet: 10, timeout: 500 });
    h.start(); h.mutate();
    await expect(h.p.result).rejects.toThrow('missingFunction');
    expect(h.listenerCount()).toBe(0);
  });
});

describe('workflow measurement validity is independent of strict budgets', () => {
  test('accepts real, complete samples and zero observed long tasks', () => {
    expect(sampleErrors([valid()], 1)).toEqual([]);
  });
  test('rejects missing samples, no-op mutations, errors and bad clock order', () => {
    expect(sampleErrors([], 1)).toContain('missing samples: expected 1, got 0');
    for (const patch of [
      { changed: false }, { mutations: 0 }, { timeout: true }, { idle: false },
      { firstReadyMs: null }, { firstReadyMs: 0 }, { finalPaintMs: 10 },
      { completionMs: 10 }, { longestTaskMs: NaN }, { completionMs: Infinity },
      { frames: [] }, { frames: [16, 0] }, { frames: [16, NaN] },
    ]) expect(sampleErrors([{ ...valid(), ...patch } as WorkflowSample], 1).length).toBeGreaterThan(0);
  });
  test('deadline rejects unresponsive CDP rather than leaving a hanging replay', async () => {
    await expect(deadline(new Promise(() => {}), 5, 'CDP')).rejects.toThrow('timeout: CDP');
    expect(await deadline(Promise.resolve(42), 100, 'CDP')).toBe(42);
  });
  test('frame cadence accounts for stalls, not only frame count', () => {
    expect(frameStats(Array(60).fill(1000 / 60)).fps).toBeCloseTo(60);
    const slow = frameStats([16, 16, 16, 500]);
    expect(slow.fps).toBeLessThan(10);
    expect(slow.p95Ms).toBe(500);
    expect(() => frameStats([])).toThrow();
  });
});

describe('retained memory plateau', () => {
  test('warmup high-water capacity is not a leak or JS live heap', () => {
    const capacities = [10, 90, 100, 100, 100, 100, 100, 100, 100];
    expect(plateau(capacities, 3, 10, 1).pass).toBe(true);
    const js = plateau([3, 6, 8, 8, 9, 8, 9, 8, 9], 3, 2, 1);
    expect(js.pass).toBe(true);
    expect(js.growth).toBe(1);
  });
  test('rejects both steady retention and a late capacity jump', () => {
    expect(plateau([0, 0, 0, 10, 20, 30, 40, 50, 60], 3, 100, 5).pass).toBe(false);
    expect(plateau([0, 0, 0, 10, 10, 10, 10, 10, 100], 3, 50, 100).pass).toBe(false);
    expect(() => plateau([1, 2, 3], 0, 1, 1)).toThrow();
    expect(() => plateau([1, 2, 3, 4, 5, NaN], 0, 1, 1)).toThrow();
  });
});

describe('configuration and fixtures', () => {
  test('flags before positional release directory do not become the directory', () => {
    const args = parseArgs(['--cpu', '1', '--runs', '3', '--label', 'main release', '/tmp/public', '--json', '/tmp/report.json']);
    expect(args.dir).toBe('/tmp/public');
    expect(args.label).toBe('main release');
    expect(args.runs).toBe(3);
    expect(args.cpu).toBe(1);
    expect(() => parseArgs(['--json'])).toThrow();
    expect(() => parseArgs(['--runs', 'NaN'])).toThrow();
    expect(() => parseArgs(['--cycles', '5'])).toThrow();
    expect(() => parseArgs(['--unknown'])).toThrow();
  });
  test('budget overrides reject typo, null, negative and nonfinite limits', () => {
    expect(budgetsFrom({ dialogReadyMs: 700 })).toEqual({ ...DEFAULT_BUDGETS, dialogReadyMs: 700 });
    for (const value of [null, [], { typo: 3 }, { editTaskMs: -1 }, { editTaskMs: Infinity }]) expect(() => budgetsFrom(value)).toThrow();
  });
  test('large Free graph has unique vertices/edges, connected endpoints, planar horizontal/vertical edges', () => {
    const base = { meta: { template: true }, style: { background: '#ffffff' } };
    const doc = freeDocument(base, 40, 'large');
    const { vertices, edges } = doc.design.source;
    expect(vertices.length).toBe(1600);
    expect(edges.length).toBe(3120);
    const points = new Map(vertices.map(v => [v.id, v.at]));
    expect(points.size).toBe(vertices.length);
    expect(new Set(edges.map(e => e.id)).size).toBe(edges.length);
    const neighbours = new Map(vertices.map(v => [v.id, [] as string[]]));
    for (const edge of edges) {
      const a = points.get(edge.from)!, b = points.get(edge.to)!;
      expect(Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1])).toBe(10);
      expect(a[0] === b[0] || a[1] === b[1]).toBe(true);
      neighbours.get(edge.from)!.push(edge.to); neighbours.get(edge.to)!.push(edge.from);
    }
    const seen = new Set<string>(), queue = ['v0'];
    while (queue.length) {
      const v = queue.pop()!;
      if (seen.has(v)) continue;
      seen.add(v); queue.push(...neighbours.get(v)!);
    }
    expect(seen.size).toBe(vertices.length);
    expect(base.meta.template).toBe(true);
    expect(doc.meta).toEqual({ title: 'large' });
  });
  test('injected probe is plain JavaScript with no syntax errors', () => {
    expect(() => new Function(PROBE)).not.toThrow();
  });
});
