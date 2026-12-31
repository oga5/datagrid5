// Shared with the standalone playground by build_playground.sh.
function configureGridColumn(grid, col, options) {
  const { choices, choiceEditor = "combo" } = options;
  if (!["combo", "dialog"].includes(choiceEditor))
    throw new TypeError("Unknown choiceEditor");
  const dynamic = typeof choices === "function";
  function validate(values) {
    if (
      !Array.isArray(values) ||
      !values.every((v) => typeof v === "string" && v.length > 0)
    )
      throw new TypeError("choices must return an array of non-empty strings");
    return [...new Set(values)];
  }
  const schema = { ...options };
  if (choices !== undefined) {
    schema.data_type ??= "enum";
    if (schema.data_type !== "enum")
      throw new TypeError("choices requires an enum column");
    schema.choices = dynamic ? [] : validate(choices);
    // Install the provider before assigning its default.
    if (dynamic) delete schema.default_value;
  }
  if (!grid.configure_column(col, JSON.stringify(schema)))
    throw new TypeError("Invalid column " + col);
  if (
    dynamic &&
    !grid.set_choice_provider(col, (row, col, rowId) =>
      validate(choices({ row, col, rowId })),
    )
  )
    throw new TypeError("Invalid choice provider");
  if (
    dynamic &&
    options.default_value !== undefined &&
    !grid.configure_column(col, JSON.stringify({ default_value: options.default_value }))
  )
    throw new TypeError("Invalid default for column " + col);
}

function choiceCombo(values, current, title) {
  const select = document.createElement("select");
  select.setAttribute("aria-label", title);
  select.add(new Option("", ""));
  for (const value of values) select.add(new Option(value, value));
  // Keep an obsolete value visible until the user explicitly replaces it.
  if (current && !values.includes(current)) {
    const previous = new Option(current, current);
    previous.disabled = true;
    select.add(previous);
  }
  select.value = current;
  return select;
}

function choiceDialog(values, current, title, finish) {
  const dialog = document.createElement("dialog");
  dialog.className = "dg-choices";
  dialog.setAttribute("aria-label", title + "を選択");
  dialog.innerHTML = `<style>
 .dg-choices{box-sizing:border-box;width:min(440px,94vw);max-height:94dvh;overflow:auto;padding:20px;background:white;color:#17243b;border:1px solid #d7deea;border-radius:14px;box-shadow:0 18px 60px #14204735;font:14px system-ui,sans-serif}
 .dg-choices::backdrop{background:#101c3859}
 .dg-choices header,.dg-choices footer{display:flex;align-items:center;gap:8px;height:auto;padding:0;background:white;border:0}
 .dg-choices header{justify-content:space-between;margin-bottom:14px;font-size:17px}
 .dg-choices output{color:#536583;font-size:13px}
 .dg-choices input,.dg-choices select{display:block;width:100%;box-sizing:border-box;padding:9px;border:1px solid #ccd6e7;border-radius:7px;background:white;color:inherit;font:inherit}
 .dg-choices select{margin:10px 0 18px;height:clamp(92px,39dvh,315px);padding:4px}
 .dg-choices option{padding:8px;border-radius:5px}
 .dg-choices option:checked{background:#e3edff;color:#1447ac}
 .dg-choices footer{justify-content:flex-end}
 .dg-choices button{border-radius:7px;padding:8px 13px;font:inherit;border:1px solid #ccd6e7;background:white;color:inherit;cursor:pointer}
 .dg-choices button:first-child{margin-right:auto}
 .dg-choices button:last-child{background:#235cd6;color:white;border-color:transparent}
 .dg-choices button:disabled{opacity:.45;cursor:default}
 </style>
 <header><strong></strong><output aria-live="polite"></output></header>
 <input type="search" placeholder="候補を検索" aria-label="候補を検索" autofocus>
 <select size="9" aria-label="候補一覧"></select>
 <footer><button type="button">クリア</button><button type="button">キャンセル</button><button type="button">決定</button></footer>`;
  dialog.querySelector("strong").textContent = title + "を選択";
  const count = dialog.querySelector("output"),
    search = dialog.querySelector("input"),
    list = dialog.querySelector("select");
  const [clear, cancel, ok] = dialog.querySelectorAll("button");
  const normalize = (s) => s.normalize("NFKC").toLocaleLowerCase();
  const keys = values.map(normalize);
  function update() {
    const query = normalize(search.value.trim());
    const matches = values.filter((v, i) => keys[i].includes(query));
    count.textContent = matches.length + " / " + values.length + " 件";
    list.replaceChildren(...matches.map((v) => new Option(v, v)));
    if (!matches.length) list.add(new Option("該当する候補がありません", ""));
    list.disabled = ok.disabled = !matches.length;
    list.value = matches.includes(current) ? current : (matches[0] ?? "");
  }
  function close(value) {
    if (!dialog.open) return;
    dialog.close();
    dialog.remove();
    finish(value);
  }
  dialog.oncancel = (e) => {
    e.preventDefault();
    close(null);
  };
  clear.onclick = () => close("");
  cancel.onclick = () => close(null);
  ok.onclick = () => close(list.value);
  list.ondblclick = () => ok.click();
  search.oninput = update;
  dialog.onkeydown = (e) => {
    e.stopPropagation();
    if (e.isComposing) return;
    if (e.key === "Enter" && (e.target === search || e.target === list)) {
      e.preventDefault();
      ok.click();
    }
    if (e.key === "ArrowDown" && e.target === search) {
      e.preventDefault();
      list.focus();
    }
    if (e.key === "Escape") {
      e.preventDefault();
      close(null);
    }
  };
  document.body.append(dialog);
  update();
  dialog.showModal();
  return dialog;
}

export { configureGridColumn, choiceCombo, choiceDialog };
