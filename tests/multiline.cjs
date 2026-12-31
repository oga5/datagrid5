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
    const target = cell(0, 1);
    const height = async () => (await target.boundingBox()).height;
    const base = await height();
    await configure(0, 1);
    await page.selectOption("#cellType", "multiline");
    await save();
    await target.dblclick();
    const editor = target.locator("textarea");
    await editor.fill("先頭末尾");
    await editor.evaluate((e) => e.setSelectionRange(2, 2));
    await editor.press("Alt+Enter");
    assert.equal(await editor.inputValue(), "先頭\n末尾");
    await editor.press("Enter");
    await editor.waitFor({ state: "detached" });
    assert.ok((await height()) > base);
    assert.equal(await target.innerText(), "先頭\n末尾");
    assert.equal(
      (await cell(1, 1).boundingBox()).y,
      (await target.boundingBox()).y + (await height()),
    );
    await page.click("#undo");
    assert.equal(await height(), base);
    await page.click("#redo");
    assert.ok((await height()) > base);
    await page.evaluate(() =>
      applySettings({ height: 32, font: 14, maxHeight: 52 }),
    );
    await target.dblclick();
    const text = "1\n2\n3\n4\n5";
    await editor.fill(text);
    await editor.press("Enter");
    await editor.waitFor({ state: "detached" });
    assert.equal(await height(), 52);
    assert.equal(await target.innerText(), "1\n2");
    await target.dblclick();
    assert.equal(await editor.inputValue(), text);
    await editor.fill("短文");
    await editor.press("Enter");
    await editor.waitFor({ state: "detached" });
    assert.equal(await height(), 32);
    assert.equal(
      await page.evaluate(() => model.column_type(109)),
      "multiline",
    );
    await page.evaluate(() => {
      applySettings({ fixedBottom: 2, maxHeight: 120 });
      for (const r of [0, 1999, order.length - 1]) {
        if (
          !model.configure_cell(
            order[r],
            1,
            JSON.stringify({ data_type: "multiline", value: "A\nB\nC" }),
          )
        )
          throw Error("setup");
      }
      filter(false);
      grid.scrollTop = offsets[1999];
    });
    const mid = cell(1999, 1);
    await mid.waitFor();
    assert.equal((await mid.boundingBox()).height, 74);
    const last = cell(await page.evaluate(() => order.length - 1), 1);
    const y = (await last.boundingBox()).y;
    assert.equal((await last.boundingBox()).height, 74);
    await mid.click();
    await page.keyboard.press("PageDown");
    await page.waitForFunction(() => selected.r > 1999);
    assert.equal((await last.boundingBox()).y, y);
    console.log("Multiline editor, heights, truncation and history OK");
  } finally {
    await browser.close();
  }
})();
