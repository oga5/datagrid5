# Sheetflow

[English](README.md) · [デモ](https://sheetflow-playground.oga5.workers.dev/) · [APIリファレンス](docs/API_REFERENCE.ja.md)

Sheetflowは、Webアプリに表計算ソフトのような操作を組み込めるデータグリッドです。RustとWebAssemblyでデータ、入力検証、編集履歴を管理し、JavaScriptから操作できます。

- 範囲を選択してコピーや貼り付けができ、編集の取り消しややり直しにも対応しています。
- 列ごとにデータ型と新規行の初期値を設定し、セル単位で書式や編集権限を変更できます。
- 複数列の並べ替え、絞り込み、行や列の固定ができます。

## デモを試す

[demo/index.html](demo/index.html)を直接開くか、`demo/` の中身だけを静的サイトとして公開できます。サンプルは10,000行×110列です。列ヘッダを右クリックして初期値を設定し、行ヘッダを右クリックして行を挿入してみてください。

## アプリに組み込む

Rust、wasm-pack、Python 3を用意し、リポジトリのルートで実行します。

```sh
rustup target add wasm32-unknown-unknown
wasm-pack build --target web --release
python3 -m http.server 8080 --bind 127.0.0.1
```

次の例をルート直下の `grid.html` に保存し、WebGL対応ブラウザーで[ローカルページ](http://127.0.0.1:8080/grid.html)を開きます。

```html
<div style="height: 360px"><div id="grid"></div></div>
<script type="module">
  import init, * as wasm from "./pkg/sheetflow.js";
  import { DataGridWrapper } from "./www/datagrid5-wrapper.js";

  await init();
  const table = new DataGridWrapper("grid", wasm, {
    rows: 100,
    cols: 3,
    columns: [
      { data_type: "text" },
      { data_type: "integer", default_value: 1 },
      { data_type: "multiline" }
    ]
  });
  const grid = table.getGrid();
  grid.load_data_json(JSON.stringify([
    { row: 0, col: 0, value: "Notebook" },
    { row: 0, col: 1, value: 3 }
  ]));
  table.render();
</script>
```

列設定、変更データの取得、デモ専用APIについては[APIリファレンス](docs/API_REFERENCE.ja.md)をご覧ください。

## 開発

```sh
cargo test
cargo test --features playground
```

静的デモを再ビルドするには、`Cargo.lock` と同じバージョンのwasm-bindgen CLIを用意し、`bash build_playground.sh` を実行します。

[MIT ライセンス](LICENSE)
