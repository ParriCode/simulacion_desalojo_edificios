//! # Organización del modelo de evacuación
//!
//! Este archivo declara los tres módulos que componen el modelo. `entitys`
//! describe a cada persona y su ubicación. `resources` define las salas, los
//! nodos de puerta y la distribución de los intervalos de paso. `system` reúne
//! esas piezas en un edificio y decide cuándo empieza a moverse cada persona,
//! qué puerta usa y cuándo llega al exterior.
//!
//! La simulación consulta el estado de ese edificio para capturar fotogramas.
//! La interfaz usa esos fotogramas para dibujar la evacuación, y el módulo de
//! resultados consulta el estado final para calcular las métricas.

pub mod entitys;
pub mod resources;
pub mod system;
