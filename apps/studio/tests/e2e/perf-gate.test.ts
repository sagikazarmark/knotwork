import { expect, test } from "bun:test";
import { historyColourErrors, historyColourPolicy, sampleErrors, stats, type Sample } from "./perf-gate.ts";

const valid: Sample = { timeout: false, derive: 2, latency: 10, commit: 3, last: 8, muts: 2, longest: 0, longtasks: 0, eventTiming: 0 };

test("walk Undo and Redo colours are mandatory by default", () => {
  const policy = historyColourPolicy(["--walk"]);
  expect(policy).toEqual({ allowLegacyColours: false, baselineDiagnosticsOnly: false });
  expect(historyColourErrors({ undoColoursEqual: false, redoColoursEqual: true }, policy)).toEqual(["Undo did not restore Strand colours"]);
  expect(historyColourErrors({ undoColoursEqual: true, redoColoursEqual: false }, policy)).toEqual(["Redo did not restore Strand colours"]);
  expect(historyColourErrors({ undoColoursEqual: true, redoColoursEqual: true }, policy)).toEqual([]);
});

test("legacy colours require an explicit diagnostic baseline report", () => {
  expect(() => historyColourPolicy(["--walk", "--allow-legacy-colours"])).toThrow();
  expect(() => historyColourPolicy(["--walk", "--allow-legacy-colours", "--json"])).toThrow();
  expect(() => historyColourPolicy(["--allow-legacy-colours", "--json", "baseline.json"])).toThrow();
  const policy = historyColourPolicy(["--walk", "--allow-legacy-colours", "--json", "baseline.json"]);
  expect(policy).toEqual({ allowLegacyColours: true, baselineDiagnosticsOnly: true });
  expect(historyColourErrors({ undoColoursEqual: false, redoColoursEqual: false }, policy)).toEqual([]);
  expect(sampleErrors([{ ...valid, timeout: true }], 1).length).toBeGreaterThan(0);
});

test("a measured fast paint is valid even without long tasks or Event Timing entries", () => {
  expect(sampleErrors([valid], 1)).toEqual([]);
  expect(stats([10, 20, 30]).median).toBe(20);
});
test("timeouts, missing samples and non-finite measurements cannot pass as fast", () => {
  for (const sample of [{ ...valid, timeout: true }, { ...valid, derive: NaN }, { ...valid, latency: -1 },
    { ...valid, latency: 0 }, { ...valid, muts: 0 }, { ...valid, latency: 7 }, { ...valid, commit: 9 }])
    expect(sampleErrors([sample], 1).length).toBeGreaterThan(0);
  expect(sampleErrors([], 1).length).toBeGreaterThan(0);
  expect(sampleErrors([valid], 2).length).toBeGreaterThan(0);
  expect(sampleErrors(new Array<Sample>(1), 1).length).toBeGreaterThan(0);
  expect(() => stats([])).toThrow();
  expect(() => stats([NaN])).toThrow();
  expect(() => stats(new Array<number>(1))).toThrow();
});
