"use strict";
function copySelection(e) {
  if (editor || !selected || !e.clipboardData) return;
  e.preventDefault();
  const { top, bottom, left, right } = bounds();
  e.clipboardData.setData(
    "text/plain",
    model.copy_range(order.subarray(top, bottom + 1), left, right - left + 1),
  );
  if (e.type === "cut" && config.edit) applyPaste("");
  else {
    copied = bounds();
    showRange(copied, ...copyBoxes);
  }
}
grid.oncopy = grid.oncut = copySelection;
grid.onpaste = (e) => {
  if (
    editor ||
    !selected ||
    !config.edit ||
    !e.clipboardData.types.includes("text/plain")
  )
    return;
  e.preventDefault();
  applyPaste(e.clipboardData.getData("text/plain"));
};
function applyPaste(text, target = bounds(), expanded = null) {
  if (!config.edit) return;
  const { top, bottom, left, right } = target;
  captureView();
  const result = model.paste_range(
    order.subarray(top),
    left,
    config.cols - left,
    bottom - top + 1,
    right - left + 1,
    text,
  );
  if (!result.length) {
    $("pos").textContent = "引用符が不正なため貼り付けを中止しました";
    return;
  }
  const [height, width, skipped] = result;
  if (!height) {
    $("pos").textContent = "表の範囲を超えるため貼り付けを中止しました";
    return;
  }
  copied = null;
  selected =
    Object.keys(columnFilters).length || $("find").value.trim()
      ? null
      : { r: top, i: left, endR: top + height - 1, endI: left + width - 1 };
  if (expanded && selected)
    selected = {
      r: expanded.top,
      i: expanded.left,
      endR: expanded.bottom,
      endI: expanded.right,
    };
  filter(false);
  if (skipped)
    $("pos").textContent = skipped + " セルをスキップ（数値以外・自動計算列）";
}
