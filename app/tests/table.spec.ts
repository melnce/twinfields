import { expect, test, type Page } from "@playwright/test";
test.beforeEach(async ({ page }) => {
  page.on("pageerror", (e) => { throw e; });
  await page.route(/^https:/, (r) => r.abort());
});
const open = (page: Page, scene: string) => page.goto(`/?scene=${scene}`);

test("plays a unit from hand with two clicks", async ({ page }) => {
  await open(page, "main");
  const card = page.locator(".hand .card", { hasText: "First Mate" });
  await card.click();
  await expect(page.locator("#options button").first()).toContainText("Play First Mate (3 Energy)");
  await card.click();
  await expect(page.locator(".home.you .perm", { hasText: "First Mate" })).toBeVisible();
  await expect(page.locator(".hand .card")).toHaveCount(4);
  await expect(page.locator("#last")).toHaveText("You play First Mate");
});
test("moves a unit: select, then click a battlefield", async ({ page }) => {
  await open(page, "main");
  await page.locator(".home.you .perm", { hasText: "Pit Rookie" }).click();
  await expect(page.locator(".field.target")).toHaveCount(2);
  await page.locator(".field.bf0 .ribbon").click();
  await expect(page.locator(".field.bf0 .perm.you")).toHaveCount(2);
});
test("drags a unit onto a battlefield and a card onto the table", async ({ page }) => {
  await open(page, "main");
  await page.locator(".home.you .perm", { hasText: "Pit Rookie" }).dragTo(page.locator(".field.bf1 .line.you"));
  await expect(page.locator(".field.bf1 .perm.you")).toHaveCount(1);
  await page.locator(".hand .card", { hasText: "First Mate" }).dragTo(page.locator(".field.bf0 .ribbon"));
  await expect(page.locator(".home.you .perm", { hasText: "First Mate" })).toBeVisible();
  await expect(page.locator(".ghost")).toHaveCount(0);
});
test("picks a target", async ({ page }) => {
  await open(page, "target");
  await page.locator(".field.bf1 .perm.you").click();
  await expect(page.locator(".field.bf1 .perm.you .mt")).toHaveText("11");
});
test("mulligan marks cards and continues", async ({ page }) => {
  await open(page, "mulligan");
  await page.locator(".mull-cards .card").nth(1).click();
  await expect(page.locator(".mull-cards .replace")).toHaveCount(1);
  await page.locator("#overlay .act").click();
  await expect(page.locator("#overlay")).toBeHidden();
});
test("help, log, trash and card preview open", async ({ page }) => {
  await open(page, "main");
  await page.getByRole("button", { name: "Rules for LoR players" }).click();
  await expect(page.locator("dialog")).toContainText("The last point");
  await page.locator("dialog").getByRole("button", { name: "Close" }).click();
  await page.locator(".home.you .counts button").click();
  await expect(page.locator(".pile .card")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await page.locator(".field.bf0 .perm.you").hover();
  await expect(page.locator("#tip")).toContainText("Opponents pay this much extra Power");
});
test("picks decks, plays a whole game against the bot, and can undo", async ({ page }) => {
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.clock.install();
  await page.goto("/");
  await page.locator(".portrait", { hasText: "Azir" }).click();
  await page.getByRole("button", { name: "For the bot" }).click();
  await page.locator(".portrait", { hasText: "Fiora" }).click();
  await expect(page.locator("#go")).toHaveText("Azir against Fiora: play");
  await page.goto("/?seed=7&decks=azir-vegas-top4,fiora-vegas-top8");
  await page.locator("#overlay .act").click();
  let undone = false;
  for (let i = 0; i < 1500; i++) {
    if (await page.locator("#overlay.end").isVisible()) break;
    await expect(page.locator("#error")).toBeHidden();
    // Clicks only what the screen offers, in the order a hasty player might.
    const did = await page.evaluate((n) => {
      const q = (s: string) => [...document.querySelectorAll<HTMLElement>(s)].filter((e) => e.offsetParent !== null || getComputedStyle(e).position === "fixed");
      const over = q("#overlay .card.target, #overlay .act");
      const act = q("#options button:not(.quiet), #table .target");
      const live = q("#table .live:not(.selected)");
      const main = q("#primary [data-key]");
      const el = over[0] ?? act[n % Math.max(1, act.length)] ?? (n % 4 ? live[n % Math.max(1, live.length)] : undefined) ?? main[0] ?? live[0];
      el?.click();
      return Boolean(el);
    }, i);
    if (!did) await page.clock.runFor(1600);
    if (!undone && i > 15 && await page.locator("#undo").isVisible() && await page.locator("#primary [data-key]").isVisible()) { await page.locator("#undo").click(); undone = true; }
  }
  await expect(page.locator("#overlay.end")).toBeVisible();
  expect(undone).toBe(true);
});
