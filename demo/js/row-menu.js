"use strict";
const rowMenu = $("rowMenu");
function closeRowMenu() {
  rowMenu.hidden = true;
}
document.addEventListener("pointerdown", (event) => {
  if (!rowMenu.contains(event.target)) closeRowMenu();
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") closeRowMenu();
});
grid.addEventListener("contextmenu", (event) => {
  const header = event.target.closest(".num[data-r]");
  if (!header || +header.dataset.r < 0 || editor || !config.edit) return;
  event.preventDefault();
  const r = +header.dataset.r;
  const rect = selected && bounds();
  const inRange =
    r < order.length &&
    rect &&
    !selected.fullColumn &&
    r >= rect.top &&
    r <= rect.bottom;
  const top = inRange ? rect.top : r;
  const bottom = inRange ? Math.min(rect.bottom, order.length - 1) : r;
  // The total is never a data row. Its header is also an append target for an empty grid.
  const rows = order.slice(top, bottom + 1);
  const count = rows.length;
  const index = count ? rows[0] : model.row_count();
  const defer = config.rowDeletion === "pending";
  const marked = rows.filter((row) => model.is_row_pending(row));
  const added = rows.filter((row) => model.is_added_row(row)).length;
  const pending = defer ? count - added - marked.length : 0;
  const immediate = defer ? added : count;
  if (!inRange) headerAnchorRow = r;
  headerAnchorCol = null;
  selectRect({
    top,
    bottom: count ? bottom : top,
    left: 0,
    right: config.cols - 1,
  });
  $("insertRows").textContent = count > 1 ? count + " 行を挿入" : "行を挿入";
  $("deleteRows").hidden = !(pending || immediate);
  const detail = [];
  if (pending) detail.push(pending + " 行を予約");
  if (immediate) detail.push(immediate + " 行を即時削除");
  $("deleteRows").textContent = "行を削除（" + detail.join("、") + "）";
  $("cancelRowDeletion").hidden = !marked.length;
  const snapshot = order;
  rowMenu.onclick = (e) => {
    const action = e.target.closest("button")?.id;
    if (!action) return;
    closeRowMenu();
    if (!config.edit || snapshot !== order) return;
    captureView();
    const inserting = action === "insertRows";
    const changed = inserting
      ? model.insert_rows(index, count || 1)
      : action === "cancelRowDeletion"
        ? model.cancel_row_deletion(marked)
        : model.delete_selected_rows(rows, defer);
    if (!changed) {
      if (inserting)
        showError(
          "行を挿入できませんでした。列の初期値と選択肢を確認してください。",
        );
      return;
    }
    selected = headerAnchorCol = headerAnchorRow = null;
    filter(false);
    const start = inserting
      ? order.indexOf(index)
      : Math.min(top, order.length - 1);
    if (start >= 0) {
      const size = inserting
        ? count || 1
        : action === "deleteRows"
          ? count - immediate
          : count;
      headerAnchorRow = start;
      selectRect({
        top: start,
        bottom: Math.min(order.length - 1, start + Math.max(1, size) - 1),
        left: 0,
        right: config.cols - 1,
      });
    } else if (inserting) {
      showError(
        "行を挿入しました。絞り込みを解除すると追加した行を表示できます。",
      );
    }
    if (inserting && start >= 0 && !count && start < view.bottomStart)
      grid.scrollTop = Math.max(
        0,
        header + offsets[start + 1] + view.pinnedHeight - grid.clientHeight,
      );
    grid.focus({ preventScroll: true });
  };
  showContextMenu(rowMenu, event);
});
