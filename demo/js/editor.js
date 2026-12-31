"use strict";
function beginEdit() {
  if (!selected || !config.edit || editor) return;
  const { r, i } = selected,
    row = order[r],
    el = space.querySelector(".selected");
  if (!el || i === 4 || i === 5) return;
  cancelAnimationFrame(frame);
  $("cellError").hidden = true;
  const type = model.column_type(i);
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
  } else input = document.createElement("input");
  if (["time", "date", "datetime"].includes(type)) {
    input.type = type === "datetime" ? "datetime-local" : type;
    input.step = "1";
  }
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
  input.focus();
  if (input.type === "text") input.select();
}
