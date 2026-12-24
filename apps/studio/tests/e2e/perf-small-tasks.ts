export interface LongTask { start: number; dur: number }

/** The strict edit window includes deferred work until quiet completion. */
export function taskWindow(tasks: LongTask[], start: number, paint: number, completion: number) {
  const measured = tasks.filter(t => t.start + t.dur >= start && t.start < completion);
  const postPaint = measured.filter(t => t.start >= paint);
  return {
    longest: Math.max(0, ...measured.map(t => t.dur)),
    longtasks: measured.length,
    postPaintLongest: Math.max(0, ...postPaint.map(t => t.dur)),
    postPaintLongtasks: postPaint.length,
    postPaintTaskTime: measured.reduce((ms, t) => ms + Math.max(0, Math.min(t.start + t.dur, completion) - Math.max(t.start, paint)), 0),
  };
}
