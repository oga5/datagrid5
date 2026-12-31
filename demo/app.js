"use strict";
async function start() {
  read();
  $("download").disabled = true;
  await wasm_bindgen({ module_or_path: engineBytes });
  const data = new wasm_bindgen.Playground(ROWS, COLS);
  const money = { currency: "¥", grouping: true, decimals: 2 };
  const schema = {
    2: { data_type: "enum", choices: ["契約中", "商談中", "検討中", "休止中"] },
    6: { data_type: "enum", choices: staffChoices },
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
  for (let i = 0; i < ROWS; i += 250) {
    data.load(
      i,
      JSON.stringify(Array.from({ length: 250 }, (_, j) => sample(i + j))),
    );
    $("loading").querySelector("progress").value = i + 250;
    if (i % 1000 === 0) await new Promise((resolve) => setTimeout(resolve, 0));
  }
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
