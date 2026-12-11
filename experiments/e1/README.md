# E1, E3 y E4: Bloco A (Gasparetto et al., 2018)

Reproducir todo: `experiments/e1/run.sh` (usa el ejecutable `simulacion_desalojo` de la release, en la raíz del repositorio o indicado con `BIN=`; simula los 12 escenarios, cada uno en su
carpeta con su `.toml`, `resultados.csv` y `salida.txt`, y ejecuta `summarize.py`, que escribe
`resumen.csv` y `resumen.md`). 40 réplicas por escenario, semilla base 2026 (réplica *i* usa 2026+*i*).

## Digitalización de `bloco_a.toml` (Fig. 3, p. 4 del artículo)
- **Una sola planta tipo** para las 4 plantas (el simulador comparte plano). Se tomó la 2.ª planta de la Fig. 3: anillo de
  pasillo alrededor del patio central, aulas al norte y al sur, la escalera protegida 1 al noroeste y la 2 al este.
  El patio (vacío) no es sala.
- **Escala**: se digitalizó a ojo en píxeles (bloque de ≈43 × 32 m) y se multiplicaron todas las cotas por un factor
  uniforme (1,041) para que la suma de áreas de las salas sea 1.133 m² (tabla 1, cada planta alta). No es un plano
  acotado; solo se conocen las áreas y los anchos de la tabla 2.
- **Salas** (22): 14 aulas de 4,7 × 6,7 m y 4,7 × 8,7 m aprox. (7 al norte, 7 al sur), «Sala este» (laboratorios/baños,
  7,5 × 17 m) y «Sala oeste» (vestíbulo/aseos, 4,9 × 23 m) como habitaciones donde también hay personas, 4 tramos de
  pasillo (norte, oeste, este, sur; unidos por pasos sin cola), y las 2 escaleras. Las personas se reparten por las
  habitaciones en proporción a su área.
- **Escaleras**: la 1 (oeste) es la **principal**, la que más usó la población (257 de 329 personas, 78,1 %, por
  la salida 1 al pie de la escalera protegida 1); la 2 (este) es la de **emergencia**.
- **Anchos**: puertas de escalera 1,40 m (explícitas en cada conexión, no cambian con `ancho_resto`); salida a la calle de la
  principal 2,00 m y de la emergencia 1,65 m (tabla 7: salida 1 = 2,00 m, salida 2 = 1,65 m; la tabla 2 las lista
  sin asignar). Puertas de aula: no figuran en el artículo; se supuso 1,00 m (`ancho_resto`), y E4 prueba 0,8 y 1,2.
- **Población**: [78, 151, 87, 13] (tabla 3; planta baja = «First floor» de la Fig. 3). La planta baja real (1.945 m², con
  auditorio) se aproxima con la planta tipo.
- **Escalera**: perfil español (`pais = "España"`) con `altura_planta = 11,20/3 ≈ 3,733 m`.
- **Simplificaciones**: sin auditorio, ascensores ni accesos secundarios (salidas del auditorio de 2,00 m y pasillos de 2,50 m
  de la tabla 2); la persona en silla de ruedas y el personal de coordinación no se modelan.

## Valores de referencia del artículo (verificados en el PDF)
| Dato | Simulacro | Pathfinder |
|---|---|---|
| Duración | 173 s (texto, 4.1) | 146,2 s (tabla 7, salida 1) |
| Primero en salir (salida 1 / 2) | 19 s / 33 s (tabla 5) | — |
| Último en salir (salida 1 / 2) | 173 s / 127 s (tabla 5) | 146,2 s / 94,7 s (tabla 7) |
| Reparto (salida 1 / 2) | 257 (78,1 %) / 72 (21,9 %) (tabla 4) | 59,9 % / 40,1 % (197 / 132 personas, tabla 7) |

Todos coinciden con el documento. Observación: el artículo estima unos 30 s de movimiento previo (el documento dice 29,5 s,
cifra de la bibliografía del artículo, línea «of 29.5 seconds»); Pathfinder se ejecutó con 0 s.
La salida 1 es la «principal» y la 2 la «de emergencia» del simulador.

## Escenarios
| Carpeta | Cambio sobre la base `e1a_retardo101` |
|---|---|
| `e1a_retardo101` | base: retardo medio 101 s (modelo) |
| `e1b_retardo30` | `retardo_media = 30` (simulacro con aviso) |
| `e3_principal1` | `probabilidad_principal = 1` (E3) |
| `e4_retardo141` | `retardo_media = 141` |
| `e4_k1.5`, `e4_k4` | `retardo_k` 1,5 y 4 (la base es 2,3): un valor más disperso y otro más concentrado |
| `e4_escalera_us` | contrahuella 0,178, huella 0,279, ancho 1,12 como **override** (solo existe el perfil España) |
| `e4_hp3.0`, `e4_hp4.5` | `altura_planta` 3,0 y 4,5 (la base es 3,73) |
| `e4_ancho0.8`, `e4_ancho1.2` | `ancho_resto` (base 1,0): solo cambia las puertas sin `ancho` propio; las de escalera (1,40 m) y las salidas (`ancho_principal`/`ancho_emergencia`) no varían |
| `e4_cruce0.93` | `tiempo_cruce = 0.93` s para toda puerta |
