import { expect, test } from "bun:test";
import { taskWindow } from "./perf-small-tasks.ts";

test("deferred disposal after a fast paint still fails the strict task budget", () => {
  // Exercise the same serialized function injected into the browser replay.
  const browserWindow = new Function(`return (${taskWindow.toString()});`)() as typeof taskWindow;
  const result = browserWindow([
    { start: 0, dur: 150 }, // before this measurement
    { start: 190, dur: 60 }, // input delivered in an already-running task
    { start: 280, dur: 130 }, // disposal after the paint at 260
    { start: 510, dur: 200 }, // next measurement, after completion
  ], 200, 260, 500);
  expect(result.longest).toBe(130);
  expect(result.longest <= 100).toBe(false);
  expect(result.longtasks).toBe(2);
  expect(result.postPaintLongest).toBe(130);
  expect(result.postPaintLongtasks).toBe(1);
  expect(result.postPaintTaskTime).toBe(130);
});

test("post-paint diagnostics include the tail of a task spanning paint", () => {
  expect(taskWindow([{ start: 230, dur: 60 }], 200, 260, 500)).toEqual({
    longest: 60, longtasks: 1, postPaintLongest: 0, postPaintLongtasks: 0, postPaintTaskTime: 30,
  });
  expect(taskWindow([], 200, 260, 500).longest).toBe(0);
});
