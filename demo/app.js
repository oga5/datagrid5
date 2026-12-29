"use strict";
const $ = (id) => document.getElementById(id);
const paths = {
  code: "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6",
  undo: "M4 10h11a6 6 0 0 1 0 12h-3M9 5l-5 5 5 5",
  redo: "M20 10H9a6 6 0 0 0 0 12h3m3-17 5 5-5 5",
  download: "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
  zoom: "M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5",
  sliders:
    "M3 6h4m4 0h10M3 18h10m4 0h4M7 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0m6 12a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  reset: "M4 4v6h6M4 10a8 8 0 1 1 1 7",
  close: "m6 6 12 12M18 6 6 18",
  table: "M3 4h18v16H3zM3 10h18M3 15h18M9 10v10",
  copy: "M8 8h12v13H8zM4 16V4h12",
  sort: "m8 9 4-4 4 4m-8 6 4 4 4-4",
  asc: "M12 20V4m-6 6 6-6 6 6",
  desc: "M12 4v16m-6-6 6 6 6-6",
};
const icon = (name, size = 18) =>
  '<svg aria-hidden="true" width="' +
  size +
  '" height="' +
  size +
  '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="' +
  paths[name] +
  '"/></svg>';
document.querySelectorAll("[data-icon]").forEach((el) => {
  el.insertAdjacentHTML("afterbegin", icon(el.dataset.icon));
  if (el.title) el.setAttribute("aria-label", el.title);
});
const names = [
  "Nova Labs",
  "Orbit Systems",
  "Luma Studio",
  "Vertex AI",
  "Folio",
  "Cloudline",
  "Forma Design",
  "Aster Health",
  "Nexus Works",
  "Prism Tech",
  "Arc Finance",
  "Bloom Market",
  "Helix",
  "Terra Foods",
  "Shift Logic",
  "Vista Digital",
  "Mono Works",
  "Alto",
  "Echo Labs",
  "Axis",
];
const industries = [
  "IT・通信",
  "製造",
  "デザイン",
  "IT・通信",
  "金融",
  "IT・通信",
  "建設",
  "医療",
  "製造",
  "IT・通信",
  "金融",
  "小売",
  "医療",
  "食品",
  "物流",
  "広告",
  "製造",
  "教育",
  "IT・通信",
  "物流",
];
const statuses = [
  "契約中",
  "商談中",
  "契約中",
  "検討中",
  "契約中",
  "契約中",
  "商談中",
  "休止中",
  "契約中",
  "検討中",
];
const colors = [
  "6359ed",
  "1887ed",
  "f47750",
  "19233d",
  "25aa83",
  "4886ec",
  "db6098",
  "0daabb",
  "8452d9",
  "e39b21",
];
const marks = [
  "M6 23V9l16 14V9",
  "M6 19Q18 3 23 9T8 23Q1 21 7 14",
  "M10 6v14h12M16 7v7h7",
  "M6 8l9 14L24 8M14 8l3 5",
  "M9 23V8h13M9 15h9",
  "M6 19l6-9 5 9 6-8",
  "M7 8h16M7 15h11M7 22h5",
  "M8 15h14M15 8v14M10 10l10 10m0-10L10 20",
  "M7 22V8l15 14V8",
  "M6 21l9-14 9 14z",
];
const latestYear = 2026;
const titles = [
  "企業名",
  "業種",
  "ステータス",
  "月間売上",
  "前月比",
  "売上推移",
  "担当者",
  "更新日",
  ...Array.from(
    { length: 92 },
    (_, i) => latestYear - Math.floor(i / 12) + "年" + (12 - (i % 12)) + "月",
  ),
];
const fmt = new Intl.NumberFormat("ja-JP");
const currency = (n) => "¥" + fmt.format(n);
const ROWS = 10000,
  COLS = 100;
function sample(i) {
  const k = i % names.length;
  let seed = i + 312;
  const rand = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  const amount =
    ([1284, 846, 562, 1932, 752, 1158, 429, 973, 1845, 632][i % 10] +
      ((Math.floor(i / 10) * 13) % 840)) *
    10000;
  const change = [12.4, 8.2, -3.6, 18.7, -5.1, 6.9, 14.3, -2.8, 9.6, 4.2, -7.5][
    i % 11
  ];
  const months = [amount, Math.round(amount / (1 + change / 100))];
  for (let m = 2; m < 92; m++)
    months.push(
      Math.round(
        amount *
          (1 +
            (rand() - 0.5) * 0.33 -
            Math.sign(change) * Math.min(m, 12) * 0.029),
      ),
    );
  return [
    names[k] + (i >= 20 ? " " + (Math.floor(i / 20) + 1) : ""),
    industries[k],
    statuses[i % 10],
    amount,
    change,
    months.slice(0, 12).reduce((a, b) => a + b),
    [
      "佐藤 美咲",
      "山田 健太",
      "高橋 直樹",
      "伊藤 陽菜",
      "渡辺 悠",
      "小林 翔太",
    ][i % 6],
    "2026/12/" + String(28 - (i % 28)).padStart(2, "0"),
    ...months,
  ];
}
const grid = $("scroll"),
  space = $("space"),
  form = $("settings"),
  dialog = document.querySelector("dialog");
let model,
  order = [],
  sort = -1,
  asc = true,
  selected = null,
  config,
  frame,
  editor = null;
const firstMonth = 8,
  monthHeight = 42,
  quarterHeight = 30;
let header = monthHeight;
const fields = [...form.querySelectorAll("input,select")];
function read() {
  config = Object.fromEntries(
    fields.map((x) => [
      x.id,
      x.type === "checkbox" ? x.checked : Number(x.value),
    ]),
  );
  header = monthHeight + (config.quarters ? quarterHeight : 0);
  for (const x of form.querySelectorAll("[type=range]")) {
    x.previousElementSibling.value = x.value + " px";
    x.style.setProperty(
      "--value",
      ((x.value - x.min) / (x.max - x.min)) * 100 + "%",
    );
  }
  for (const b of form.querySelectorAll("[data-step]"))
    b.disabled = !(
      config.fixed + Number(b.dataset.step) >= 0 &&
      config.fixed + Number(b.dataset.step) <= 3
    );
  space.style.fontSize = config.font + "px";
  space.classList.toggle("stripe", config.stripe);
  space.classList.toggle("lines", config.lines);
}
function filter(reset = true) {
  if (!model) return;
  const query = $("find").value.trim().toLowerCase();
  order = [];
  for (let i = 0; i < ROWS; i++) {
    if (
      (config.rows === ROWS || model.id(i) < config.rows) &&
      (!query || model.value(i, 0).toLowerCase().includes(query))
    )
      order.push(i);
  }
  if (reset) {
    selected = null;
    grid.scrollTop = 0;
  }
  $("count").innerHTML =
    icon("table", 15) +
    fmt.format(order.length) +
    " 行 × " +
    config.cols +
    " 列";

  grid.setAttribute("aria-colcount", config.cols);
  draw();
}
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
const customWidths = new Map();
function layout() {
  const widths = [188, 111, 124, 130, 102, 138, 122, 124];
  const gutter = config.numbers ? 48 : 0;
  let left = gutter;
  const columns = Array.from({ length: config.cols }, (_, i) => {
    const width =
      customWidths.get(i) ??
      (widths[i] || 136) + Math.max(0, config.font - 14) * 7;
    const item = { i, left, width };
    left += width;
    return item;
  });
  let fixed = config.fixed;
  while (fixed && columns[fixed].left > grid.clientWidth - 120) fixed--;
  return { columns, gutter, fixed, total: left };
}
function queue() {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(() => draw());
}
// Keep the header mounted while recycling the visible body rows.
const bodyRows = document.createElement("div");
bodyRows.className = "body-rows";
const rendered = new Map();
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
let headerKey = "",
  windowKey = "";
function draw(scrolling = false) {
  if (!model) return;
  if (editor) editor.blur();
  const previous = view;
  view = layout();
  const { columns, gutter, fixed, total } = view;
  const { height: h } = config;
  grid.setAttribute("aria-rowcount", order.length + (config.quarters ? 2 : 1));
  space.style.width = total + "px";
  space.style.height = header + order.length * h + "px";
  const x = grid.scrollLeft,
    y = grid.scrollTop;
  const visible = columns.filter(
    (c) =>
      c.i < fixed ||
      (c.left + c.width > x - 160 && c.left < x + grid.clientWidth + 160),
  );
  const first = Math.max(0, Math.floor(y / h) - 5);
  const end = Math.min(
    order.length,
    Math.ceil((y + grid.clientHeight) / h) + 5,
  );
  const visibleKey = visible.map((c) => c.i).join(",");
  const key = [first, end, visibleKey, total, fixed].join(",");
  if (scrolling && key === windowKey) return;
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
      (head ? header : h) +
      "px;left:" +
      c.left +
      "px";
    if (head && config.quarters) {
      if (i < firstMonth) el.setAttribute("aria-rowspan", "2");
      else {
        el.style.top = quarterHeight + "px";
        el.style.height = monthHeight + "px";
      }
    }
    if (locked) el.classList.add("pinned");
    el.dataset.r = r;
    el.dataset.c = i;
    el.setAttribute(
      "role",
      head ? "columnheader" : num ? "rowheader" : "gridcell",
    );
    lineElement.append(el);
    if (num) {
      el.textContent = head ? "#" : fmt.format(r + 1);
      return;
    }
    if (head) {
      el.textContent = titles[i];
      if (config.sorting) {
        el.classList.add("sortable");
        el.insertAdjacentHTML(
          "beforeend",
          icon(sort === i ? (asc ? "asc" : "desc") : "sort", 15),
        );
      }
      if (sort === i) {
        el.classList.add("sorted");
        el.setAttribute("aria-sort", asc ? "ascending" : "descending");
      }
      return;
    }
    lineElement.cells.set(i, el);
    if (i === 4 || i === 5) el.setAttribute("aria-readonly", "true");
    const row = order[r],
      value = model.value(row, i);

    const text = document.createElement("span");
    text.textContent = value;
    if (i === 0) {
      const k = model.id(row) % 10;
      el.classList.add("company");
      el.innerHTML =
        '<svg width="27" height="27" viewBox="0 0 30 30" style="background:#' +
        colors[k] +
        '"><path d="' +
        marks[k] +
        '" stroke="white" fill="none" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/></svg>';
    } else if (i === 2) {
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
    } else if (i === 5) {
      el.innerHTML = chart(row, +model.value(row, 4) >= 0);
      el.title = "年間売上 " + currency(value);
      return;
    }
    el.title = text.textContent;
    el.append(text);
  }
  function line(r, row = document.createElement("div")) {
    row.replaceChildren();
    row.cells = new Map();
    row.setAttribute("role", "row");
    row.className = r < 0 ? "grid-header" : "grid-row";
    row.style.height = (r < 0 ? header : h) + "px";
    if (r >= 0) row.style.top = header + r * h + "px";
    if (gutter) cell(row, r, { i: -1, width: gutter, left: 0 });
    if (r < 0 && config.quarters) {
      // The latest December comes first. Keep partial quarters at the column limit.
      for (const c of columns.slice(0, firstMonth)) cell(row, r, c);
      const months = document.createElement("div");
      months.setAttribute("role", "row");
      for (let start = firstMonth; start < columns.length; start += 3) {
        const group = columns.slice(start, start + 3);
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
  const nextHeader = [
    total,
    gutter,
    fixed,
    header,
    config.sorting,
    sort,
    asc,
  ].join(",");
  if (headerKey !== nextHeader) {
    space.replaceChildren(line(-1), bodyRows, scrollLayer, fixedLayer);
    headerKey = nextHeader;
  }
  // Keep overlapping rows mounted. Recycle only rows leaving the viewport.
  const reuse = scrolling && previous?.fixed === fixed;
  const geometryChanged = previous?.total !== total;
  if (reuse && (visibleKey !== lastColumns || geometryChanged)) {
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
        } else if (geometryChanged) {
          el.style.left = c.left + "px";
          el.style.width = c.width + "px";
        }
        next = el;
      }
    }
  }
  lastColumns = visibleKey;
  const pool = [];
  for (const [r, node] of rendered) {
    if (!reuse || r < first || r >= end) {
      rendered.delete(r);
      node.remove();
      pool.push(node);
    }
  }
  bodyRows.querySelector("#empty")?.remove();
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

  if (!order.length) {
    const empty = document.createElement("div");
    empty.id = "empty";
    empty.textContent = "該当する企業がありません";
    empty.style.width = grid.clientWidth + "px";
    bodyRows.append(empty);
  }

  $("undo").disabled = !config.edit || !model.can_undo();
  $("redo").disabled = !config.edit || !model.can_redo();
  paintSelection();
}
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
grid.oncopy = (e) => {
  if (editor || !selected) return;
  e.preventDefault();
  const { top, bottom, left, right } = bounds();
  e.clipboardData.setData(
    "text/plain",
    model.copy_range(
      Uint32Array.from(order.slice(top, bottom + 1)),
      left,
      right - left + 1,
    ),
  );
};
grid.onpaste = (e) => {
  if (
    editor ||
    !selected ||
    !config.edit ||
    !e.clipboardData.types.includes("text/plain")
  )
    return;
  e.preventDefault();
  const { top, left, bottom, right } = bounds();
  const result = model.paste_range(
    Uint32Array.from(order.slice(top)),
    left,
    config.cols - left,
    bottom - top + 1,
    right - left + 1,
    e.clipboardData.getData("text/plain"),
  );
  if (!result.length) {
    $("pos").textContent = "引用符が不正なため貼り付けを中止しました";
    return;
  }
  const [height, width, skipped] = result;
  if (!height) {
    $("pos").textContent = "表の範囲を超えるため貼り付けを中止しました";
    return;
  }
  selected = $("find").value.trim()
    ? null
    : { r: top, i: left, endR: top + height - 1, endI: left + width - 1 };
  filter(false);
  if (skipped)
    $("pos").textContent = skipped + " セルをスキップ（数値以外・自動計算列）";
};
function beginEdit() {
  if (!selected || !config.edit || editor) return;
  const { r, i } = selected,
    row = order[r],
    el = space.querySelector(".selected");
  if (!el || i === 4 || i === 5) return;
  cancelAnimationFrame(frame);
  const input = document.createElement("input");
  editor = input;
  input.value = model.value(row, i);
  input.setAttribute("aria-label", titles[i]);
  let cancelled = false;
  input.onkeydown = (e) => {
    e.stopPropagation();
    if (!e.isComposing && (e.key === "Escape" || e.key === "Enter")) {
      cancelled = e.key === "Escape";
      input.blur();
      grid.focus();
    }
  };
  input.onblur = () => {
    editor = null;
    if (!cancelled && input.value !== model.value(row, i)) {
      if (!model.edit(row, i, input.value)) {
        input.setCustomValidity("数値を入力してください");
        input.reportValidity();
        selected = null;
      } else {
        selected = null;
        filter(false);
        return;
      }
    }
    queue();
  };
  el.replaceChildren(input);
  input.focus();
  input.select();
}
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
  customWidths.set(i, next);
  draw(true);
});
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
$("monthly").onclick = () => {
  const { columns, fixed } = layout();
  const start = columns[firstMonth].left - columns[fixed].left;
  grid.scrollLeft =
    grid.scrollLeft >= Math.min(start, grid.scrollWidth - grid.clientWidth) - 1
      ? 0
      : start;
  grid.focus({ preventScroll: true });
};
grid.onscroll = () => draw(true);
new ResizeObserver(queue).observe(grid);
$("undo").onclick = () => {
  model.undo();
  selected = null;
  filter(false);
};
$("redo").onclick = () => {
  model.redo();
  selected = null;
  filter(false);
};
$("find").oninput = () => {
  grid.scrollLeft = 0;
  filter();
};
document.onkeydown = (e) => {
  if (dialog.open || e.target.tagName === "INPUT") return;
  if (e.key === "/") {
    e.preventDefault();
    $("find").focus();
  }
  if (e.key === "Escape") {
    if (document.body.classList.contains("open"))
      document.body.classList.remove("open");
    else if (document.body.classList.contains("big")) $("zoom").click();
  }
};
form.oninput = (e) => {
  read();
  if (["rows", "cols"].includes(e.target.id)) {
    grid.scrollLeft = 0;
    filter();
  } else queue();
};
form.onsubmit = (e) => e.preventDefault();
for (const b of form.querySelectorAll("[data-step]"))
  b.onclick = () => {
    $("fixed").value = Number($("fixed").value) + Number(b.dataset.step);
    read();
    queue();
  };
$("reset").onclick = () => {
  customWidths.clear();
  form.reset();
  model?.reset_order();
  sort = -1;
  read();
  $("find").value = "";
  grid.scrollLeft = 0;
  filter();
};
$("zoom").onclick = () => {
  const big = document.body.classList.toggle("big");
  $("zoom").title = big ? "元のサイズに戻す" : "プレビューを拡大";
  $("zoom").setAttribute("aria-label", $("zoom").title);
  $("zoom").innerHTML = icon(big ? "close" : "zoom");
};
$("mobile").onclick = () => document.body.classList.add("open");
$("close").onclick = () => document.body.classList.remove("open");
function applySettings(options) {
  for (const field of fields) {
    if (!Object.hasOwn(options, field.id)) continue;
    const value = options[field.id];
    if (field.type === "checkbox") field.checked = Boolean(value);
    else if (field.tagName === "SELECT") {
      if ([...field.options].some((o) => +o.value === value))
        field.value = value;
    } else if (Number.isInteger(value))
      field.value = Math.min(+field.max, Math.max(+field.min, value));
  }
  read();
  filter();
}
$("code").onclick = () => {
  dialog.querySelector("pre").textContent =
    "applySettings(" + JSON.stringify(config, null, 2) + ");";
  $("copy").textContent = "コピー";
  dialog.showModal();
};
$("dismiss").onclick = () => dialog.close();
$("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(
      dialog.querySelector("pre").textContent,
    );
    $("copy").textContent = "コピーしました";
  } catch {
    getSelection().selectAllChildren(dialog.querySelector("pre"));
    $("copy").textContent = "選択済み・手動でコピー";
  }
};
$("download").onclick = () => {
  const quote = (v) =>
    '"' +
    (/^[=+@\t\r-]/.test(v) && !Number.isFinite(Number(v)) ? "'" : "") +
    v.replaceAll('"', '""') +
    '"';
  const lines = [
    "\uFEFF" +
      titles
        .slice(0, config.cols)
        .map((t, i) => (i === 5 ? "年間売上" : t))
        .join(","),
  ];
  for (const r of order)
    lines.push(
      Array.from({ length: config.cols }, (_, i) =>
        quote(model.value(r, i)),
      ).join(","),
    );
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8" }),
  );
  a.download = "datagrid5.csv";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 2000);
};
async function start() {
  read();
  $("download").disabled = true;
  await wasm_bindgen({ module_or_path: engineBytes });
  const data = new wasm_bindgen.Playground(ROWS, COLS);
  for (let i = 0; i < ROWS; i += 250) {
    data.load(
      i,
      JSON.stringify(Array.from({ length: 250 }, (_, j) => sample(i + j))),
    );
    $("loading").querySelector("progress").value = i + 250;
    if (i % 1000 === 0) await new Promise((resolve) => setTimeout(resolve, 0));
  }
  model = data;
  filter();
  $("loading").remove();
  $("download").disabled = false;
  $("ready").textContent = "WASM Ready";
}
start().catch((err) => {
  console.error(err);
  $("loading").textContent =
    "読み込みに失敗しました。ページを再読み込みしてください。";
});
