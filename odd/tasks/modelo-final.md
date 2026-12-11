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
- S9 (Parte II). Usuario: "Fijate en la parte I y actualiza la parte II." + "una vez terminado crea otro agente para documentarlo."

## Tasks

- T1 [S1-S8] worker: implementar en `code/` (config, system, settings, hover, building3d, edificio.toml, tests). Commit: pendiente.
- T2 [S1-S8] verify independiente (Risk item 3: cambia el formato de `edificio.toml`). Commit: —
- T3 [S9] worker documentación: Parte II de `docs/main.typ`, `docs/gen-uml.py` → `docs/uml/`, resultados regenerados. Commit: pendiente.

## Log

- L1 (petición original, literal): "Vamos con el ultimo empujon final, he actualizado la documentacion al resultado final, quiero que adaptes el codigo para que lo cumpla. Fijate en la parte I y actualiza la parte II. COmo variables he puesto el fondo y alto de los peldaños pero por defecto usan el estandar de cada pais, por ahora vamos a poner solo españa, eso se puede cambiar justo al resto de parametros (retraso inicial fijo, etc). Orquesta el codigo y crea los subagentes que veas convenientes, una vez terminado crea otro agente para documentarlo."
- L2 (análisis de huecos, explorador): el código usa ℓ = altura/(N_f−1) (`config.rs:476-482`), `altura` total en `[edificio]`; escalera_media/desviación 0,44/0,19; réplicas por defecto 1; `personas_por_planta` escalar; sin opción p_princ=1 ni tiempo de cruce fijo; `settings.rs` con 17 campos fijos. Retardo, v(D), puertas, logística, cola común y métricas ya coinciden.
- L3 (decisiones del orquestador): `altura` total se sustituye por `h_p` (altura entre plantas) dentro del perfil de escalera; país por defecto "España" (único disponible), con c, H, w, h_p sobrescribibles en TOML y en el menú de ajustes; cambiar de país restablece el perfil a su estándar. "retraso inicial fijo" se interpreta como ejemplo de parámetro ya editable (retardo_media), no como un parámetro nuevo.
