"use strict";
const hiddenColumnWidths = new Map();
let menuColumn = -1,
  menuColumns = [];
const columnMenu = $("columnMenu");
function rangeHiddenColumns(ranges) {
  const widths = model.column_widths();
  const found = [];
  for (const range of ranges) {
    for (let col = range.left; col <= range.right; col++)
      if (widths[col] === 0 && !found.includes(col)) found.push(col);
  }
  return found.sort((a, b) => a - b);
}
function closeColumnMenu() {
  columnMenu.hidden = true;
}
function openColumnMenu(e) {
  const header = e.target.closest(".cell.head[data-c]");
  const cell = e.target.closest(".cell[data-r][data-c]");
  const col = header ? +header.dataset.c : cell ? +cell.dataset.c : -1;
  if (col < 0) return;
  const clickedSelected =
    selected &&
    (header ||
      (() => {
        const rect = bounds();
        return (
          +cell.dataset.r >= rect.top &&
          +cell.dataset.r <= rect.bottom &&
          col >= rect.left &&
          col <= rect.right
        );
      })());
  if (!header && !clickedSelected) return;
  e.preventDefault();
  menuColumn = col;
  const selectedRange = clickedSelected ? bounds() : { left: col, right: col };
  menuColumns = rangeHiddenColumns([selectedRange]);
  const isVisible = model.column_widths()[col] > 0;
  $("hideColumn").hidden = !isVisible;
  $("showColumns").hidden = menuColumns.length === 0;
  if (menuColumns.length)
    $("showColumns").textContent =
      menuColumns.length === 1
        ? "非表示の列を再表示"
        : menuColumns.length + " 列を再表示";
  if ($("hideColumn").hidden && $("showColumns").hidden) {
    closeColumnMenu();
    return;
  }
  columnMenu.hidden = false;
  columnMenu.style.left =
    Math.max(8, Math.min(e.clientX, innerWidth - columnMenu.offsetWidth - 8)) +
    "px";
  columnMenu.style.top =
    Math.max(8, Math.min(e.clientY, innerHeight - 80)) + "px";
}
grid.addEventListener("contextmenu", openColumnMenu);
document.addEventListener("pointerdown", (e) => {
  if (!columnMenu.contains(e.target)) closeColumnMenu();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") closeColumnMenu();
});
$("hideColumn").onclick = () => {
  const width = model.column_widths()[menuColumn];
  if (width > 0) {
    hiddenColumnWidths.set(menuColumn, width);
    captureView();
    model.set_column_width(menuColumn, 0);
    draw(true);
  }
  closeColumnMenu();
};
$("showColumns").onclick = () => {
  captureView();
  for (const col of menuColumns) {
    const width = hiddenColumnWidths.get(col) ?? defaultWidth(col, config.font);
    model.set_column_width(col, width);
  }
  draw(true);
  closeColumnMenu();
};
