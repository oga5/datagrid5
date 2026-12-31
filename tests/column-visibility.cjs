const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(process.env.DEMO_URL || pathToFileURL("demo/index.html").href);
    await page.waitForFunction(() => document.querySelector("#ready").textContent === "WASM Ready");
    const head = (i) => page.locator(`.head[data-c="${i}"]`);
    const select = async (a, b) => {
      await head(a).click();
      await head(b).click({ modifiers: ["Shift"] });
    };
    const widths = () => page.evaluate(() => Array.from(model.column_widths().slice(3, 6)));
    const original = await widths();
    await select(5, 3);
    await head(4).click({ button: "right" });
    assert.equal(await page.innerText("#hideColumn"), "3 列を非表示");
    await page.click("#hideColumn");
    assert.deepEqual(await widths(), [0, 0, 0]);
    await page.click("#undo");
    assert.deepEqual(await widths(), original);
    await page.click("#redo");
    assert.deepEqual(await widths(), [0, 0, 0]);
    await select(2, 6);
    await head(6).click({ button: "right" });
    await page.click("#showColumns");
    assert.deepEqual(await widths(), original);
    await page.click("#undo");
    assert.deepEqual(await widths(), [0, 0, 0]);
    await page.click("#redo");
    await head(1).click({ button: "right" });
    await page.click("#hideColumn");
    assert.equal(await page.evaluate(() => model.column_widths()[1]), 0);
    assert.deepEqual(await widths(), original);
    console.log("Column visibility OK");
  } finally {
    await browser.close();
  }
})();
