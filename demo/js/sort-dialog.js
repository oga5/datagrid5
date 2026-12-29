"use strict";
function updateSortButton() {
  const button = $("multiSort");
  button.disabled = !config.sorting;
  const count = button.querySelector("b");
  count.hidden = !sortKeys.length;
  count.textContent = sortKeys.length;
  const summary = sortKeys
    .map((key) => titles[Math.abs(key) - 1] + (key > 0 ? " ↑" : " ↓"))
    .join(" → ");
  button.title = summary ? "複数列ソート　" + summary : "複数列ソート";
  button.setAttribute("aria-label", button.title);
}

(() => {
  const modal = $("sortDialog"),
    list = $("sortLevels");
  let draft = [];
  function render(focusIndex) {
    list.replaceChildren();
    if (!draft.length) list.textContent = "適用すると元の行順に戻ります。";
    const used = new Set(draft.map(Math.abs));
    draft.forEach((key, index) => {
      const row = $("sortLevel").content.firstElementChild.cloneNode(true);
      const [column, direction] = row.querySelectorAll("select");
      const [up, down, remove] = row.querySelectorAll("button");
      row.querySelector("strong").textContent = index + 1;
      for (let i = 1; i <= config.cols; i++) {
        const option = new Option(
          i === 6 ? "売上推移（年間売上）" : titles[i - 1],
          i,
        );
        option.disabled = used.has(i) && i !== Math.abs(key);
        column.add(option);
      }
      if (Math.abs(key) > config.cols)
        column.add(
          new Option(titles[Math.abs(key) - 1] + "（非表示）", Math.abs(key)),
        );
      column.value = Math.abs(key);
      direction.value = Math.sign(key);
      column.onchange = () => {
        draft[index] = Number(column.value) * Number(direction.value);
        render(index);
      };
      direction.onchange = () => {
        draft[index] = Number(column.value) * Number(direction.value);
      };
      function move(to) {
        [draft[index], draft[to]] = [draft[to], draft[index]];
        render(to);
      }
      up.disabled = index === 0;
      down.disabled = index === draft.length - 1;
      up.onclick = () => move(index - 1);
      down.onclick = () => move(index + 1);
      remove.onclick = () => {
        draft.splice(index, 1);
        render(Math.min(index, draft.length - 1));
      };
      list.append(row);
    });
    const next =
      titles.slice(0, config.cols).findIndex((_, i) => !used.has(i + 1)) + 1;
    $("addLevel").disabled = !next;
    $("addLevel").onclick = () => {
      draft.push(next);
      render(draft.length - 1);
    };
    $("clearLevels").disabled = !draft.length;
    if (focusIndex !== undefined)
      list.children[focusIndex]?.querySelector("select").focus();
  }
  $("multiSort").onclick = () => {
    draft = sortKeys.length ? [...sortKeys] : [2, -4];
    render();
    modal.showModal();
    list.querySelector("select").focus();
  };
  $("clearLevels").onclick = () => {
    draft = [];
    render();
  };
  $("sortClose").onclick = $("sortCancel").onclick = () => modal.close();
  $("sortApply").onclick = () => {
    captureView();
    if (!model.set_sort_keys(Int32Array.from(draft))) return;
    modal.close();
    filter();
    grid.focus({ preventScroll: true });
  };
})();
