//! # Organización del modelo de evacuación
//!
//! `config` lee y valida `edificio.toml`: la planta tipo (salas con área y
//! conexiones con longitud), el número de plantas y personas y los parámetros.
//! `entitys` describe a la persona, sus atributos y su ubicación. `resources`
//! define las puertas (canales con cola FIFO y tiempo de paso constante), las
//! estadísticas de escalera y la lista de sucesos. `system` construye el
//! edificio de una réplica y ejecuta sus sucesos: fin de reacción, llegada a
//! nodo, fin de servicio de puerta y llegada a la puerta de la calle.
//!
//! La simulación consulta el estado del edificio para capturar fotogramas, la
//! interfaz los dibuja y el módulo de resultados calcula las métricas finales.

pub mod config;
pub mod entitys;
pub mod resources;
pub mod system;
