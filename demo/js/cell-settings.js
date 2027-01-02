"use strict";
const cellFormats = {
  plain: { html: false },
  html: { html: true },
  group: { grouping: true, decimals: 0 },
  decimal: { grouping: true, decimals: 2 },
  yen: { currency: "¥", grouping: true, decimals: 0 },
  percent: { percent: true, decimals: 2 },
};
function datePattern(row, col) {
  return (
    JSON.parse(model.cell_settings(row, col)).format?.date ??
    (model.column_type(col) === "date" ? config.dateFormat : "YYYY-MM-DD")
  );
}
function formatPreset(format, type) {
  if (!format) return "";
  if (format.html) return "html";
  if (format.currency) return "yen";
  if (format.percent) return "percent";
  if (format.grouping) return format.decimals === 2 ? "decimal" : "group";
  return type === "date" ? format.date : "plain";
}
function openCellSettings(r, i) {
  const row = order[r];
  const settings = JSON.parse(model.cell_settings(row, i));
  const panel = $("cellDialog");
  const type = $("cellType");
  const format = $("cellFormat");
  const lock = $("cellLock");
  const content = $("cellContent");
  const initial = $("cellOriginal");
  initial.parentElement.hidden = !model.is_cell_modified(row, i);
  initial.value = model.get_original_cell_value(row, i) || "（空欄）";
  $("cellTitle").textContent = r + 1 + "行目 · " + titles[i];
  type.value = settings.data_type ?? "";
  lock.value = String(settings.readonly ?? "");
  lock.options[0].textContent = model.column_readonly(i)
    ? "列に従う（読み取り専用）"
    : "列に従う（編集可能）";
  format.value = formatPreset(settings.format, model.cell_type(row, i));
  const originalFormat = format.value;
  content.value =
    model.cell_type(row, i) === "date"
      ? model.display_value(row, i)
      : model.value(row, i);
  content.readOnly = !model.can_edit(row, i);
  const original = content.value;
  $("cellWarning").textContent = "";
  $("cellChoices").value = settings.choices?.join(", ") ?? "";
  type.onchange = () => {
    const multi = ["multiline", "html"].includes(type.value || model.column_type(i));
    content.rows = multi ? 4 : 1;
    content.onkeydown = (e) => {
      if (e.key !== "Enter" || e.isComposing) return;
      e.preventDefault();
      if (multi && e.altKey) insertNewline(content);
      else $("cellForm").requestSubmit();
    };
    $("choiceLabel").hidden = type.value !== "enum";
  };
  type.onchange();
  $("cancelCell").onclick = () => panel.close();
  $("cellForm").onsubmit = (event) => {
    event.preventDefault();
    const options = {
      data_type: type.value || null,
      readonly: lock.value === "" ? null : lock.value === "true",
    };
    if (format.value !== originalFormat)
      options.format = !format.value
        ? null
        : (cellFormats[format.value] ?? { date: format.value });
    if (type.value === "enum" && $("cellChoices").value.trim())
      options.choices = $("cellChoices")
        .value.split(",")
        .map((s) => s.trim())
        .filter(Boolean);
    else if (settings.choices) options.choices = null;
    if (content.value !== original) options.value = content.value;
    captureView();
    if (!model.configure_cell(row, i, JSON.stringify(options))) {
      $("cellWarning").textContent =
        "値がデータ型に合いません。値を修正するか空欄にしてください。";
      return;
    }
    panel.close();
    filter(false);
  };
  panel.onclose = () => grid.focus({ preventScroll: true });
  panel.showModal();
}
