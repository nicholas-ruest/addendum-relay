import { expect, test } from "@playwright/test";
import { mkdir } from "node:fs/promises";
import path from "node:path";

test.beforeEach(async ({ page }) => {
  await page.goto("");
  await expect(page.getByRole("heading", { name: /answers need another look/i })).toBeVisible();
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
