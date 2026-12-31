const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    page.setDefaultTimeout(10000);
    page.on("pageerror", (error) => { throw error; });
    await page.goto(process.env.DEMO_URL || pathToFileURL("demo/index.html").href);
    await page.waitForFunction(() => document.querySelector("#ready").textContent === "WASM Ready");
    await page.evaluate(() => { grid.scrollLeft = 400; draw(true); });
    await page.waitForTimeout(150);
    const cell = page.locator('.cell[data-r="0"][data-c="7"]');
    const input = cell.locator("input:not(.date-picker)");
    const displayed = await cell.innerText();
    assert.match(displayed, /^\d{4}-\d{2}-\d{2}$/);
    await cell.dblclick();
    assert.equal(await input.evaluate((el) => el.type), "text");
    assert.equal(await input.inputValue(), displayed);
    await input.fill("2026-10-12");
    await input.press("Enter");
    await page.waitForFunction(() => document.querySelector(".cell.selected")?.textContent === "2026-10-12");
    await cell.dblclick();
    assert.equal(await input.inputValue(), "2026-10-12");
    await cell.locator(".date-trigger").click();
    await page.keyboard.press("Escape");
    await cell.locator(".date-picker").evaluate((picker) => {
      picker.value = "2028-02-29";
      picker.dispatchEvent(new Event("input"));
    });
    assert.equal(await input.inputValue(), "2028-02-29");
    await input.fill("2026-02-30");
    await input.press("Enter");
    await page.locator("#cellError").waitFor();
    await input.waitFor({ state: "detached" });
    assert.equal(await cell.innerText(), "2026-10-12");
    for (const sep of ["/", ".", "", "-"]) {
      const format = ["YYYY", "MM", "DD"].join(sep);
      const expected = ["2026", "10", "12"].join(sep);
      await page.selectOption("#dateFormat", format);
      await page.waitForFunction((text) =>
        document.querySelector('.cell[data-r="0"][data-c="7"]').textContent === text, expected);
      await cell.dblclick();
      assert.equal(await input.inputValue(), expected);
      await cell.locator(".date-trigger").click();
      assert.equal(await cell.locator(".date-picker").inputValue(), "2026-10-12");
      await page.keyboard.press("Escape");
      await cell.locator(".date-picker").evaluate((picker) => {
        picker.value = "2028-02-29";
        picker.dispatchEvent(new Event("input"));
      });
      assert.equal(await input.inputValue(), ["2028", "02", "29"].join(sep));
      await input.press("Enter");
      await input.waitFor({ state: "detached" });
      assert.equal(await cell.innerText(), ["2028", "02", "29"].join(sep));
      await cell.dblclick();
      await input.fill(expected);
      await input.press("Enter");
      await input.waitFor({ state: "detached" });
      assert.equal(await cell.innerText(), expected);
    }
    console.log("Date editor OK");
  } finally {
    await browser.close();
  }
})();
