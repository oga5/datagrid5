"use strict";
const handle = document.createElement("div");
handle.id = "fill-handle";
handle.title = "ドラッグで連続入力";
let filling = null,
  copied = null;
const copyBoxes = [fixedLayer, scrollLayer].map((layer) => {
  const box = document.createElement("div");
  box.className = "copy-box";
  layer.append(box);
  return box;
});
const bottomFixed = fixedLayer.cloneNode(true);
const bottomScroll = scrollLayer.cloneNode(true);
const bottomRanges = [bottomFixed, bottomScroll].map((layer) =>
  layer.querySelector(".selection-box"),
);
const bottomCopies = [bottomFixed, bottomScroll].map((layer) =>
  layer.querySelector(".copy-box"),
);
function showRange(rect, pinned, normal) {
  const { columns, fixed } = view;
  const split = view.bottomStart;
  function place(el, start, end, lower) {
    const top = lower ? Math.max(rect?.top, split) : rect?.top;
    const bottom = lower ? rect?.bottom : Math.min(rect?.bottom, split - 1);
    el.hidden = !rect || end < start || bottom < top;
    if (el.hidden) return;
    const x = columns[start].left;
    el.style.left = x + "px";
    el.style.width = columns[end].left + columns[end].width - x + "px";
    el.style.top = (top - (lower ? split : 0)) * config.height + "px";
    el.style.height = (bottom - top + 1) * config.height + "px";
  }
  const lower = pinned === fixedRange ? bottomRanges : bottomCopies;
  for (const [a, b] of [[pinned, normal], lower]) {
    place(a, rect?.left, Math.min(rect?.right, fixed - 1), a === lower[0]);
    place(b, Math.max(rect?.left, fixed), rect?.right, a === lower[0]);
  }
}
function selectRect({ top, left, bottom, right }) {
  selected = { r: top, i: left, endR: bottom, endI: right };
  paintSelection();
}
let statsTimer, statsOrder, statsRange;
function updateStats(rect) {
  // Filtering and edits replace order. Scrolling only recycles visible cells.
  const key = rect && [rect.top, rect.bottom, rect.left, rect.right].join(",");
  if (statsOrder === order && statsRange === key) return;
  statsOrder = order;
  statsRange = key;
  clearTimeout(statsTimer);
  const stats = $("stats");
  stats.textContent = stats.title = "";
  if (!rect || (rect.left === rect.right && rect.top === rect.bottom)) return;
  statsTimer = setTimeout(() => {
    let [count, n, sum] = model.range_stats(
      order.subarray(rect.top, rect.bottom + 1),
      rect.left,
      rect.right - rect.left + 1,
    );
    if (rect.bottom === order.length) {
      for (let i = rect.left; i <= rect.right; i++) {
        const value = totalValue(i);
        if (value !== "") count++;
        if (typeof value === "number") {
          n++;
          sum += value;
        }
      }
    }
    stats.textContent =
      "件数 " +
      fmt.format(count) +
      (n ? "　合計 " + fmt.format(sum) + "　平均 " + fmt.format(sum / n) : "");
    stats.title = stats.textContent;
  }, 80);
}
function previewFill(r, c) {
  const { source: s } = filling;
  const dr = r - Math.max(s.top, Math.min(s.bottom, r));
  const dc = c - Math.max(s.left, Math.min(s.right, c));
  const vertical = Math.abs(dr) >= Math.abs(dc);
  const steps = vertical ? dr : dc;
  const expanded = { ...s };
  if (vertical) expanded[steps < 0 ? "top" : "bottom"] += steps;
  else expanded[steps < 0 ? "left" : "right"] += steps;
  Object.assign(filling, { steps, vertical, expanded });
  showRange(expanded, fixedRange, scrollRange);
}
function finishFill() {
  if (!filling) return;
  const { source, steps, vertical, expanded } = filling;
  filling = null;
  if (!steps || !config.edit) {
    paintSelection();
    return;
  }
  const text = model.fill_text(
    order.subarray(source.top, source.bottom + 1),
    source.left,
    source.right - source.left + 1,
    vertical,
    steps,
  );
  const top = vertical && steps > 0 ? source.bottom + 1 : expanded.top;
  const left = !vertical && steps > 0 ? source.right + 1 : expanded.left;
  applyPaste(text, { top, left, bottom: top, right: left }, expanded);
}
handle.onmousedown = (e) => {
  if (e.button !== 0 || !config.edit) return;
  e.preventDefault();
  grid.focus({ preventScroll: true });
  filling = { source: bounds() };
  pointer = { x: e.clientX, y: e.clientY };
  handle.hidden = true;
};

function bounds() {
  const { r, i, endR = r, endI = i } = selected;
  return {
    top: selected.fullColumn ? 0 : Math.min(r, endR),
    bottom: selected.fullColumn ? order.length - 1 : Math.max(r, endR),
    left: Math.min(i, endI),
    right: Math.max(i, endI),
  };
}
let anchor = null,
  headerAnchorCol = null,
  headerAnchorRow = null,
  headerPressScroll = null;
const marked = new Set();
function paintSelection() {
  const rect = selected && bounds();
  const { columns, fixed } = view;
  const next = new Set();
  let active = null;
  if (rect) {
    const { top, bottom, left, right } = rect;
    for (const rows of [rendered, pinnedRows])
      for (const [r, row] of rows) {
        if (r < top || r > bottom) continue;
        for (const [i, el] of row.cells) {
          if (i < left || i > right) continue;
          if (r === selected.r && i === selected.i) active = el;
          next.add(el);
          if (!marked.has(el)) el.setAttribute("aria-selected", "true");
        }
      }
  }
  for (const el of marked)
    if (!next.has(el)) el.removeAttribute("aria-selected");
  for (const header of headerCells) {
    const col = +header.dataset.c;
    header.classList.toggle(
      "selected-axis",
      !!rect && col >= rect.left && col <= rect.right,
    );
  }
  for (const rowHeader of space.querySelectorAll(".num[data-r]")) {
    const row = +rowHeader.dataset.r;
    rowHeader.classList.toggle(
      "selected-axis",
      !!rect && row >= rect.top && row <= rect.bottom,
    );
  }
  marked.clear();
  for (const el of next) marked.add(el);
  if (active !== anchor) {
    anchor?.classList.remove("selected");
    anchor = active;
    anchor?.classList.add("selected");
  }
  showRange(filling?.expanded ?? rect, fixedRange, scrollRange);
  showRange(copied, ...copyBoxes);
  handle.hidden =
    !config.edit || !rect || rect.bottom >= order.length || !!filling;
  if (!handle.hidden) {
    const layers =
      rect.bottom >= view.bottomStart
        ? bottomRanges
        : [fixedRange, scrollRange];
    const parent = layers[rect.right < fixed ? 0 : 1];
    if (handle.parentElement !== parent) parent.append(handle);
  }
  updateStats(rect);
  if (!rect) $("pos").textContent = "";
  else {
    const { top, bottom, left, right } = rect;
    $("pos").textContent =
      top === bottom && left === right
        ? (top === order.length ? "合計行" : top + 1 + " 行") +
          "  " +
          (left + 1) +
          " 列"
        : bottom - top + 1 + " 行 × " + (right - left + 1) + " 列";
  }
}
function extend(r, i) {
  delete selected.fullColumn;
  selected.endR = r;
  selected.endI = i;
  paintSelection();
}
let dragFrame = 0,
  pointer = null;
function stopDrag() {
  pointer = null;
  cancelAnimationFrame(dragFrame);
  dragFrame = 0;
  if (filling) {
    filling = null;
    paintSelection();
  }
}
function drag() {
  dragFrame = 0;
  if (!pointer || !selected) return;
  const { x, y } = pointer;
  const box = grid.getBoundingClientRect();
  const left = box.left + grid.clientLeft,
    top = box.top + grid.clientTop + header;
  const right = left + grid.clientWidth,
    bottom = top - header + grid.clientHeight;
  const dx = x < left ? -24 : x >= right ? 24 : 0,
    dy = y < top ? -config.height : y >= bottom ? config.height : 0;
  if (dx || dy) {
    grid.scrollBy(dx, dy);
    dragFrame = requestAnimationFrame(drag);
  }
  const el = document
    .elementFromPoint(
      Math.max(left + 1, Math.min(x, right - 1)),
      Math.max(top + 1, Math.min(y, bottom - 1)),
    )
    ?.closest(".cell");
  if (
    !el ||
    !el.hasAttribute("data-r") ||
    (!bodyRows.contains(el) && !bottomRows.contains(el))
  )
    return;
  const r = +el.dataset.r,
    i = Math.max(0, +el.dataset.c);
  if (filling) return previewFill(Math.min(r, order.length - 1), i);
  if (
    r !== (selected.endR ?? selected.r) ||
    i !== (selected.endI ?? selected.i)
  )
    extend(r, i);
}
function inHeaderBand(e) {
  const top = grid.getBoundingClientRect().top + grid.clientTop;
  return e.clientY >= top && e.clientY < top + header;
}
function columnHeaderAt(e) {
  const direct = e.target.closest(".cell.head[data-c]");
  if (direct) return direct;
  if (!inHeaderBand(e)) return null;
  for (const candidate of headerCells) {
    const box = candidate.getBoundingClientRect();
    if (
      e.clientX >= box.left &&
      e.clientX < box.right &&
      e.clientY >= box.top &&
      e.clientY < box.bottom
    )
      return candidate;
  }
  return null;
}
grid.addEventListener("click", (e) => {
  const columnHeader = columnHeaderAt(e);
  if (!columnHeader || e.target.closest(".filter-trigger") || edgeAt(e) >= 0)
    return;
  if (!order.length) return;
  const col = +columnHeader.dataset.c;
  grid.focus({ preventScroll: true });
  if (col < 0) {
    headerAnchorRow = headerAnchorCol = null;
    selectRect({
      top: 0,
      bottom: order.length - 1,
      left: 0,
      right: config.cols - 1,
    });
    return;
  }
  e.preventDefault();
  if (!e.shiftKey) headerAnchorCol = col;
  else if (headerAnchorCol === null) headerAnchorCol = selected?.i ?? col;
  headerAnchorRow = null;
  const activeRow = Math.max(
    0,
    Math.min(order.length - 1, Math.ceil(grid.scrollTop / config.height)),
  );
  const scrollTop = headerPressScroll?.top ?? grid.scrollTop;
  const scrollLeft = headerPressScroll?.left ?? grid.scrollLeft;
  headerPressScroll = null;
  selected = {
    r: activeRow,
    i: col,
    endR: activeRow,
    endI: headerAnchorCol,
    fullColumn: true,
  };
  paintSelection();
  if (grid.scrollTop !== scrollTop) grid.scrollTop = scrollTop;
  if (grid.scrollLeft !== scrollLeft) grid.scrollLeft = scrollLeft;
});
grid.onmousedown = (e) => {
  if (e.button !== 0) return;
  if (editor) return;
  // A sticky group header can overlap a virtual row. Never start a cell drag there.
  headerPressScroll = null;
  if (e.target.closest(".grid-header") || inHeaderBand(e)) {
    stopDrag();
    headerPressScroll = { top: grid.scrollTop, left: grid.scrollLeft };
    e.preventDefault();
    return;
  }
  const numberCell = e.target.closest(".num[data-r]");
  if (numberCell && (order.length || numberCell.hasAttribute("data-total"))) {
    const r = +numberCell.dataset.r;
    e.preventDefault();
    stopDrag();
    grid.focus({ preventScroll: true });
    if (!e.shiftKey) headerAnchorRow = r;
    else if (headerAnchorRow === null) headerAnchorRow = selected?.r ?? r;
    headerAnchorCol = null;
    selected = {
      r: Math.min(headerAnchorRow, r),
      i: 0,
      endR: Math.max(headerAnchorRow, r),
      endI: config.cols - 1,
    };
    paintSelection();
    return;
  }
  const el = e.target.closest('[role="gridcell"]');
  if (!el || !el.hasAttribute("data-r") || e.target === editor) return;
  e.preventDefault();
  grid.focus({ preventScroll: true });
  const r = +el.dataset.r,
    i = +el.dataset.c;
  headerAnchorCol = headerAnchorRow = null;
  if (e.shiftKey && selected) extend(r, i);
  else {
    selected = { r, i };
    paintSelection();
  }
  pointer = { x: e.clientX, y: e.clientY };
};
window.addEventListener("mousemove", (e) => {
  if (!pointer) return;
  if (!(e.buttons & 1)) return stopDrag();
  pointer = { x: e.clientX, y: e.clientY };
  if (!dragFrame) drag();
});
window.addEventListener("mouseup", () => {
  finishFill();
  stopDrag();
});
window.addEventListener("blur", stopDrag);
