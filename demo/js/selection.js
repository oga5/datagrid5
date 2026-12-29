"use strict";
function bounds() {
  const { r, i, endR = r, endI = i } = selected;
  return {
    top: Math.min(r, endR),
    bottom: Math.max(r, endR),
    left: Math.min(i, endI),
    right: Math.max(i, endI),
  };
}
let anchor = null;
const marked = new Set();
function paintSelection() {
  const rect = selected && bounds();
  const { columns, fixed } = view;
  const next = new Set();
  let active = null;
  if (rect) {
    const { top, bottom, left, right } = rect;
    for (const [r, row] of rendered) {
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
  marked.clear();
  for (const el of next) marked.add(el);
  if (active !== anchor) {
    anchor?.classList.remove("selected");
    anchor = active;
    anchor?.classList.add("selected");
  }
  function region(el, start, end) {
    el.hidden = !rect || end < start;
    if (el.hidden) return;
    const x = columns[start].left;
    el.style.left = x + "px";
    el.style.width = columns[end].left + columns[end].width - x + "px";
    el.style.top = rect.top * config.height + "px";
    el.style.height = (rect.bottom - rect.top + 1) * config.height + "px";
  }
  region(fixedRange, rect?.left, Math.min(rect?.right, fixed - 1));
  region(scrollRange, Math.max(rect?.left, fixed), rect?.right);
  if (!rect) $("pos").textContent = "";
  else {
    const { top, bottom, left, right } = rect;
    $("pos").textContent =
      top === bottom && left === right
        ? top + 1 + " 行  " + (left + 1) + " 列"
        : bottom - top + 1 + " 行 × " + (right - left + 1) + " 列";
  }
}
function extend(r, i) {
  selected.endR = r;
  selected.endI = i;
  paintSelection();
}
let dragFrame = 0,
  pointer = null;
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
  if (!el || !bodyRows.contains(el)) return;
  const r = +el.dataset.r,
    i = Math.max(0, +el.dataset.c);
  if (
    r !== (selected.endR ?? selected.r) ||
    i !== (selected.endI ?? selected.i)
  )
    extend(r, i);
}
grid.onmousedown = (e) => {
  const el = e.target.closest('[role="gridcell"]');
  if (e.button !== 0 || !el || e.target === editor) return;
  e.preventDefault();
  grid.focus({ preventScroll: true });
  const r = +el.dataset.r,
    i = +el.dataset.c;
  if (e.shiftKey && selected) extend(r, i);
  else {
    selected = { r, i };
    paintSelection();
  }
  pointer = { x: e.clientX, y: e.clientY };
};
function stopDrag() {
  pointer = null;
  cancelAnimationFrame(dragFrame);
  dragFrame = 0;
}
window.addEventListener("mousemove", (e) => {
  if (!pointer) return;
  if (!(e.buttons & 1)) return stopDrag();
  pointer = { x: e.clientX, y: e.clientY };
  if (!dragFrame) drag();
});
window.addEventListener("mouseup", stopDrag);
window.addEventListener("blur", stopDrag);
