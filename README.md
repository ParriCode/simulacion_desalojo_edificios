# simulacion_desalojo_edificios
Prácticas de la asignatura de simulación. El modelo a construir será una simulación del tiempo de  desalojo de edificios con visualización 3D en tiempo real.

## Ejecución y resultados

Desde la raíz del repositorio, ejecuta `cargo run --manifest-path code/Cargo.toml`. El edificio de ejemplo carga a los ocupantes, completa una réplica y abre la ventana de reproducción. **Ver resultados** muestra las métricas de esa réplica. Cada ejecución escribe `resultados.csv` en el directorio desde el que se lanzó el programa y sustituye el CSV anterior.

El CSV usa las columnas `metrica,puerta,tipo,valor`. Las filas globales dejan vacías las columnas de puerta y tipo. Las filas por salida incluyen el identificador que aparece en el grafo. Los tiempos se expresan en segundos desde la alarma. T95 es el instante de salida de la primera persona que alcanza al menos el 95 % del total evacuado. T100 corresponde a la última evacuación. El resumen calcula esos instantes a partir de los sucesos exactos.

## Código de la simulación

| Archivo | Responsabilidad |
| --- | --- |
| [main.rs](code/src/main.rs) | Construye el edificio de ejemplo, ejecuta la réplica, exporta el CSV e inicia Macroquad. |
| [model/mod.rs](code/src/model/mod.rs) | Declara los módulos de entidades, recursos y reglas del edificio. |
| [model/entitys.rs](code/src/model/entitys.rs) | Guarda la ubicación de cada ocupante, su salida asignada, el retardo de reacción y el instante de evacuación. |
| [model/resources.rs](code/src/model/resources.rs) | Define los tipos de sala, calcula su tiempo de recorrido y genera los pasos de Hawkes de cada puerta. |
| [model/system.rs](code/src/model/system.rs) | Valida el grafo, calcula los pesos mediante Dijkstra, sortea la salida y el retardo de cada persona y aplica el criterio voraz al asignar los servicios. |
| [simulation.rs](code/src/simulation.rs) | Avanza la réplica y captura un fotograma por segundo para la interfaz. |
| [result.rs](code/src/result.rs) | Agrega los tiempos finales, cuenta los evacuados por salida y escribe el CSV. |
| [interface.rs](code/src/interface.rs) | Dibuja el grafo, reproduce los fotogramas y muestra el panel de resultados. |

Cada módulo, estructura y campo del simulador tiene documentación en el código. Para consultarla en HTML, ejecuta `cargo doc --manifest-path code/Cargo.toml --document-private-items --open`.
