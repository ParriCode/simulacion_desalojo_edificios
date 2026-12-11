# Simulación de desalojo de edificios

Simulador de sucesos discretos del tiempo de desalojo de un edificio de oficinas de varias plantas,
con visualización 3D de la evacuación. Práctica de la asignatura de Simulación (Universidad de Jaén).

La documentación completa (modelo, decisiones, implementación y experimentos) está en
[`docs/main.pdf`](docs/main.pdf).

## Descarga

Descarga el ejecutable de tu sistema desde la página de *Releases* del repositorio:

| Sistema | Archivo |
| --- | --- |
| Linux (x86_64) | `simulacion_desalojo` |
| Windows (x86_64) | `simulacion_desalojo.exe` |

No hace falta instalar nada más. En Linux, dale permiso de ejecución la primera vez:

```sh
chmod +x simulacion_desalojo
```

## Ejecución

```sh
./simulacion_desalojo                                   # usa ./edificio.toml, con ventana
./simulacion_desalojo ruta/plano.toml                   # otro plano
./simulacion_desalojo ruta/plano.toml --sin-interfaz    # solo resumen por consola y CSV
```

En Windows se usa igual con `simulacion_desalojo.exe`.

- El primer argumento que no empieza por `--` es la ruta del plano. Si no se indica, se busca
  `edificio.toml` en el directorio actual; si tampoco existe, se usa el edificio de ejemplo incluido
  en el ejecutable (5 plantas, 30 personas por planta, semilla 2026).
- Cada ejecución imprime un resumen por réplica ($T_{95}$, $T_{100}$, uso de cada salida) y escribe
  `resultados.csv` en el directorio desde el que se lanza, con las columnas
  `replica,metrica,elemento,valor`.
- Con interfaz, la ventana reproduce la réplica 0: vista 3D del edificio, plano de cada planta,
  tarjetas con el cálculo de cada persona, sala o puerta al pasar el ratón y un menú de ajustes para
  cambiar los parámetros y volver a simular.

## Describir un edificio

El plano se describe en un archivo TOML. [`code/edificio.toml`](code/edificio.toml) es un ejemplo
comentado; las secciones son:

- `[edificio]`: plantas, personas por planta (un número o una lista, una por planta), semilla y
  réplicas (40 por defecto).
- `[escalera]` (opcional): país del perfil por defecto (`"España"`) y, si se conocen, altura entre
  plantas, contrahuella, huella y ancho.
- `[parametros]` (opcional): parámetros del modelo (retardo, elección de salida, velocidades, puertas).
- `[[sala]]` y `[[conexion]]`: salas rectangulares de la planta tipo y las puertas o pasos que las unen.

## Experimentos

[`experiments/`](experiments) contiene los planos, resultados y resúmenes de los experimentos E1 a E4
descritos en la documentación. Para repetirlos, copia el ejecutable de Linux en la raíz del repositorio
(o indica otro con `BIN=/ruta/al/ejecutable`) y lanza `experiments/e1/run.sh` o `experiments/e2/run.sh`
(necesitan `bash` y `python3`).

## Compilar desde el código

Con Rust 1.85 o posterior:

```sh
cd code
cargo build --release   # deja el ejecutable en code/target/release/simulacion_desalojo
```

## Autores

César Moreno Cabello y Jose Luis Parrilla Fuentes.
