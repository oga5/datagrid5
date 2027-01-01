// Run with Playwright and optional paths to old/new demo/index.html files.
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
const { createHash } = require("node:crypto");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch();
  try {
    const paths = process.argv.slice(2);
    if (!paths.length) paths.push("demo/index.html");
    const results = paths.map(() => []);
    let digest;
    for (let i = 0; i < 7; i++)
      for (const index of paths.map((_, n) =>
        i % 2 ? paths.length - 1 - n : n,
      )) {
        const page = await browser.newPage({
          viewport: { width: 1440, height: 900 },
        });
        page.on("pageerror", (e) => {
          throw e;
        });
        await page.addInitScript(() => {
          const observer = new MutationObserver(() => {
            if (
              document.getElementById("ready")?.textContent === "WASM Ready"
            ) {
              window.readyMs = performance.now();
              observer.disconnect();
            }
          });
          observer.observe(document, { childList: true, subtree: true });
        });
        await page.goto(pathToFileURL(paths[index]).href);
        await page.waitForFunction(() => window.readyMs);
        const ms = await page.evaluate(() => window.readyMs);
        if (i === 0) {
          const hash = createHash("sha256");
          for (let start = 0; start < 10000; start += 500)
            hash.update(
              await page.evaluate(
                (start) =>
                  model.copy_range(order.slice(start, start + 500), 0, 110),
                start,
              ),
            );
          const actual = hash.digest("hex");
          digest ??= actual;
          assert.equal(actual, digest);
        }
        if (i >= 2) results[index].push(ms);
        await page.close();
      }
    console.log("Data digest", digest);
    results.forEach((values, i) =>
      console.log(
        paths[i],
        values.sort((a, b) => a - b),
        "median ms",
        values[2],
      ),
    );
  } finally {
    await browser.close();
  }
})();
