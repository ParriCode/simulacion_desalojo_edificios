# Modelo final: adaptar el código a la Parte I y actualizar la Parte II

Fuente de verdad: `docs/main.typ`, "Parte I: Modelo" (líneas ~140-525). El código (`code/`) debe cumplirla;
después se reescribe la "Parte II: Implementación" para describir el código final.
Rama: `feature/interfaz`. Comando de pruebas: `cd code && cargo test`.

## Specs

- S1 (escalera, D1). Doc `main.typ` tab-funciones: "Recorrido de escalera por planta: $ell = n sqrt((h_p / n)^2 + H^2) + pi w$, con $n = ceil(h_p / c)$. Perfil español por defecto ($c = "17,5"$ cm, $H = 28$ cm, $w = 1$ m, $h_p = "3,5"$ m): $ell approx "9,75"$ m." Tab-variables (entrada): "escalera: altura entre plantas $h_p$ y, si se conocen, contrahuella máxima $c$, huella $H$ y ancho $w$". Tiempo de escalera: "$t_"esc" = f dot ell / v$, con $f$ las plantas a bajar (0 en la planta baja)."
- S2 (perfil por país). Usuario: "COmo variables he puesto el fondo y alto de los peldaños pero por defecto usan el estandar de cada pais, por ahora vamos a poner solo españa, eso se puede cambiar justo al resto de parametros (retraso inicial fijo, etc)." Doc tab-variables (parámetros): "el perfil de escalera por defecto de cada país", "Ajustables en la configuración".
- S3 (velocidad en escalera, D9). Doc tab-dist: "Normal truncada (rechazo) | $mu = "0,51"$, $sigma = "0,18"$, en $["0,07"; "1,7"]$ m/s (media armónica 0,44 m/s)".
- S4 (réplicas). Doc sec-condiciones: "Se harán 40 por configuración".
- S5 (población por planta, E1). Doc E1: "permitir una población distinta en cada planta" (78, 151, 87 y 13; 329 en total), con $h_p approx "3,73"$ m.
- S6 (E3). Doc: "*E3. Todos por la salida principal.* Sobre el edificio de E1, $p_"princ" = 1$ frente a la logística."
- S7 (E4). Doc: "el ancho de las puertas (0,8 y 1,2 m) y el flujo alternativo de las puertas (0,93 s de cruce)."
- S8 (coherencia). Resto de Parte I (retardo Gamma k=2,3 media 101 s; v(D); s = 1/(1,03 W); logística; cola común FIFO; sucesos; salidas y acumuladores; $T_95$ = persona $ceil(0,95 N)$, $N$ total) se mantiene; comentarios del código que digan "servicio = d / v(D) + s" se corrigen: el tramo no ocupa canal, el servicio es solo $s$.
- S10 (experimentos). Usuario: "Recuerda realizar los experimentos, este es el documento" (adjunto: /home/cmc00150/Downloads/32-IJAERS-JUL-2018-18-ComputerSimulation.pdf, Gasparetto et al. 2018, Bloco A). Doc `main.typ` sec-experimentos E1-E4 (E1 Bloco A con retardo 101 s y 30 s; E2 NIST edificios 4, 5 y 8 frente a $T_95$ por escalera, listón ±17 %, retardo medio por escalera de la tabla 18; E3 $p_"princ" = 1$ sobre E1, se espera ≈ +20 % de $T_95$; E4 sensibilidad: retardo 101 y 141 s y su $k$, perfil de escalera y $h_p$, ancho de puertas 0,8 y 1,2 m, cruce 0,93 s). 40 réplicas por configuración.
- S9 (Parte II). Usuario: "Fijate en la parte I y actualiza la parte II." + "una vez terminado crea otro agente para documentarlo."

## Tasks

- T1 [S1-S8] worker: implementar en `code/` (config, system, settings, hover, building3d, edificio.toml, tests). Commit: c76cb9d.
- T2 [S1-S8] verify independiente (Risk item 3). PASS S1-S8. Commit: —
- T4 [S10] worker: E1, E3, E4 sobre Bloco A (`experiments/e1/`), métricas por puerta a la calle (primera, última salida, T95 por puerta) en `code/src/result.rs`. Commit: ver L6.
- T5 [S10] explore NIST TN1839 + worker E2 (`experiments/e2/`). Commit: ver L7.
- T3 [S9] worker documentación: Parte II de `docs/main.typ`, `docs/gen-uml.py` → `docs/uml/`, resultados regenerados. Commit: ver L8.

## Log

- L1 (petición original, literal): "Vamos con el ultimo empujon final, he actualizado la documentacion al resultado final, quiero que adaptes el codigo para que lo cumpla. Fijate en la parte I y actualiza la parte II. COmo variables he puesto el fondo y alto de los peldaños pero por defecto usan el estandar de cada pais, por ahora vamos a poner solo españa, eso se puede cambiar justo al resto de parametros (retraso inicial fijo, etc). Orquesta el codigo y crea los subagentes que veas convenientes, una vez terminado crea otro agente para documentarlo."
- L2 (análisis de huecos, explorador): el código usa ℓ = altura/(N_f−1) (`config.rs:476-482`), `altura` total en `[edificio]`; escalera_media/desviación 0,44/0,19; réplicas por defecto 1; `personas_por_planta` escalar; sin opción p_princ=1 ni tiempo de cruce fijo; `settings.rs` con 17 campos fijos. Retardo, v(D), puertas, logística, cola común y métricas ya coinciden.
- L3 (decisiones del orquestador): `altura` total se sustituye por `h_p` (altura entre plantas) dentro del perfil de escalera; país por defecto "España" (único disponible), con c, H, w, h_p sobrescribibles en TOML y en el menú de ajustes; cambiar de país restablece el perfil a su estándar. "retraso inicial fijo" se interpreta como ejemplo de parámetro ya editable (retardo_media), no como un parámetro nuevo.
- L4 (verify): PASS S1-S8, 78 tests. El worker rechazaba población 0 (no pedido): revertido por el orquestador, vuelve a valer. Revisión nativa: rechazada por el usuario para este candidato.
- L5 (usuario): "Recuerda realizar los experimentos, este es el documento" + PDF de Gasparetto et al. (2018).
- L6 (T4): E1a T95 283,7 ± 4,2 s, T100 464 s (simulacro 173 s); E1b (retardo 30) T95 138 s, T100 267 s; reparto 65,4/34,6 (simulacro 78,1/21,9); E3 +2,1 % (doc esperaba ≈ +20 %); E4 muy sensible a retardo (141 s: +31 %) y k, casi nada a escalera, h_p, anchos y cruce. Plano del Bloco A digitalizado a ojo (ver experiments/e1/README.md).
- L7 (T5): E2 T95 simulado vs medido: 4A 789 vs 564 (+40 %), 4B 763 vs 631 (+21 %), 5A 607 vs 601 (+1 %), 5B 562 vs 587 (−4 %), 8N 1093 vs 1043 (+5 %), 8S 1008 vs 922 (+9 %). 4 de 6 dentro de ±17 %. Supuestos: ocupación uniforme por planta, plano y anchos supuestos (ver experiments/e2/README.md).
- L8 (T3): Parte II reescrita (perfil por país, 23 campos de ajustes, mapeo de los 9 sucesos, tabla «Dónde se aplica la Parte I», resultados E1-E4, comparación y conclusiones); UML regenerado; typst compila sin errores.
