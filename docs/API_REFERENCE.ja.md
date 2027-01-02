# Sheetflow APIリファレンス

[English](API_REFERENCE.md) · [README](../README.ja.md) · [デモ](https://sheetflow-playground.oga5.workers.dev/)

ブラウザーの入力操作を含むグリッドには **DataGridWrapper** を使います。データ操作には `table.getGrid()` で取得した **Sheetflow** を使います。静的デモは専用のデータモデル **Playground** を使います。

- [DataGridWrapper](#wrapper)
- [Sheetflow · 生成と終了](#start)
- [Sheetflow · 列とセルの設定](#schema)
- [Sheetflow · データの読み込みと編集](#data)
- [Sheetflow · 変更の追跡と履歴](#changes)
- [Sheetflow · 行と列の操作](#rows)
- [Sheetflow · 選択とクリップボード](#range)
- [Sheetflow · 並べ替えと絞り込み](#sort)
- [Sheetflow · 検索と置換](#search)
- [Sheetflow · レイアウトとスクロール](#layout)
- [Sheetflow · セルの装飾](#style)
- [Sheetflow · 入力とコンテキストメニュー](#events)
- [Sheetflow · データの受け渡し](#export)
- [Sheetflow · 描画と診断](#render)
- [Playground](#play)

<a id="wrapper"></a>

## DataGridWrapper

READMEの手順でWeb用パッケージをビルドし、高さを指定した親要素にグリッドのコンテナを置きます。ラッパーには初期化済みのモジュール全体を渡します。ラッパーは2枚のCanvasを作成し、入力イベントを登録します。CanvasのIDは固定のため、同じページではラッパーを1つだけ使います。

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

### オプション

| オプション | 既定値 | 用途 |
|---|---|---|
| `rows`, `cols` | 100, 26 | 初期行数と列数 |
| `columns` | — | 列順の設定配列。省略する列には `null` を指定。 |
| `enableEditing`, `enableVirtualScroll` | `true` | セル編集と仮想スクロール |
| `blurBehavior`, `saveOnScroll` | `"save"`, `true` | フォーカス移動時の処理（`save` / `cancel`）とスクロール時の保存 |
| `rowDeletion` | `"pending"` | 行メニューで即時削除する場合は `"immediate"`。 |
| `frozenBottomRows`, `maxRowHeight` | 0, 160 | 下側の固定行数と自動拡張の上限（px） |
| `debug` | `false` | デバッグログ |

### ラッパーのメソッド

- `getCellValue(row, col)` は文字列を返します。`setCellValue(row, col, text)` は値を設定して再描画を予約します。
- `getSelectedCell()` は `[row, col]` または `null`、`getSelectedCells()` は座標ペアの配列を返します。
- `startCellEdit(row, col, initialValue = null)` で編集を開始し、`endCellEdit(save = false, moveDown = false, moveRight = false, moveLeft = false)` で終了します。保存には第1引数に `true` を渡します。
- `copy()`、`cut()`、`paste(tsvData)` は選択範囲を対象にします。貼り付けの引数を省略するとクリップボードを読みます。
- 履歴の操作は `undo()`、`redo()`、可否の確認は `canUndo()`、`canRedo()`、履歴の消去は `clearUndoHistory()`、`clearRedoHistory()` を使います。
- `setScroll(x, y)` はpx単位です。`getViewportInfo()` は `[width, height, scrollY, scrollX]` を返します。
- グリッドを直接操作して内容のサイズが変わった場合、仮想スクロールが有効なら `updateVirtualScrollSize()` を呼びます。`render()` は次のフレームで、`renderNow()` は直ちに描画します。`destroy()` でUIとイベント登録を解除します。

コンテナで `celleditstart`、`celleditend`、`choiceerror`、`gridcopy`、`gridcut`、`gridpaste`、`gridpasteerror`、`rowinserterror`、`gridcontextmenu` を受け取れます。詳細は `event.detail` に入ります。`gridcontextmenu` で `preventDefault()` を呼ぶと標準メニューを抑止できます。

<a id="start"></a>

## Sheetflow · 生成と終了

以下はJavaScriptから呼び出せるメソッドのTypeScript宣言です。特記しない限り行・列は0始まりです。JSONは文字列で受け渡し、型付き配列はそのまま扱います。以下の例では冒頭の `grid` と `table` を使います。

直接使う場合、既存のCanvasのIDを `new wasm.Sheetflow(...)` に渡します。`wasm.Sheetflow.from_container("grid", JSON.stringify(options))` ならコンテナ内にCanvasを生成します。イベントの登録と `render()` の呼び出しはアプリ側で行います。直接生成したインスタンスは使用後に `free()` で解放します。

`from_container` の設定項目は `rows`、`cols`、`width`、`height`、`columns`、`dense`、`readonly`、`frozen_rows`、`frozen_cols`、`frozen_bottom_rows`、`show_headers`、`show_grid_lines`、`enable_context_menu`、`enable_row_selection`、`enable_col_selection`、`alternate_row_colors`、`row_header_width`、`col_header_height` です。`dense: false` で疎なストレージを使います。

```ts
constructor(webgl_canvas_id: string, text_canvas_id: string, rows: number, cols: number);
free(): void;
static from_container(container_id: string, options_json: string): Sheetflow;
```

<a id="schema"></a>

## Sheetflow · 列とセルの設定

型、選択肢、小数桁数はデータの読み込み前に設定します。値が入った列で型を変更したり、選択肢や小数桁数を指定したりすると `false` が返ります。初期値、表示書式、読み取り専用設定は後から変更できます。`configure_cell` では項目ごとに上書きでき、同時に `value` も指定できます。上書き項目に `null` を渡すと列設定に戻ります。設定後は戻り値で成否を確認してください。

| `data_type` | 入力 |
|---|---|
| `html` | 文字色、装飾、HTTPSリンクを許可した文字列 |
| `text`, `multiline` | 文字列、またはLFで改行する複数行テキスト |
| `integer`, `number`, `decimal` | 整数、有限の浮動小数点数、固定小数。小数の `scale` は既定で2。 |
| `date` | `YYYY-MM-DD`, `YYYY/MM/DD`, `YYYY.MM.DD`, `YYYYMMDD` |
| `time`, `datetime` | `09:30`, `09:30:00`, `2028-02-29T09:30:00` |
| `boolean` | `true`, `false`, `1`, `0` |
| `enum` | `choices` の候補に含まれる文字列 |
| `formula` | 数値セルを参照する四則演算。例は `=B1*C1`、現在行の参照は `=@B*@C`。 |

```js
grid.configure_cell(0, 1, JSON.stringify({
  data_type: "html",
  value: '<span style="color:#c00">赤</span> <a href="https://example.org/">Example</a>'
}));
```

デモでは列ヘッダを右クリックして「この列をHTMLで表示」を選びます。既存の値とデータ型は変わりません。`column_format` は現在の書式をJSON文字列で返します。ほかの書式を維持するには次のように設定します。

```js
const format = JSON.parse(grid.column_format(1));
grid.configure_column(1, JSON.stringify({ format: { ...format, html: true } }));
```

セルごとの書式が列書式に優先します。`format: { html: false }` でHTML表示を無効にし、セルの `format: null` で列書式に戻せます。有効な書式に `html` が未指定の場合は、従来どおり `html` 型だけを装飾します。デモと `DataGridWrapper` では、`span`、`font`、`a`、`b`、`strong`、`i`、`em`、`u` から新しい要素を組み立て、文字色だけを反映します。リンクは認証情報のない絶対HTTPS URLを別タブで開きます。許可外の要素は内容ごと除外します。16,384 UTF-16コード単位を超える値はプレーンテキストで表示します。編集・コピー・API取得時の値は元のHTMLです。取得した値を直接 `innerHTML` に渡さないでください。

Canvas単体の `render()` はソースを描画します。`render_with_html()` はHTMLセルを除いて描画し、ラッパー用に表示位置と元の値をJSONで返します。対象がなければ空文字列です。

```js
grid.configure_column(2, JSON.stringify({
  format: { currency: "$", grouping: true, decimals: 2 }
}));
grid.configure_cell(0, 4, JSON.stringify({
  data_type: "formula", value: "=@B*@C", readonly: true
}));
table.render();
```

`format.percent` は表示用に値を100倍します。`format.date` は表の日付書式から選びます。日付の保存形式はISOです。セルの `readonly` は列設定に優先します。実際の編集可否は `can_edit` で確認します。列の入力検証にはRustの正規表現を使います。

ラッパーでは `choiceEditor: "combo"` または `"dialog"` と、同期関数 `choices: ({row, col, rowId}) => ["A", "B"]` が使えます。低レベルのプロバイダーには `(row, col, rowId)` の3引数を渡します。`column_choices` は固定候補をJSONで、`cell_choices` はセル設定やコールバックを反映した候補を配列で返します。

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

## Sheetflow · データの読み込みと編集

数値の一括初期化には `load_numbers(start, col, width, values)` を使います。開始行と開始列、列数、行優先の数値配列を指定します。対象は `number` 型です。範囲外、列数が0、行が不完全、型不一致、非有限値の場合は書き込まずにfalseを返します。読み取り専用列も初期化でき、Undoには記録されません。

`load_data_json` と `import_worker_result` は書き込み前に全件の座標と値の構造を確認します。座標の欠落、範囲外、配列やオブジェクトの値は全体を拒否します。上限は128 MiB、120万件です。

貼り付けの上限は32 MiB、120万セルです。1セルの範囲展開にも適用します。デモのCSVとデモ・ラッパーのクリップボード出力では、表計算ソフトが数式と解釈し得る値の先頭に `'` を付けます。同一グリッドで直前のコピーと一致する場合は元の値に戻します。低レベルのコピーAPIは生のTSVを返します。

`load_data_json` には `{row, col, value}` の配列をJSON文字列で渡します。`set_cells_batch` は `[row, col, kind, value]` の配列をJSONで受け取ります。種別は0が空欄、1が文字列、2が数値、3が真偽値です。一括読み込みでは不正な項目がスキップされる場合があります。`is_range_loaded` は両端を含む範囲に格納済みのセルが1つでもあるかを調べます。

`get_cell_value` は数式を含む元の文字列、`display_value` は書式適用後の計算結果を返します。`set_cell_value` は入力を検証し、不正な値を無視します。`set_cell_value_no_undo` は読み取り専用列も初期化できます。`get_dimensions()` は `[行数, 列数]`、`get_cell_edit_rect` はCanvas上の `[x, y, 幅, 高さ]` をpxで返します。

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

## Sheetflow · 変更の追跡と履歴

読み込みや初期化でセルの基準値が決まります。何度編集しても初期値は保持され、型と値が元に戻ると強調表示が消えます。書式だけの変更は対象外です。削除予約行の灰色が優先されます。

```js
table.setCellValue(0, 1, "5");
const original = grid.get_original_cell_value(0, 1);
const changes = JSON.parse(grid.get_modified_cells_json());
const pending = Array.from(grid.pending_row_ids());
```

差分の各要素には `row`、並べ替え後も変わらない `row_id`、`col`、文字列の `original_value` と `value`、型名の `original_type` と `type`（空欄はnull）が入ります。差分一覧と件数の取得は全体を走査します。保存成功後に `clear_all_modified_flags()` を呼ぶと現在値が新しい基準になります。削除予約は別に処理します。

`undo()` と `redo()` は処理を適用できたかを返します。履歴にはセル編集、行の挿入と削除、列幅、ソート、フィルターが含まれます。`find_modified_cells()` は変更セルを検索し、最初の一致を選択します。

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

## Sheetflow · 行と列の操作

```js
grid.configure_column(1, JSON.stringify({ default_value: 4 }));
const inserted = grid.insert_rows(1, 2);
grid.configure_column(1, JSON.stringify({ default_value: null }));
table.updateVirtualScrollSize();
table.render();
```

`index` の直前に挿入します。末尾に追加する場合は `row_count()` を渡します。挿入件数は1から現在の行数までで、空のグリッドには1行追加できます。`default_value` は読み取り専用列を含め新規行すべてに適用され、既存行は変わりません。nullまたは空文字で解除し、省略時は設定を維持します。`column_default` は文字列を返します。やり直しでは挿入当時の値を復元します。

型や固定候補に合わない値は設定できません。動的な候補は挿入前に全行分を検証し、1件でも失敗すると `insert_rows` は行を追加せずfalseを返します。

`delete_selected_rows([0, 1], true)` は初期行を削除予約し、追加行を即時削除します。`false` なら両方を即時削除します。`cancel_row_deletion` には行番号を渡します。`pending_row_ids` が返すのは固定IDです。`delete_rows` には行番号の配列をJSONで渡します。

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

## Sheetflow · 選択とクリップボード

`get_selected_cell` は座標ペアのJSONまたは `undefined`、`get_selected_cells` は座標ペアの配列をJSONで返します。`copy_range` にはコピーしたい順に行番号を渡します。`range_stats` は `[空欄以外の件数, 数値件数, 合計, 平均]` を返します。`fill_text` は書き込みを行わずTSVを生成します。

`paste_cells` にはタブ区切り、改行区切りのTSVを渡します。タブや改行を含む値はダブルクォートで囲みます。単一の値は選択範囲全体に反映されます。不正な値や書き込み禁止のセルが1つでもあると貼り付け全体が失敗します。低レベルAPIでは例外を捕捉してください。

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

## Sheetflow · 並べ替えと絞り込み

`sort_by_column(1, true)` は2列目を昇順にします。複数列は優先順に `add_multi_column_sort` で指定します。`get_multi_column_sort_state` のJSONは `[列番号, 方向]` の配列です。1は昇順、0は降順です。キーを消去しても現在の行順は残ります。

`filter_column_by_text` は部分一致で絞り込みます。空文字でその列の条件を解除します。`is_row_filtered` は除外された行でtrueです。外部でソートする場合は `prepare_sort_data` に `"[1,2]"` と `"[true,false]"` のようなJSON配列を渡し、並べ替えた全行の行番号をJSON配列で `apply_sorted_indices` に渡します。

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

## Sheetflow · 検索と置換

検索は一致件数を返します。`get_current_search_index` は1始まりで、選択中の一致がなければ−1です。`search_next` と `search_prev` で移動できます。入力された正規表現は `validate_regex_pattern` で検証できます。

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

## Sheetflow · レイアウトとスクロール

幅と高さはpx単位です。列幅0で非表示になります。再表示用に元の幅を保存してください。`add_column_group("261Q", 1, 3, 0)` は列番号1から3までをグループ化します。上端、下端、左端の固定数を個別に設定できます。

複数行テキストはAlt＋Enterで改行、Enterで確定、Escでキャンセルします。表示列のうち明示的な改行による行数が最も多いセルに合わせて高さを自動調整します。元の行高が下限で、上限の既定値は160pxです。先頭から収まる行だけを表示し、編集とコピーでは全文を保持します。

`get_visible_range()` は `[先頭行, 最終行, 先頭列, 最終列]` です。`get_viewport_info_array()` は `[幅, 高さ, 縦スクロール量, 横スクロール量]` のJSON、`get_viewport_info()` は説明文です。`get_total_size()` と `get_max_scroll()` は2要素のJSON配列を返します。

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

## Sheetflow · セルの装飾

色は `0xfff1b8ff` のようなRGBAの数値で渡します。罫線の辺は上、右、下、左の順に0、1、2、3です。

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

## Sheetflow · 入力とコンテキストメニュー

イベントを受け取るメソッドにはブラウザーのイベントオブジェクトを渡します。`_at` 系にはCanvas基準のpx座標を渡します。行操作名は `get_row_context_operations` で取得し、`execute_row_operation` に渡します。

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

## Sheetflow · データの受け渡し

エクスポート結果は空欄を除いたセルのJSON配列で、各要素は `row`、`col`、文字列の `value`、`type` を含みます。`get_grid_metadata_json` は行列数と固定数を含みます。`import_worker_result` は更新件数を返します。

```ts
export_grid_data_json(): string;
export_range_json(start_row: number, end_row: number, start_col: number, end_col: number): string;
get_grid_metadata_json(): string;
import_worker_result(result_json: string): number;
```

<a id="render"></a>

## Sheetflow · 描画と診断

`render` は表示範囲を描画します。再描画用のフラグはデータの変更履歴とは独立しています。時間の単位はミリ秒です。`get_memory_usage` は推定バイト数を返します。`clear_caches` は検索結果、再描画フラグ、FPSのサンプルも消去します。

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

Sheetflowと同じ `load_numbers` を使用できます。`load_at(start, col, json)` は指定した行・列から2次元のJSON配列を読み込みます。

静的デモは `playground` 機能でビルドした `Playground` を使います。再ビルドは `bash build_playground.sh` です。DOM表示、合計行、売上の自動集計はデモ専用です。`load(start, json)` は指定行から2次元のJSON配列を読み込みます。保存値は `value`、表示値は `display_value` で取得します。

```js
applySettings({
  fixedBottom: 2,
  maxHeight: 120,
  modifiedColor: "#fff1b8",
  rowDeletion: "pending",
  columnDefaults: { 1: "New", 2: "検討中", 3: 0 }
});
```

デモの読み込み後に実行します。下側の固定数には合計行を含めます。最大行高は通常の行高から480pxまでです。列ヘッダの右クリックで新規行の初期値を変更できます。月間売上と最新月の初期値は共通で、売上推移と前月比は自動計算されます。

- `set_sort_keys([2, -1])` は2列目の昇順、次に1列目の降順で並べ替えます。キーは1始まりで符号が方向を表し、同じ列は重複指定できません。空配列で元の順序に戻ります。
- `set_filters` には `{"enabled":true,"columns":{"1":{"values":["A","B"]},"3":{"atLeast":100}}}` のようなJSONを渡します。条件は `values`、`contains`、`startsWith`、`endsWith`、`"nonEmpty"`、`equal`、`above`、`below`、`atLeast`、`atMost`、`between` です。
- `visible_rows(limit, query)` は該当行の行番号を返します。上限は初期行のIDに適用され、追加行も検索対象です。検索文字列は先頭列に適用します。
- `paste_range` は成功時に `[高さ, 幅, スキップ数]`、不正なセルでは `[0,0,1,行オフセット,列番号]`、範囲外では `[0,0,0]`、TSVの形式不正では `[]` を返します。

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
