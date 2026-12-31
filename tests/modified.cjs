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
    const cell = page.locator('.cell[data-r="0"][data-c="1"]');
    const original = await page.evaluate(() => model.value(order[0], 1));
    const edit = async (value) => {
      await cell.dblclick();
      await cell.locator("input").fill(value);
      await page.keyboard.press("Enter");
      await cell.locator("input").waitFor({ state: "detached" });
    };
    const color = () =>
      cell.evaluate((e) => getComputedStyle(e).backgroundColor);
    const changes = () =>
      page.evaluate(() => JSON.parse(model.get_modified_cells_json()));
    assert.deepEqual(await changes(), []);
    await edit("変更1");
    assert.equal(await color(), "rgb(255, 241, 184)");
    await edit("変更2");
    assert.ok((await cell.getAttribute("title")).includes(original));
    const [change] = await changes();
    assert.equal(change.original_value, original);
    assert.equal(change.value, "変更2");
    await page.evaluate(() => applySettings({ modifiedColor: "#ffeeee" }));
    assert.equal(await color(), "rgb(255, 238, 238)");
    await edit(original);
    assert.deepEqual(await changes(), []);
    assert.notEqual(await color(), "rgb(255, 238, 238)");
    await page.click("#undo");
    assert.equal(await color(), "rgb(255, 238, 238)");
    console.log("modified cells OK");
  } finally {
    await browser.close();
  }
})();
