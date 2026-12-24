import { expect, test } from "bun:test";
import toggle from "daisyui/components/toggle/object.js";
import { inputToggleRules } from "../scripts/input-toggle.mjs";

test("native toggle keeps upstream declarations and excludes only wrapper selectors", () => {
  const before = JSON.stringify(toggle);
  const filtered = inputToggleRules();
  const layer = "@layer daisyui.l1.l2.l3";
  const base = toggle[".toggle"][layer];
  const native = filtered[".toggle"][layer];
  expect(native["&:checked, &[aria-checked=\"true\"]"]).toEqual(
    base['&:checked, &[aria-checked="true"], &:has(> input:checked)'],
  );
  expect(native["&:focus-visible"]).toEqual(base["&:focus-visible, &:has(:focus-visible)"]);
  expect(native["&:before"]).toEqual(base["&:before"]);
  expect(native["&:disabled"]).toEqual(base["&:disabled"]);
  expect(filtered[".toggle-sm"]["@layer daisyui.l1.l2"]['&:is([type="checkbox"])']["--size"]).toBeDefined();
  expect(JSON.stringify(filtered)).not.toContain(":has(");
  expect(JSON.stringify(filtered)).not.toContain(":nth-child");
  expect(JSON.stringify(toggle)).toBe(before);
});

test("app uses only native input toggles and no excluded fab/stack component", async () => {
  // Class values are complete Rust literals. Check the RSX element
  // associated with each class rather than matching words such as fab-body.
  let toggles = 0;
  for (const path of new Bun.Glob("src/**/*.rs").scanSync({ cwd: import.meta.dir + "/.." })) {
    const source = await Bun.file(import.meta.dir + "/../" + path).text();
    for (const match of source.matchAll(/class:\s*"([^"]*)"/g)) {
      const classes = match[1].split(/\s+/);
      expect(classes, path).not.toContain("fab");
      expect(classes, path).not.toContain("stack");
      if (classes.includes("toggle")) {
        const prefix = source.slice(0, match.index);
        expect(prefix.match(/(\w+)\s*\{[^{}]*$/)?.[1], path).toBe("input");
        toggles++;
      }
    }
  }
  expect(toggles).toBeGreaterThan(0);
});
