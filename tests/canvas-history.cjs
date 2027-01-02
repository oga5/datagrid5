const { chromium } = require("playwright");
const fs = require("node:fs"),
  assert = require("node:assert/strict");
(async () => {
  const b = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
  try {
    const p = await b.newPage();
    p.on("pageerror", (e) => console.log(e.message));
    await p.goto(
      require("node:url").pathToFileURL(process.cwd() + "/demo/style.css").href,
    );
    await p.setContent(
      '<div id="test" style="width:600px;height:350px"></div>',
    );
    await p.addScriptTag({ path: "demo/engine.js" });
    await p.evaluate(
      async (source) => {
        const url = URL.createObjectURL(
          new Blob([source], { type: "text/javascript" }),
        );
        window.DataGridWrapper = (await import(url)).DataGridWrapper;
        URL.revokeObjectURL(url);
      },
      fs
        .readFileSync("www/datagrid5-wrapper.js", "utf8")
        .replace("'./cell-content.js'", JSON.stringify("data:text/javascript;base64," + fs.readFileSync("www/cell-content.js").toString("base64")))
        .replace(
          "'./choices.js'",
          JSON.stringify(
            "data:text/javascript;base64," +
              fs.readFileSync("www/choices.js").toString("base64"),
          ),
        ),
    );
    await p.evaluate(async () => {
      await wasm_bindgen({ module_or_path: engineBytes });
      window.wrapper = new DataGridWrapper("test", wasm_bindgen, {
        rows: 150,
        cols: 20,
        columns: [
          null,
          { choices: ["A", "B"], choiceEditor: "combo", default_value: "A" },
          {
            choices: ({ row }) => ["shared", window.extra || "option-" + row],
            choiceEditor: "dialog",
            default_value: "shared",
          },
        ],
      });
      window.g = wrapper.grid;
      g.set_cell_value(0, 0, "Z");
      for (const method of ["import_worker_result", "load_data_json"]) {
        for (const row of [undefined, -1, "0", 999999, 4294967296]) {
          let rejected = false;
          try {
            g[method](JSON.stringify([{row:0,col:0,value:"changed"},{row,col:0,value:"bad"}]));
          } catch { rejected = true; }
          if (!rejected || g.get_cell_value(0,0)!=="Z") throw Error(method);
        }
      }
      g.resize(600,350);
      const html = '<a href="https://example.org/">column</a>';
      g.set_cell_value(0,0,html);
      g.configure_column(0,JSON.stringify({format:{html:true}}));
      wrapper.renderNow();
      if (g.cell_type(0,0) !== "text" || wrapper.htmlLayer.querySelector("a")?.textContent !== "column") throw Error("Column HTML");
      g.configure_column(0,JSON.stringify({format:{}}));
      wrapper.renderNow();
      if (wrapper.htmlLayer.querySelector("a") || g.get_cell_value(0,0) !== html) throw Error("Clear HTML format");
      g.undo();
      g.configure_cell(0,0,JSON.stringify({data_type:"html",value:'<a href="https://example.org/">link</a>'}));
      wrapper.renderNow();
      if (wrapper.htmlLayer.querySelector("a")?.textContent !== "link") throw Error("HTML overlay");
      g.undo();
      g.set_cell_value(1, 0, "A");
      g.select_cell(2, 2);
      g.set_scroll(80, 120);
      g.sort_by_column(0, true);
      g.set_scroll(0, 0);
      wrapper.textCanvas.focus();
    });
    await p.keyboard.press("Control+z");
    const state = await p.evaluate(() => [
      g.get_undo_count(),
      g.get_cell_value(0, 0),
      g.get_selected_cells(),
      wrapper.scrollContainer.scrollTop,
    ]);
    assert.deepEqual(state, [2, "Z", "[[2,2]]", 120]);
    await p.keyboard.press("Control+Shift+z");
    assert.equal(await p.evaluate(() => g.get_undo_count()), 3);
    assert.deepEqual(
      await p.evaluate(() => {
        const widths = g.column_widths();
        g.auto_fit_all_columns();
        const steps = g.get_undo_count();
        wrapper.undo();
        return [steps, g.column_widths().every((v, i) => v === widths[i])];
      }),
      [4, true],
    );
    assert.deepEqual(
      await p.evaluate(() => {
        const counts = [];
        g.filter_column_show_non_empty(0);
        counts.push(g.get_visible_row_count());
        g.filter_column_by_text(0, "z");
        counts.push(g.get_visible_row_count());
        g.clear_column_filters();
        counts.push(g.get_visible_row_count());
        wrapper.undo();
        counts.push(g.get_visible_row_count());
        wrapper.undo();
        counts.push(g.get_visible_row_count());
        wrapper.redo();
        counts.push(g.get_visible_row_count());
        return counts;
      }),
      [2, 1, 150, 1, 2, 1],
    );
    assert.deepEqual(
      await p.evaluate(() => {
        g.clear_column_filters();
        g.configure_column(10, '{"data_type":"integer"}');
        g.configure_column(11, '{"data_type":"date"}');
        g.select_cell(0, 10);
        const before = g.get_undo_count();
        try {
          g.paste_cells("2\t2026-01-01\n3\t2026-02-29");
        } catch (err) {
          return [
            g.get_undo_count() - before,
            g.get_cell_value(0, 10),
            g.get_cell_value(0, 11),
            g.get_cell_value(1, 10),
          ];
        }
      }),
      [0, "", "", ""],
    );
    await p.evaluate(() => wrapper.startCellEdit(0, 1));
    await p.selectOption("#test select", "B");
    await p.keyboard.press("Enter");
    assert.equal(await p.evaluate(() => g.get_cell_value(0, 1)), "B");
    await p.evaluate(() => wrapper.startCellEdit(0, 2));
    await p.fill(".dg-choices input", "option-0");
    await p.keyboard.press("Enter");
    assert.equal(await p.evaluate(() => g.get_cell_value(0, 2)), "option-0");
    assert.deepEqual(
      await p.evaluate(() => {
        g.select_cell(0, 1);
        const count = g.get_undo_count();
        try {
          g.paste_cells("A\tshared\nA\toption-0");
        } catch {
          return [
            g.get_undo_count() - count,
            g.get_cell_value(0, 1),
            g.get_cell_value(0, 2),
          ];
        }
      }),
      [0, "B", "option-0"],
    );
    await p.evaluate(() => {
      window.extra = "updated";
      wrapper.startCellEdit(0, 2);
    });
    await p.fill(".dg-choices input", "updated");
    await p.keyboard.press("Enter");
    assert.equal(await p.evaluate(() => g.get_cell_value(0, 2)), "updated");
    assert.deepEqual(
      await p.evaluate(() => {
        const calls = [];
        g.set_choice_provider(2, (row, col, id) => {
          calls.push(row);
          if (row === 1) throw Error("provider unavailable");
          return ["shared"];
        });
        g.select_cell(0, 1);
        const count = g.get_undo_count();
        try {
          g.paste_cells("A\tshared\nA\tshared");
        } catch {
          return [
            calls,
            g.get_undo_count() - count,
            g.get_cell_value(0, 1),
            g.get_cell_value(0, 2),
          ];
        }
      }),
      [[0, 1], 0, "B", "updated"],
    );
    assert.deepEqual(await p.evaluate(() => {
      g.configure_column(11, '{"format":{"date":"YYYY/MM/DD"}}');
      g.set_cell_value(0, 11, "2026-10-12");
      wrapper.startCellEdit(0, 11);
      const initial = wrapper.cellEditor.value;
      wrapper.cellEditor.value = "2028/02/29";
      wrapper.endCellEdit(true);
      return [initial, g.display_value(0, 11), g.get_cell_value(0, 11)];
    }), ["2026/10/12", "2028/02/29", "2028-02-29"]);
    assert.deepEqual(await p.evaluate(() => {
      g.configure_column(12, '{"data_type":"integer","readonly":true}');
      g.set_cell_value_no_undo(0, 12, "42");
      g.set_cell_value(0, 12, "19");
      const locked = g.get_cell_value(0, 12);
      g.configure_cell(0, 12, '{"readonly":false,"data_type":"text"}');
      g.set_cell_value(0, 12, "合計");
      g.configure_cell(1, 12, '{"format":{"currency":"¥"}}');
      g.set_cell_value_no_undo(1, 12, "200");
      g.select_cell(0, 12);
      let failed = false;
      try { g.paste_cells("変更\n99"); } catch { failed = true; }
      return [locked, g.can_edit(0, 12), g.can_edit(1, 12), failed,
        g.get_cell_value(0, 12), g.display_value(1, 12)];
    }), ["42", true, false, true, "合計", "¥200"]);
    assert.deepEqual(await p.evaluate(() => {
      g.resize(600, 350);
      g.set_frozen_bottom_rows(2);
      const positions = [];
      for (const y of [0, 400, 99999]) {
        g.set_scroll(0, y);
        g.render();
        const [x, top] = g.get_cell_edit_rect(149, 0);
        positions.push([top, g.handle_double_click_at(x + 5, top + 5)]);
        g.end_edit();
      }
      return [g.get_frozen_bottom_rows(), new Set(positions.map(p => p[0])).size, ...positions.map(p => p[1])];
    }), [2, 1, "[149,0]", "[149,0]", "[149,0]"]);
    // Restore choices after the provider-failure test above.
    await p.evaluate(() => g.set_choice_provider(2, () => ["shared"]));
    const rowClick = (row, type, shiftKey=false) => p.evaluate(([row, type, shiftKey]) => {
      g.set_scroll(0,0);
      const canvas = wrapper.textCanvas;
      const rect = canvas.getBoundingClientRect();
      const y = g.get_cell_edit_rect(row,0)[1] + 10;
      canvas.dispatchEvent(new MouseEvent(type, { bubbles:true, cancelable:true,
        clientX: rect.left+5, clientY: rect.top+y, shiftKey, button:type === "contextmenu" ? 2 : 0 }));
    },[row,type,shiftKey]);
    await rowClick(1,"mousedown");
    await rowClick(2,"mousedown",true);
    await rowClick(2,"contextmenu");
    await p.getByRole("menuitem",{name:"行を挿入"}).click();
    assert.equal(await p.evaluate(()=>g.row_count()),152);
    await rowClick(0,"mousedown");
    await rowClick(2,"mousedown",true);
    await rowClick(1,"contextmenu");
    await p.getByRole("menuitem",{name:"行を削除"}).click();
    assert.deepEqual(await p.evaluate(()=>[g.row_count(),g.is_row_pending(0)]),[150,true]);
    await p.evaluate(()=>wrapper.undo());
    assert.deepEqual(await p.evaluate(()=>[g.row_count(),g.is_row_pending(0)]),[152,false]);
    await p.evaluate(() => {
      g.configure_column(3, '{"data_type":"multiline"}');
      g.set_max_row_height(48);
      wrapper.startCellEdit(0, 3);
    });
    const area = p.locator("textarea#cell-editor");
    await area.fill("first");
    await area.press("Alt+Enter");
    await area.press("Alt+Enter");
    await p.keyboard.type("third");
    await area.press("Enter");
    assert.deepEqual(
      await p.evaluate(() => [g.get_cell_value(0, 3), g.get_cell_edit_rect(0, 3)[3]]),
      ["first\n\nthird", 48],
    );
    await p.evaluate(() => wrapper.undo());
    assert.equal(await p.evaluate(() => g.get_cell_edit_rect(0, 3)[3]), 25);
    assert.deepEqual(await p.evaluate(() => {
      g.insert_row(0);
      const initial = [g.get_cell_value(0, 1), g.get_cell_value(0, 2), g.is_cell_modified(0, 2)];
      g.undo();
      const before = g.row_count();
      g.set_choice_provider(2, (row) => row === 0 ? ["shared"] : ["other"]);
      const ok = g.insert_rows(0, 2);
      return [...initial, ok, g.row_count() - before];
    }), ["A", "shared", false, false, 0]);
    console.log("Canvas history, choices, atomic paste, row menu and multiline OK");
  } finally {
    await b.close();
  }
})();
