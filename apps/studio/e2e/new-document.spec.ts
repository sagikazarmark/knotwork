import { expect, test, waitForHydration } from "./fixtures";

test("Home, retained creation drafts and replacement of an unsaved document", async ({ page }) => {
  await page.goto("/");
  await waitForHydration(page);
  const home = page.getByTestId("document-home");
  const canvas = page.getByTestId("canvas-wrap");
  const start = home.locator(".home-choices a").filter({ hasText: "Create a Document" });
  const create = page.locator("#new-create");
  const cancel = page.locator(".creation-footer button").filter({ hasText: "Cancel" });
  const dimensions = page.locator(".creation-dimensions input");
  const dialogs = page.getByRole("dialog", { includeHidden: true });

  await expect(canvas).toHaveCount(0);
  await expect(home.locator(".home-choice-work img")).toHaveCount(2);
  await expect(home.locator(".home-bottom > section")).toHaveCount(2);
  await start.click();
  await expect(page.locator(".creation-source small")).toHaveCount(6);
  await expect(page.locator(".creation-source-icon")).toHaveCount(6);
  const tops = await dimensions.evaluateAll((fields) => fields.map((field) => field.getBoundingClientRect().top));
  expect(Math.abs(tops[0] - tops[1])).toBeLessThan(2);
  await expect.poll(() => home.evaluate((element) => !!element.closest("[inert]"))).toBe(true);
  await dimensions.first().fill("12");
  await dimensions.nth(1).fill("6");
  await cancel.click();
  await start.click();
  await expect(dimensions.first()).toHaveValue("12");
  await dimensions.nth(1).press("Enter");
  await expect(canvas).toContainText("12 by 6");

  const retained = await canvas.elementHandle();
  await canvas.press("Space");
  await page.keyboard.press("Control+n");
  await page.locator(".creation-sources button").filter({ hasText: "Free graph" }).click();
  await create.focus();
  await create.click();
  await expect(dialogs).toHaveCount(2);
  await expect(page.locator("[inert] .creation-host, .creation-host[inert]")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(create).toBeFocused();
  await cancel.click();
  expect(await canvas.evaluate((current, original) => current === original, retained)).toBe(true);
  await canvas.press("Control+z");
  await page.keyboard.press("Control+n");
  await create.click();
  await expect(dialogs).toHaveCount(2);
  await page.getByRole("button", { name: "Don’t save" }).click();
  await expect(page.locator("#free-counts")).toContainText("0 vertices, 0 edges");

  await page.keyboard.press("Control+n");
  await page.locator(".creation-tabs a").filter({ hasText: "From Template" }).click();
  await page.locator(".creation-templates button").filter({ hasText: "Trefoil" }).first().click();
  await page.setViewportSize({ width: 390, height: 844 });
  const modal = await page.locator(".creation-dialog").boundingBox();
  expect(modal?.x).toBeCloseTo(0, 0);
  expect(modal?.width).toBeCloseTo(390, 0);
  expect(await create.evaluate((button) => {
    const bottom = button.getBoundingClientRect().bottom;
    return bottom <= button.closest(".modal-box")!.getBoundingClientRect().bottom
      && bottom <= innerHeight && document.documentElement.scrollWidth <= innerWidth;
  })).toBe(true);
  await create.click();
  await expect(dialogs).toHaveCount(0);
  await expect(canvas).toContainText("3 vertices, 3 edges");
});
