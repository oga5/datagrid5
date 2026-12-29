"use strict";
// Both sides of a shared edge resize the column on its left.
function edgeAt(e) {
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
let resizing = null;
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
  resizing.next = Math.max(
    72,
    Math.min(1200, Math.round(width + e.clientX - x)),
  );
  guide.style.transform = "translateX(" + (resizing.next - width) + "px)";
}
grid.addEventListener("pointerup", (e) => {
  if (!resizing || e.pointerId !== resizing.id) return;
  resizeColumn(e);
  const { i, width, next } = resizing;
  if (next === width) return;
  setWidth(i, next);
});
