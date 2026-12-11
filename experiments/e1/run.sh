#!/usr/bin/env bash
# Reproduce todos los experimentos E1, E3 y E4 sobre Bloco A.
# Uso: experiments/e1/run.sh   (desde cualquier carpeta)
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
# Ejecutable de la release; se puede indicar otro con BIN=/ruta/al/ejecutable.
BIN="${BIN:-$ROOT/simulacion_desalojo}"

# mk <escenario> [seccion:clave=valor ...]: copia bloco_a.toml cambiando esas
# claves (secciones: parametros, escalera) y simula con cwd = la carpeta del escenario.
mk() {
  local name="$1"; shift
  local dir="$HERE/$name"
  mkdir -p "$dir"
  cp "$HERE/bloco_a.toml" "$dir/$name.toml"
  local spec section rest key value
  for spec in "$@"; do
    section="${spec%%:*}"; rest="${spec#*:}"; key="${rest%%=*}"; value="${rest#*=}"
    sed -i "/^\[${section}\]/,/^$/{/^${key} *=/d}" "$dir/$name.toml"
    sed -i "/^\[${section}\]/a ${key} = ${value}" "$dir/$name.toml"
  done
  echo "== $name"
  (cd "$dir" && "$BIN" "$name.toml" --sin-interfaz > salida.txt)
  tail -n 1 "$dir/salida.txt" >/dev/null
}

mk e1a_retardo101                                    # E1 (a): retardo del modelo
mk e1b_retardo30   parametros:retardo_media=30.0     # E1 (b): retardo del simulacro
mk e3_principal1   parametros:probabilidad_principal=1.0
mk e4_retardo141   parametros:retardo_media=141.0
mk e4_k1.5         parametros:retardo_k=1.5
mk e4_k4           parametros:retardo_k=4.0
mk e4_escalera_us  escalera:contrahuella=0.178 escalera:huella=0.279 escalera:ancho=1.12
mk e4_hp3.0        escalera:altura_planta=3.0
mk e4_hp4.5        escalera:altura_planta=4.5
mk e4_ancho0.8     parametros:ancho_resto=0.8
mk e4_ancho1.2     parametros:ancho_resto=1.2
mk e4_cruce0.93    parametros:tiempo_cruce=0.93

python3 "$HERE/summarize.py"
