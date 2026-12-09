//! # Persona y ubicación en el edificio
//!
//! `Location` representa las posiciones que se pueden observar en un fotograma.
//! `Room` abarca tres situaciones en la misma sala: la reacción inicial, la
//! espera en cola y el recorrido hasta la puerta. `Door` identifica el nodo donde
//! se espera el paso de Hawkes. `Outside` indica que el ocupante ya evacuó.
//!
//! `Person::new` registra la sala de origen, la salida ya sorteada y el retardo
//! de reacción calculado por el edificio. `get_id` identifica al ocupante en las
//! colas y los fotogramas. `location` permite consultar su posición, `exit` fija
//! la referencia para el encaminamiento y el recuento por puerta,
//! `reaction_delay` informa del tiempo inicial y `evacuated_at` expone el instante
//! exacto de salida cuando existe. `is_active` indica si ese instante sigue
//! pendiente, lo que permite decidir si la réplica debe continuar.
//!
//! `set_room` y `set_door` actualizan la posición tras un cruce interior o al
//! terminar un recorrido de sala. `evacuate` registra a la vez la posición
//! exterior y el tiempo del cruce definitivo, que usan las métricas finales.
//! El edificio decide cuándo aplicar estas transiciones.

/// Posición observable de una persona en un instante.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Location {
    /// Sala en la que reacciona, espera o camina. Contiene el índice de sala.
    Room(usize),
    /// Puerta en la que espera el paso de Hawkes. Contiene el índice de puerta.
    Door(usize),
    /// La persona ya cruzó su salida al exterior.
    Outside,
}

/// Ocupante con una salida asignada al inicio de la réplica.
pub struct Person {
    /// Identificador único dentro de la réplica.
    id: u32,
    /// Posición actual, que se copia en cada fotograma.
    location: Location,
    /// Índice de la puerta exterior elegida en el sorteo inicial.
    exit: usize,
    /// Segundos desde la alarma hasta que puede iniciar el recorrido.
    reaction_delay: u64,
    /// Instante exacto de evacuación en segundos, una vez cruzada la salida.
    evacuated_at: Option<f64>,
}

impl Person {
    pub fn new(id: u32, room_id: usize, exit: usize, reaction_delay: u64) -> Self {
        Self {
            id,
            location: Location::Room(room_id),
            exit,
            reaction_delay,
            evacuated_at: None,
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

    pub fn is_active(&self) -> bool {
        self.evacuated_at.is_none()
    }

    pub fn location(&self) -> Location {
        self.location
    }

    pub fn exit(&self) -> usize {
        self.exit
    }

    pub fn reaction_delay(&self) -> u64 {
        self.reaction_delay
    }

    pub fn evacuated_at(&self) -> Option<f64> {
        self.evacuated_at
    }

    pub fn set_room(&mut self, room_id: usize) {
        self.location = Location::Room(room_id);
    }

    pub fn set_door(&mut self, door_id: usize) {
        self.location = Location::Door(door_id);
    }

    pub fn evacuate(&mut self, time: f64) {
        self.location = Location::Outside;
        self.evacuated_at = Some(time);
    }
}
