# Sheetflow Playground

This directory is a standalone static site and a Cloudflare Workers Static Assets project.

## Local preview

Open `index.html` directly, or serve this directory with any static file server.

## Deploy to Cloudflare Workers

Install Wrangler and authenticate once:

```sh
npm install --global wrangler
wrangler login
```

Deploy this directory:

```sh
cd demo
wrangler deploy
```

The Worker is named `sheetflow-playground` and uses the `*.workers.dev` hostname. Wrangler deploys only this directory's static assets. `README.md`, `wrangler.jsonc`, and `.assetsignore` are excluded from public assets.

After changing the Rust playground adapter, regenerate `engine.js` from the repository root with `./build_playground.sh`.

## Structure and tests

The ordered scripts in `js/` keep local file previews working without a bundler. The sample generator and settings are separate from rendering, selection, editing, keyboard, clipboard and column resizing. The last script, `app.js`, initializes WASM and loads the sample.

Both WASM adapters expose `copy_range(rows, col, width)`, `range_stats(rows, col, width)`, `column_widths()` and `set_column_width(col, width)`. Pass a Uint32Array of row indices in display order. Statistics return nonempty count, numeric count, sum and numeric average.

From the repository root run `cargo test --features playground` and, with Playwright and Chromium installed, `node tests/playground.cjs`. Set DEMO_URL to test a deployed site.

## Spreadsheet controls

Click a row number or Shift-click a column heading to select it. Double-click a column separator to fit the current filtered data. Drag the lower-right handle vertically or horizontally to repeat a selection or extend an arithmetic progression of numeric cells. Text, including numeric-looking identifiers, repeats. Ctrl/Cmd+D and Ctrl/Cmd+R copy the top row or left column through the selection. Ctrl/Cmd+A, X, C, V, Z, Y and Delete work while the grid has focus. Escape dismisses the dashed copy outline. The footer counts nonempty cells and sums and averages numeric cells only.

The shared `fill_text(rows, col, width, vertical, steps)` method generates TSV for the adjacent destination. Negative steps extend upward or leftward. Apply the result with the normal paste API to preserve validation and undo.

## Sort and resize history

Click a heading to sort. Ctrl/Cmd-click headings to add keys in priority order, reverse a key, or remove it. Shift-click still selects a column. Undo (Ctrl/Cmd+Z) and redo (Ctrl/Cmd+Y or Ctrl/Cmd+Shift+Z) replay edits, sorts and column resizes in order. A drag or an auto-fit counts as one action. The settings reset discards layout history and the redo stack while keeping earlier cell edits. Search and parameter changes are outside history.

Run `node tests/canvas-history.cjs` to exercise the Canvas wrapper with the embedded WASM build.

Before deploying JavaScript or CSS changes, run `bash version_playground.sh` from the repository root. It updates per-file cache keys in the static HTML. The WASM build also runs this step.

The toolbar's 複数列ソート dialog edits a draft list of columns, directions and priorities. If no sort is active, the draft suggests industry ascending and monthly sales descending. Apply commits all levels together. Clear all and apply to restore the original order. Cancel or Escape discards the draft.

## Column filters

Enable フィルター in the 操作 settings. Open a header dropdown or press Alt+Down in a selected cell. Choose values (including blanks), search across all pages, or use a text or numeric condition. Searching selects the matching candidates. The list shows up to 100 values per page. A column matches any checked value, and rows must match every filtered column. Candidate lists respect the company search and filters on other columns.

The active filter bar shows the row count and opens each applied condition. Clear one column, clear all, or switch filtering off. Each change uses the same undo and redo history as sorting, column resizing and editing. Switching off clears the conditions, and Undo restores them. CSV export and range operations use the filtered rows.

## Typed columns and paste validation

The default view is 110 columns by 10,000 rows, including ten typed sample columns at the far right. Double-click to edit a value. The checkbox updates on click. The sample amount uses `=@CW*@CX` to multiply quantity and unit price on the same row.

Configure empty columns before loading data with `configure_column(index, JSON.stringify(options))`. The method returns false for an invalid configuration. Display formats can also be changed on populated columns.

| data_type | Accepted values |
| --- | --- |
| text | Any text |
| number | Finite floating-point number |
| integer | Signed 64-bit integer |
| decimal | Fixed-point decimal with at most `scale` fractional digits (default 2) |
| date | Valid YYYY-MM-DD |
| time | HH:MM or HH:MM:SS |
| datetime | Date and time separated by T or a space |
| boolean | true, false, 1, 0 |
| enum | Exact entry in the `choices` array |
| formula | Leading =, arithmetic (+ - * /), parentheses, decimal literals, numeric column references |

Formula references use grid coordinates such as A1 before filtering, or @A for the current row. References to other formulas and spreadsheet functions are unsupported. Syntax and reference types are checked before paste. Evaluation errors such as division by zero display #ERROR!.

For example, `{"data_type":"decimal","scale":2,"format":{"currency":"¥","grouping":true,"decimals":2}}` displays 1250.5 as ¥1,250.50. The format option `percent` multiplies by 100 for display. Copy uses the underlying value or formula without display symbols. Empty fields clear cells.

Both paste APIs validate every destination before writing, including when filling a selection from one value. Invalid input leaves the grid and history unchanged. The playground identifies the first invalid cell in view order. Valid pasted values in the computed change and trend columns are ignored and the grid derives those values from monthly sales. A successful paste with changes is one undo step.

## Choice editors

In the settings panel, 選択肢の表示 switches each enum column independently between コンボボックス and ダイアログ. Double-click the cell or press F2. The 担当者 example generates 120 names through a JavaScript callback. Type a partial name, then choose a result and press Enter. Escape cancels. ステータス and 区分 use fixed arrays.

See [wrapper options](../www/README.md#choice-columns) for column configuration. In the standalone demo, `app.js` sets up the choices and the form controls the editor mode. Edit the shared helper in `www/choices.js` and run `bash build_playground.sh` to refresh its standalone copy.

## Bottom rows and totals

The 下側の固定行 control counts the total row. Set `fixedBottom` to 0 for an unpinned total at the end of the table, 1 (default) to pin only the total, or 2 to pin the last matching data row above the total. The viewport limits the number of pinned rows so a data row can still scroll.

The read-only total is outside the data model and sort keys. Select individual total cells or click Σ for the entire total row. Copy exports numeric totals without currency or grouping. Column-header selection and Ctrl+A keep their data-only scope. Its count and sums include all matching records after filters and search, including pinned data rows once. It aggregates monthly and annual sales, quantity, unit price and calculated amount. Rates are left blank. Sums are computed on demand for visible columns and reused during scrolling. Edits, undo and redo refresh them.

## Row operations

Right-click a row number to insert above or delete. Shift-click row numbers to select several rows. The Σ header lets you append a row even after deleting the last record. With a filter active, operations use the matching rows only. A newly inserted blank row can be hidden by the current filter.

初期行の削除 defaults to 削除予約 (`rowDeletion: "pending"`). Gray rows remain in the grid, totals and CSV until explicitly removed. Use the row menu to cancel pending deletion. 即時削除 (`"immediate"`) removes the selected rows immediately. Rows added since initialization have a green marker and are always removed immediately. A mixed batch records one history entry, subject to the grid's undo memory budget.
