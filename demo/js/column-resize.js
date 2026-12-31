"use strict";
// Both sides of a shared edge resize the column on its left.
function edgeAt(e) {
  let hiddenEdge = null;
  const widths = model.column_widths();
  for (const header of space.querySelectorAll(".head[data-c]")) {
    if (widths[+header.dataset.c] !== 0) continue;
    const x = header.getBoundingClientRect().left;
    const distance = Math.abs(e.clientX - x);
    if (distance <= 6 && (!hiddenEdge || distance < hiddenEdge.distance))
      hiddenEdge = { i: +header.dataset.c, distance };
  }
  if (hiddenEdge) return hiddenEdge.i;
  const el = e.target.closest(".head, .quarter");
  if (!el || el.classList.contains("num")) return -1;
  const box = el.getBoundingClientRect();
  if (box.right - e.clientX <= 6) return +(el.dataset.last ?? el.dataset.c);
  if (e.clientX - box.left <= 6) {
    const i = +(el.dataset.first ?? el.dataset.c) - 1;
    if (i >= 0) {
      const previous = space.querySelector('.head[data-c="' + i + '"]');
      if (Math.abs(previous.getBoundingClientRect().right - e.clientX) <= 6)
        return i;
    }
  }
  return -1;
}
const guide = document.createElement("div");
guide.className = "resize-guide";
let resizing = null,
  lastEdge = null;
grid.addEventListener("pointerdown", (e) => {
  if (e.button !== 0) return;
  const i = edgeAt(e);
  if (i < 0) return;
  e.preventDefault();
  grid.focus({ preventScroll: true });
  const box = grid.getBoundingClientRect();
  const edge = space
    .querySelector('.head[data-c="' + i + '"]')
    .getBoundingClientRect().right;
  guide.style.cssText =
    "top:" +
    box.top +
    "px;height:" +
    grid.clientHeight +
    "px;left:" +
    edge +
    "px";
  document.body.append(guide);
  resizing = {
    i,
    x: e.clientX,
    width: layout().columns[i].width,
    id: e.pointerId,
  };
  grid.setPointerCapture(e.pointerId);
  grid.classList.add("resizing");
});
grid.addEventListener("lostpointercapture", () => {
  guide.remove();
  resizing = null;
  grid.classList.remove("resizing");
});
function resizeColumn(e) {
  if (e.pointerId !== resizing.id) return;
  const { x, width } = resizing;
  const delta = e.clientX - x;
  resizing.next =
    width === 0 && Math.abs(delta) < 3
      ? 0
      : Math.max(72, Math.min(1200, Math.round(width + delta)));
  guide.style.transform = "translateX(" + (resizing.next - width) + "px)";
}
grid.addEventListener("pointerup", (e) => {
  if (!resizing || e.pointerId !== resizing.id) return;
  resizeColumn(e);
  const { i, width, next } = resizing;
  if (next === width) {
    if (width === 0) {
      lastEdge = null;
      return;
    }
    if (lastEdge?.i === i && e.timeStamp - lastEdge.time < 450) {
      lastEdge = null;
      autoFit(i);
    } else lastEdge = { i, time: e.timeStamp };
    return;
  }
  lastEdge = null;
  setWidth(i, next);
});
function autoFit(i) {
  const ctx = document.createElement("canvas").getContext("2d");
  const family = getComputedStyle(space).fontFamily;
  ctx.font = "550 12px " + family;
  let width = ctx.measureText(titles[i]).width + 60;
  if (i === 5 && config.charts) width = Math.max(width, 140);
  else {
    ctx.font = (i === 0 ? "600 " : "") + config.font + "px " + family;
    const extra = 36 + (i === 0 ? 36 : i === 2 ? 18 : 0);
    for (const row of order) {
      const v = model.value(row, i);
      const display =
        i >= 100
          ? model.display_value(row, i)
          : v && (i === 3 || i === 5 || i >= 8)
            ? currency(v)
            : i === 4 && v
              ? (+v >= 0 ? "↗ +" : "↘ ") + v + "%"
              : v;
      width = Math.max(width, ctx.measureText(display).width + extra);
      if (width >= 1200) break;
    }
  }
  setWidth(i, Math.ceil(width));
}
