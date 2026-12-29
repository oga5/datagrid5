#!/usr/bin/env bash
# Refresh the cache key only for assets whose contents have changed.
set -euo pipefail
cd "$(dirname "$0")/demo"
for file in style.css engine.js js/*.js app.js; do
  read -r version _ < <(cksum < "$file")
  sed -E -i "s|(\"$file)([?]v=[0-9]+)?\"|\\1?v=$version\"|g" index.html
done
