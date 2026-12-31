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
    const total = page.locator(".total-row");
    const sum = () => page.locator('[data-total="3"]').innerText();
    const top = async (locator) => (await locator.boundingBox()).y;
    const bottom = await page.evaluate(
      () =>
        grid.getBoundingClientRect().top + grid.clientTop + grid.clientHeight,
    );
    const initial = await sum();
    assert.equal(
      initial,
      await page.evaluate(() =>
        currency(Array.from(order).reduce((s, r) => s + sample(r)[3], 0)),
      ),
    );
    assert.equal(await top(total), bottom - 52);
    assert.equal(await page.locator(".bottom-rows .grid-row").count(), 1);
    await page.locator('.cell[data-r="1"][data-c="1"]').click();
    await page.locator('[data-total="3"]').dblclick();
    const totalCell = (i) => page.locator(`[data-total="${i}"]`);
    const copy = async () => {
      await page.keyboard.press("Control+c");
      return page.evaluate(() => navigator.clipboard.readText());
    };
    await page
      .context()
      .grantPermissions(["clipboard-read", "clipboard-write"]);
    assert.equal(await totalCell(3).getAttribute("aria-selected"), "true");
    const amount = initial.replace(/[^0-9]/g, "");
    assert.equal(await copy(), amount);
    await page.keyboard.press("Shift+ArrowRight");
    assert.equal(await copy(), amount + '\t""');
    await totalCell(3).dragTo(totalCell(5));
    assert.equal((await copy()).split("\t").length, 3);
    await totalCell(-1).click();
    const fields = (await copy()).split("\t");
    assert.equal(fields.length, 110);
    assert.equal(fields[3], amount);
    await totalCell(3).click();
    await page.keyboard.press("Delete");
    assert.equal(await sum(), initial);
    assert.equal(await page.evaluate(() => editor), null);
    await page.getByLabel("下側の固定行を増やす").click();
    const last = page.locator('.bottom-rows [data-r="9999"][data-c="1"]');
    await last.waitFor();
    assert.equal(await top(last), bottom - 104);
    for (const y of [100000, 999999, 0]) {
      await page.evaluate((y) => {
        grid.scrollTop = y;
        draw(true);
      }, y);
      assert.equal(await top(total), bottom - 52);
      assert.equal(await top(last), bottom - 104);
      assert.equal(
        await page.locator('[data-r="9999"][data-c="1"]').count(),
        1,
      );
    }
    await page.locator('.cell[data-r="3"][data-c="1"]').click();
    await page.keyboard.down("PageDown");
    for (let n = 0; n < 5; n++) await page.keyboard.down("PageDown");
    await page.keyboard.up("PageDown");
    assert.equal(await top(last), bottom - 104);
    assert.equal(await top(total), bottom - 52);
    await page.evaluate(() => {
      grid.scrollLeft = 600;
      draw(true);
    });
    assert.equal(await top(total), bottom - 52);
    assert.equal(
      await page
        .locator('[data-total="0"]')
        .evaluate((el) => el.getBoundingClientRect().left),
      await page
        .locator('.head[data-c="0"]')
        .evaluate((el) => el.getBoundingClientRect().left),
    );
    await page.evaluate(() => {
      grid.scrollLeft = 0;
      draw(true);
    });
    await page.evaluate(() => {
      grid.scrollTop = grid.scrollHeight;
      draw(true);
      applySettings({ fixedBottom: 1 });
    });
    await page.evaluate(() => {
      grid.scrollTop = grid.scrollHeight;
      draw(true);
    });
    await page.getByLabel("下側の固定行を増やす").click();
    await last.waitFor();
    assert.equal(await page.locator('[data-r="9999"][data-c="1"]').count(), 1);
    const lastAmount = page.locator('.bottom-rows [data-r="9999"][data-c="3"]');
    await lastAmount.click();
    await totalCell(3).click({ modifiers: ["Shift"] });
    const raw = await page.evaluate(() => model.value(order[9999], 3));
    assert.equal((await copy()).replace(/\r/g, ""), raw + "\n" + amount);
    await page.keyboard.press("Control+v");
    await page.keyboard.press("Control+x");
    await page.keyboard.press("Delete");
    assert.equal(await page.evaluate(() => model.value(order[9999], 3)), raw);
    await last.dblclick();
    await last.locator("input").press("Escape");
    await last.locator("input").waitFor({ state: "detached" });
    await page.evaluate(() => {
      model.sort(3, false);
      filter();
    });
    assert.equal(await sum(), initial);
    assert.equal(await top(total), bottom - 52);
    await page.evaluate(() => commitFilters({ 2: { values: ["契約中"] } }));
    const [n, expected] = await page.evaluate(() => [
      order.length,
      currency(
        Array.from(order).reduce((s, r) => s + Number(model.value(r, 3)), 0),
      ),
    ]);
    assert.ok(n > 0 && n < 10000);
    assert.equal(await sum(), expected);
    await totalCell(3).click();
    assert.equal(await copy(), expected.replace(/[^0-9]/g, ""));
    await page.evaluate(() => commitFilters({ 0: { values: ["Nova Labs"] } }));
    assert.equal(await sum(), "¥12,840,000");
    assert.equal(await top(total), bottom - 52);
    await page.evaluate(() => {
      model.edit(order[0], 3, "1234");
      filter(false);
    });
    assert.equal(await sum(), "¥1,234");
    await page.click("#undo");
    assert.equal(await sum(), "¥12,840,000");
    await page.evaluate(() => commitFilters({ 0: { values: ["no match"] } }));
    assert.equal(await sum(), "¥0");
    await totalCell(3).click();
    assert.equal(await copy(), "0");
    assert.equal(await top(total), bottom - 52);
    await page.evaluate(() => {
      commitFilters({});
      applySettings({ fixedBottom: 0 });
    });
    await page.waitForFunction(
      (y) =>
        document.querySelector(".total-row")?.getBoundingClientRect().top > y,
      bottom,
    );
    await page.evaluate(() => {
      grid.scrollTop = grid.scrollHeight;
      draw(true);
    });
    assert.equal(await top(total), bottom - 52);
    await totalCell(3).click();
    assert.equal(await copy(), amount);
    console.log("Fixed bottom rows and filtered totals OK");
  } finally {
    await browser.close();
  }
})();
