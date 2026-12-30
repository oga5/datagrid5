"use strict";
grid.onclick = (e) => {
  if (edgeAt(e) >= 0) return;
  const el = e.target.closest(".cell");
  if (!el || editor) return;
  const r = +el.dataset.r,
    i = +el.dataset.c;
  if (
    r >= 0 &&
    el.classList.contains("enum-cell") &&
    e.clientX > el.getBoundingClientRect().right - 25
  ) {
    beginEdit();
    return;
  }
  if (i < 0) return;
  if (r < 0) {
    if (e.shiftKey && order.length) {
      grid.focus({ preventScroll: true });
      selectRect({ top: 0, bottom: order.length - 1, left: i, right: i });
      return;
    }
    if (!config.sorting) return;
    captureView();
    if (e.ctrlKey || e.metaKey) model.toggle_multi_column_sort(i);
    else model.sort(i, sortKeys[0] !== i + 1);
    filter();
  }
};
grid.ondblclick = (e) => {
  if (e.target.closest(".selected")) beginEdit();
};
let hovered;
grid.onpointermove = (e) => {
  if (resizing) return resizeColumn(e);
  grid.classList.toggle("at-edge", edgeAt(e) >= 0);
  const r = e.target.closest(".cell")?.dataset.r;
  if (r === hovered) return;
  hovered = r;
  space
    .querySelectorAll(".hover")
    .forEach((el) => el.classList.remove("hover"));
  if (r >= 0)
    space
      .querySelectorAll('[data-r="' + r + '"]')
      .forEach((el) => el.classList.add("hover"));
};
grid.onpointerleave = () => {
  hovered = null;
  space
    .querySelectorAll(".hover")
    .forEach((el) => el.classList.remove("hover"));
};
grid.onkeydown = (e) => {
  if (e.altKey && e.key === "ArrowDown" && selected && config.filters) {
    e.preventDefault();
    openFilter(
      selected.i,
      space.querySelector(
        '.head[data-c="' + selected.i + '"] .filter-trigger',
      ) ?? grid,
    );
    return;
  }
  const command = e.ctrlKey || e.metaKey;
  const key = e.key.toLowerCase();
  if (e.key === "Escape" && (copied || filling)) {
    e.stopPropagation();
    stopDrag();
    copied = null;
    paintSelection();
    return;
  }
  if (command && key === "a" && order.length) {
    e.preventDefault();
    selectRect({
      top: 0,
      left: 0,
      bottom: order.length - 1,
      right: config.cols - 1,
    });
    return;
  }
  if (command && key === "y") {
    e.preventDefault();
    $("redo").click();
    return;
  }
  if (selected && (e.key === "Delete" || e.key === "Backspace")) {
    e.preventDefault();
    applyPaste("");
    return;
  }
  if (selected && command && (key === "d" || key === "r")) {
    e.preventDefault();
    if (!config.edit) return;
    const source = bounds(),
      vertical = key === "d";
    const steps = vertical
      ? source.bottom - source.top
      : source.right - source.left;
    if (!steps) return;
    filling = {
      source: vertical
        ? { ...source, bottom: source.top }
        : { ...source, right: source.left },
      steps,
      vertical,
      expanded: source,
    };
    finishFill();
    return;
  }
  if (command && e.key.toLowerCase() === "z") {
    e.preventDefault();
    $(e.shiftKey ? "redo" : "undo").click();
    return;
  }
  if (!selected || !order.length) return;
  if (e.key === "Enter" || e.key === "F2") {
    e.preventDefault();
    beginEdit();
    return;
  }
  const page = Math.max(
    1,
    Math.floor((grid.clientHeight - header) / config.height),
  );
  let r = e.shiftKey ? (selected.endR ?? selected.r) : selected.r;
  let i = e.shiftKey ? (selected.endI ?? selected.i) : selected.i;
  switch (e.key) {
    case "PageUp":
      r -= page;
      break;
    case "PageDown":
      r += page;
      break;
    case "Home":
      i = 0;
      if (command) r = 0;
      break;
    case "End":
      i = config.cols - 1;
      if (command) r = order.length - 1;
      break;
    case "Tab":
      if (command || e.altKey) return;
      i += e.shiftKey ? -1 : 1;
      if (i >= config.cols) {
        i = 0;
        r++;
      }
      if (i < 0) {
        i = config.cols - 1;
        r--;
      }
      if (r < 0 || r >= order.length) return;
      break;
    case "ArrowDown":
      r++;
      break;
    case "ArrowUp":
      r--;
      break;
    case "ArrowLeft":
      i--;
      break;
    case "ArrowRight":
      i++;
      break;
    default:
      return;
  }
  e.preventDefault();
  r = Math.max(0, Math.min(order.length - 1, r));
  i = Math.max(0, Math.min(config.cols - 1, i));
  if (e.shiftKey && e.key !== "Tab")
    Object.assign(selected, { endR: r, endI: i });
  else selected = { r, i };
  if (e.key.startsWith("Page"))
    grid.scrollTop += (e.key === "PageUp" ? -1 : 1) * page * config.height;
  const { columns, fixed } = layout(),
    c = columns[i];
  if (i >= fixed)
    grid.scrollLeft = Math.max(
      c.left + c.width - grid.clientWidth,
      Math.min(grid.scrollLeft, c.left - columns[fixed].left),
    );
  grid.scrollTop = Math.max(
    header + (r + 1) * config.height - grid.clientHeight,
    Math.min(grid.scrollTop, r * config.height),
  );
  draw(true);
  paintSelection();
};
