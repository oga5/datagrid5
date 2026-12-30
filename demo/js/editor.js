"use strict";
function beginEdit() {
  if (!selected || !config.edit || editor) return;
  const { r, i } = selected,
    row = order[r],
    el = space.querySelector(".selected");
  if (!el || i === 4 || i === 5) return;
  cancelAnimationFrame(frame);
  const type = model.column_type(i);
  const input = document.createElement(type === "enum" ? "select" : "input");
  if (type === "enum") {
    for (const choice of ["", ...JSON.parse(model.column_choices(i))])
      input.add(new Option(choice, choice));
  } else if (["time", "date", "datetime"].includes(type)) {
    input.type = type === "datetime" ? "datetime-local" : type;
    input.step = "1";
  }
  $("cellError").hidden = true;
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
        reportCellError(r, i, "入力");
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
  if (input.type === "text") input.select();
}
