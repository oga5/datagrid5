"use strict";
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
      captureView();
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
