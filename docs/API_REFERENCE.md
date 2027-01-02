# Sheetflow API reference

[日本語](API_REFERENCE.ja.md) · [README](../README.md) · [Demo](https://sheetflow-playground.oga5.workers.dev/)

Use **DataGridWrapper** for a browser grid with input handling. Call **Sheetflow** through `table.getGrid()` for data operations. **Playground** is the separate data model for the static demo.

- [DataGridWrapper](#wrapper)
- [Sheetflow · Construction and lifetime](#start)
- [Sheetflow · Column and cell settings](#schema)
- [Sheetflow · Loading and editing](#data)
- [Sheetflow · Changes and history](#changes)
- [Sheetflow · Rows and columns](#rows)
- [Sheetflow · Selection and clipboard](#range)
- [Sheetflow · Sorting and filtering](#sort)
- [Sheetflow · Search and replacement](#search)
- [Sheetflow · Layout and scrolling](#layout)
- [Sheetflow · Cell appearance](#style)
- [Sheetflow · Input and context menus](#events)
- [Sheetflow · Data exchange](#export)
- [Sheetflow · Rendering and diagnostics](#render)
- [Playground](#play)

<a id="wrapper"></a>

## DataGridWrapper

Build the web package and create a sized parent element as shown in the README. Pass the initialized module namespace to the wrapper. The wrapper creates two canvases and binds input handlers. Its canvas IDs are fixed, so use one wrapper per document.

```js
import init, * as wasm from "./pkg/sheetflow.js";
import { DataGridWrapper } from "./www/datagrid5-wrapper.js";

await init();
const table = new DataGridWrapper("grid", wasm, {
  rows: 100, cols: 5,
  columns: [
    { data_type: "text" },
    { data_type: "integer", default_value: 1 },
    { data_type: "decimal", scale: 2, format: { grouping: true, decimals: 2 } },
    { data_type: "enum", choices: ["Open", "Closed"], default_value: "Open" },
    { data_type: "multiline" }
  ]
});
const grid = table.getGrid();
grid.load_data_json(JSON.stringify([
  { row: 0, col: 0, value: "Notebook" },
  { row: 0, col: 1, value: 2 },
  { row: 0, col: 2, value: "3.50" }
]));
table.render();
```

### Options

| Option | Default | Meaning |
|---|---|---|
| `rows`, `cols` | 100, 26 | Initial dimensions |
| `columns` | — | Schema array in column order. Use `null` to skip a column. |
| `enableEditing`, `enableVirtualScroll` | `true` | Cell editor and scroll container |
| `blurBehavior`, `saveOnScroll` | `"save"`, `true` | Save or cancel on blur, save when scrolling |
| `rowDeletion` | `"pending"` | Use `"immediate"` for immediate deletion in the row menu. |
| `frozenBottomRows`, `maxRowHeight` | 0, 160 | Bottom row count and automatic height limit in pixels |
| `debug` | `false` | Diagnostic logs |

### Wrapper methods

- `getCellValue(row, col)` returns a string. `setCellValue(row, col, text)` schedules a redraw.
- `getSelectedCell()` returns `[row, col]` or `null`. `getSelectedCells()` returns an array of pairs.
- `startCellEdit(row, col, initialValue = null)` opens an editor. `endCellEdit(save = false, moveDown = false, moveRight = false, moveLeft = false)` closes it.
- `copy()`, `cut()`, `paste(tsvData)` use the selection. Omit the paste argument to read the clipboard.
- `undo()`, `redo()`, `canUndo()`, `canRedo()`, `clearUndoHistory()`, `clearRedoHistory()` manage history.
- `setScroll(x, y)` uses pixels. `getViewportInfo()` returns `[width, height, scrollY, scrollX]`.
- After direct grid calls, use `updateVirtualScrollSize()` if the content size changed with virtual scrolling enabled, then `render()` for the next frame or `renderNow()` for immediate drawing. `destroy()` removes the wrapper UI and listeners.

Listen on the container for `celleditstart`, `celleditend`, `choiceerror`, `gridcopy`, `gridcut`, `gridpaste`, `gridpasteerror`, `rowinserterror` and `gridcontextmenu`. Read `event.detail`. Calling `preventDefault()` on `gridcontextmenu` suppresses the built-in menu.

<a id="start"></a>

## Sheetflow · Construction and lifetime

The following TypeScript signatures describe the JavaScript bindings. Rows and columns are zero-based unless noted. JSON arguments and JSON results are strings. Pass typed arrays directly. The remaining examples use the `grid` and `table` above.

For direct use, supply existing canvas IDs to `new wasm.Sheetflow(...)` or use `wasm.Sheetflow.from_container("grid", JSON.stringify(options))` to create canvases inside a container. Bind input events and call `render()` yourself. Call `free()` when finished with a directly owned instance.

`from_container` accepts `rows`, `cols`, `width`, `height`, `columns`, `dense`, `readonly`, `frozen_rows`, `frozen_cols`, `frozen_bottom_rows`, `show_headers`, `show_grid_lines`, `enable_context_menu`, `enable_row_selection`, `enable_col_selection`, `alternate_row_colors`, `row_header_width` and `col_header_height`. Use `dense: false` for sparse storage.

```ts
constructor(webgl_canvas_id: string, text_canvas_id: string, rows: number, cols: number);
free(): void;
static from_container(container_id: string, options_json: string): Sheetflow;
```

<a id="schema"></a>

## Sheetflow · Column and cell settings

Set types, choices and decimal scale before loading data. Changing the type or supplying choices or scale on a populated column returns `false`. Defaults, display formats and read-only settings can change later. `configure_cell` accepts partial overrides and an optional `value`. Pass `null` for an override to inherit from the column again. Check the boolean result before continuing.

| `data_type` | Input |
|---|---|
| `html` | Text with restricted formatting, colors and HTTPS links |
| `text`, `multiline` | Plain text or text with LF line breaks |
| `integer`, `number`, `decimal` | Integer, finite floating-point number or fixed-scale decimal. Default `scale` is 2. |
| `date` | `YYYY-MM-DD`, `YYYY/MM/DD`, `YYYY.MM.DD`, `YYYYMMDD` |
| `time`, `datetime` | `09:30`, `09:30:00`, `2028-02-29T09:30:00` |
| `boolean` | `true`, `false`, `1`, `0` |
| `enum` | One of the strings in `choices` |
| `formula` | Arithmetic with numeric references, e.g. `=B1*C1` or `=@B*@C` for the current row |

```js
grid.configure_cell(0, 1, JSON.stringify({
  data_type: "html",
  value: '<span style="color:#c00">赤</span> <a href="https://example.org/">Example</a>'
}));
```

Right-click a column header in the demo to toggle HTML rendering without changing stored values or types. `column_format` returns the current format as JSON. Preserve other format properties as follows.

```js
const format = JSON.parse(grid.column_format(1));
grid.configure_column(1, JSON.stringify({ format: { ...format, html: true } }));
```

A cell format overrides the column format. Use `format: { html: false }` to disable rendering or set the cell format to `null` to inherit the column format. If the effective format omits `html`, only the `html` data type enables rendering. The demo and `DataGridWrapper` rebuild `span`, `font`, `a`, `b`, `strong`, `i`, `em` and `u` elements with text color only. Absolute HTTPS links without credentials open in a new tab. Unsupported elements and their contents are omitted. Values longer than 16,384 UTF-16 code units display as plain text. Editing, copying and API reads preserve the original HTML. Never insert the returned value directly into `innerHTML`.

Canvas-only `render()` draws the source. `render_with_html()` omits HTML text and returns JSON containing visible positions and raw values for the wrapper, or an empty string when none are visible.

```js
grid.configure_column(2, JSON.stringify({
  format: { currency: "$", grouping: true, decimals: 2 }
}));
grid.configure_cell(0, 4, JSON.stringify({
  data_type: "formula", value: "=@B*@C", readonly: true
}));
table.render();
```

`format.percent` scales by 100 for display. `format.date` selects a date pattern from the table. Dates are stored as ISO dates. A cell's `readonly` overrides the column setting. Use `can_edit` to check effective permissions. Column validation patterns use Rust regex syntax.

The wrapper accepts `choiceEditor: "combo"` or `"dialog"` and a synchronous `choices: ({row, col, rowId}) => ["A", "B"]`. The low-level provider receives three positional arguments `(row, col, rowId)`. `column_choices` returns static choices as JSON. `cell_choices` resolves overrides and callbacks and returns an array.

```ts
can_edit(row: number, col: number): boolean;
cell_choices(row: number, col: number): Array<any>;
cell_settings(row: number, col: number): string;
cell_type(row: number, col: number): string;
clear_column_validation(col: number): void;
column_choices(col: number): string;
column_default(col: number): string;
column_format(col: number): string;
column_readonly(col: number): boolean;
column_type(col: number): string;
configure_cell(row: number, col: number, json: string): boolean;
configure_column(col: number, json: string): boolean;
get_all_column_editable_status(): string;
get_column_validation(col: number): string;
has_cell_settings(row: number, col: number): boolean;
is_column_editable(col: number): boolean;
set_choice_provider(col: number, provider: Function): boolean;
set_column_editable(col: number, editable: boolean): void;
set_column_name(col: number, name: string): void;
set_column_readonly(col: number, readonly: boolean): void;
set_column_validation(col: number, pattern: string, message: string): void;
```

<a id="data"></a>

## Sheetflow · Loading and editing

Use `load_numbers(start, col, width, values)` to initialize a rectangle of `number` cells from a row-major array. Specify the starting row, starting column and column count. Invalid bounds, zero width, incomplete rows, type mismatches or nonfinite numbers return false without writing. This initializes even read-only columns and creates no undo entry.

Before writing, `load_data_json` and `import_worker_result` reject the entire batch for missing or out-of-range coordinates, missing values, arrays or object values. Limits are 128 MiB and 1,200,000 entries.

Paste limits are 32 MiB and 1,200,000 cells, including single-value fills. Demo CSV and demo/wrapper clipboard exports prefix potential spreadsheet formulas with `'`. The same grid restores the original when pasted text matches the latest copy. Low-level copy APIs return raw TSV.

`load_data_json` accepts an array of `{row, col, value}` records serialized as JSON. `set_cells_batch` takes JSON tuples `[row, col, kind, value]` with 0 for empty, 1 for text, 2 for number and 3 for boolean. Bulk operations can skip invalid entries. `is_range_loaded` checks whether any stored cell exists within the inclusive bounds.

`get_cell_value` returns raw text, including formula expressions. `display_value` returns the formatted result. `set_cell_value` validates edits and ignores rejected values. `set_cell_value_no_undo` initializes data even in read-only columns. `get_dimensions()` returns `[rows, cols]`. `get_cell_edit_rect` returns `[x, y, width, height]` in canvas pixels.

```ts
col_count(): number;
display_value(row: number, col: number): string;
end_edit(): void;
get_cell_edit_rect(row: number, col: number): Float32Array;
get_cell_value(row: number, col: number): string;
get_dimensions(): Uint32Array;
is_editing(): boolean;
is_range_loaded(start_row: number, end_row: number, start_col: number, end_col: number): boolean;
load_data_json(data_json: string): void;
load_numbers(start: number, col: number, width: number, values: Float64Array | number[]): boolean;
row_count(): number;
set_cell_value(row: number, col: number, value: string): void;
set_cell_value_no_undo(row: number, col: number, value: string): void;
set_cells_batch(cells_data_json: string): void;
start_edit(row: number, col: number): boolean;
update_cell_value(row: number, col: number, value: string): void;
```

<a id="changes"></a>

## Sheetflow · Changes and history

Loading or initializing a cell sets its baseline. Repeated edits preserve the initial value. Restoring the same typed value removes highlighting. Formatting alone leaves the cell unmodified. Pending deletion takes visual priority.

```js
table.setCellValue(0, 1, "5");
const original = grid.get_original_cell_value(0, 1);
const changes = JSON.parse(grid.get_modified_cells_json());
const pending = Array.from(grid.pending_row_ids());
```

Each change contains `row`, stable `row_id`, `col`, string fields `original_value` and `value`, and type names `original_type` and `type` (null for blanks). Change lists and counts scan the grid. After a successful save, call `clear_all_modified_flags()` to accept the current values. Handle pending deletions separately.

`undo()` and `redo()` return whether an operation was applied. History includes cell edits, row insertion and deletion, column widths, sorting and filters. `find_modified_cells()` starts a search for edits and selects the first match.

```ts
can_redo(): boolean;
can_undo(): boolean;
clear_all_modified_flags(): void;
clear_redo_history(): void;
clear_undo_history(): void;
find_modified_cells(): number;
get_modified_cell_count(): number;
get_modified_cells_json(): string;
get_original_cell_value(row: number, col: number): string;
get_redo_count(): number;
get_undo_count(): number;
is_cell_modified(row: number, col: number): boolean;
redo(): boolean;
undo(): boolean;
```

<a id="rows"></a>

## Sheetflow · Rows and columns

```js
grid.configure_column(1, JSON.stringify({ default_value: 4 }));
const inserted = grid.insert_rows(1, 2);
grid.configure_column(1, JSON.stringify({ default_value: null }));
table.updateVirtualScrollSize();
table.render();
```

Insert before `index` or append at `row_count()`. The count must be positive and at most the current row count, or one for an empty grid. `default_value` applies to each new row, including read-only columns. Existing rows stay unchanged. Null or an empty string clears a default. Omitting the property preserves it. `column_default` returns a string. Redo restores the values used at insertion.

Invalid types or static choices make configuration fail. Dynamic choices are checked for each new row before insertion. One failure makes `insert_rows` return false without adding rows.

`delete_selected_rows([0, 1], true)` marks initial rows and removes added rows immediately. Pass `false` to remove both immediately. `cancel_row_deletion` takes row indexes. `pending_row_ids` returns stable IDs. `delete_rows` takes a JSON array of indexes.

```ts
cancel_row_deletion(rows: Uint32Array | number[]): boolean;
delete_column(index: number): void;
delete_empty_rows(): number;
delete_row(index: number): void;
delete_rows(indices_json: string): void;
delete_selected_rows(rows: Uint32Array | number[], defer: boolean): boolean;
insert_column(at_index: number): void;
insert_row(at_index: number): void;
insert_rows(index: number, count: number): boolean;
is_added_row(row: number): boolean;
is_row_empty(row: number): boolean;
is_row_pending(row: number): boolean;
pending_row_ids(): Uint32Array;
```

<a id="range"></a>

## Sheetflow · Selection and clipboard

`get_selected_cell` returns a JSON pair or `undefined`. `get_selected_cells` returns a JSON array of pairs. `copy_range` takes row indexes in the desired order. `range_stats` returns `[nonempty count, numeric count, sum, mean]`. `fill_text` generates TSV without writing it.

`paste_cells` accepts tab-separated fields and newline-separated rows. Quote fields containing tabs or line breaks. One value fills a selected range. An invalid value or protected destination rejects the entire paste. Catch the thrown error when calling the low-level API.

```ts
copy_range(rows: Uint32Array | number[], col: number, width: number): string;
copy_selected_cells(): string;
cut_selected_cells(): string;
fill_text(rows: Uint32Array | number[], col: number, width: number, vertical: boolean, steps: number): string;
get_selected_cell(): string | undefined;
get_selected_cells(): string;
get_selected_row_indices(): string;
get_selection_count(): number;
is_selecting(): boolean;
paste_cells(tsv_text: string): void;
range_stats(rows: Uint32Array | number[], col: number, width: number): Float64Array;
select_all(): void;
select_cell(row: number, col: number): void;
select_col(col: number): void;
select_row(row: number): void;
```

<a id="sort"></a>

## Sheetflow · Sorting and filtering

`sort_by_column(1, true)` sorts ascending. For multiple keys, call `add_multi_column_sort` in priority order. `get_multi_column_sort_state` returns JSON pairs `[col, direction]` with 1 ascending and 0 descending. Clearing keys leaves the current order in place.

`filter_column_by_text` matches substrings. Empty text clears that column's rule. `is_row_filtered` is true for an excluded row. For external sorting, pass JSON arrays such as `"[1,2]"` and `"[true,false]"` to `prepare_sort_data`, then supply a full permutation of row indexes to `apply_sorted_indices` as JSON.

```ts
add_multi_column_sort(col: number, ascending: boolean): void;
apply_sorted_indices(indices_json: string): void;
clear_column_filter(col: number): void;
clear_column_filters(): void;
clear_multi_column_sort(): void;
filter_column_by_text(col: number, text: string): void;
filter_column_show_non_empty(col: number): void;
get_column_multi_sort_state(col: number): string;
get_column_sort_state(col: number): string;
get_multi_column_sort_state(): string;
get_visible_row_count(): number;
is_row_filtered(row: number): boolean;
prepare_sort_data(sort_columns_json: string, ascending_json: string): string;
sort_by_column(col: number, ascending: boolean): void;
toggle_column_sort(col: number): void;
toggle_multi_column_sort(col: number): void;
```

<a id="search"></a>

## Sheetflow · Search and replacement

Search methods return match counts. `get_current_search_index` is one-based and returns −1 without an active match. Use `search_next` and `search_prev` to navigate. Validate user patterns with `validate_regex_pattern`.

```ts
clear_search(): void;
get_current_search_index(): number;
get_search_result_count(): number;
is_current_search_result(row: number, col: number): boolean;
is_search_result(row: number, col: number): boolean;
replace_all(replacement: string): number;
replace_current(replacement: string): boolean;
replace_in_selection(search: string, replacement: string, case_sensitive: boolean): number;
search_next(): boolean;
search_prev(): boolean;
search_regex(pattern: string, case_sensitive: boolean): number;
search_text(query: string): number;
search_text_with_options(query: string, case_sensitive: boolean, whole_word: boolean): number;
validate_regex_pattern(pattern: string): boolean;
```

<a id="layout"></a>

## Sheetflow · Layout and scrolling

Widths and heights are pixels. A width of zero hides a column. Save its width before hiding it. `add_column_group("261Q", 1, 3, 0)` groups columns 1 through 3. Frozen counts apply to the top, bottom and left edges.

In a multiline editor, Alt+Enter inserts a line break, Enter commits and Escape cancels. The largest explicit line count in visible columns determines the automatic height. The base height is the minimum. The default cap is 160px. Only complete lines from the top are displayed. Editing and copying preserve the full text.

`get_visible_range()` returns `[firstRow, lastRow, firstCol, lastCol]`. `get_viewport_info_array()` returns JSON in the order `[width, height, scrollY, scrollX]`. `get_viewport_info()` returns descriptive text. `get_total_size()` and `get_max_scroll()` return JSON pairs.

```ts
add_column_group(label: string, start_col: number, end_col: number, level: number): void;
auto_fit_all_columns(): void;
auto_fit_column(col: number): void;
clear_column_groups(): void;
column_widths(): Float32Array;
freeze_cols(count: number): void;
freeze_rows(count: number): void;
get_frozen_bottom_rows(): number;
get_frozen_cols(): number;
get_frozen_rows(): number;
get_header_height(): number;
get_header_levels(): number;
get_max_scroll(): string;
get_total_size(): string;
get_viewport_info(): string;
get_viewport_info_array(): string;
get_visible_range(): Uint32Array;
set_all_columns_equal_width(width: number): void;
set_column_width(col: number, width: number): void;
set_frozen_bottom_rows(count: number): void;
set_frozen_cols(count: number): void;
set_frozen_rows(count: number): void;
set_header_row_height(height: number): void;
set_max_row_height(pixels: number): void;
set_scroll(x: number, y: number): void;
```

<a id="style"></a>

## Sheetflow · Cell appearance

Use numeric RGBA values such as `0xfff1b8ff`. Border sides 0, 1, 2 and 3 correspond to top, right, bottom and left.

```ts
clear_cell_bg_color(row: number, col: number): void;
clear_cell_border(row: number, col: number, side: number): void;
clear_cell_fg_color(row: number, col: number): void;
set_cell_bg_color(row: number, col: number, color: number): void;
set_cell_bg_color_no_undo(row: number, col: number, color: number): void;
set_cell_border(row: number, col: number, side: number, color: number, width: number): void;
set_cell_borders(row: number, col: number, color: number, width: number): void;
set_cell_fg_color(row: number, col: number, color: number): void;
set_cell_font_style(row: number, col: number, bold: boolean, italic: boolean): void;
set_cell_style(row: number, col: number, bg_color: number | null | undefined, fg_color: number | null | undefined, bold: boolean, italic: boolean): void;
```

<a id="events"></a>

## Sheetflow · Input and context menus

Use event objects for browser handlers and canvas-relative pixel coordinates for `_at` methods. Query `get_row_context_operations` for operation names before calling `execute_row_operation`.

```ts
check_resize_handle(x: number, y: number): string;
end_resize(): void;
execute_row_operation(operation: string, row: number): string;
get_row_context_operations(row: number): string[];
handle_context_menu(event: MouseEvent): string;
handle_double_click(event: MouseEvent): Uint32Array | undefined;
handle_double_click_at(x: number, y: number): string | undefined;
handle_keyboard(event: KeyboardEvent): boolean;
handle_keyboard_with_modifiers(event: KeyboardEvent, ctrl: boolean): boolean;
handle_keyboard_with_modifiers_key(key: string, ctrl: boolean, shift: boolean): boolean;
handle_mouse_down(event: MouseEvent): void;
handle_mouse_down_at(x: number, y: number): void;
handle_mouse_down_at_with_modifiers(x: number, y: number, shift: boolean, ctrl: boolean): void;
handle_mouse_down_with_modifiers(event: MouseEvent, shift: boolean, ctrl: boolean): void;
handle_mouse_move(event: MouseEvent): void;
handle_mouse_up(_event: MouseEvent): void;
handle_mouse_up_at(_x: number, _y: number): void;
handle_wheel(event: WheelEvent): void;
is_resizing(): boolean;
resize(width: number, height: number): void;
start_resize(x: number, y: number, resize_type: string): boolean;
update_resize(x: number, y: number): void;
```

<a id="export"></a>

## Sheetflow · Data exchange

Exports contain nonempty cells as JSON records with `row`, `col`, string `value` and `type`. `get_grid_metadata_json` includes dimensions and frozen counts. `import_worker_result` returns the update count.

```ts
export_grid_data_json(): string;
export_range_json(start_row: number, end_row: number, start_col: number, end_col: number): string;
get_grid_metadata_json(): string;
import_worker_result(result_json: string): number;
```

<a id="render"></a>

## Sheetflow · Rendering and diagnostics

`render` draws the current viewport. Dirty flags control redraws separately from data changes. Timing values are milliseconds. `get_memory_usage` estimates bytes. `clear_caches` also clears search results, dirty tracking and FPS samples.

```ts
benchmark_end(start_time: number): number;
benchmark_start(): number;
clear_caches(): void;
clear_dirty_cells(): void;
compact_memory(): void;
get_dirty_cell_count(): number;
get_fps(): number;
get_frame_count(): number;
get_last_render_time(): number;
get_memory_usage(): number;
mark_all_dirty(): void;
mark_cell_dirty(row: number, col: number): void;
needs_full_render(): boolean;
render(): void;
render_with_html(): string;
reserve_capacity(expected_cells: number): void;
reset_performance_metrics(): void;
run_benchmark(frame_count: number): number;
update_performance_metrics(): void;
```

<a id="play"></a>

## Playground

The same `load_numbers` method is available here. Use `load_at(start, col, json)` to load a JSON matrix at a row and column offset.

The static demo uses `Playground` from the `playground` feature. Rebuild with `bash build_playground.sh`. Its DOM, aggregate row and sales projections belong to the demo. `load(start, json)` takes a JSON matrix beginning at the specified row. Use `value` for stored text and `display_value` for formatted text.

```js
applySettings({
  fixedBottom: 2,
  maxHeight: 120,
  modifiedColor: "#fff1b8",
  rowDeletion: "pending",
  columnDefaults: { 1: "New", 2: "検討中", 3: 0 }
});
```

Run this in the demo after loading. The bottom count includes the total row. The maximum height ranges from the base height to 480px. Right-click a column header to edit new-row defaults. Monthly sales shares its default with the latest month. The trend and percentage change are calculated.

- `set_sort_keys([2, -1])` sorts by the second column ascending, then the first descending. Keys are signed, one-based and unique. An empty array restores the natural order.
- `set_filters` takes JSON such as `{"enabled":true,"columns":{"1":{"values":["A","B"]},"3":{"atLeast":100}}}`. Rules include `values`, `contains`, `startsWith`, `endsWith`, `"nonEmpty"`, `equal`, `above`, `below`, `atLeast`, `atMost` and `between`.
- `visible_rows(limit, query)` returns matching row indexes. The limit applies to original IDs. Added rows remain eligible. The query searches the first column.
- `paste_range` returns `[height, width, skipped]` on success, `[0,0,1,rowOffset,col]` for a rejected cell, `[0,0,0]` for overflow or `[]` for malformed TSV.

```ts
constructor(rows: number, cols: number);
can_edit(row: number, col: number): boolean;
can_redo(): boolean;
can_undo(): boolean;
cancel_row_deletion(rows: Uint32Array | number[]): boolean;
capture_view(x: number, y: number, coords: Uint32Array | number[]): void;
cell_choices(row: number, col: number): Array<any>;
cell_settings(row: number, col: number): string;
cell_type(row: number, col: number): string;
column_choices(col: number): string;
column_default(col: number): string;
column_format(col: number): string;
column_readonly(col: number): boolean;
column_type(col: number): string;
column_widths(): Float32Array;
configure_cell(row: number, col: number, json: string): boolean;
configure_column(col: number, json: string): boolean;
copy_range(rows: Uint32Array | number[], col: number, width: number): string;
default_column_width(col: number, width: number): void;
delete_selected_rows(rows: Uint32Array | number[], defer: boolean): boolean;
display_value(row: number, col: number): string;
edit(row: number, col: number, text: string): boolean;
fill_text(rows: Uint32Array | number[], col: number, width: number, vertical: boolean, steps: number): string;
filter_state(): string;
filter_values(limit: number, query: string, col: number): string;
free(): void;
get_modified_cell_count(): number;
get_modified_cells_json(): string;
get_original_cell_value(row: number, col: number): string;
has_cell_settings(row: number, col: number): boolean;
history_view(redo: boolean): Float32Array;
id(row: number): number | undefined;
insert_rows(index: number, count: number): boolean;
is_added_row(row: number): boolean;
is_cell_modified(row: number, col: number): boolean;
is_row_pending(row: number): boolean;
layout_action(redo: boolean): boolean;
load(start: number, json: string): void;
load_at(start: number, col: number, json: string): void;
load_numbers(start: number, col: number, width: number, values: Float64Array | number[]): boolean;
paste_range(rows: Uint32Array | number[], col: number, max_width: number, selected_height: number, selected_width: number, text: string): Uint32Array;
pending_row_ids(): Uint32Array;
range_stats(rows: Uint32Array | number[], col: number, width: number): Float64Array;
redo(): boolean;
reset_order(): void;
row_count(): number;
row_line_counts(rows: Uint32Array | number[], cols: number): Uint32Array;
set_choice_provider(col: number, provider: Function): boolean;
set_column_readonly(col: number, readonly: boolean): void;
set_column_width(col: number, width: number): void;
set_column_widths(start: number, widths: Float32Array | number[]): void;
set_filters(json: string): boolean;
set_sort_keys(keys: Int32Array | number[]): boolean;
sort(col: number, ascending: boolean): void;
sort_keys(): Int32Array;
toggle_multi_column_sort(col: number): void;
undo(): boolean;
value(row: number, col: number): string;
visible_rows(limit: number, query: string): Uint32Array;
```
