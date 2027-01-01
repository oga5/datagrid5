// Run from the repository root with Playwright. An optional argument selects an older engine.
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({
    args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage();
    await page.goto(require("node:url").pathToFileURL("demo/style.css").href);
    await page.setContent(
      '<canvas id="gl" width="960" height="640"></canvas><canvas id="text" width="960" height="640"></canvas>',
    );
    await page.addScriptTag({ path: process.argv[2] || "demo/engine.js" });
    console.log(
      await page.evaluate(async () => {
        await wasm_bindgen({ module_or_path: engineBytes });
        const grid = new wasm_bindgen.Sheetflow("gl", "text", 10000, 100);
        grid.set_frozen_rows(1);
        grid.set_frozen_bottom_rows(2);
        function measure(fn) {
          const samples = [];
          let checksum = 0;
          for (let i = 0; i < 9; i++) {
            const start = performance.now();
            checksum += fn();
            if (i >= 2) samples.push(performance.now() - start);
          }
          return { medianMs: samples.sort((a, b) => a - b)[3], checksum };
        }
        const scroll = measure(() => {
          let sum = 0;
          for (let n = 0; n < 2000; n++) {
            grid.set_scroll(0, (n * 137) % 245000);
            sum += grid.get_visible_range()[0];
          }
          return sum;
        });
        grid.set_scroll(0, 225000);
        const positions = measure(() => {
          let sum = 0;
          for (let n = 0; n < 10000; n++)
            sum += grid.get_cell_edit_rect(9000 + (n % 20), n % 10)[1];
          return sum;
        });
        grid.free();
        return { scroll, positions };
      }),
    );
  } finally {
    await browser.close();
  }
})();
