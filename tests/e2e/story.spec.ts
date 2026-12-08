import { expect, test } from "@playwright/test";

test("happy path opens a river, compares a bend, and captures evidence", async ({ page }, testInfo) => {
  const errors: string[] = [];
  page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await expect(page.getByRole("heading", { name: /no current yet/i })).toBeVisible();
  await page.getByRole("button", { name: "Explore the sample" }).click();
  await expect(page.getByRole("heading", { name: "The Lantern Crossing" })).toBeVisible();
  await page.getByRole("button", { name: /Passage 3/ }).click();
  await page.getByRole("button", { name: /Compare this bend/ }).click();
  await expect(page.getByText(/Comparing original order/)).toBeVisible();
  const viewport = testInfo.project.name === "mobile" ? "mobile" : "desktop";
  await page.screenshot({ path: `docs/screenshots/${viewport}.png`, fullPage: true, animations: "disabled" });
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(1);
  expect(errors).toEqual([]);
});

test("adversarial text preserves accepted story", async ({ page }) => {
  await page.goto("./");
  await page.getByRole("button", { name: "Explore the sample" }).click();
  const receipt = await page.locator(".receipt code").textContent();
  await page.getByRole("button", { name: "Paste a story" }).click();
  await page.getByLabel("Story title").fill("");
  await page.getByRole("textbox", { name: "Passages", exact: true }).fill("one\n\ntwo\n\nthree");
  await page.getByRole("button", { name: "Analyze in Rust" }).click();
  await expect(page.getByRole("alert")).toContainText("Accepted state preserved");
  await expect(page.locator(".receipt code")).toHaveText(receipt ?? "");
});

test("restart restores validated accepted project", async ({ page }) => {
  await page.goto("./");
  await page.getByRole("button", { name: "Explore the sample" }).click();
  await page.getByRole("button", { name: /Passage 2/ }).click();
  await page.getByRole("button", { name: /Compare this bend/ }).click();
  const receipt = await page.locator(".receipt code").textContent();
  await page.reload();
  await expect(page.locator(".receipt code")).toHaveText(receipt ?? "");
  await expect(page.getByText(/Validated project restored locally/)).toBeVisible();
});

test("empty, focus, escape, PDF rejection, reduced motion, and semantics", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/no current yet/i);
  await page.getByRole("button", { name: "Paste a story" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(page.getByLabel("Story title")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(page.getByRole("button", { name: "Close" })).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(page.getByRole("button", { name: "Analyze in Rust" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Close" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await page.getByRole("button", { name: "Explore the sample" }).click();
  await expect(page.getByRole("img", { name: /Story momentum current/ })).toBeVisible();
  expect(await page.locator(".river-line").first().evaluate((node) => getComputedStyle(node).animationName)).toBe("none");
  await page.locator('input[type="file"][accept*="pdf"]').setInputFiles({ name: "not.pdf.txt", mimeType: "text/plain", buffer: Buffer.from("not pdf") });
  await expect(page.getByRole("alert")).toContainText("Choose a PDF");

  const colors = await page.evaluate(() => {
    const style = getComputedStyle(document.body);
    return { foreground: style.color, background: style.backgroundColor };
  });
  const rgb = (value: string) => value.match(/\d+/g)?.slice(0, 3).map(Number) ?? [];
  const luminance = (channels: number[]) => {
    const linear = channels.map((channel) => {
      const normalized = channel / 255;
      return normalized <= 0.04045 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * (linear[0] ?? 0) + 0.7152 * (linear[1] ?? 0) + 0.0722 * (linear[2] ?? 0);
  };
  const foreground = luminance(rgb(colors.foreground));
  const background = luminance(rgb(colors.background));
  expect((Math.max(foreground, background) + 0.05) / (Math.min(foreground, background) + 0.05)).toBeGreaterThanOrEqual(4.5);
});

test("WASM load failure blocks analysis without a semantic fallback", async ({ page }) => {
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("./");
  await expect(page.getByRole("alert")).toContainText("Rust/WASM initialization blocked");
  await expect(page.getByText(/no JavaScript fallback is active/i)).toBeVisible();
  await expect(page.getByRole("button", { name: "Explore the sample" })).toBeVisible();
});

