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
    await page.selectOption("#cellType", "html");
    const source =
      '<span style="color:#c00;position:fixed" onclick="void 0">赤</span><a href="https://example.org/" target="_self">外部</a><script type="text/plain">omit</script><svg></svg><img src=""><a href="javascript:void(0)">無効</a>';
    await page.fill("#cellContent", source);
    await save();
    const row = cell(2, 1);
    assert.equal(await row.innerText(), "赤外部無効");
    assert.equal(await row.locator("script,svg,img,[onclick]").count(), 0);
    assert.deepEqual(
      await row
        .locator("a")
        .evaluateAll((links) => links.map((a) => [a.href, a.target, a.rel])),
      [["https://example.org/", "_blank", "noopener noreferrer"]],
    );
    assert.deepEqual(
      await row
        .locator("span[style]")
        .evaluate((el) => [el.style.color, el.style.position]),
      ["rgb(204, 0, 0)", ""],
    );
    assert.equal(await page.evaluate(() => model.value(2, 1)), source);
    assert.deepEqual(
      await page.evaluate(() => {
        const codec = clipboardCodec();
        const raw = ' =1\t-12.3\t"@x\nnext"\r\n＋2\ttext';
        const safe = codec.encode(raw);
        return [safe, codec.decode(safe) === raw, spreadsheetField("\t=2")];
      }),
      ["' =1\t-12.3\t\"'@x\nnext\"\r\n'＋2\ttext", true, "'\t=2"],
    );
    await page
      .context()
      .route("https://example.org/", (route) => route.fulfill({ body: "OK" }));
    const [popup] = await Promise.all([
      page.waitForEvent("popup"),
      row.locator("a").click(),
    ]);
    assert.equal(popup.url(), "https://example.org/");
    assert.equal(await popup.evaluate(() => window.opener), null);
    await popup.close();
    const toggle = async () => {
      await page.locator('.head[data-c="1"]').click({ button: "right" });
      await page.click("#columnHtml");
    };
    await configure(1, 1);
    await page.fill("#cellContent", source);
    await save();
    const existing = cell(1, 1);
    assert.equal(await existing.textContent(), source);
    await toggle();
    assert.equal(await existing.innerText(), "赤外部無効");
    assert.equal(await existing.locator("a").count(), 1);
    assert.equal(await existing.locator("script,svg,img,[onclick]").count(), 0);
    assert.equal(await page.evaluate(() => model.cell_type(1, 1)), "text");
    await configure(1, 1);
    await page.selectOption("#cellFormat", "plain");
    await save();
    assert.equal(await existing.textContent(), source);
    await configure(1, 1);
    await page.selectOption("#cellFormat", "");
    await save();
    assert.equal(await existing.locator("a").count(), 1);
    await toggle();
    assert.equal(await existing.textContent(), source);
    assert.equal(await page.evaluate(() => model.value(1, 1)), source);
    assert.equal(await row.locator("a").count(), 1);
    console.log("HTML and spreadsheet output OK");
  } finally {
    await browser.close();
  }
})();
