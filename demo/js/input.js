"use strict";
grid.onclick = (e) => {
  const el = e.target.closest(".enum-cell");
  if (!editor && el && e.clientX > el.getBoundingClientRect().right - 25) {
    beginEdit();
    return;
  }
};
grid.ondblclick = (e) => {
  if (e.target.closest(".selected")) beginEdit();
};
grid.onpointermove = (e) => {
  if (resizing) return resizeColumn(e);
  grid.classList.toggle("at-edge", edgeAt(e) >= 0);
};
grid.onpointerleave = () => grid.classList.remove("at-edge");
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
    if (bounds().bottom >= order.length) return;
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
  if (!selected) return;
  if (e.key === "Enter" || e.key === "F2") {
    e.preventDefault();
    beginEdit();
    return;
  }
  const page = Math.max(1, grid.clientHeight - header - view.pinnedHeight);
  let r = e.shiftKey ? (selected.endR ?? selected.r) : selected.r;
  let i = e.shiftKey ? (selected.endI ?? selected.i) : selected.i;
  const previousRow = r;
  switch (e.key) {
    case "PageUp":
      r = Math.min(r - 1, rowAt(offsets[r] - page));
      break;
    case "PageDown":
      r = Math.max(r + 1, rowAt(offsets[r] + page));
      break;
    case "Home":
      i = 0;
      if (command) r = 0;
      break;
    case "End":
      i = config.cols - 1;
      if (command) r = order.length;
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
      if (r < 0 || r > order.length) return;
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
  r = Math.max(0, Math.min(order.length, r));
  i = Math.max(0, Math.min(config.cols - 1, i));
  if (e.shiftKey && e.key !== "Tab") {
    delete selected.fullColumn;
    Object.assign(selected, { endR: r, endI: i });
  } else selected = { r, i };
  if (e.key.startsWith("Page") && selected.r < view.bottomStart)
    grid.scrollTop += offsets[r] - offsets[previousRow];
  const { columns, fixed } = layout(),
    c = columns[i];
  if (i >= fixed)
    grid.scrollLeft = Math.max(
      c.left + c.width - grid.clientWidth,
      Math.min(grid.scrollLeft, c.left - columns[fixed].left),
    );
  if (!view.bottom || r < view.bottomStart)
    grid.scrollTop = Math.max(
      header + offsets[r + 1] + view.pinnedHeight - grid.clientHeight,
      Math.min(grid.scrollTop, offsets[r]),
    );
  draw(true);
  paintSelection();
};
