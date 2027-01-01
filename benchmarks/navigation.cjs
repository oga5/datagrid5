// Compare demo/index.html with a previous build by passing HTML paths in order.
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch();
  try {
    const paths = process.argv.slice(2);
    for (const file of paths.length ? paths : ["demo/index.html"]) {
      const page = await browser.newPage({
        viewport: { width: 1440, height: 900 },
      });
      page.on("pageerror", (error) => {
        throw error;
      });
      await page.goto(pathToFileURL(file).href);
      await page.waitForFunction(
        () => document.querySelector("#ready").textContent === "WASM Ready",
      );
      await page.locator('.cell[data-r="1"][data-c="1"]').click();
      const result = await page.evaluate(() => {
        const samples = [];
        for (let run = 0; run < 9; run++) {
          const start = performance.now();
          for (let n = 0; n < 200; n++) {
            grid.dispatchEvent(
              new KeyboardEvent("keydown", {
                key: n % 2 ? "ArrowUp" : "ArrowDown",
                bubbles: true,
                cancelable: true,
              }),
            );
            if (selected.r !== (n % 2 ? 1 : 2))
              throw Error("Unexpected selection");
          }
          if (run >= 2) samples.push(performance.now() - start);
        }
        return {
          medianMs: samples.sort((a, b) => a - b)[3],
          row: document.querySelector(".cell.selected").dataset.r,
        };
      });
      assert.equal(result.row, "1");
      console.log(file, result);
      await page.close();
    }
  } finally {
    await browser.close();
  }
})();
