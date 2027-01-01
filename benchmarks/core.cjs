// Run from the repository root with Node.js after bash build_playground.sh.
// Optional first argument selects a previously built demo/engine.js.
const { readFileSync } = require("node:fs");
const { createHash } = require("node:crypto");
const { performance } = require("node:perf_hooks");
// --numeric passes the 92 monthly columns as one row-major block per batch.
const numeric = process.argv.includes("--numeric");
const source = readFileSync(
  process.argv.slice(2).find((arg) => arg !== "--numeric") || "demo/engine.js",
  "utf8",
);
const { wasm_bindgen, engineBytes } = new Function(
  source + "\nreturn {wasm_bindgen,engineBytes}",
)();
const sample = new Function(
  readFileSync("demo/js/sample-data.js", "utf8") + "\nreturn sample",
)();
const digest = createHash("sha256");
const rows = Uint32Array.from({ length: 10000 }, (_, i) => i);
const batches = Array.from({ length: 40 }, (_, i) => {
  const data = Array.from({ length: 250 }, (_, j) =>
    sample(i * 250 + j).slice(0, 100),
  );
  if (!numeric) return { json: JSON.stringify(data) };
  return {
    json: JSON.stringify(data.map((row) => row.slice(0, 8))),
    months: Float64Array.from(data.flatMap((row) => row.slice(8))),
  };
});
function measure(label, run, output = (x) => x) {
  const times = [];
  for (let i = 0; i < 9; i++) {
    const start = performance.now();
    const result = run();
    const ms = performance.now() - start;
    if (i >= 2) times.push(ms);
    const data = output(result, i);
    digest.update(
      ArrayBuffer.isView(data)
        ? Buffer.from(data.buffer, data.byteOffset, data.byteLength)
        : String(data),
    );
  }
  console.log(label, times.sort((a, b) => a - b)[3].toFixed(2));
}
(async () => {
  await wasm_bindgen({ module_or_path: engineBytes });
  let g;
  measure(
    "create+load",
    () => {
      g = new wasm_bindgen.Playground(rows.length, 100);
      batches.forEach(({ json, months }, i) => {
        g.load(i * 250, json);
        if (months && !g.load_numbers(i * 250, 8, 92, months))
          throw Error("Numeric load failed");
      });
      return g.value(9999, 99);
    },
    (value, i) => {
      if (i < 8) g.free();
      return value;
    },
  );
  digest.update(g.copy_range(rows, 0, 100));
  measure("stats", () => g.range_stats(rows, 0, 100));
  measure("copy", () => g.copy_range(rows, 0, 10));
  measure("search", () => g.visible_rows(rows.length, "lab"));
  for (const [name, columns] of Object.entries({
    numeric: { 3: { above: 9000000 } },
    text: { 0: { contains: "LAB" } },
    values: { 2: { values: ["契約中"] } },
  })) {
    if (!g.set_filters(JSON.stringify({ enabled: true, columns })))
      throw Error(name);
    measure(name, () => g.visible_rows(rows.length, ""));
  }
  g.set_filters('{"enabled":false,"columns":{}}');
  const order = () => Uint32Array.from(rows, (r) => g.id(r));
  for (const keys of [[1], [2, -3, 4]]) {
    g.reset_order();
    measure(
      "sort " + keys,
      () => g.set_sort_keys(Int32Array.from(keys)),
      () => {
        const sorted = order();
        g.reset_order();
        return sorted;
      },
    );
  }
  console.log("results", digest.digest("hex"));
  g.free();
})();
