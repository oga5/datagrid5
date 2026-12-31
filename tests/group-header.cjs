const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(process.env.DEMO_URL || pathToFileURL("demo/index.html").href);
    await page.waitForFunction(() => document.querySelector("#ready").textContent === "WASM Ready");
    await page.evaluate(() => {
      grid.scrollLeft = 600;
      grid.scrollTop = 2000 * config.height;
      draw(true);
    });
    const box = await page.locator(".quarter").first().boundingBox();
    const x = box.x + box.width / 2, y = box.y + box.height / 2;
    const state = () => page.evaluate(() => [grid.scrollTop, grid.scrollLeft, selected, pointer, dragFrame]);
    const before = await state();
    assert.ok(before[0] > 0);
    for (const underlyingCell of [false, true]) {
      await page.mouse.move(x, y);
      await page.mouse.down();
      if (underlyingCell) {
        // Simulate a hit on the virtualized row behind the sticky header.
        await page.evaluate(([clientX, clientY]) => {
          const cell = document.elementsFromPoint(clientX, clientY)
            .find((el) => el.matches('[role="gridcell"]'));
          cell.dispatchEvent(new MouseEvent("mousedown", {
            bubbles: true, buttons: 1, clientX, clientY,
          }));
        }, [x, y]);
      }
      await page.mouse.move(x + 4, y + 2);
      await page.waitForTimeout(120);
      assert.deepEqual(await state(), before);
      await page.mouse.up();
      assert.deepEqual(await state(), before);
    }
    console.log("Group header scroll OK");
  } finally {
    await browser.close();
  }
})();
