# Sheetflow

[日本語](README.ja.md) · [Live demo](https://sheetflow-playground.oga5.workers.dev/) · [API reference](docs/API_REFERENCE.md)

Sheetflow is a spreadsheet-style grid for browser applications. Rust and WebAssembly handle data, validation and edit history. A JavaScript wrapper connects the grid to the browser.

- Select ranges, copy and paste, and undo or redo edits.
- Set column types and defaults for new rows. Override formats and editing permissions per cell.
- Sort by multiple columns, filter rows and freeze rows or columns.

## Try the demo

Open [demo/index.html](demo/index.html) locally or publish the contents of `demo/` as static files. The sample contains 10,000 rows and 110 columns. Right-click a column header to set a default, then right-click a row header to insert a row.

## Use Sheetflow in an application

With Rust, wasm-pack and Python 3 installed, run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
wasm-pack build --target web --release
python3 -m http.server 8080 --bind 127.0.0.1
```

Save this example as `grid.html` in the repository root and open [the local page](http://127.0.0.1:8080/grid.html) in a WebGL-capable browser.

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

See the [API reference](docs/API_REFERENCE.md) for column settings, change tracking and the separate demo adapter.

## Development

```sh
cargo test
cargo test --features playground
```

To rebuild the static demo, install the wasm-bindgen CLI matching `Cargo.lock` and run `bash build_playground.sh`.

[MIT License](LICENSE)
