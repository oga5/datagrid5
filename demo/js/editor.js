"use strict";
function insertNewline(input) {
  input.setRangeText("\n", input.selectionStart, input.selectionEnd, "end");
  input.dispatchEvent(new Event("input", { bubbles: true }));
  const line = input.value.slice(0, input.selectionStart).split("\n").length;
  const y = line * parseFloat(getComputedStyle(input).lineHeight);
  input.scrollTop = Math.min(
    y,
    Math.max(input.scrollTop, y - input.clientHeight + 8),
  );
}
function beginEdit() {
  if (!selected || selected.r >= order.length || !config.edit || editor) return;
  const { r, i } = selected,
    row = order[r],
    el = space.querySelector(".selected");
  if (
    !el ||
    el.getAttribute("aria-readonly") === "true" ||
    !model.can_edit(row, i)
  )
    return;
  cancelAnimationFrame(frame);
  $("cellError").hidden = true;
  const type = model.cell_type(row, i);
  const multiline = type === "multiline" || type === "html";
  let input;
  if (type === "enum") {
    let values;
    try {
      values = model.cell_choices(row, i);
    } catch {
      showError("「" + titles[i] + "」の候補を取得できませんでした。");
      return;
    }
    const current = model.value(row, i);
    if (config["choices" + i]) {
      editor = choiceDialog(values, current, titles[i], (value) => {
        editor = null;
        if (value !== null && value !== current) {
          captureView();
          if (model.edit(row, i, value)) filter(false);
          else reportCellError(r, i, "入力");
        }
        grid.focus({ preventScroll: true });
      });
      return;
    }
    input = choiceCombo(values, current, titles[i]);
  } else if (multiline) {
    input = document.createElement("textarea");
    input.wrap = "off";
    input.title = "Alt＋Enter で改行、Enter で確定";
    input.oninput = () => {
      input.style.height =
        Math.max(rowHeight(r), heightForLines(input.value.split("\n").length)) +
        "px";
    };
  } else input = document.createElement("input");
  // Native date inputs localize separators even when their value is ISO.
  if (type === "date") {
    input.placeholder = datePattern(row, i);
  } else if (type === "time" || type === "datetime") {
    input.type = type === "datetime" ? "datetime-local" : type;
    input.step = "1";
  }
  editor = input;
  const original =
    type === "date" ? model.display_value(row, i) : model.value(row, i);
  input.value = original;
  input.setAttribute("aria-label", titles[i]);
  let cancelled = false;
  input.onkeydown = (e) => {
    e.stopPropagation();
    if (!e.isComposing && (e.key === "Escape" || e.key === "Enter")) {
      e.preventDefault();
      if (multiline && e.altKey && e.key === "Enter")
        return insertNewline(input);
      cancelled = e.key === "Escape";
      input.blur();
      grid.focus();
    }
  };
  input.onblur = () => {
    editor = null;
    if (!cancelled && input.value !== original) {
      captureView();
      if (!input.validity.valid || !model.edit(row, i, input.value)) {
        selected = { r, i };
        reportCellError(r, i, "入力");
      } else {
        selected = { r, i };
        filter(false);
        return;
      }
    }
    queue();
  };
  el.replaceChildren(input);
  if (type === "date") addDatePicker(el, input);
  input.focus();
  if (input.type === "text" || multiline) input.select();
}

function addDatePicker(cell, input) {
  const picker = document.createElement("input");
  picker.type = "date";
  if (!picker.showPicker || picker.type !== "date") return;
  picker.tabIndex = -1;
  picker.setAttribute("aria-hidden", "true");
  picker.className = "date-picker";
  picker.oninput = () => {
    const [year, month, day] = picker.value.split("-");
    input.value = picker.value
      ? input.placeholder
          .replace("YYYY", year)
          .replace("MM", month)
          .replace("DD", day)
      : "";
    input.focus();
  };
  const button = document.createElement("button");
  button.type = "button";
  button.title = "カレンダーを開く (Alt+↓)";
  button.setAttribute("aria-label", "カレンダーを開く");
  button.className = "date-trigger";
  button.innerHTML =
    '<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" aria-hidden="true"><rect x="2" y="3" width="12" height="11" rx="2"/><path d="M5 1v4m6-4v4M2 7h12"/></svg>';
  button.tabIndex = -1;
  button.onmousedown = (e) => e.preventDefault();
  button.onclick = () => {
    picker.value = input.value.replace(
      /^(\d{4})([-/.]?)(\d{2})\2(\d{2})$/,
      "$1-$3-$4",
    );
    picker.showPicker();
  };
  input.addEventListener("keydown", (e) => {
    if (e.altKey && e.key === "ArrowDown") {
      e.preventDefault();
      button.click();
    }
  });
  cell.append(picker, button);
}
