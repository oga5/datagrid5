"use strict";
$("monthly").onclick = () => {
  if (!view) return;
  const { columns, fixed } = view;
  const start = columns[firstMonth].left - columns[fixed].left;
  grid.scrollLeft =
    grid.scrollLeft >= Math.min(start, grid.scrollWidth - grid.clientWidth) - 1
      ? 0
      : start;
  grid.focus({ preventScroll: true });
};
grid.onscroll = () => draw(true);
new ResizeObserver(queue).observe(grid);
function captureView() {
  const coords = selected
    ? [
        selected.r,
        selected.i,
        selected.endR ?? selected.r,
        selected.endI ?? selected.i,
      ]
    : [];
  model.capture_view(grid.scrollLeft, grid.scrollTop, Uint32Array.from(coords));
}
function replay(redo) {
  const [x, y, r, i, endR, endI] = model.history_view(redo);
  if (!(redo ? model.redo() : model.undo())) return;
  selected = null;
  filter(false);
  if (
    endI !== undefined &&
    Math.max(r, endR) < order.length &&
    Math.max(i, endI) < config.cols
  )
    selected = { r, i, endR, endI };
  if (x !== undefined) grid.scrollTo(x, y);
  draw(true, true);
  grid.focus({ preventScroll: true });
}
$("undo").onclick = () => replay(false);
$("redo").onclick = () => replay(true);
$("find").oninput = () => {
  grid.scrollLeft = 0;
  filter();
};
document.onkeydown = (e) => {
  if (
    $("filterMenu").open ||
    $("cellDialog").open ||
    $("defaultDialog").open ||
    $("sortDialog").open ||
    dialog.open ||
    e.target.tagName === "INPUT"
  )
    return;
  if (e.key === "/") {
    e.preventDefault();
    $("find").focus();
  }
  if (e.key === "Escape") {
    if (document.body.classList.contains("open"))
      document.body.classList.remove("open");
    else if (document.body.classList.contains("big")) $("zoom").click();
  }
};
form.oninput = (e) => {
  read();
  if (e.target.id === "filters") return toggleFilters();
  if (["rows", "cols"].includes(e.target.id)) {
    grid.scrollLeft = 0;
    filter();
  } else queue();
};
form.onsubmit = (e) => e.preventDefault();
for (const b of form.querySelectorAll("[data-step]"))
  b.onclick = () => {
    const field = b.parentElement.querySelector("input");
    field.value = Number(field.value) + Number(b.dataset.step);
    read();
    queue();
  };
$("reset").onclick = () => {
  widthFont = undefined;
  form.reset();
  model?.reset_order();
  if (model)
    for (const col of Object.keys(columnDefaults()))
      model.configure_column(+col, '{"default_value":null}');
  read();
  $("find").value = "";
  grid.scrollLeft = 0;
  filter();
};
$("zoom").onclick = () => {
  const big = document.body.classList.toggle("big");
  $("zoom").title = big ? "元のサイズに戻す" : "プレビューを拡大";
  $("zoom").setAttribute("aria-label", $("zoom").title);
  $("zoom").innerHTML = icon(big ? "close" : "zoom");
};
$("mobile").onclick = () => document.body.classList.add("open");
$("close").onclick = () => document.body.classList.remove("open");
function columnDefaults() {
  const result = {};
  if (model)
    for (let i = 0; i < COLS; i++) {
      const value = model.column_default(i);
      if (value !== "") result[i] = value;
    }
  return result;
}
function applySettings(options) {
  for (const [col, value] of Object.entries(options.columnDefaults ?? {})) {
    const i = Number(col);
    if (
      !model ||
      !Number.isInteger(i) ||
      i < 0 ||
      i >= COLS ||
      i === 4 ||
      i === 5 ||
      !model.configure_column(
        i === 3 ? firstMonth : i,
        JSON.stringify({ default_value: value }),
      )
    )
      throw new TypeError("初期値を設定できません " + col);
  }
  for (const field of fields) {
    if (!Object.hasOwn(options, field.id)) continue;
    if (field.id === "maxHeight") field.min = $("height").value;
    const value = options[field.id];
    if (field.type === "checkbox") field.checked = Boolean(value);
    else if (field.type === "color" && /^#[0-9a-f]{6}$/i.test(value))
      field.value = value;
    else if (field.tagName === "SELECT") {
      if ([...field.options].some((o) => o.value === String(value)))
        field.value = value;
    } else if (Number.isInteger(value))
      field.value = Math.min(+field.max, Math.max(+field.min, value));
  }
  read();
  if (model && config.filters !== filtersEnabled) return toggleFilters();
  filter();
}
$("code").onclick = () => {
  dialog.querySelector("pre").textContent =
    "applySettings(" +
    JSON.stringify({ ...config, columnDefaults: columnDefaults() }, null, 2) +
    ");";
  $("copy").textContent = "コピー";
  dialog.showModal();
};
$("dismiss").onclick = () => dialog.close();
$("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(
      dialog.querySelector("pre").textContent,
    );
    $("copy").textContent = "コピーしました";
  } catch {
    getSelection().selectAllChildren(dialog.querySelector("pre"));
    $("copy").textContent = "選択済み・手動でコピー";
  }
};
$("download").onclick = () => {
  const quote = (v) =>
    '"' +
    (/^[=+@\t\r-]/.test(v) && !Number.isFinite(Number(v)) ? "'" : "") +
    v.replaceAll('"', '""') +
    '"';
  const lines = [
    "\uFEFF" +
      titles
        .slice(0, config.cols)
        .map((t, i) => (i === 5 ? "年間売上" : t))
        .join(","),
  ];
  for (const r of order)
    lines.push(
      Array.from({ length: config.cols }, (_, i) =>
        quote(model.value(r, i)),
      ).join(","),
    );
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8" }),
  );
  a.download = "sheetflow.csv";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 2000);
};
