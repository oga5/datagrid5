"use strict";
async function start() {
  read();
  $("download").disabled = true;
  await wasm_bindgen({ module_or_path: engineBytes });
  const data = new wasm_bindgen.Playground(ROWS, COLS);
  const money = { currency: "¥", grouping: true, decimals: 2 };
  const schema = {
    2: { data_type: "enum", choices: ["契約中", "商談中", "検討中", "休止中"] },
    // Sample rows share one list. Enable dynamic lookup for interactive edits below.
    6: { data_type: "enum", choices: staffChoices() },
    7: { data_type: "date" },
    100: { data_type: "integer", format: { grouping: true } },
    101: { data_type: "decimal", scale: 2, format: money },
    102: { data_type: "formula", format: money },
    103: { data_type: "boolean" },
    104: { data_type: "enum", choices: ["標準", "優先", "保留"] },
    105: { data_type: "date" },
    106: { data_type: "time" },
    107: { data_type: "datetime" },
    108: { data_type: "number", format: { percent: true, decimals: 1 } },
    109: { data_type: "multiline" },
  };
  for (const [col, options] of Object.entries(schema)) {
    configureGridColumn(data, Number(col), options);
  }
  const progress = $("loading").querySelector("progress");
  let lastYield = performance.now();
  for (let i = 0; i < ROWS; i += 500) {
    const count = Math.min(500, ROWS - i);
    const { headers, months, monthCount, tail } = sampleBatch(i, count);
    data.load(i, JSON.stringify(headers));
    if (!data.load_numbers(i, firstMonth, monthCount, months))
      throw Error("Invalid monthly data");
    data.load_at(i, firstMonth + monthCount, JSON.stringify(tail));
    progress.value = i + count;
    if (i + count < ROWS && performance.now() - lastYield >= 16) {
      await new Promise((resolve) => setTimeout(resolve, 0));
      lastYield = performance.now();
    }
  }
  if (!data.set_choice_provider(6, staffChoices))
    throw Error("Invalid staff column");
  model = data;
  applyDateFormat();
  filter();
  $("loading").remove();
  $("download").disabled = false;
  $("ready").textContent = "WASM Ready";
}
start().catch((err) => {
  console.error(err);
  $("loading").textContent =
    "読み込みに失敗しました。ページを再読み込みしてください。";
});
