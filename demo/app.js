"use strict";
async function start() {
  read();
  $("download").disabled = true;
  await wasm_bindgen({ module_or_path: engineBytes });
  const data = new wasm_bindgen.Playground(ROWS, COLS);
  for (let i = 0; i < ROWS; i += 250) {
    data.load(
      i,
      JSON.stringify(Array.from({ length: 250 }, (_, j) => sample(i + j))),
    );
    $("loading").querySelector("progress").value = i + 250;
    if (i % 1000 === 0) await new Promise((resolve) => setTimeout(resolve, 0));
  }
  model = data;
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
