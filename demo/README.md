# DataGrid5 Playground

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

The Worker is named `datagrid5-playground` and uses the `*.workers.dev` hostname. Wrangler deploys only this directory's static assets. `README.md`, `wrangler.jsonc`, and `.assetsignore` are excluded from public assets.

After changing the Rust playground adapter, regenerate `engine.js` from the repository root with `./build_playground.sh`.
