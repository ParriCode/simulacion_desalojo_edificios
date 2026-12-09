//! # Salas, puertas e intervalos de paso
//!
//! `Room::new` guarda la clase de espacio y su longitud en metros.
//! `Room::traversal_time` divide esa longitud por la velocidad de la clase:
//! 1,2 m/s en habitaciones y pasillos, 0,44 m/s en escaleras. El edificio usa el
//! resultado en los pesos de las rutas y como duración efectiva del recorrido
//! de cada persona.
//!
//! `Door::new` registra los extremos del nodo. Una puerta interior comunica
//! dos salas y una salida exterior tiene un solo extremo interior.
//! `DoorKind::label` comparte los nombres de las categorías entre la interfaz y
//! el CSV. `Door::reset` limpia el historial de pasos al preparar una réplica.
//!
//! `excitation_at` calcula cuánto influye el historial sobre la intensidad de
//! salida en un instante, aplicando el decaimiento exponencial. Bastan el último
//! instante y la excitación acumulada en él porque todas las contribuciones
//! decaen con la misma tasa. `next_departure` usa esa intensidad en el método
//! de rechazo de Ogata para sortear el siguiente paso, partiendo de la llegada
//! a la puerta. La salida principal multiplica la espera por 1,2. Cuando el
//! cruce ocurre, `record_departure` incorpora ese paso efectivo a la excitación
//! que condicionará los siguientes.

use rand::RngExt;
use rand_distr::Exp1;

/// Clase de espacio que determina su velocidad de recorrido.
#[derive(Clone, Copy)]
pub enum RoomKind {
    /// Habitación con velocidad de marcha de 1,2 m/s.
    Room,
    /// Pasillo modelado como sala, con velocidad de 1,2 m/s.
    Corridor,
    /// Tramo de escalera con velocidad de 0,44 m/s.
    Stairs,
}

/// Espacio interior que se atraviesa antes de cruzar una puerta.
pub struct Room {
    /// Clase utilizada para calcular la velocidad y rotular el grafo.
    pub kind: RoomKind,
    /// Longitud que recorre cada persona dentro de la sala, en metros.
    distance: f64,
}

impl Room {
    pub fn new(kind: RoomKind, distance: f64) -> Self {
        Self { kind, distance }
    }

    pub fn traversal_time(&self) -> f64 {
        let speed = match self.kind {
            RoomKind::Room | RoomKind::Corridor => 1.2,
            RoomKind::Stairs => 0.44,
        };
        self.distance / speed
    }
}

/// Categoría de puerta que distingue conexiones interiores y salidas exteriores.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    /// Conecta dos salas y admite el cruce en ambos sentidos.
    Interior,
    /// Da al exterior y multiplica por 1,2 el intervalo de Hawkes.
    MainExit,
    /// Da al exterior con el intervalo de Hawkes sin penalización.
    EmergencyExit,
}

impl DoorKind {
    /// Etiqueta compartida por el panel de resultados y el CSV.
    pub fn label(self) -> &'static str {
        match self {
            Self::Interior => "Interior",
            Self::MainExit => "Principal",
            Self::EmergencyExit => "Emergencia",
        }
    }
}

/// Nodo con una plaza de servicio compartida entre sus extremos.
pub struct Door {
    /// Categoría de la puerta.
    pub kind: DoorKind,
    /// Índice de una de las salas incidentes.
    pub room: usize,
    /// Índice de la segunda sala, o None cuando la puerta da al exterior.
    pub other_room: Option<usize>,
    /// Último cruce efectivo y excitación acumulada inmediatamente después de él.
    last_departure: Option<(f64, f64)>,
}

impl Door {
    pub fn new(kind: DoorKind, room: usize, other_room: Option<usize>) -> Self {
        Self {
            kind,
            room,
            other_room,
            last_departure: None,
        }
    }

    pub fn reset(&mut self) {
        self.last_departure = None;
    }

    fn excitation_at(&self, time: f64) -> f64 {
        const BETA: f64 = 0.57;
        // La contribución total decae exponencialmente entre dos salidas.
        self.last_departure.map_or(0.0, |(last, excitation)| {
            excitation * (-BETA * (time - last)).exp()
        })
    }

    pub fn record_departure(&mut self, time: f64) {
        const ALPHA: f64 = 0.38;
        self.last_departure = Some((time, self.excitation_at(time) + ALPHA));
    }

    pub fn next_departure(&self, start: f64) -> f64 {
        const MU: f64 = 0.14;
        let mut rng = rand::rng();
        let mut candidate = start;
        loop {
            let upper = MU + self.excitation_at(candidate);
            let increment: f64 = rng.sample(Exp1);
            candidate += increment / upper;
            let intensity = MU + self.excitation_at(candidate);
            if rng.random::<f64>() <= intensity / upper {
                let factor = match self.kind {
                    DoorKind::MainExit => 1.2,
                    DoorKind::Interior | DoorKind::EmergencyExit => 1.0,
                };
                return start + factor * (candidate - start);
            }
        }
    }
}
