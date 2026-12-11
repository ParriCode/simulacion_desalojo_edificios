# E2: edificios NIST 4, 5 y 8 frente a T95 por escalera

Reproducir: `experiments/e2/run.sh` (usa el ejecutable `simulacion_desalojo` de la release, en la raíz del repositorio o indicado con `BIN=`; genera los `edificio.toml` con `gen.py`, simula
cada escalera con cwd = `<escalera>/`, que escribe `resultados.csv`, y `summarize.py` produce
`resumen.csv` y `resumen.md`). Semilla 2026 (réplica i usa 2026+i), 40 réplicas.

## Datos (NIST TN 1839, Peacock et al.)
- Tabla 18 (p. 114): Weibull de la demora de entrada a la escalera (forma, escala): 4A 1,1742/155,89; 4B 1,7281/126,17;
  5A 1,5229/191,99; 5B 1,5940/168,41; 8N 1,5135/231,33; 8S 1,8857/166,88. Media = escala·Γ(1+1/forma):
  147,49; 112,45; 173,01; 151,04; 208,61; 148,12 s (se usa como `retardo_media`, con k = 2,3 del modelo).
- Tabla 19 (p. 115): T95 medido 564, 631, 601, 587, 1043, 922 s; rangos de EvacuatioNZ (40 simulaciones por escalera)
  474-608, 561-601, 610-643, 524-558, 1139-1189, 882-920 s. Texto: "at most a ±17 % difference" (sin el edificio 6).
- Tabla 4 (pp. 47-49) y §3.4.4, 3.4.5, 3.4.8; Apéndice A, tablas A-4, A-5, A-8 (pp. A-4 a A-6, A-15):
  - Edificio 4 (24 plantas): 4A 257 personas, sale al vestíbulo de la planta 2; 4B 364, sale a la calle en la planta 1;
    planta superior 22; 10 pasos/tramo, 2 tramos por planta = 20 pasos; ancho 1120 mm; huella 280, contrahuella 180 mm; puerta de salida 910 mm.
  - Edificio 5 (10 plantas): 5A 436, 5B 371; planta superior 10, salida en la 1; 22 pasos/planta; 1270 mm; 280/180; puerta 910 mm (5A figura "190", se toma 910 por errata evidente).
  - Edificio 8 (30 plantas, numeradas hasta 31): 8N 685, 8S 533; planta superior 30, salida en la 2 (28 plantas recorridas); 18 pasos/planta; 1380 mm; 270/180; puerta 910 mm.

## Traducción al modelo (una escalera = un edificio)
NIST simuló cada escalera por separado, y aquí igual: `probabilidad_principal = 1`, todos usan esa escalera.
- Planta 0 = planta de salida (0 personas). Plantas ocupadas = las que van de la siguiente a la superior: 4A 20 (3-22), 4B 21 (2-22),
  5A/5B 9 (2-10), 8N/8S 28 (3-30). NIST no da la población por planta: se reparte por igual (el resto, en las plantas más bajas).
- `[escalera]`: altura_planta = pasos por planta × 0,18 m (3,60; 3,96; 3,24), contrahuella 0,18, huella y ancho de la tabla.
  Se ignoran las configuraciones especiales cerca de la salida (3 plantas de 30 pasos en 4A/4B, pasillo de transferencia en el 8, 27 pasos en 5), así que la altura es uniforme.
- Planta tipo SUPUESTA (NIST no da planos): dos rellanos de 4×4 m, pasillo de 24×2 m y 7 despachos (la del `code/edificio.toml`).
  Puerta pasillo-escalera = ancho de la escalera; puerta a la calle (`ancho_principal`) = 0,91 m; resto de puertas 0,8 m.
- Estar en la planta 2 de 4A: el vestíbulo y su recorrido hasta la calle NO se modelan (la salida a la calle está en el rellano de la planta 0).
- Todo lo demás es el modelo final: velocidad en escalera N(0,51; 0,18) truncada, v(D), s = 1/(1,03 W).
- Sensibilidad opcional (retardo 230 s, k variado): no se ha hecho.
