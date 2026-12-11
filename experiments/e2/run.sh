#!/usr/bin/env bash
# Reproduce E2 (NIST TN 1839, edificios 4, 5 y 8). Uso: experiments/e2/run.sh
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
BIN="$ROOT/code/target/release/code"
(cd "$ROOT/code" && cargo build --release)
python3 "$HERE/gen.py"
for s in 4A 4B 5A 5B 8N 8S; do
  echo "== $s"
  (cd "$HERE/$s" && "$BIN" edificio.toml --sin-interfaz > salida.txt)
done
python3 "$HERE/summarize.py"
