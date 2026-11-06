#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
mkdir -p build
compiler="${TECTONIC:-tectonic}"
if ! command -v "$compiler" >/dev/null 2>&1; then
  printf 'Install Tectonic or set TECTONIC to its executable path.\n' >&2
  exit 1
fi
for document in ostep notes short; do
  if ! "$compiler" --keep-logs --keep-intermediates --outdir build "$document.tex" >"build/$document.console.log" 2>&1; then
    tail -n 35 "build/$document.console.log" >&2
    exit 1
  fi
  printf "Built %s.pdf\n" "$document"
  cp "build/$document.pdf" "$document.pdf"
done
python3 scripts/render_preview.py ostep.pdf
