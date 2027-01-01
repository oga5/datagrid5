// NODE_PATH pointing to Playwright's node_modules, or npm install --no-save playwright
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch({ args: ["--disable-gpu"] });
  try {
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.setDefaultTimeout(5000);
    await p.goto(
      process.env.DEMO_URL ||
        pathToFileURL(require("node:path").resolve("demo/index.html")).href,
    );
    await p.waitForSelector('#ready:text("WASM Ready")');
    const stats = await p.evaluate(() => {
      const grid = document.querySelector("#scroll");
      const rows = document.querySelector(".body-rows");
      const observer = new MutationObserver(() => {});
      observer.observe(rows, { childList: true });
      const start = performance.now();
      for (let n = 1; n <= 100; n++) {
        grid.scrollTop = n * 40;
        grid.dispatchEvent(new Event("scroll"));
        void rows.offsetHeight;
      }
      const ms = performance.now() - start;
      const added = observer
        .takeRecords()
        .reduce((sum, r) => sum + r.addedNodes.length, 0);
      observer.disconnect();
      grid.scrollTop = 0;
      grid.dispatchEvent(new Event("scroll"));
      return { ms, added };
    });
    console.log("100 vertical steps", stats);
    assert.ok(stats.added < 200);
    const cell = (r, c) => p.locator(`.cell[data-r="${r}"][data-c="${c}"]`);
    const paste = (text) =>
      p.evaluate((text) => {
        const data = new DataTransfer();
        data.setData("text/plain", text);
        document.querySelector("#scroll").dispatchEvent(
          new ClipboardEvent("paste", {
            clipboardData: data,
            cancelable: true,
            bubbles: true,
          }),
        );
      }, text);
    const value = (r, c) => p.evaluate(([r, c]) => model.value(r, c), [r, c]);
    await cell(0, 0).click();
    const next = await value(1, 0);
    await paste('"first\r\nsecond"\r\n');
    assert.equal(await value(0, 0), "first\r\nsecond");
    assert.equal(await value(1, 0), next);
    await paste('"invalid');
    assert.equal(await value(0, 0), "first\r\nsecond");
    await p.click("#monthly");
    await cell(0, 8).click();
    const annual = Number(await value(0, 5)),
      original = Number(await value(0, 8));
    await paste("123");
    assert.equal(await value(0, 3), "123");
    assert.equal(Number(await value(0, 5)), annual - original + 123);
    await p.keyboard.press("PageDown");
    const target = Number(await p.locator(".selected").getAttribute("data-r"));
    assert.ok(target > 0);
    await paste("999");
    assert.equal(await value(0, 8), "123");
    assert.equal(await value(target, 8), "999");
    await p.keyboard.press("Control+End");
    assert.equal(await p.locator(".selected").getAttribute("data-r"), "10000");
    await p.keyboard.press("ArrowUp");
    assert.equal(await p.locator(".selected").getAttribute("data-r"), "9999");
    const last = await value(9999, 109);
    await paste("10\t11");
    assert.equal(await value(9999, 109), last);
    await p.keyboard.press("Control+Home");
    assert.equal(await p.locator(".selected").getAttribute("data-r"), "0");
    await p.keyboard.press("Shift+PageDown");
    await paste("範囲");
    assert.equal(await value(target, 0), "範囲");
    await p.keyboard.press("Control+z");
    assert.equal(await value(1, 0), next);
    console.log("clipboard, summaries, navigation and undo OK");
    await p.click("#reset");
    async function drag(r, c, y, x) {
      const a = await cell(r, c).boundingBox(),
        z = await cell(y, x).boundingBox();
      await p.mouse.move(a.x + 24, a.y + 16);
      await p.mouse.down();
      await p.mouse.move(z.x + 24, z.y + 16, { steps: 5 });
      await p.mouse.up();
    }
    const display = (r, c) => cell(r, c).innerText();
    const key = async (k) => {
      await p.keyboard.press("Control+" + k);
      await p.waitForTimeout(120);
    };
    await drag(1, 1, 0, 0);
    assert.equal(await p.locator('.cell[aria-selected="true"]').count(), 4);
    const boxes = await p.locator(".selection-box:visible").all();
    assert.equal(boxes.length, 2);
    const start = await cell(0, 0).boundingBox();
    const pinned = await p
      .locator(".fixed-layer .selection-box:visible")
      .boundingBox();
    assert.equal(pinned.x, start.x);
    assert.equal(pinned.y, start.y);
    assert.equal(pinned.height, start.height * 2);
    const old = await display(4, 0);
    await key("c");
    await cell(4, 0).click();
    await key("v");
    for (let r = 0; r < 2; r++)
      for (let c = 0; c < 2; c++)
        assert.equal(await display(r + 4, c), await display(r, c));
    await key("z");
    assert.equal(await display(4, 0), old);
    await cell(0, 0).click();
    await key("c");
    await drag(2, 0, 5, 1);
    await key("v");
    for (let r = 2; r < 6; r++)
      for (let c = 0; c < 2; c++)
        assert.equal(await display(r, c), await display(0, 0));
    await cell(1, 0).dblclick();
    assert.equal(await p.locator(".cell input").count(), 1);
    await p.keyboard.press("Escape");
    async function resize(i, delta) {
      const h = cell(-1, i);
      const a = await h.boundingBox();
      await p.mouse.move(a.x + a.width - 2, a.y + 14);
      await p.mouse.down();
      await p.mouse.move(a.x + a.width - 2 + delta, a.y + 14, { steps: 6 });
      assert.equal((await h.boundingBox()).width, a.width);
      assert.equal(await p.locator(".resize-guide").count(), 1);
      await p.mouse.up();
      await p.waitForTimeout(180);
      assert.equal((await h.boundingBox()).width, a.width + delta);
      assert.equal((await cell(0, i).boundingBox()).width, a.width + delta);
      assert.equal(await p.locator(".head.sorted").count(), 0);
    }
    await resize(0, 50);
    await p.click("#monthly");
    await resize(8, -30);
    assert.equal(
      (await p.locator(".quarter").first().boundingBox()).width,
      378,
    );
    await p.click("#reset");
    await p.waitForTimeout(150);
    assert.equal((await cell(-1, 0).boundingBox()).width, 188);

    await cell(0, 0).click();
    await p.keyboard.press("Shift+End");
    const fixedX = (await cell(0, 0).boundingBox()).x;
    assert.equal(
      (await p.locator(".fixed-layer .selection-box:visible").boundingBox()).x,
      fixedX,
    );
    const headerY = (await cell(-1, 0).boundingBox()).y;
    for (const key of ["PageDown", "PageUp"]) {
      for (let i = 0; i < 12; i++) {
        await p.keyboard.press("Shift+" + key);
        assert.equal((await cell(-1, 0).boundingBox()).y, headerY);
        assert.equal(
          (await p.locator(".company").first().boundingBox()).x,
          fixedX,
        );
      }
    }
    console.log("drag, clipboard, fixed panes and resize OK");
    await p.click("#reset");
    await cell(0, 0).click();
    await key("a");
    assert.match(await p.locator("#pos").innerText(), /10000 行 × 110 列/);
    await cell(2, -1).click();
    assert.match(await p.locator("#pos").innerText(), /1 行 × 110 列/);
    await cell(-1, 1).click();
    assert.match(await p.locator("#pos").innerText(), /10000 行 × 1 列/);
    await cell(-1, 2).click({ modifiers: ["Shift"] });
    assert.match(await p.locator("#pos").innerText(), /10000 行 × 2 列/);
    await cell(1, 1).click();
    const beforeCut = await value(1, 1);
    await key("x");
    assert.equal(await value(1, 1), "");
    await cell(3, 1).click();
    await key("v");
    assert.equal(await value(3, 1), beforeCut);
    await key("z");
    await key("z");
    assert.equal(await value(1, 1), beforeCut);
    await cell(2, 0).click();
    await key("c");
    await cell(4, 1).click();
    assert.equal(await p.locator(".copy-box:visible").count(), 1);
    await p.keyboard.press("Escape");
    assert.equal(await p.locator(".copy-box:visible").count(), 0);
    const headerBox = await cell(-1, 1).boundingBox();
    await p.mouse.dblclick(headerBox.x + headerBox.width - 2, headerBox.y + 12);
    assert.notEqual((await cell(-1, 1).boundingBox()).width, headerBox.width);
    await p.click("#monthly");
    await cell(0, 8).click();
    await paste("2\n4");
    await p.waitForTimeout(150);
    assert.match(
      await p.locator("#stats").innerText(),
      /件数 2.*合計 6.*平均 3/,
    );
    async function fillTo(r, c) {
      const h = await p.locator("#fill-handle").boundingBox();
      const dest = await cell(r, c).boundingBox();
      await p.mouse.move(h.x + 4, h.y + 4);
      await p.mouse.down();
      await p.mouse.move(dest.x + 25, dest.y + 15, { steps: 6 });
      await p.mouse.up();
    }
    const previous = await value(4, 8);
    await fillTo(4, 8);
    assert.equal(await value(4, 8), "10");
    await key("z");
    assert.equal(await value(4, 8), previous);
    await cell(0, 8).click();
    await paste("10\t20");
    await fillTo(0, 11);
    assert.equal(await value(0, 11), "40");
    await key("r");
    assert.equal(await value(0, 11), "10");
    await p.keyboard.press("Delete");
    assert.equal(await value(0, 11), "");
    await key("z");
    assert.equal(await value(0, 11), "10");
    await key("y");
    assert.equal(await value(0, 11), "");
    console.log("selection, cut, auto-fit, stats, fill and delete OK");
    await p.reload();
    await p.waitForSelector('#ready:text("WASM Ready")');
    assert.ok(await p.locator("#undo").isDisabled());
    const sampleOrder = () =>
      p.evaluate(() => Array.from({ length: 10000 }, (_, r) => model.id(r)));
    const originalOrder = await sampleOrder();
    await cell(0, 0).click();
    const company = await value(0, 0);
    await paste("Edited company");
    await p.click("#monthly");
    await p.evaluate(
      () => (document.querySelector("#scroll").scrollTop = 1040),
    );
    await cell(21, 8).waitFor();
    await drag(21, 8, 23, 9);
    const viewState = () =>
      p.evaluate(() => [grid.scrollTop, grid.scrollLeft, selected]);
    const originalView = await viewState();
    assert.ok(originalView[0] > 0 && originalView[1] > 0);
    assert.equal(originalView[2].endR, 23);
    await p.click("#multiSort");
    await p.locator('[title="条件を削除"]').last().click();
    await p.locator(".sort-column").first().selectOption("9");
    await p.click("#sortApply");
    const sortedOrder = await sampleOrder();
    assert.notDeepEqual(sortedOrder, originalOrder);
    assert.equal(await cell(-1, 8).getAttribute("aria-sort"), "ascending");
    await key("z");
    assert.deepEqual(await sampleOrder(), originalOrder);
    assert.deepEqual(await viewState(), originalView);
    assert.equal(await value(0, 0), "Edited company");
    assert.equal(await p.locator(".head.sorted").count(), 0);
    await key("z");
    assert.equal(await value(0, 0), company);
    await key("y");
    await key("y");
    assert.deepEqual(await sampleOrder(), sortedOrder);
    assert.equal((await viewState())[0], 0);
    await p.click("#multiSort");
    await p.locator(".sort-direction").first().selectOption("-1");
    await p.click("#sortApply");
    assert.equal(await cell(-1, 8).getAttribute("aria-sort"), "descending");
    await p.click("#multiSort");
    await p.click("#addLevel");
    await p.locator(".sort-column").last().selectOption("10");
    await p.click("#sortApply");
    assert.equal(await p.locator(".head.sorted").count(), 2);
    assert.deepEqual(await p.evaluate(() => sortKeys), [-9, 10]);
    await p.click("#undo");
    assert.deepEqual(await p.evaluate(() => sortKeys), [-9]);
    await key("z");
    assert.deepEqual(await sampleOrder(), sortedOrder);
    await key("Shift+z");
    await key("y");
    assert.deepEqual(await p.evaluate(() => sortKeys), [-9, 10]);
    await p.click("#reset");
    await drag(1, 1, 2, 2);
    const oldView = await viewState();
    await resize(0, 40);
    await cell(3, 2).click();
    await key("z");
    assert.equal((await cell(-1, 0).boundingBox()).width, 188);
    assert.deepEqual(await viewState(), oldView);
    await key("y");
    assert.equal((await cell(-1, 0).boundingBox()).width, 228);
    const edge = await cell(-1, 0).boundingBox();
    await p.mouse.dblclick(edge.x + edge.width - 2, edge.y + 10);
    const fitted = (await cell(-1, 0).boundingBox()).width;
    assert.notEqual(fitted, 228);
    await key("z");
    assert.equal((await cell(-1, 0).boundingBox()).width, 228);
    await key("y");
    assert.equal((await cell(-1, 0).boundingBox()).width, fitted);
    console.log("sort, multi-sort, selection, scroll and width history OK");
    await p.click("#reset");
    await p.click("#multiSort");
    assert.equal(await p.locator(".sort-level").count(), 2);
    await p.click("#addLevel");
    await p.locator(".sort-column").nth(2).selectOption("7");
    await p.locator(".sort-direction").nth(2).selectOption("-1");
    await p.locator('[title="優先順位を上げる"]').last().click();
    assert.equal(await p.locator(".sort-column").nth(1).inputValue(), "7");
    assert.ok(
      await p
        .locator(".sort-column")
        .first()
        .locator('option[value="7"]')
        .isDisabled(),
    );
    await p.click("#sortCancel");
    assert.deepEqual(await p.evaluate(() => sortKeys), []);
    await p.click("#multiSort");
    await p.click("#sortApply");
    assert.deepEqual(await p.evaluate(() => sortKeys), [2, -4]);
    assert.ok(
      await p.evaluate(() => {
        for (let i = 1; i < order.length; i++) {
          const prev = model.value(i - 1, 1),
            next = model.value(i, 1);
          if (
            prev > next ||
            (prev === next && +model.value(i - 1, 3) < +model.value(i, 3))
          )
            return false;
        }
        return true;
      }),
    );
    await key("z");
    assert.deepEqual(await sampleOrder(), originalOrder);
    await key("y");
    await p.click("#multiSort");
    await p.locator('[title="条件を削除"]').first().click();
    assert.equal(await p.locator(".sort-column").count(), 1);
    await p.click("#clearLevels");
    await p.click("#sortApply");
    assert.deepEqual(await sampleOrder(), originalOrder);
    await key("z");
    assert.deepEqual(await p.evaluate(() => sortKeys), [2, -4]);
    await p.setViewportSize({ width: 375, height: 760 });
    await p.click("#multiSort");
    assert.ok(
      await p
        .locator(".sort-body")
        .evaluate((el) => el.scrollWidth <= el.clientWidth),
    );
    await p.keyboard.press("Escape");
    await p.setViewportSize({ width: 1440, height: 900 });
    await p.uncheck("#sorting");
    assert.ok(await p.locator("#multiSort").isDisabled());
    console.log("multi-sort dialog OK");
    await p.click("#reset");
    await p.reload();
    await p.waitForSelector('#ready:text("WASM Ready")');
    const trigger = (i) => cell(-1, i).locator(".filter-trigger");
    const count = () => p.evaluate(() => order.length);
    assert.equal(await trigger(0).count(), 0);
    await p.check("#filters");
    await trigger(1).click();
    await p.uncheck("#filterAll");
    assert.ok(await p.locator("#filterApply").isDisabled());
    await p
      .locator("#filterValues label")
      .filter({ hasText: "IT・通信" })
      .click();
    await p.locator("#filterValues label").filter({ hasText: "製造" }).click();
    await p.click("#filterApply");
    assert.equal(await count(), 4000);
    assert.equal(await p.locator(".head.sorted").count(), 0);
    await trigger(3).click();
    await p.selectOption("#filterMode", "between");
    await p.fill("#filterFrom", "10000000");
    await p.fill("#filterTo", "15000000");
    await p.click("#filterApply");
    const subset = await count();
    assert.ok(subset > 0 && subset < 4000);
    assert.ok(
      await p.evaluate(() =>
        order.every(
          (r) =>
            ["製造", "IT・通信"].includes(model.value(r, 1)) &&
            +model.value(r, 3) >= 10000000 &&
            +model.value(r, 3) <= 15000000,
        ),
      ),
    );
    await key("z");
    assert.equal(await count(), 4000);
    await key("y");
    assert.equal(await count(), subset);
    await trigger(3).click();
    await p.click("#filterDesc");
    assert.equal(await cell(-1, 3).getAttribute("aria-sort"), "descending");
    assert.equal(await count(), subset);
    await key("z");
    await p.click("#clearFilters");
    assert.equal(await count(), 10000);
    await key("z");
    assert.equal(await count(), subset);
    await trigger(3).click();
    await p.click("#clearColumn");
    assert.equal(await count(), 4000);
    await p.click("#clearFilters");
    await cell(0, 0).click();
    await p.keyboard.press("Alt+ArrowDown");
    assert.equal(await p.locator("#filterValues label").count(), 100);
    await p.click("#filterNext");
    assert.equal(await p.locator("#filterPage").innerText(), "2 / 100");
    await p.fill("#filterSearch", "Nova Labs");
    await p.keyboard.press("Enter");
    assert.equal(await count(), 500);
    await p.uncheck("#filters");
    assert.equal(await count(), 10000);
    await key("z");
    assert.equal(await count(), 500);
    assert.ok(await p.locator("#filters").isChecked());
    await trigger(0).click();
    await p.selectOption("#filterMode", "startsWith");
    await p.fill("#filterFrom", "No match for this name");
    await p.click("#filterApply");
    assert.equal(await count(), 0);
    await key("z");
    assert.equal(await count(), 500);
    await p.setViewportSize({ width: 375, height: 740 });
    await trigger(0).click();
    const filterBox = await p.locator("#filterMenu").boundingBox();
    assert.ok(filterBox.x >= 0 && filterBox.x + filterBox.width <= 375);
    await p.click("#filterCancel");
    console.log("column filters, value search, combined criteria and undo OK");
    await p.setViewportSize({ width: 1440, height: 900 });
    await p.reload();
    await p.waitForSelector('#ready:text("WASM Ready")');
    await p.evaluate(() => {
      grid.scrollLeft = view.columns[100].left - view.columns[view.fixed].left;
      draw(true);
    });
    await cell(0, 100).click();
    await paste("2\t12.50\n3\t5.60");
    assert.equal(await display(0, 102), "¥25.00");
    await key("z");
    await paste("9\t12.50\n4\t5.601");
    assert.match(await p.innerText("#cellError"), /2行目.*単価/);
    assert.equal(await value(0, 100), "1");
    assert.equal(await value(1, 100), "2");
    assert.equal(await value(0, 101), "1250.50");
    await key("y");
    assert.equal(await value(1, 101), "5.60");
    await drag(0, 100, 1, 102);
    await paste("5");
    assert.match(await p.innerText("#cellError"), /1行目.*数式/);
    assert.equal(await value(0, 100), "2");
    await cell(0, 103).locator("input").click();
    assert.equal(await value(0, 103), "false");
    await cell(0, 104).dblclick();
    await cell(0, 104).locator("select").selectOption("保留");
    await p.keyboard.press("Enter");
    assert.equal(await value(0, 104), "保留");
    await cell(0, 105).click();
    await paste("2025-02-29");
    assert.equal(await value(0, 105), "2026-12-30");
    console.log("typed columns and atomic paste OK");
    await p.click("#reset");
    const assignee = cell(0, 6);
    await assignee.dblclick();
    const picker = p.locator(".dg-choices");
    assert.equal(await picker.locator("option").count(), 120);
    await picker.locator("input").fill("該当なし");
    assert.ok(await picker.getByText("決定").isDisabled());
    await picker.locator("input").fill("山崎 葵");
    await p.keyboard.press("Enter");
    assert.equal(await value(0, 6), "山崎 葵");
    await key("z");
    assert.equal(await value(0, 6), "佐藤 美咲");
    await assignee.click();
    await p.keyboard.press("F2");
    await picker.locator("input").fill("木村");
    await p.keyboard.press("Escape");
    assert.equal(await value(0, 6), "佐藤 美咲");
    await paste("山崎 葵\n不正な担当者");
    assert.equal(await value(0, 6), "佐藤 美咲");
    assert.match(await p.innerText("#cellError"), /2行目.*担当者/);
    await p.selectOption("#choices6", "0");
    await p.selectOption("#choices2", "1");
    await assignee.dblclick();
    assert.equal(await assignee.locator("option").count(), 121);
    await p.keyboard.press("Escape");
    await cell(0, 2).dblclick();
    assert.equal(await picker.locator("option").count(), 4);
    await picker.getByText("キャンセル").click();
    console.log("searchable dialog, cancel, undo and per-column modes OK");
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
