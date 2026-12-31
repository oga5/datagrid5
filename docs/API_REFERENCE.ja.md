# Sheetflow APIリファレンス

Sheetflow WebAssemblyグリッドコントロールの完全なAPIドキュメント

[English version](./API_REFERENCE.md)

## 目次

- [DataGridWrapperでのクイックスタート](#datagridwrapperでのクイックスタート)
- [DataGridWrapper API](#datagridwrapper-api)
- [低レベル Sheetflow API](#低レベル-datagrid-api)
  - [初期化](#初期化)
  - [グリッド設定](#グリッド設定)
  - [データ管理](#データ管理)
  - [レンダリング](#レンダリング)
  - [イベント処理](#イベント処理)
  - [編集](#編集)
  - [選択](#選択)
  - [検索と置換](#検索と置換)
  - [ソートとフィルタ](#ソートとフィルタ)
  - [スタイリング](#スタイリング)
  - [元に戻す/やり直し](#元に戻すやり直し)
  - [パフォーマンス](#パフォーマンス)
  - [ワーカースレッド対応](#ワーカースレッド対応)
  - [コンテキストメニュー](#コンテキストメニュー)

---

## DataGridWrapperでのクイックスタート

**DataGridWrapper** は推奨される高レベルAPIで、Sheetflowの使用を50-80%少ないコードで簡素化します：

```javascript
import init, { Sheetflow } from './pkg/sheetflow.js';

// WASMを初期化
await init();

// 最小限の設定でラッパーを作成
const wrapper = new DataGridWrapper('grid-container', Sheetflow, {
    rows: 100,
    cols: 10,
    enableEditing: true  // オプション: セル編集を有効化
});

// データをロード
const data = [
    { row: 0, col: 0, value: "Hello" },
    { row: 0, col: 1, value: "World" }
];
wrapper.loadData(data);

// これだけ！ラッパーが以下を処理します：
// - キャンバスのセットアップとDOM構造
// - イベントハンドラー（マウス、キーボード、ホイール）
// - 仮想スクロール
// - リサイズ処理
// - クリップボード操作（Ctrl+C/V/X）
// - 必要に応じたレンダリング
```

**主な利点：**
- ✅ キャンバスとDOMの自動セットアップ
- ✅ 組み込みイベント処理
- ✅ すぐに使える仮想スクロール
- ✅ Excelライクなキーボードショートカット
- ✅ レスポンシブなリサイズ対応
- ✅ 手動レンダリングループ不要

---

## DataGridWrapper API

### コンストラクター

```javascript
new DataGridWrapper(containerId, Sheetflow, options)
```

**パラメータ:**
- `containerId: string` - コンテナdivのID
- `Sheetflow: class` - WASMからのDataGridクラス
- `options: object` - 設定オプション

**オプション:**
```typescript
interface WrapperOptions {
    rows: number;              // 行数
    cols: number;              // 列数
    width?: number;            // 初期幅（デフォルト: コンテナ幅）
    height?: number;           // 初期高さ（デフォルト: コンテナ高さ）
    enableEditing?: boolean;   // セル編集を有効化（デフォルト: false）
    columns?: ColumnConfig[];  // 列設定
    frozen_rows?: number;      // 固定行（デフォルト: 0）
    frozen_cols?: number;      // 固定列（デフォルト: 0）
}
```

### メソッド

#### `loadData(data)`
グリッドデータをロード
```javascript
wrapper.loadData([
    { row: 0, col: 0, value: "テキスト" },
    { row: 0, col: 1, value: 123 }
]);
```

#### `setCellValue(row, col, value)`
個別のセル値を設定
```javascript
wrapper.setCellValue(0, 0, "新しい値");
```

#### `getCellValue(row, col)`
セル値を取得
```javascript
const value = wrapper.getCellValue(0, 0);
```

#### `resize(width, height)`
グリッドをリサイズ
```javascript
wrapper.resize(1000, 600);
```

#### `setZebraColor(color)`
交互の行のゼブラストライプ色を設定
```javascript
wrapper.setZebraColor(0xF5F5F5FF); // ライトグレー
```

#### `destroy()`
リソースをクリーンアップ
```javascript
wrapper.destroy();
```

### 組み込み機能

**キーボードショートカット:**
- `Ctrl+C` - 選択したセルをコピー
- `Ctrl+X` - 選択したセルをカット
- `Ctrl+V` - クリップボードから貼り付け
- 矢印キー - セル間を移動
- `Shift+矢印` - 選択範囲を拡張
- `Enter` - 編集開始（有効化されている場合）
- `Escape` - 編集をキャンセル

**マウス操作:**
- クリック - セルを選択
- ドラッグ - 範囲選択
- Shift+クリック - 選択範囲を拡張
- Ctrl+クリック - 複数選択
- ダブルクリック - 編集開始（有効化されている場合）
- ホイール - グリッドをスクロール
- 列/行の境界をドラッグ - サイズ変更

**クリップボード:**
- TSV（タブ区切り値）形式
- Excel/Googleスプレッドシートと互換
- 範囲のコピー/貼り付けをサポート

---

## 低レベル Sheetflow API

高度な使用例では、低レベルSheetflow APIを直接使用できます。**注意:** ほとんどのユーザーはDataGridWrapperを使用すべきです。

### 初期化

#### `Sheetflow.from_container(container_id, options_json)`

コンテナdivから新しいDataGridインスタンスを作成します。

既定のDense方式は全セル分のメモリを最初に確保し、行IDと列番号で直接セルを参照します。空欄の多い表ではJSONに `"dense": false` を指定すると疎な保存方式を選べます。行の挿入・削除では既存の領域を維持し、追加行の値のみを疎な形式で保存します。列の追加・削除や表のサイズ変更時は疎な保存方式に切り替わり、変換中は一時的にメモリ使用量が増えます。並べ替えや列幅変更では切り替わりません。

日付列の表示・編集書式は `format.date` で指定します。既定の `YYYY-MM-DD` に加え、`YYYY/MM/DD`、`YYYY.MM.DD`、`YYYYMMDD` を使用できます。入力と貼り付けには4書式すべてを使用できます。内部値は常に `YYYY-MM-DD` です。

```js
grid.configure_column(7, JSON.stringify({ data_type: "date", format: { date: "YYYY/MM/DD" } }));
```

**パラメータ:**
- `container_id: string` - コンテナdiv要素のID
- `options_json: string` - グリッド設定を含むJSON文字列

**戻り値:** `Sheetflow` インスタンス

**例:**
```javascript
const options = {
    rows: 100,
    cols: 10,
    width: 800,
    height: 600,
    columns: [
        {
            display_name: "ID",
            internal_name: "id",
            width: 60,
            data_type: "number",
            editable: false
        }
    ],
    frozen_rows: 1,
    frozen_cols: 0,
    readonly: false
};

const grid = Sheetflow.from_container('my-grid', JSON.stringify(options));
```

#### `new Sheetflow(webgl_canvas_id, text_canvas_id, rows, cols)`

明示的なキャンバスIDで新しいDataGridインスタンスを作成します（レガシーメソッド）。

**パラメータ:**
- `webgl_canvas_id: string` - WebGLキャンバス要素のID
- `text_canvas_id: string` - テキストオーバーレイキャンバス要素のID
- `rows: number` - 行数
- `cols: number` - 列数

**戻り値:** `Sheetflow` インスタンス

---

### グリッド設定

#### 下側の固定行

`Sheetflow.from_container` の `frozen_bottom_rows` またはラッパーの `frozenBottomRows` で指定します。初期値は0です。実行中は `set_frozen_bottom_rows(count)` で変更し、`get_frozen_bottom_rows()` で設定値を取得します。固定位置には表の末尾から画面に収まる行を表示します。

デモの `applySettings({ fixedBottom: 1 })` は合計行だけを固定します。2なら末尾のデータ1行も固定します。0は固定解除です。合計行はデモが追加する読み取り専用の行で、検索とフィルターを通過した全件を集計します。

#### 列設定オプション

```typescript
interface ColumnConfig {
    display_name: string;      // ヘッダーの表示名
    internal_name: string;     // 一意の内部識別子
    width: number;             // 列幅（ピクセル）
    data_type: "text" | "number" | "date" | "boolean";
    editable: boolean;         // セルを編集可能か
    visible: boolean;          // 列が表示されるか
    sortable: boolean;         // 列をソート可能か
    filterable: boolean;       // 列をフィルタ可能か
}
```

#### グリッドオプション

```typescript
interface GridOptions {
    rows: number;              // 行数
    cols: number;              // 列数
    width: number;             // グリッド幅（ピクセル）
    height: number;            // グリッド高さ（ピクセル）
    columns?: ColumnConfig[];  // 列設定

    // 固定ペイン
    frozen_rows?: number;      // 固定行数（デフォルト: 0）
    frozen_cols?: number;      // 固定列数（デフォルト: 0）

    // 表示オプション
    show_headers?: boolean;    // 行/列ヘッダーを表示（デフォルト: true）
    show_grid_lines?: boolean; // グリッド線を表示（デフォルト: true）
    alternate_row_colors?: boolean; // 交互の行色（デフォルト: false）

    // インタラクション
    readonly?: boolean;        // 読み取り専用モード（デフォルト: false）
    enable_context_menu?: boolean; // コンテキストメニューを有効化（デフォルト: true）
    enable_row_selection?: boolean; // 行選択を有効化（デフォルト: true）
    enable_col_selection?: boolean; // 列選択を有効化（デフォルト: true）

    // ヘッダー寸法
    row_header_width?: number; // 行ヘッダー幅（デフォルト: 60）
    col_header_height?: number; // 列ヘッダー高さ（デフォルト: 30）
}
```

---

#### セル単位の設定と読み取り専用

列を既定として、`configure_cell(row, col, json)` で個別設定を上書きできます。行と列は0始まりで、ソートした後も設定は元のデータに付随します。次の例では数値列の3行目だけを合計式にします。

```js
grid.configure_column(1, JSON.stringify({ data_type: "number" }));
grid.set_cell_value(0, 1, "1200");
grid.set_cell_value(1, 1, "800");
grid.configure_cell(2, 1, JSON.stringify({
  data_type: "formula", value: "=B1+B2",
  format: { currency: "¥", grouping: true, decimals: 0 },
  readonly: true
}));
grid.set_column_readonly(1, true);
grid.configure_cell(0, 1, '{"readonly":false}');
grid.configure_cell(0, 1, '{"readonly":null}');
```

- `data_type`、`format`、`readonly`、`scale`、`choices` は独立して指定します。省略すると現設定を維持し、`null` で列設定に戻ります。`format` はオブジェクト単位で置き換えます。
- `value` を省略すると現在値を使います。型変更時に変換できない場合は `false` を返し、設定も値も変更しません。数式の参照先は表内の位置です。
- `readonly` は列定義でも使用できます。セルの明示指定が列より優先され、表全体が読み取り専用なら編集できません。読み取り専用はユーザーの編集を制御します。初期ロード用の `set_cell_value_no_undo` は保護セルにも書き込めます。
- `cell_settings(row,col)` は上書き設定のJSON、`cell_type(row,col)` は有効な型、`can_edit(row,col)` は編集可否、`column_readonly(col)` は列の保護状態を返します。`configure_cell` と `set_column_readonly` はUndo・Redoに対応します。

### データ管理

#### `load_data_json(data_json)`

JSONからグリッドデータをロード

**パラメータ:**
- `data_json: string` - セルデータのJSON配列

**形式:**
```javascript
const data = [
    { row: 0, col: 0, value: "テキスト" },
    { row: 0, col: 1, value: 123.45 },
    { row: 0, col: 2, value: "2024-01-15" }, // 日付
    { row: 0, col: 3, value: true }          // 真偽値
];

grid.load_data_json(JSON.stringify(data));
```

#### `set_cell_value(row, col, value)`

単一セルの値を設定

**パラメータ:**
- `row: number` - 行インデックス（0ベース）
- `col: number` - 列インデックス（0ベース）
- `value: string` - セル値（列タイプに基づいて自動変換）

#### `get_cell_value(row, col)`

セルの値を取得

**パラメータ:**
- `row: number` - 行インデックス
- `col: number` - 列インデックス

**戻り値:** `string` - セル値

#### `get_dimensions()`

グリッドの寸法を取得

**戻り値:** `[number, number]` - [行数, 列数]

#### `clear_all()`

すべてのセルデータをクリア

---

### レンダリング

#### `render()`

グリッドをレンダリングします。DataGridWrapperを使用していない場合、データや設定を変更した後に呼び出してください。

**例:**
```javascript
// 変更を加える
grid.set_cell_value(0, 0, "更新済み");

// 変更をレンダリング
grid.render();
```

**注意:** DataGridWrapperは自動的にレンダリングを処理します - ラッパーを使用する場合はこのメソッドを呼び出す必要はありません。

#### `resize(width, height)`

グリッドをリサイズ

**パラメータ:**
- `width: number` - 新しい幅（ピクセル）
- `height: number` - 新しい高さ（ピクセル）

---

### イベント処理

**注意:** DataGridWrapperはすべてのイベントを自動的に処理します。これらのメソッドは低レベルの使用のみを対象としています。

#### `handle_wheel(delta_x, delta_y)`

スクロール用のマウスホイールイベントを処理

**パラメータ:**
- `delta_x: number` - 水平スクロールデルタ
- `delta_y: number` - 垂直スクロールデルタ

#### `handle_mouse_down_at_with_modifiers(x, y, shift, ctrl)`

修飾キー付きのマウスダウンイベントを処理

**パラメータ:**
- `x: number` - X座標
- `y: number` - Y座標
- `shift: boolean` - Shiftキーが押されている
- `ctrl: boolean` - Ctrl/Cmdキーが押されている

#### `handle_mouse_up(x, y)`

マウスアップイベントを処理

#### `handle_mouse_move(event)`

マウス移動イベントを処理

#### `handle_keyboard_with_modifiers_key(key, ctrl, shift)`

修飾キー付きのキーボードイベントを処理

**パラメータ:**
- `key: string` - キー文字列（例: "ArrowDown", "Enter"）
- `ctrl: boolean` - Ctrl/Cmdキーが押されている
- `shift: boolean` - Shiftキーが押されている

**サポートされているキー:**
- 矢印キー: ナビゲーション
- Shift+矢印: 範囲選択
- Delete: セルをクリア
- Enter: 編集開始
- Escape: 編集をキャンセル
- Page Up/Down: ページナビゲーション
- Home/End: 開始/終了にジャンプ

#### `handle_context_menu(event)`

コンテキストメニュー（右クリック）イベントを処理

**パラメータ:**
- `event: MouseEvent` - マウスイベント

**戻り値:** `string` - コンテキスト情報を含むJSON

---

### 編集

#### `start_edit(row, col)`

セルの編集を開始

**パラメータ:**
- `row: number` - 行インデックス
- `col: number` - 列インデックス

#### `end_edit()`

編集を停止して変更を保存

#### `is_editing()`

現在編集中かどうかをチェック

**戻り値:** `boolean`

---

### 選択

#### `select_cell(row, col)`

単一セルを選択

**パラメータ:**
- `row: number` - 行インデックス
- `col: number` - 列インデックス

#### `get_selected_range()`

選択されたセル範囲を取得

**戻り値:** `[number, number, number, number]` - [start_row, start_col, end_row, end_col]

---

### 検索と置換

#### `search(query, case_sensitive, whole_word, use_regex)`

グリッド内のテキストを検索

**パラメータ:**
- `query: string` - 検索クエリ
- `case_sensitive: boolean` - 大文字小文字を区別
- `whole_word: boolean` - 単語全体のみマッチ
- `use_regex: boolean` - 正規表現を使用

**戻り値:** `number` - 見つかったマッチの数

#### `find_next()`

次の検索結果に移動

**戻り値:** `boolean` - マッチが見つかった場合true

#### `find_previous()`

前の検索結果に移動

**戻り値:** `boolean` - マッチが見つかった場合true

---

### ソートとフィルタ

#### `sort_by_column(col, ascending)`

単一列でソート

**パラメータ:**
- `col: number` - 列インデックス
- `ascending: boolean` - ソート方向

#### `filter_by_column(col, predicate)`

列の値で行をフィルタ

**パラメータ:**
- `col: number` - 列インデックス
- `predicate: string` - フィルタ述語（テキストマッチ）

---

### スタイリング

#### `set_cell_bg_color(row, col, color)`

セルの背景色を設定

**パラメータ:**
- `row: number` - 行インデックス
- `col: number` - 列インデックス
- `color: number` - u32としてのRGBA色（0xRRGGBBAA）

**例:**
```javascript
// ライトブルーの背景を設定
grid.set_cell_bg_color(0, 0, 0xADD8E6FF);
```

#### `set_cell_fg_color(row, col, color)`

セルの前景（テキスト）色を設定

#### `set_cell_font_style(row, col, bold, italic)`

セルのフォントスタイルを設定

**パラメータ:**
- `row: number` - 行インデックス
- `col: number` - 列インデックス
- `bold: boolean` - 太字テキスト
- `italic: boolean` - イタリックテキスト

---

### 元に戻す/やり直し

#### `undo()`

最後のアクションを元に戻す

**戻り値:** `boolean` - 元に戻すが実行された場合true

#### `redo()`

最後に元に戻したアクションをやり直す

**戻り値:** `boolean` - やり直しが実行された場合true

---

### パフォーマンス

#### `get_render_time()`

最後のフレームのレンダリング時間を取得

**戻り値:** `number` - レンダリング時間（ミリ秒）

#### `reserve_capacity(expected_cells)`

パフォーマンス向上のためメモリ容量を予約

**パラメータ:**
- `expected_cells: number` - 予想されるセル数

---

### ワーカースレッド対応

#### `export_grid_data_json()`

ワーカー処理用にすべてのグリッドデータをJSONとしてエクスポート

**戻り値:** `string` - セルデータのJSON配列

#### `import_worker_result(result_json)`

ワーカーから処理されたデータをインポート

**パラメータ:**
- `result_json: string` - ワーカーからのJSON配列

**戻り値:** `number` - 更新されたセルの数

---

### コンテキストメニュー

#### `execute_row_operation(operation, row)`

行のコンテキストメニュー操作を実行

**パラメータ:**
- `operation: string` - 操作名
- `row: number` - 行インデックス

**操作:**
- `"insert_row_above"` - 上に行を挿入
- `"insert_row_below"` - 下に行を挿入
- `"delete_row"` - 行を削除
- `"copy_row"` - 行をクリップボードにコピー
- `"cut_row"` - 行をクリップボードにカット

---

### その他のメソッド

#### 行/列操作

行番号を右クリックして挿入・削除します。Shift＋クリックで選択した行の数だけ先頭行の上に挿入します。ラッパーとデモの `rowDeletion` には `"pending"`（既定）または `"immediate"` を指定できます。追加行はどちらでも即時削除します。予約は初期行のIDに紐づき、並べ替え後も維持されます。モード変更だけでは予約を確定しません。ラッパーの独自メニューを使う場合は `gridcontextmenu` イベントで `preventDefault()` を呼びます。

- `insert_rows(index, count)` で指定位置に空行を挿入します。
- `delete_selected_rows(indices, defer)` は0始まりの行位置の `Uint32Array` を受け取ります。`true` で初期行を削除予約、`false` で全対象を即時削除します。
- `cancel_row_deletion(indices)` で予約を取り消します。`is_added_row(row)` と `is_row_pending(row)` は行位置で照会し、`pending_row_ids()` は予約中の初期行のID一覧を返します。
- `insert_row(index)` - 新しい行を挿入
- `delete_row(index)` - 行を削除
- `insert_column(index)` - 新しい列を挿入
- `delete_column(index)` - 列を削除
- `set_col_width(col, width)` - 列幅を設定
- `set_row_height(row, height)` - 行高を設定

#### 固定

- `freeze_rows(count)` - 上部の行を固定
- `freeze_columns(count)` - 左側の列を固定

#### ビューポート

- `scroll_to(row, col)` - セルにスクロール
- `set_scroll(x, y)` - スクロール位置を設定
- `get_viewport_info_array()` - ビューポート情報を取得

---

実用的な例については、[examples](../examples/)ディレクトリを参照してください。

## 変更セルと初期値

Sheetflow と Playground では、初期値と現在の値を型も含めて比較します。初期値に戻ると強調表示が消えます。書式だけの変更は対象外です。

- `is_cell_modified(row, col)` で変更の有無を確認できます。
- `get_original_cell_value(row, col)` は書式適用前の初期値を文字列で返します。未変更なら現在値、空セルなら空文字です。
- `get_modified_cell_count()` と `get_modified_cells_json()` は全行を走査します。JSON 配列の各要素には 0 始まりの row、col、並べ替えで変わらない row_id、文字列の original_value、value、型名の original_type、type が含まれます。空セルの型は null です。

Sheetflow の一括ロード、`set_cells_batch`、`set_cell_value_no_undo` は対象セルの初期値を設定します。保存後に `clear_all_modified_flags()` を呼ぶと、現在値が新しい基準になります。デモでは `applySettings({ modifiedColor: "#fff1b8" })` で色を指定できます。削除予約行は灰色を優先します。

## 複数行テキスト

列またはセルに `{"data_type":"multiline"}` を指定します。編集中は Alt＋Enter で改行し、Enter で確定、Esc でキャンセルします。改行は LF に統一します。自動折り返しは行数に含めません。

表示対象の列のうち最も行数の多いセルに合わせて行高が変わります。最大行高の既定値は 160px です。上限を超えた場合も全文を保持し、表示時は先頭から収まる行だけを表示します。

- デモでは「設定」→「レイアウト」→「最大行高」または `applySettings({maxHeight:120})` で設定します。通常の行高以上、480px 以下で指定できます。「メモ」列が複数行対応です。
- Canvas 版ではラッパーの `maxRowHeight` または `grid.set_max_row_height(120)` で自動拡張の上限を指定します。元の行高が優先されます。

## 行を挿入するときの初期値

列設定の `default_value` は新しく挿入する全行に適用されます。既存の値、初期ロード、読み取り専用の設定は変わりません。挿入直後の値が変更判定の基準で、Redo でも挿入当時の値が復元されます。

```js
grid.configure_column(1, JSON.stringify({ default_value: "新規" }));
grid.configure_column(2, JSON.stringify({ default_value: 0 }));
grid.insert_rows(0, 2);
grid.configure_column(1, JSON.stringify({ default_value: null }));
```

列番号は 0 始まりです。`column_default(col)` は設定値を文字列で返します。空文字または null で解除し、省略すると現在の設定を維持します。型や固定の選択肢に合わない場合は `configure_column` が false を返します。動的な選択肢は行挿入時に全件検証し、失敗すると `insert_rows` は行を追加せず false を返します。

デモでは列ヘッダを右クリックして「新規行の初期値…」を選びます。`applySettings({columnDefaults: {1: "新規", 2: "検討中", 3: 0}})` でも指定できます。月間売上は最新月と共通で、前月比と売上推移は自動計算です。
