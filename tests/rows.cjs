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
    const state = () =>
      page.evaluate(() => [
        order.length,
        Array.from(order.slice(0, 5), (r) => model.id(r)),
        Array.from(model.pending_row_ids()),
      ]);
    const total = () => page.locator('[data-total="3"]').innerText();
    const original = await total();
    await select(3, 2);
    await menu(3, "insertRows");
    assert.deepEqual(await state(), [10002, [0, 1, 10000, 10001, 2], []]);
    assert.equal(await total(), original);
    const cell = page.locator('.cell[data-r="2"][data-c="1"]');
    await cell.dblclick();
    await cell.locator("input").fill("追加");
    await page.keyboard.press("Enter");
    await cell.locator("input").waitFor({ state: "detached" });
    await select(1, 4);
    await menu(2, "deleteRows");
    assert.deepEqual(await state(), [10000, [0, 1, 2, 3, 4], [1, 2]]);
    assert.equal(await page.locator(".pending-row").count(), 2);
    await head(0).click();
    assert.equal(
      await cell.evaluate((el) => getComputedStyle(el).backgroundColor),
      "rgb(216, 220, 226)",
    );
    assert.equal(await total(), original);
    await page.click("#undo");
    assert.equal(await cell.innerText(), "追加");
    assert.deepEqual(await state(), [10002, [0, 1, 10000, 10001, 2], []]);
    await page.click("#redo");
    await select(1, 2);
    await menu(1, "cancelRowDeletion");
    assert.deepEqual(await state(), [10000, [0, 1, 2, 3, 4], []]);
    await page.selectOption("#rowDeletion", "immediate");
    await select(2, 3);
    await menu(2, "deleteRows");
    assert.deepEqual(await state(), [9998, [0, 1, 4, 5, 6], []]);
    assert.notEqual(await total(), original);
    await page.click("#undo");
    assert.equal(await total(), original);
    await page.selectOption("#rowDeletion", "pending");
    await page.evaluate(() => commitFilters({ 2: { values: ["契約中"] } }));
    const ids = await page.evaluate(() =>
      Array.from(order.slice(0, 3), (r) => model.id(r)),
    );
    await select(0, 2);
    await menu(1, "deleteRows");
    assert.deepEqual((await state())[2], ids);
    await page.evaluate(() => {
      model.sort(3, true);
      filter();
    });
    assert.deepEqual((await state())[2], ids);
    await page.evaluate(() => {
      commitFilters({});
      model.reset_order();
      filter();
    });
    await menu(10000, "insertRows");
    assert.equal((await state())[0], 10001);
    await page.evaluate(() =>
      applySettings({ rows: 100, rowDeletion: "immediate" }),
    );
    await page.locator('.cell[data-r="0"][data-c="1"]').click();
    await page.keyboard.press("Control+a");
    await menu(0, "deleteRows");
    assert.equal((await state())[0], 0);
    await menu(0, "insertRows");
    assert.equal((await state())[0], 1);
    await menu(0, "deleteRows");
    assert.equal((await state())[0], 0);
    await page.click("#undo");
    assert.equal((await state())[0], 1);
    console.log(
      "Row menu, mixed deletion, filtered selections and empty grid OK",
    );
  } finally {
    await browser.close();
  }
})();
