"use strict";
const gridClipboard = clipboardCodec();
function copySelection(e) {
  if (editor || !selected || !e.clipboardData) return;
  e.preventDefault();
  const { top, bottom, left, right } = bounds();
  if (e.type === "cut" && bottom === order.length) {
    showError("合計行を含む範囲は切り取れません。コピーを使用してください。");
    return;
  }
  const width = right - left + 1;
  const rows = order.subarray(top, bottom + 1);
  let text = model.copy_range(rows, left, width);
  if (bottom === order.length) {
    // Export the numeric value, as for ordinary cells, without currency decorations.
    const totals = Array.from({ length: width }, (_, offset) => {
      const value = totalValue(left + offset);
      return value === "" ? '""' : value;
    });
    text += (rows.length ? "\r\n" : "") + totals.join("\t");
  }
  e.clipboardData.setData("text/plain", gridClipboard.encode(text));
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
  const text = e.clipboardData.getData("text/plain");
  if (text.length > 32 * 1024 * 1024)
    return showError("貼り付けサイズの上限は32 MiBです。");
  applyPaste(gridClipboard.decode(text));
};
let errorTimer;
function showError(message) {
  const alert = $("cellError");
  alert.textContent = message;
  alert.hidden = false;
  clearTimeout(errorTimer);
  errorTimer = setTimeout(() => (alert.hidden = true), 7000);
}
function reportCellError(r, i, action) {
  if (!model.can_edit(order[r], i)) {
    showError(
      action +
        "を中止しました。" +
        (r + 1) +
        "行目「" +
        titles[i] +
        "」は読み取り専用です。",
    );
    return;
  }
  const hint = {
    number: "数値",
    integer: "整数",
    decimal: "小数第2位までの数値",
    boolean: "true / false / 1 / 0",
    date: "日付 (" + datePattern(order[r], i) + ")",
    time: "時刻 (HH:MM:SS)",
    datetime: "日時 (YYYY-MM-DD HH:MM:SS)",
    enum: "候補一覧にある値",
    formula: "数式 (例 =@CW*@CX)",
  };
  showError(
    action +
      "を中止しました。" +
      (r + 1) +
      "行目「" +
      titles[i] +
      "」には " +
      (hint[model.cell_type(order[r], i)] || "有効な値") +
      " を入力してください。",
  );
}
function applyPaste(text, target = bounds(), expanded = null) {
  if (!config.edit) return;
  if (target.bottom >= order.length || expanded?.bottom >= order.length) {
    showError("合計行は読み取り専用です。");
    return;
  }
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
  $("cellError").hidden = true;
  if (result.length === 5) {
    selected = { r: top + result[3], i: result[4] };
    if (selected.r < view.bottomStart)
      grid.scrollTop = Math.max(
        0,
        header + offsets[selected.r] - grid.clientHeight / 2,
      );
    const { columns, fixed } = view;
    if (selected.i >= fixed) {
      const column = columns[selected.i];
      if (column.left + column.width > grid.scrollLeft + grid.clientWidth)
        grid.scrollLeft = column.left + column.width - grid.clientWidth;
      else if (column.left < grid.scrollLeft + columns[fixed].left)
        grid.scrollLeft = Math.max(0, column.left - columns[fixed].left);
    }
    queue();
    reportCellError(selected.r, selected.i, "貼り付け");
    return;
  }
  if (!result.length) {
    showError("引用符が不正か、貼り付け上限（32 MiB・120万セル）を超えています");
    return;
  }
  const [height, width, skipped] = result;
  if (!height) {
    showError("表の範囲を超えるため貼り付けを中止しました");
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
  if (skipped) $("pos").textContent = skipped + " セルをスキップ（自動計算列）";
}
