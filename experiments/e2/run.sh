#!/usr/bin/env bash
# Reproduce E2 (NIST TN 1839, edificios 4, 5 y 8). Uso: experiments/e2/run.sh
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
# Ejecutable de la release; se puede indicar otro con BIN=/ruta/al/ejecutable.
BIN="${BIN:-$ROOT/simulacion_desalojo}"
python3 "$HERE/gen.py"
for s in 4A 4B 5A 5B 8N 8S; do
  echo "== $s"
  (cd "$HERE/$s" && "$BIN" edificio.toml --sin-interfaz > salida.txt)
done
python3 "$HERE/summarize.py"
