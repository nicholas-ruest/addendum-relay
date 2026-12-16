import { expect, test, type Page } from "@playwright/test";
import { mkdir } from "node:fs/promises";
import path from "node:path";

const runtimeFaults = new WeakMap<Page, string[]>();

test.beforeEach(async ({ page }) => {
  const faults: string[] = [];
  runtimeFaults.set(page, faults);
  page.on("console", (message) => {
    if (message.type() === "error") faults.push(`console: ${message.text()}`);
  });
  page.on("pageerror", (error) => faults.push(`page: ${error.message}`));
  page.on("requestfailed", (request) => faults.push(`request: ${request.method()} ${request.url()} ${request.failure()?.errorText ?? "failed"}`));
  page.on("response", (response) => {
    if (response.status() >= 400) faults.push(`response: ${response.status()} ${response.url()}`);
  });
  await page.goto("");
  await expect(page.getByRole("heading", { name: /answers need another look/i })).toBeVisible();
});

test.afterEach(async ({ page }) => {
  expect(runtimeFaults.get(page) ?? [], "console, page, request, and bad-response faults").toEqual([]);
});

test("happy path edits a routed answer and records a new receipt", async ({ page }, testInfo) => {
  const before = await page.locator(".receipt strong").textContent();
  const beforeReview = await page.locator("#editor-title").textContent();
  await expect(page.locator("#impact-chart canvas")).toBeVisible();
  const screenshotDir = path.resolve("../evidence/screenshots");
  await mkdir(screenshotDir, { recursive: true });
  await page.screenshot({ path: path.join(screenshotDir, `${testInfo.project.name}-happy.png`), fullPage: false });
  await page.locator("#editor").click();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("Revised answer tied to the accepted addendum evidence.");
  await expect(page.locator("#editor")).toContainText("Revised answer tied to the accepted addendum evidence.");
  await page.getByRole("button", { name: "Accept revision" }).click();
  await expect(page.locator(".receipt strong")).not.toHaveText(before ?? "");
  await expect(page.locator("#editor-title")).not.toHaveText(beforeReview ?? "");
});

test("adversarial snapshot preserves accepted state", async ({ page }) => {
  const before = await page.locator(".receipt strong").textContent();
  page.on("dialog", (dialog) => { void dialog.accept(); });
  await page.locator("#snapshot-file").setInputFiles({ name: "hostile.json", mimeType: "application/json", buffer: Buffer.from('{"version":99,"title":"broken"}') });
  await expect(page.locator(".receipt strong")).toHaveText(before ?? "");
  await expect(page.getByText(/answers need another look/i)).toBeVisible();
});

test("script-only HTML import preserves accepted state", async ({ page }) => {
  const before = await page.locator(".receipt strong").textContent();
  page.on("dialog", (dialog) => { void dialog.accept(); });
  await page.locator("#import-file").setInputFiles({ name: "hostile.html", mimeType: "text/html", buffer: Buffer.from("<html><body><script>alert('x')</script></body></html>") });
  await expect(page.locator(".receipt strong")).toHaveText(before ?? "");
  await expect(page.locator("#editor-title")).toContainText("Edit ");
});

test("restart restores the accepted revision and receipt", async ({ page }) => {
  const beforeReview = await page.locator("#editor-title").textContent();
  await page.locator("#editor").click();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("Persistent revision after controlled reload.");
  await expect(page.locator("#editor")).toContainText("Persistent revision after controlled reload.");
  await page.getByRole("button", { name: "Accept revision" }).click();
  const receipt = await page.locator(".receipt strong").textContent();
  const nextReview = await page.locator("#editor-title").textContent();
  expect(nextReview).not.toBe(beforeReview);
  const persisted = await page.evaluate(() => localStorage.getItem("addendum-relay.workspace.v2"));
  const parsed = JSON.parse(persisted ?? "{}") as { revisions?: Array<{ accepted_text: string }> };
  expect(parsed.revisions?.some((revision) => revision.accepted_text.includes("Persistent revision after controlled reload"))).toBe(true);
  await page.reload();
  await expect(page.locator(".receipt strong")).toHaveText(receipt ?? "");
  await expect(page.locator("#editor-title")).toHaveText(nextReview ?? "");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBe(0);
});

test("successful Readability import atomically replaces the accepted change corpus", async ({ page }) => {
  const html = `<!doctype html><html><head><title>Addendum 04</title></head><body><article>
    <h1>Accepted Addendum 04</h1>
    <p>Pricing must remain valid for one hundred and twenty days after closing.</p>
    <p>The incident notification commitment is reduced to four hours.</p>
  </article></body></html>`;
  await page.locator("#import-file").setInputFiles({
    name: "addendum-04.html",
    mimeType: "text/html",
    buffer: Buffer.from(html),
  });
  await expect(page.getByText("addendum-04.html").first()).toBeVisible();
  await expect(page.getByText(/Pricing must remain valid for one hundred and twenty days/i)).toBeVisible();
  await expect.poll(async () => page.evaluate(() => {
    const raw = localStorage.getItem("addendum-relay.workspace.v2");
    return raw ? (JSON.parse(raw) as { coherence?: { epoch?: number } }).coherence?.epoch : undefined;
  })).toBe(2);
});

test("keyboard and reduced-motion semantics remain operable", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.reload();
  await expect(page.getByRole("img", { name: /graph connecting addendum changes/i })).toBeVisible();
  await expect(page.getByRole("textbox", { name: /edit r-/i })).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Skip to workspace" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#workspace$/);
  const transitionDuration = await page.getByRole("button", { name: "Import addendum" }).evaluate((element) => getComputedStyle(element).transitionDuration);
  expect(transitionDuration).toBe("0s");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBe(0);
});
