"use strict";
function chart(row, positive) {
  const values = Array.from({ length: 12 }, (_, i) =>
    Number(model.value(row, 19 - i)),
  );
  const min = Math.min(...values),
    span = Math.max(...values) - min || 1;
  const points = values
    .map((v, i) => i * 9 + "," + (25 - (22 * (v - min)) / span).toFixed(1))
    .join(" ");
  const color = positive ? "#10ae82" : "#ed586c";
  return (
    '<svg width="102" height="28" viewBox="-1 0 102 28" aria-hidden="true"><defs><linearGradient id="g' +
    row +
    '" x2="0" y2="1"><stop stop-color="' +
    color +
    '" stop-opacity=".2"/><stop offset="1" stop-color="' +
    color +
    '" stop-opacity=".015"/></linearGradient></defs><polygon fill="url(#g' +
    row +
    ')" points="0,28 ' +
    points +
    ' 99,28"/><polyline fill="none" stroke="' +
    color +
    '" stroke-width="1.9" stroke-linejoin="round" points="' +
    points +
    '"/></svg>'
  );
}
function defaultWidth(i, font) {
  const defaults = [188, 111, 124, 130, 102, 138, 122, 124];
  return (defaults[i] ?? (i === 107 ? 220 : 136)) + Math.max(0, font - 14) * 7;
}
let widthFont;
function setWidth(i, width) {
  captureView();
  model.set_column_width(i, Math.max(72, Math.min(1200, width)));
  draw();
}
// Offsets include the total row. Scroll-only draws reuse this index.
let offsets = new Float64Array(0);
function linePitch() {
  return Math.ceil(config.font * 1.45);
}
function heightForLines(lines) {
  return Math.min(config.maxHeight, config.height + (lines - 1) * linePitch());
}
function measureRows() {
  const counts = model.row_line_counts(order, config.cols);
  offsets = new Float64Array(order.length + 2);
  for (let r = 0; r < order.length; r++)
    offsets[r + 1] = offsets[r] + heightForLines(counts[r]);
  offsets[order.length + 1] = offsets[order.length] + config.height;
}
function rowHeight(r) {
  return offsets[r + 1] - offsets[r];
}
function rowAt(y) {
  let lo = 0,
    hi = order.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (offsets[mid + 1] <= y) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}
function layout() {
  if (widthFont !== config.font) {
    const current = model.column_widths();
    for (let i = 0; i < COLS; i++) {
      if (widthFont === undefined || current[i] === defaultWidth(i, widthFont))
        model.default_column_width(i, defaultWidth(i, config.font));
    }
    widthFont = config.font;
  }
  const widths = model.column_widths();
  const gutter = config.numbers ? 48 : 0;
  let left = gutter;
  const columns = Array.from({ length: config.cols }, (_, i) => {
    const width = widths[i];
    const item = {
      i,
      left,
      width,
      type: model.column_type(i),
      html: JSON.parse(model.column_format(i)).html,
    };
    left += width;
    return item;
  });
  let fixed = config.fixed;
  while (fixed && columns[fixed].left > grid.clientWidth - 120) fixed--;
  let bottom = Math.min(config.fixedBottom, order.length + 1, bottomCapacity());
  const totalHeight = offsets[order.length + 1];
  while (
    bottom > 1 &&
    totalHeight - offsets[order.length + 1 - bottom] >
      grid.clientHeight - header - config.height
  )
    bottom--;
  const bottomStart = order.length - Math.max(0, bottom - 1);
  const pinnedHeight = bottom ? totalHeight - offsets[bottomStart] : 0;
  return {
    columns,
    gutter,
    fixed,
    total: left,
    bottom,
    bottomStart,
    pinnedHeight,
  };
}
function queue() {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(() => draw());
}
// Keep the header mounted while recycling the visible body rows.
const bodyRows = document.createElement("div");
bodyRows.className = "body-rows";
const rendered = new Map();
const pinnedRows = new Map();
const bottomRows = document.createElement("div");
bottomRows.className = "bottom-rows";
const bodySpacer = document.createElement("div");
let totalsOrder;
const sums = new Map();
function totalValue(i) {
  if (i === 0) return "合計 (" + fmt.format(order.length) + "件)";
  if (i !== 3 && i !== 5 && (i < 8 || i > 102)) return "";
  // Filtering, sorting and editing replace order. Scroll events reuse the sums.
  if (totalsOrder !== order) {
    totalsOrder = order;
    sums.clear();
  }
  if (!sums.has(i)) {
    const sum = model.range_stats(order, i, 1)[2];
    sums.set(i, sum);
  }
  return sums.get(i);
}
function totalText(i) {
  const value = totalValue(i);
  if (typeof value !== "number") return value;
  return i === 100 ? fmt.format(value) : currency(value);
}
const fixedRange = document.createElement("div"),
  scrollRange = document.createElement("div");
fixedRange.className = scrollRange.className = "selection-box";
const fixedLayer = document.createElement("div"),
  scrollLayer = document.createElement("div");
fixedLayer.className = "fixed-layer";
scrollLayer.className = "scroll-layer";
fixedLayer.append(fixedRange);
scrollLayer.append(scrollRange);
let lastColumns = "",
  view;
let headerCells = [],
  hiddenHeaders = [];
let headerKey = "",
  windowKey = "";
function draw(scrolling = false, selectionChanged = false) {
  if (!model) return;
  if (editor && !editor.open) editor.blur();
  // Width and visibility changes always request a full draw.
  if (!scrolling || !view) {
    measureRows();
    view = layout();
  }
  const { columns, gutter, fixed, total } = view;

  if (!scrolling) {
    updateSteppers();
    grid.setAttribute(
      "aria-rowcount",
      order.length + 1 + (config.quarters ? 2 : 1),
    );
    space.style.width = total + "px";
    const contentHeight =
      header + offsets[order.length + 1] + (order.length ? 0 : 48);
    const fullHeight = view.bottom
      ? Math.max(grid.clientHeight, contentHeight)
      : contentHeight;
    space.style.height = fullHeight + "px";
    bottomRows.classList.toggle("sticky-bottom", view.bottom > 0);
    bodySpacer.style.height =
      fullHeight -
      header -
      (offsets[order.length + 1] - offsets[view.bottomStart]) +
      "px";
  }
  const viewportWidth = grid.clientWidth;
  const x = grid.scrollLeft,
    y = grid.scrollTop;
  const visible = columns.filter(
    (c) =>
      c.i < fixed ||
      (c.left + c.width > x - 160 && c.left < x + viewportWidth + 160),
  );
  const first = Math.max(0, rowAt(y) - 5);
  const end = Math.min(
    view.bottomStart,
    rowAt(y + grid.clientHeight - view.pinnedHeight) + 6,
  );
  const visibleKey = visible.map((c) => c.i).join(",");
  const key = [first, end, visibleKey, total, fixed].join(",");
  if (scrolling && key === windowKey) {
    if (selectionChanged) paintSelection();
    return;
  }
  windowKey = key;
  fixedLayer.style.width = columns[fixed].left + "px";
  function cell(lineElement, r, c) {
    const head = r === -1,
      num = c.i === -1,
      locked = c.i < fixed;
    const el = document.createElement("div");
    const i = c.i;
    el.className =
      "cell" +
      (head ? " head" : r % 2 ? " even" : "") +
      (num ? " num" : "") +
      (locked && i === fixed - 1 && fixed ? " fixed" : "");
    el.style.cssText =
      "width:" +
      c.width +
      "px;height:" +
      (head ? header : rowHeight(r)) +
      "px;left:" +
      c.left +
      "px";
    if (head && config.quarters) {
      if (i < firstMonth || i >= 100) el.setAttribute("aria-rowspan", "2");
      else {
        el.style.top = quarterHeight + "px";
        el.style.height = monthHeight + "px";
      }
    }
    if (!c.width) el.classList.add("collapsed");
    if (locked) el.classList.add("pinned");
    el.dataset.r = r;
    el.dataset.c = i;
    if (r === order.length) {
      if (!num) lineElement.cells.set(i, el);
      el.setAttribute("role", num ? "rowheader" : "gridcell");
      el.setAttribute("aria-readonly", "true");
      el.dataset.total = i;
      el.textContent = num ? "Σ" : totalText(i);
      el.title = el.textContent;
      if (i > 0) el.classList.add("right");
      lineElement.append(el);
      return;
    }
    el.setAttribute(
      "role",
      head ? "columnheader" : num ? "rowheader" : "gridcell",
    );
    lineElement.append(el);
    if (num) {
      el.textContent = head ? "#" : fmt.format(r + 1);
      if (!head) {
        const status = lineElement.classList.contains("pending-row")
          ? "削除予約中"
          : lineElement.classList.contains("added-row")
            ? "追加行"
            : "初期行";
        el.title = status + "・右クリックで行を操作";
        el.setAttribute("aria-label", el.textContent + " 行目 " + status);
      }
      return;
    }
    if (head) {
      const priority = sortKeys.findIndex((k) => Math.abs(k) === i + 1);
      const sorted = priority >= 0,
        ascending = sortKeys[priority] > 0;
      el.textContent = titles[i];
      if (sorted && sortKeys.length > 1) el.append(" " + (priority + 1));
      if (config.filters) {
        el.classList.add("filter-head");
        const name = document.createElement("span");
        name.textContent = el.textContent;
        el.replaceChildren(name);
        el.title = name.textContent;
      }
      if (config.filters) el.append(filterButton(i));
      if (sorted) {
        el.classList.add("sorted");
        el.setAttribute("aria-sort", ascending ? "ascending" : "descending");
      }
      return;
    }
    lineElement.cells.set(i, el);
    const row = order[r],
      value = model.value(row, i);
    const modified = model.is_cell_modified(row, i);
    if (modified) {
      el.classList.add("modified");
      el.title =
        "初期値 " + (model.get_original_cell_value(row, i) || "（空欄）");
    }

    const settings = model.has_cell_settings(row, i)
      ? JSON.parse(model.cell_settings(row, i))
      : null;
    const custom = settings?.data_type || settings?.format;
    const writable = model.can_edit(row, i);
    const editable =
      config.edit && writable && (settings?.data_type || (i !== 4 && i !== 5));
    if (!editable) el.setAttribute("aria-readonly", "true");
    if (config.edit && !writable) el.classList.add("user-locked");
    if (settings) el.classList.add("custom-cell");
    if (
      editable &&
      (settings?.data_type
        ? settings.data_type === "enum"
        : config["choices" + i] !== undefined)
    ) {
      el.classList.add("enum-cell");
      el.dataset.picker = config["choices" + i] ? "…" : "▾";
      el.setAttribute(
        "aria-haspopup",
        config["choices" + i] ? "dialog" : "listbox",
      );
    }
    const text = document.createElement("span");
    const html = settings?.format ? settings.format.html : c.html;
    if (html ?? (settings?.data_type ?? c.type) === "html") {
      renderCellHtml(text, model.display_value(row, i));
      el.append(text);
      return;
    }
    text.textContent = value;
    if ((settings?.data_type ?? c.type) === "multiline") {
      el.classList.add("multiline");
      const pitch = linePitch();
      const limit = Math.max(1, Math.floor((rowHeight(r) - 6) / pitch));
      text.style.lineHeight = pitch + "px";
      text.textContent = value.split("\n", limit).join("\n");
      el.title = value + (modified ? "\n" + el.title : "");
      el.append(text);
      return;
    }
    if (settings?.data_type ? settings.data_type === "boolean" : i === 103) {
      const box = document.createElement("input");
      box.type = "checkbox";
      box.checked = value === "true";
      box.indeterminate = value === "";
      box.disabled = !editable;
      box.setAttribute("aria-label", titles[i]);
      box.onmousedown =
        box.onclick =
        box.ondblclick =
        box.onpointerdown =
          (e) => e.stopPropagation();
      box.onchange = () => {
        captureView();
        model.edit(row, i, String(box.checked));
        filter(false);
        grid.focus({ preventScroll: true });
      };
      el.append(box);
      return;
    } else if (custom || i === 7 || i >= 100) {
      text.textContent = model.display_value(row, i);
      if ([100, 101, 102, 108].includes(i)) el.classList.add("right");
    } else if (i === 0 && value !== "") {
      const k = model.id(row) % 10;
      el.classList.add("company");
      el.innerHTML =
        '<svg width="27" height="27" viewBox="0 0 30 30" style="background:#' +
        colors[k] +
        '"><path d="' +
        marks[k] +
        '" stroke="white" fill="none" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/></svg>';
    } else if (i === 2 && value !== "") {
      text.className =
        "badge " +
        ({ 契約中: "active", 商談中: "trial", 検討中: "hold" }[value] || "off");
    } else if (
      value !== "" &&
      (i === 3 || i >= 8 || (i === 5 && !config.charts))
    ) {
      el.classList.add("right");
      text.textContent = currency(value);
    } else if (i === 4 && value !== "") {
      el.classList.add("right", +value >= 0 ? "up" : "down");
      text.textContent = (+value >= 0 ? "↗ +" : "↘ ") + value + "%";
    } else if (i === 5 && value !== "") {
      el.innerHTML = chart(row, +model.value(row, 4) >= 0);
      el.title =
        "年間売上 " + currency(value) + (modified ? "\n" + el.title : "");
      return;
    }
    el.title =
      (i === 102 ? value : text.textContent) +
      (modified ? "\n" + el.title : "");
    el.append(text);
  }
  function line(r, row = document.createElement("div")) {
    row.replaceChildren();
    row.cells = new Map();
    row.setAttribute("role", "row");
    row.className = r < 0 ? "grid-header" : "grid-row";
    row.style.height = (r < 0 ? header : rowHeight(r)) + "px";
    if (r >= 0 && r < order.length) {
      if (model.is_row_pending(order[r])) row.classList.add("pending-row");
      if (model.is_added_row(order[r])) row.classList.add("added-row");
    }
    if (r === order.length) {
      row.classList.add("total-row");
      row.setAttribute("aria-label", "合計");
      row.setAttribute("aria-readonly", "true");
    }
    if (r >= 0 && r < view.bottomStart)
      row.style.top = header + offsets[r] + "px";
    if (gutter) cell(row, r, { i: -1, width: gutter, left: 0 });
    row.rowHeader = gutter ? row.firstElementChild : null;
    if (r < 0 && config.quarters) {
      // The latest December comes first. Keep partial quarters at the column limit.
      for (const c of columns.slice(0, firstMonth)) cell(row, r, c);
      const months = document.createElement("div");
      months.setAttribute("role", "row");
      for (
        let start = firstMonth;
        start < Math.min(100, columns.length);
        start += 3
      ) {
        const group = columns.slice(start, Math.min(100, start + 3));
        const offset = start - firstMonth;
        const year = latestYear - Math.floor(offset / 12);
        const quarter = 4 - (offset % 12) / 3;
        const label = document.createElement("div");
        label.className = "quarter";
        label.dataset.first = start;
        label.dataset.last = start + group.length - 1;
        label.setAttribute("role", "columnheader");
        label.setAttribute("aria-colspan", group.length);
        label.textContent = String(year).slice(-2) + quarter + "Q";
        label.title = year + "年第" + quarter + "四半期";
        label.style.left = group[0].left + "px";
        label.style.width = group.reduce((sum, c) => sum + c.width, 0) + "px";
        label.style.height = quarterHeight + "px";
        row.append(label);
        for (const c of group) cell(months, r, c);
      }
      for (const c of columns.slice(100)) cell(row, r, c);
      row.setAttribute("role", "rowgroup");
      const upper = document.createElement("div");
      upper.className = "upper-row";
      upper.setAttribute("role", "row");
      upper.append(...row.children);
      row.append(upper, months);
    } else {
      for (const c of r < 0 ? columns : visible) cell(row, r, c);
    }
    return row;
  }
  if (!scrolling) {
    const nextHeader = [
      columns.map((c) => c.width).join(","),
      gutter,
      fixed,
      header,
      config.sorting,
      config.filters,
      Object.keys(columnFilters).join("/"),
      sortKeys.join("/"),
    ].join(",");
    if (headerKey !== nextHeader) {
      space.replaceChildren(
        line(-1),
        bodyRows,
        scrollLayer,
        fixedLayer,
        bodySpacer,
        bottomRows,
      );
      headerCells = Array.from(space.querySelectorAll(".head[data-c]"));
      hiddenHeaders = headerCells.filter(
        (el) => columns[+el.dataset.c]?.width === 0,
      );
      headerKey = nextHeader;
    }
  }
  // Keep overlapping rows mounted. Recycle only rows leaving the viewport.
  if (scrolling && visibleKey !== lastColumns) {
    const ids = new Set(visible.map((c) => c.i));
    for (const [r, row] of rendered) {
      if (r < first || r >= end) continue;
      for (const [i, el] of row.cells) {
        if (!ids.has(i)) {
          el.remove();
          row.cells.delete(i);
        }
      }
      let next = null;
      for (let j = visible.length - 1; j >= 0; j--) {
        const c = visible[j];
        let el = row.cells.get(c.i);
        if (!el) {
          cell(row, r, c);
          el = row.cells.get(c.i);
          if (next) row.insertBefore(el, next);
        }
        next = el;
      }
    }
  }
  if (!scrolling || visibleKey !== lastColumns) {
    pinnedRows.clear();
    bottomFixed.style.width = fixedLayer.style.width;
    bottomRows.replaceChildren(bottomScroll, bottomFixed);
    for (let r = view.bottomStart; r <= order.length; r++) {
      const node = line(r);
      pinnedRows.set(r, node);
      bottomRows.append(node);
    }
  }
  lastColumns = visibleKey;
  const pool = [];
  for (const [r, node] of rendered) {
    if (!scrolling || r < first || r >= end) {
      rendered.delete(r);
      node.remove();
      pool.push(node);
    }
  }
  if (!scrolling) bodySpacer.replaceChildren();
  let cursor = bodyRows.firstChild;
  for (let r = first; r < end; r++) {
    const old = rendered.get(r);
    if (old) {
      cursor = old.nextSibling;
      continue;
    }
    const node = line(r, pool.pop());
    rendered.set(r, node);
    bodyRows.insertBefore(node, cursor);
  }

  if (!order.length && !scrolling) {
    const empty = document.createElement("div");
    empty.id = "empty";
    empty.textContent = "該当する企業がありません";
    empty.style.width = grid.clientWidth + "px";
    bodySpacer.replaceChildren(empty);
  }

  $("undo").disabled =
    !model.can_undo() || (!config.edit && !model.layout_action(false));
  $("redo").disabled =
    !model.can_redo() || (!config.edit && !model.layout_action(true));
  if (!scrolling || selectionChanged || selected || copied) paintSelection();
}
