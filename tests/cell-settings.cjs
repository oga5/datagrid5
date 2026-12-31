const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({
      viewport: { width: 1440, height: 900 },
    });
    page.setDefaultTimeout(10000);
    page.on("pageerror", (error) => {
      throw error;
    });
    await page.goto(
      process.env.DEMO_URL || pathToFileURL("demo/index.html").href,
    );
    await page.waitForFunction(
      () => document.querySelector("#ready").textContent === "WASM Ready",
    );
    const cell = (r, c) => page.locator(`.cell[data-r="${r}"][data-c="${c}"]`);
    async function configure(r, c) {
      await cell(r, c).click({ button: "right" });
      await page.click("#cellOptions");
    }
    const save = () => page.click("#cellForm button.primary");
    await configure(2, 1);
    await page.selectOption("#cellType", "formula");
    assert.equal(await page.isVisible("#cellChoices"), false);
    await page.selectOption("#cellFormat", "yen");
    await page.selectOption("#cellLock", "true");
    await page.fill("#cellContent", "=D1+D2");
    await save();
    assert.equal(await cell(2, 1).innerText(), "¥21,300,000");
    await cell(2, 1).dblclick();
    assert.equal(await page.evaluate(() => editor === null), true);
    await page.click("#undo");
    assert.equal(await page.evaluate(() => model.cell_type(2, 1)), "text");
    await page.click("#redo");
    assert.equal(await cell(2, 1).innerText(), "¥21,300,000");
    await page.locator('.head[data-c="1"]').click({ button: "right" });
    await page.click("#columnLock");
    assert.equal(await cell(1, 1).getAttribute("aria-readonly"), "true");
    await configure(0, 1);
    await page.selectOption("#cellLock", "false");
    await save();
    await cell(0, 1).dblclick();
    await cell(0, 1).locator("input").fill("例外");
    await page.keyboard.press("Enter");
    await cell(0, 1).locator("input").waitFor({ state: "detached" });
    assert.equal(await cell(0, 1).innerText(), "例外");
    await page.evaluate(() => applyPaste("abc\nxyz"));
    assert.match(await page.innerText("#cellError"), /読み取り専用/);
    assert.equal(await cell(0, 1).innerText(), "例外");
    await configure(0, 1);
    await page.selectOption("#cellLock", "");
    await save();
    assert.equal(await cell(0, 1).getAttribute("aria-readonly"), "true");
    console.log("Cell settings and readonly OK");
  } finally {
    await browser.close();
  }
})();
