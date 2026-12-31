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
    const head = (r) => page.locator(`.num[data-r="${r}"]`);
    const select = async (a, b) => {
      await head(a).click();
      await head(b).click({ modifiers: ["Shift"] });
    };
    const menu = async (r, action) => {
      await head(r).click({ button: "right" });
      await page.click("#" + action);
    };
    const open = async (col) => {
      await page
        .locator('.head[data-c="' + col + '"]')
        .click({ button: "right" });
      await page.click("#columnDefault");
    };
    const save = () => page.click("#defaultForm button.primary");
    const current = () =>
      page.evaluate(() =>
        [0, 1].map((r) =>
          [1, 2, 3, 8, 103, 109].map((c) => model.value(order[r], c)),
        ),
      );
    const before = await current();
    await open(1);
    await page.fill("#defaultValue", "新規");
    await save();
    await open(2);
    await page.selectOption("#defaultValue", "検討中");
    await save();
    await open(3);
    await page.fill("#defaultValue", "bad");
    await save();
    assert.ok(await page.isVisible("#defaultWarning"));
    await page.fill("#defaultValue", "150");
    await save();
    await page.evaluate(() =>
      applySettings({ columnDefaults: { 103: false, 109: "a\nb" } }),
    );
    assert.deepEqual(await current(), before);
    await select(0, 1);
    await menu(0, "insertRows");
    const values = Array(2).fill([
      "新規",
      "検討中",
      "150",
      "150",
      "false",
      "a\nb",
    ]);
    assert.deepEqual(await current(), values);
    assert.equal(await page.evaluate(() => model.get_modified_cell_count()), 0);
    await page.click("#undo");
    assert.deepEqual(await current(), before);
    await open(1);
    assert.equal(await page.inputValue("#defaultValue"), "新規");
    await page.fill("#defaultValue", "");
    await save();
    await page.click("#redo");
    assert.deepEqual(await current(), values);
    await menu(0, "insertRows");
    assert.equal((await current())[0][0], "");
    console.log("New row defaults, validation, baseline and redo OK");
  } finally {
    await browser.close();
  }
})();
