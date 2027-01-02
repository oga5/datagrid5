"use strict";
const hiddenColumnWidths = new Map();
let menuRange;
const columnMenu = $("columnMenu");
function closeColumnMenu() {
  columnMenu.hidden = true;
}
function openColumnDefault(col) {
  const panel = $("defaultDialog");
  const i = col === 3 ? firstMonth : col;
  const kind = model.column_type(i);
  const current = model.column_default(i);
  let input;
  if (kind === "enum" || kind === "boolean") {
    const choices =
      kind === "boolean"
        ? ["true", "false"]
        : i === 6
          ? staffChoices()
          : JSON.parse(model.column_choices(i));
    input = choiceCombo(choices, current, titles[col]);
    input.options[0].textContent = "未設定";
    if (kind === "boolean") {
      input.options[1].textContent = "オン";
      input.options[2].textContent = "オフ";
    }
  } else {
    input = document.createElement(kind === "multiline" ? "textarea" : "input");
    input.autocomplete = "off";
    if (kind === "multiline") {
      input.rows = 4;
      input.onkeydown = (e) => {
        if (!e.isComposing && e.altKey && e.key === "Enter") {
          e.preventDefault();
          insertNewline(input);
        }
      };
    }
    input.placeholder =
      {
        date: "YYYY-MM-DD",
        time: "HH:mm",
        datetime: "YYYY-MM-DDTHH:mm",
        formula: "=@CW*@CX",
        integer: "例 1",
        decimal: "例 1250.50",
        number: "例 100",
      }[kind] || "";
    input.value = current;
  }
  input.id = "defaultValue";
  $("defaultTitle").textContent = titles[col] + " の新規行の初期値";
  $("defaultField").replaceChildren("初期値", input);
  $("defaultNote").textContent =
    i === firstMonth ? "月間売上と最新月で同じ値を使用します。" : "";
  $("defaultWarning").textContent = "";
  $("cancelDefault").onclick = () => panel.close();
  $("defaultForm").onsubmit = (e) => {
    e.preventDefault();
    if (
      !model.configure_column(
        i,
        JSON.stringify({ default_value: input.value || null }),
      )
    ) {
      $("defaultWarning").textContent =
        "この列のデータ型に合う値を入力してください。";
      input.focus();
      return;
    }
    panel.close();
  };
  panel.onclose = () => grid.focus({ preventScroll: true });
  panel.showModal();
  input.focus();
}
function openColumnMenu(e) {
  const header = e.target.closest(".cell.head[data-c]");
  const cell = e.target.closest(".cell[data-r][data-c]");
  const col = header ? +header.dataset.c : cell ? +cell.dataset.c : -1;
  if (col < 0) return;
  const rect = selected && bounds();
  const inSelection =
    rect &&
    col >= rect.left &&
    col <= rect.right &&
    (header || (+cell.dataset.r >= rect.top && +cell.dataset.r <= rect.bottom));
  if (editor) return;
  if (cell && !header && !inSelection) {
    selected = { r: +cell.dataset.r, i: col };
    paintSelection();
  }
  $("cellOptions").hidden =
    !!header || cell.hasAttribute("data-total") || !config.edit;
  $("cellOptions").onclick = () => {
    closeColumnMenu();
    openCellSettings(+cell.dataset.r, col);
  };
  $("columnDefault").hidden = !header || !config.edit || col === 4 || col === 5;
  $("columnDefault").onclick = () => {
    closeColumnMenu();
    openColumnDefault(col);
  };
  const htmlButton = $("columnHtml");
  htmlButton.hidden = !header;
  if (header) {
    const format = JSON.parse(model.column_format(col));
    const byType = model.column_type(col) === "html";
    const enabled = format.html ?? byType;
    htmlButton.textContent = enabled
      ? "この列のHTML表示を解除"
      : "この列をHTMLで表示";
    htmlButton.onclick = () => {
      closeColumnMenu();
      // Restore type-based rendering when the column override is cleared.
      if (!enabled === byType) delete format.html;
      else format.html = !enabled;
      if (model.configure_column(col, JSON.stringify({ format }))) {
        draw();
      } else {
        showError("列の表示書式を変更できませんでした。");
      }
      grid.focus({ preventScroll: true });
    };
  }
  $("columnLock").hidden = !header || !config.edit;
  const locked = model.column_readonly(col);
  $("columnLock").textContent = locked
    ? "この列の読み取り専用を解除"
    : "この列を読み取り専用にする";
  $("columnLock").onclick = () => {
    closeColumnMenu();
    captureView();
    model.set_column_readonly(col, !locked);
    draw();
    grid.focus({ preventScroll: true });
  };
  e.preventDefault();
  menuRange = inSelection ? rect : { left: col, right: col };
  const widths = model
    .column_widths()
    .subarray(menuRange.left, menuRange.right + 1);
  const visible = widths.reduce((n, width) => n + (width > 0), 0);
  const hidden = widths.length - visible;
  $("hideColumn").hidden = !visible;
  $("hideColumn").textContent =
    visible > 1 ? visible + " 列を非表示" : "この列を非表示";
  $("showColumns").hidden = !hidden;
  $("showColumns").textContent =
    hidden > 1 ? hidden + " 列を再表示" : "非表示の列を再表示";
  if ($("hideColumn").hidden && $("showColumns").hidden) {
    closeColumnMenu();
    return;
  }
  showContextMenu(columnMenu, e);
}
function showContextMenu(menu, e) {
  menu.hidden = false;
  menu.style.left =
    Math.max(8, Math.min(e.clientX, innerWidth - menu.offsetWidth - 8)) + "px";
  menu.style.top =
    Math.max(8, Math.min(e.clientY, innerHeight - menu.offsetHeight - 8)) +
    "px";
}
grid.addEventListener("contextmenu", openColumnMenu);
document.addEventListener("pointerdown", (e) => {
  if (!columnMenu.contains(e.target)) closeColumnMenu();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") closeColumnMenu();
});
function changeColumnVisibility(show) {
  const { left, right } = menuRange;
  const widths = model.column_widths().slice(left, right + 1);
  for (let i = 0; i < widths.length; i++) {
    const col = left + i;
    if (show && widths[i] === 0) {
      widths[i] = hiddenColumnWidths.get(col) ?? defaultWidth(col, config.font);
    } else if (!show && widths[i] > 0) {
      hiddenColumnWidths.set(col, widths[i]);
      widths[i] = 0;
    }
  }
  captureView();
  model.set_column_widths(left, widths);
  draw();
  closeColumnMenu();
}
$("hideColumn").onclick = () => changeColumnVisibility(false);
$("showColumns").onclick = () => changeColumnVisibility(true);
