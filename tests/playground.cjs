// NODE_PATH pointing to Playwright's node_modules, or npm install --no-save playwright
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch({ args: ["--disable-gpu"] });
  try {
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await p.goto(
      process.env.DEMO_URL ||
        pathToFileURL(require("node:path").resolve("demo/index.html")).href,
    );
    await p.waitForSelector('#ready:text("WASM Ready")');
    const stats = await p.evaluate(() => {
      const grid = document.querySelector("#scroll");
      const rows = document.querySelector(".body-rows");
      const observer = new MutationObserver(() => {});
      observer.observe(rows, { childList: true, subtree: true });
      const start = performance.now();
      for (let n = 1; n <= 100; n++) {
        grid.scrollTop = n * 40;
        grid.dispatchEvent(new Event("scroll"));
        void rows.offsetHeight;
      }
      const ms = performance.now() - start;
      const added = observer
        .takeRecords()
        .reduce((sum, r) => sum + r.addedNodes.length, 0);
      observer.disconnect();
      grid.scrollTop = 0;
      grid.dispatchEvent(new Event("scroll"));
      return { ms, added };
    });
    console.log("100 vertical steps", stats);
    const cell = (r, c) => p.locator(`.cell[data-r="${r}"][data-c="${c}"]`);
    const paste = (text) =>
      p.evaluate((text) => {
        const data = new DataTransfer();
        data.setData("text/plain", text);
        document
          .querySelector("#scroll")
          .dispatchEvent(
            new ClipboardEvent("paste", {
              clipboardData: data,
              cancelable: true,
              bubbles: true,
            }),
          );
      }, text);
    const value = (r, c) => p.evaluate(([r, c]) => model.value(r, c), [r, c]);
    await cell(0, 0).click();
    const next = await value(1, 0);
    await paste('"first\r\nsecond"\r\n');
    assert.equal(await value(0, 0), "first\r\nsecond");
    assert.equal(await value(1, 0), next);
    await paste('"invalid');
    assert.equal(await value(0, 0), "first\r\nsecond");
    await p.click("#monthly");
    await cell(0, 8).click();
    const annual = Number(await value(0, 5)),
      original = Number(await value(0, 8));
    await paste("123");
    assert.equal(await value(0, 3), "123");
    assert.equal(Number(await value(0, 5)), annual - original + 123);
    await p.keyboard.press("PageDown");
    const target = Number(await p.locator(".selected").getAttribute("data-r"));
    assert.ok(target > 0);
    await paste("999");
    assert.equal(await value(0, 8), "123");
    assert.equal(await value(target, 8), "999");
    await p.keyboard.press("Control+End");
    assert.equal(await p.locator(".selected").getAttribute("data-r"), "9999");
    const last = await value(9999, 99);
    await paste("10\t11");
    assert.equal(await value(9999, 99), last);
    await p.keyboard.press("Control+Home");
    assert.equal(await p.locator(".selected").getAttribute("data-r"), "0");
    await p.keyboard.press("Shift+PageDown");
    await paste("範囲");
    assert.equal(await value(target, 0), "範囲");
    await p.keyboard.press("Control+z");
    assert.equal(await value(1, 0), next);
    console.log("clipboard, summaries, navigation and undo OK");
  } finally {
    await browser.close();
  }
})();
