"use strict";
grid.onclick = (e) => {
  if (edgeAt(e) >= 0) return;
  const el = e.target.closest(".cell");
  if (!el || editor) return;
  const r = +el.dataset.r,
    i = +el.dataset.c;
  if (i < 0) return;
  if (r < 0) {
    if (!config.sorting) return;
    asc = i === sort ? !asc : true;
    sort = i;
    model.sort(i, asc);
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
  const command = e.ctrlKey || e.metaKey;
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
  if (e.shiftKey) Object.assign(selected, { endR: r, endI: i });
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
