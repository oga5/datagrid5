"use strict";
const $ = (id) => document.getElementById(id);
const paths = {
  code: "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6",
  undo: "M4 10h11a6 6 0 0 1 0 12h-3M9 5l-5 5 5 5",
  redo: "M20 10H9a6 6 0 0 0 0 12h3m3-17 5 5-5 5",
  download: "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
  zoom: "M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5",
  sliders:
    "M3 6h4m4 0h10M3 18h10m4 0h4M7 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0m6 12a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  reset: "M4 4v6h6M4 10a8 8 0 1 1 1 7",
  close: "m6 6 12 12M18 6 6 18",
  table: "M3 4h18v16H3zM3 10h18M3 15h18M9 10v10",
  copy: "M8 8h12v13H8zM4 16V4h12",
  sort: "m8 9 4-4 4 4m-8 6 4 4 4-4",
  asc: "M12 20V4m-6 6 6-6 6 6",
  desc: "M12 4v16m-6-6 6 6 6-6",
};
const icon = (name, size = 18) =>
  '<svg aria-hidden="true" width="' +
  size +
  '" height="' +
  size +
  '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="' +
  paths[name] +
  '"/></svg>';
document.querySelectorAll("[data-icon]").forEach((el) => {
  el.insertAdjacentHTML("afterbegin", icon(el.dataset.icon));
  if (el.title) el.setAttribute("aria-label", el.title);
});
const grid = $("scroll"),
  space = $("space"),
  form = $("settings"),
  dialog = document.querySelector("dialog");
let model,
  order = [],
  sortKeys = [],
  selected = null,
  config,
  frame,
  editor = null;
const firstMonth = 8,
  monthHeight = 42,
  quarterHeight = 30;
let header = monthHeight;
const fields = [...form.querySelectorAll("input,select")];
function applyDateFormat() {
  for (const col of [7, 105]) {
    const format = JSON.parse(model.column_format(col));
    model.configure_column(
      col,
      JSON.stringify({ format: { ...format, date: config.dateFormat } }),
    );
  }
}
function bottomCapacity() {
  // Always leave one scrollable row below the header.
  return Math.max(
    1,
    Math.floor((grid.clientHeight - header) / config.height) - 1,
  );
}
function updateSteppers() {
  for (const button of form.querySelectorAll("[data-step]")) {
    const field = button.parentElement.querySelector("input");
    const next = +field.value + Number(button.dataset.step);
    const limit = field.id === "fixedBottom" ? bottomCapacity() : +field.max;
    button.disabled =
      next < +field.min || (next > limit && next > +field.value);
  }
}
function read() {
  $("maxHeight").min = $("height").value;
  const previousDateFormat = config?.dateFormat;
  config = Object.fromEntries(
    fields.map((x) => [
      x.id,
      x.type === "checkbox"
        ? x.checked
        : x.type === "color" || x.id === "dateFormat" || x.id === "rowDeletion"
          ? x.value
          : Number(x.value),
    ]),
  );
  if (model && previousDateFormat !== config.dateFormat) applyDateFormat();
  $("multiSort").disabled = !model || !config.sorting;
  header = monthHeight + (config.quarters ? quarterHeight : 0);
  for (const x of form.querySelectorAll("[type=range]")) {
    x.previousElementSibling.value = x.value + " px";
    x.style.setProperty(
      "--value",
      ((x.value - x.min) / (x.max - x.min)) * 100 + "%",
    );
  }
  updateSteppers();
  space.style.setProperty("--modified-color", config.modifiedColor);
  space.style.fontSize = config.font + "px";
  space.classList.toggle("stripe", config.stripe);
  space.classList.toggle("lines", config.lines);
}
function filter(reset = true) {
  if (!model) return;
  copied = null;
  syncFilters();
  sortKeys = Array.from(model.sort_keys());
  updateSortButton();
  order = model.visible_rows(config.rows, $("find").value.trim());
  const pending = model.pending_row_ids().length;
  $("pendingCount").hidden = pending === 0;
  $("pendingCount").textContent =
    "削除予約中 " + fmt.format(pending) + " 行（灰色）";
  updateFilterBar();
  if (reset) {
    selected = null;
    grid.scrollTop = 0;
  }
  $("count").innerHTML =
    icon("table", 15) +
    fmt.format(order.length) +
    " 行 × " +
    config.cols +
    " 列";

  grid.setAttribute("aria-colcount", config.cols);
  draw();
}
