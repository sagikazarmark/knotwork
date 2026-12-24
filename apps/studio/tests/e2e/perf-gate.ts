// Measurement validity is mandatory even on a non-reference machine. Timing
// budgets are optional (--strict); broken/missing samples never count as fast.
export type Sample = {
  timeout: boolean; derive: number; latency: number; commit: number; last: number;
  muts: number; longest: number; longtasks: number; eventTiming: number;
};

// Evaluate after the paint window. Preserved releases predating the diagnostics
// attribute exposed the same stage total in a tooltip.
export const deriveMs = `(() => {
  const bar = document.querySelector('[data-testid=statusbar]');
  const raw = bar.dataset.deriveTimings;
  return raw ? JSON.parse(raw).compute_ms.reduce((a,b) => a+b, 0)
    : parseFloat((bar.querySelector('[title^="derive "]')?.title || '').slice(7));
})()`;

export function historyColourPolicy(args: string[]) {
  const allowLegacyColours = args.includes("--allow-legacy-colours");
  const report = args.indexOf("--json");
  if (allowLegacyColours && (!args.includes("--walk") || report < 0 || !args[report + 1] || args[report + 1].startsWith("--")))
    throw new Error("--allow-legacy-colours requires --walk and --json <baseline report>; diagnostics only");
  return { allowLegacyColours, baselineDiagnosticsOnly: allowLegacyColours };
}

export function historyColourErrors(check: { undoColoursEqual: boolean; redoColoursEqual: boolean }, policy: ReturnType<typeof historyColourPolicy>): string[] {
  if (policy.allowLegacyColours) return [];
  const errors: string[] = [];
  if (check.undoColoursEqual !== true) errors.push("Undo did not restore Strand colours");
  if (check.redoColoursEqual !== true) errors.push("Redo did not restore Strand colours");
  return errors;
}

export function sampleErrors(samples: Sample[], expected: number): string[] {
  const errors: string[] = [];
  if (!Number.isInteger(expected) || expected < 1 || samples.length !== expected)
    errors.push(`expected ${expected} samples, received ${samples.length}`);
  Array.from(samples).forEach((sample, i) => {
    if (!sample || sample.timeout !== false) errors.push(`sample ${i}: timeout or missing result`);
    for (const key of ["derive", "latency", "commit", "last", "muts", "longest", "longtasks", "eventTiming"] as const)
      if (!Number.isFinite(sample?.[key]) || sample[key] < 0) errors.push(`sample ${i}: invalid ${key}`);
    if (!(sample?.latency > 0) || !(sample?.muts > 0) || sample?.latency < sample?.last || sample?.commit > sample?.last)
      errors.push(`sample ${i}: no completed paint`);
  });
  return errors;
}

export function stats(xs: number[]) {
  if (!xs.length || Array.from(xs).some(x => !Number.isFinite(x) || x < 0)) throw new Error("missing or invalid performance samples");
  const s = [...xs].sort((a, b) => a - b);
  const q = (p: number) => s[Math.min(s.length - 1, Math.floor(p * (s.length - 1) + 0.5))];
  return { n: s.length, min: s[0], median: q(0.5), p90: q(0.9), max: s[s.length - 1] };
}
