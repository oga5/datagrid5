"use strict";
// Rust owns the applied criteria and their undo history. The menu edits a draft.
let filtersEnabled = false,
  columnFilters = {};
function syncFilters() {
  const state = JSON.parse(model.filter_state());
  filtersEnabled = state.enabled;
  $("filters").checked = config.filters = filtersEnabled;
  columnFilters = state.columns;
}
function commitFilters(columns, enabled = true) {
  captureView();
  if (!model.set_filters(JSON.stringify({ enabled, columns }))) return;
  filter();
  grid.focus({ preventScroll: true });
}
function toggleFilters() {
  if (model) commitFilters({}, config.filters);
}
function filterName(i) {
  return +i === 5 ? "売上推移（年間売上）" : titles[i];
}
function filterButton(i) {
  const button = document.createElement("button");
  button.className = "filter-trigger";
  button.title = filterName(i) + "のフィルター";
  button.setAttribute("aria-label", button.title);
  button.setAttribute("aria-haspopup", "dialog");
  if (columnFilters[i]) {
    button.classList.add("filtered");
    button.innerHTML =
      '<svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true"><path fill="currentColor" d="M1 2h14L10 8v5l-4 2V8Z"/></svg>';
  } else button.textContent = "▾";
  button.onpointerdown = (e) => e.stopPropagation();
  button.onclick = (e) => {
    e.stopPropagation();
    openFilter(i, button);
  };
  return button;
}
const filterModes = {
  values: "値を選択",
  nonEmpty: "空白以外",
  contains: "次の文字を含む",
  startsWith: "前方一致",
  endsWith: "後方一致",
  equal: "等しい",
  atLeast: "以上",
  atMost: "以下",
  above: "より大きい",
  below: "より小さい",
  between: "範囲内（両端を含む）",
};
function updateFilterBar() {
  const entries = Object.entries(columnFilters);
  $("filterBar").hidden = !entries.length;
  $("filterCount").textContent = fmt.format(order.length) + " 件";
  $("filterTags").replaceChildren();
  for (const [i, rule] of entries) {
    const tag = document.createElement("button");
    const [mode, value] =
      rule === "nonEmpty" ? [rule, ""] : Object.entries(rule)[0];
    const label =
      mode === "values"
        ? value.length === 1
          ? value[0] || "（空白）"
          : value.length + " 項目"
        : filterModes[mode] +
          " " +
          (Array.isArray(value) ? value.join("～") : value);
    tag.textContent = filterName(i) + " · " + label;
    tag.title = tag.textContent;
    tag.onclick = () => openFilter(+i, tag);
    $("filterTags").append(tag);
  }
}
$("clearFilters").onclick = () => commitFilters({});
const openFilter = (() => {
  const menu = $("filterMenu"),
    mode = $("filterMode"),
    search = $("filterSearch"),
    all = $("filterAll"),
    list = $("filterValues"),
    apply = $("filterApply"),
    from = $("filterFrom"),
    to = $("filterTo");
  const pageSize = 100;
  const collator = new Intl.Collator("ja", { numeric: true });
  let col, numeric, values, matches, chosen, page;
  function display(value) {
    if (value === "") return "（空白）";
    if (!numeric || col >= 100) return value;
    return col === 4 ? value + "%" : currency(value);
  }
  function validate() {
    if (mode.value === "values") {
      const selected = matches.reduce(
        (count, v) => count + Number(chosen.has(v)),
        0,
      );
      all.checked = selected > 0 && selected === matches.length;
      all.indeterminate = selected > 0 && selected < matches.length;
      all.disabled = !matches.length;
      $("filterMatches").textContent =
        fmt.format(selected) + " / " + fmt.format(matches.length);
      apply.disabled = !selected;
    } else {
      apply.disabled =
        mode.value !== "nonEmpty" &&
        (!from.value.trim() ||
          !from.validity.valid ||
          (mode.value === "between" &&
            (!to.validity.valid || to.valueAsNumber < from.valueAsNumber)));
    }
  }
  function renderPage() {
    const fragment = document.createDocumentFragment();
    for (const v of matches.slice(page * pageSize, (page + 1) * pageSize)) {
      const label = document.createElement("label"),
        input = document.createElement("input"),
        name = document.createElement("span");
      input.type = "checkbox";
      input.checked = chosen.has(v);
      name.textContent = display(v);
      label.title = name.textContent;
      input.onchange = () => {
        if (input.checked) chosen.add(v);
        else chosen.delete(v);
        validate();
      };
      label.append(input, name);
      fragment.append(label);
    }
    list.replaceChildren(fragment);
    if (!matches.length) list.textContent = "該当する値がありません";
    list.scrollTop = 0;
    $("filterPager").hidden = matches.length <= pageSize;
    $("filterPrev").disabled = page === 0;
    $("filterNext").disabled = (page + 1) * pageSize >= matches.length;
    $("filterPage").textContent =
      page + 1 + " / " + Math.ceil(matches.length / pageSize);
    validate();
  }
  function configure() {
    const check = mode.value === "values";
    $("filterChecklist").hidden = !check;
    $("filterInputs").hidden = check || mode.value === "nonEmpty";
    to.hidden = mode.value !== "between";
    from.placeholder = !to.hidden
      ? "下限"
      : numeric
        ? "数値を入力"
        : "文字を入力";
    validate();
  }
  function save(rule) {
    const next = { ...columnFilters };
    if (rule) next[col] = rule;
    else delete next[col];
    menu.close();
    commitFilters(next);
  }
  mode.onchange = configure;
  new ResizeObserver(() => {
    if (menu.open)
      menu.style.top =
        Math.max(
          8,
          Math.min(
            parseFloat(menu.style.top),
            innerHeight - menu.offsetHeight - 8,
          ),
        ) + "px";
  }).observe(menu);
  from.oninput = to.oninput = validate;
  search.oninput = () => {
    const q = search.value.trim().toLowerCase();
    matches = q
      ? values.filter(
          (v) =>
            v.toLowerCase().includes(q) || display(v).toLowerCase().includes(q),
        )
      : values;
    chosen = new Set(matches);
    page = 0;
    renderPage();
  };
  all.onchange = () => {
    chosen = all.checked ? new Set(matches) : new Set();
    renderPage();
  };
  $("filterPrev").onclick = () => {
    page--;
    renderPage();
  };
  $("filterNext").onclick = () => {
    page++;
    renderPage();
  };
  $("closeFilter").onclick = $("filterCancel").onclick = () => menu.close();
  function sortColumn(ascending) {
    menu.close();
    captureView();
    model.sort(col, ascending);
    filter();
    grid.focus({ preventScroll: true });
  }
  $("filterAsc").onclick = () => sortColumn(true);
  $("filterDesc").onclick = () => sortColumn(false);
  $("clearColumn").onclick = () => save(null);
  $("clearFilters").title = "すべての列フィルターを解除";
  apply.onclick = () => {
    const op = mode.value;
    if (op === "values")
      save(
        values.every((v) => chosen.has(v)) && chosen.size === values.length
          ? null
          : { values: [...chosen] },
      );
    else if (op === "nonEmpty") save(op);
    else
      save({
        [op]:
          op === "between"
            ? [from.valueAsNumber, to.valueAsNumber]
            : numeric
              ? from.valueAsNumber
              : from.value.trim(),
      });
  };
  menu.onkeydown = (e) => {
    if (
      e.key === "Enter" &&
      !e.isComposing &&
      [search, from, to].includes(e.target)
    ) {
      e.preventDefault();
      apply.click();
    }
  };
  menu.onclick = (e) => {
    if (e.target !== menu) return;
    const box = menu.getBoundingClientRect();
    if (
      e.clientX < box.left ||
      e.clientX > box.right ||
      e.clientY < box.top ||
      e.clientY > box.bottom
    )
      menu.close();
  };
  return function open(i, trigger) {
    col = i;
    numeric = ["number", "decimal", "integer", "formula"].includes(
      model.column_type(i),
    );
    const rule = columnFilters[i];
    const [op, operand] =
      rule === "nonEmpty" ? [rule] : Object.entries(rule ?? { values: [] })[0];
    $("filterSort").hidden = !config.sorting;
    $("filterTitle").textContent = filterName(i);
    $("clearColumn").disabled = !rule;
    search.value = "";
    values = JSON.parse(
      model.filter_values(config.rows, $("find").value.trim(), i),
    );
    values.sort((a, b) =>
      a === ""
        ? 1
        : b === ""
          ? -1
          : numeric
            ? Number(a) - Number(b)
            : collator.compare(a, b),
    );
    matches = values;
    chosen = new Set(rule?.values ?? values);
    page = 0;
    const conditions = numeric
      ? ["equal", "atLeast", "atMost", "above", "below", "between"]
      : ["contains", "startsWith", "endsWith"];
    mode.replaceChildren(
      ...["values", "nonEmpty", ...conditions].map(
        (k) => new Option(filterModes[k], k),
      ),
    );
    mode.value = op;
    from.type = numeric ? "number" : "text";
    to.type = "number";
    from.step = to.step = "any";
    from.value =
      op === "values" ? "" : op === "between" ? operand[0] : (operand ?? "");
    to.value = op === "between" ? operand[1] : "";
    renderPage();
    configure();
    const box = trigger.getBoundingClientRect();
    menu.showModal();
    menu.style.left =
      Math.max(
        8,
        Math.min(
          box.right - menu.offsetWidth,
          innerWidth - menu.offsetWidth - 8,
        ),
      ) + "px";
    menu.style.top =
      Math.max(
        8,
        Math.min(box.bottom + 4, innerHeight - menu.offsetHeight - 8),
      ) + "px";
    (op === "values" ? search : op === "nonEmpty" ? mode : from).focus();
  };
})();
