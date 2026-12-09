//! # Entidad Persona y su ubicación
//!
//! `Person` guarda los atributos de la entidad del modelo (tabla de elementos):
//! planta $f$, habitación inicial, retardo $R_i$, distancias $d_P$ y $d_E$ a las
//! dos escaleras, probabilidad $p_"princ"$, salida elegida, ruta (lista de
//! conexiones), velocidad y tiempo de escalera $t_"esc,i"$, llegada a la puerta
//! de la calle $t_"ll,i"$, salida $t_"sal,i"$ y espera acumulada en colas.
//! Los atributos que se deciden en «Fin de reacción» valen `None` hasta entonces.
//!
//! `Location` dice dónde está la persona en cada instante. Las variantes con
//! `start` y `end` permiten a la interfaz interpolar la posición entre sucesos.

/// Salida a la calle elegida por una persona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExitKind {
    Main,
    Emergency,
}

impl ExitKind {
    pub fn label(self) -> &'static str {
        match self {
            ExitKind::Main => "Principal",
            ExitKind::Emergency => "Emergencia",
        }
    }
}

/// Ubicación de una persona. Los nodos, conexiones y puertas son índices
/// globales del edificio (ver `Building`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Location {
    /// En su habitación inicial, antes de terminar el retardo.
    Reacting { node: usize },
    /// En la cola de una puerta. `node` es la sala que deja (`None` en la calle,
    /// ante la puerta de salida tras bajar la escalera).
    DoorQueue { door: usize, node: Option<usize> },
    /// Cruzando una puerta durante su tiempo de servicio $s$.
    Crossing {
        door: usize,
        node: Option<usize>,
        start: f64,
        end: f64,
    },
    /// Recorriendo un paso de `from` a `to`.
    Walking {
        connection: usize,
        from: usize,
        to: usize,
        start: f64,
        end: f64,
    },
    /// Bajando la escalera de `exit` desde la planta `floor`.
    Stairs {
        exit: ExitKind,
        floor: usize,
        start: f64,
        end: f64,
    },
    /// Fuera del edificio.
    Outside,
}

/// Entidad del modelo. Los campos son de solo lectura fuera del módulo `system`.
#[derive(Debug, Clone)]
pub struct Person {
    pub id: u32,
    /// Planta $f$ (0 = planta baja).
    pub floor: usize,
    /// Habitación inicial (índice global de nodo).
    pub start_node: usize,
    /// Retardo de reacción $R_i$ (s).
    pub reaction: f64,
    /// Distancias $d_P$ y $d_E$ a las escaleras (m), si son accesibles.
    pub d_main: Option<f64>,
    pub d_emergency: Option<f64>,
    /// Probabilidad de elegir la principal usada en el sorteo.
    pub p_main: Option<f64>,
    /// Salida sorteada en «Fin de reacción».
    pub exit: Option<ExitKind>,
    /// Ruta fija hasta la escalera, como conexiones globales.
    pub route: Vec<usize>,
    /// Índice en `route` de la siguiente conexión que tomará.
    pub next_step: usize,
    /// Velocidad en escalera $v$ (m/s) y tiempo de bajada $t_"esc,i"$ (s).
    pub stair_speed: Option<f64>,
    pub stair_time: Option<f64>,
    /// Llegada a la puerta de la calle $t_"ll,i"$ (s).
    pub door_arrival: Option<f64>,
    /// Salida al exterior $t_"sal,i"$ (s).
    pub evacuated_at: Option<f64>,
    /// Suma de las esperas en las colas de todas las puertas (s).
    pub queue_wait: f64,
    pub location: Location,
    /// Instante en que entró en la cola actual.
    pub(crate) queued_at: f64,
}

impl Person {
    pub fn new(id: u32, floor: usize, start_node: usize, reaction: f64) -> Self {
        Self {
            id,
            floor,
            start_node,
            reaction,
            d_main: None,
            d_emergency: None,
            p_main: None,
            exit: None,
            route: Vec::new(),
            next_step: 0,
            stair_speed: None,
            stair_time: None,
            door_arrival: None,
            evacuated_at: None,
            queue_wait: 0.0,
            location: Location::Reacting { node: start_node },
            queued_at: 0.0,
        }
    }

    pub fn is_active(&self) -> bool {
        self.evacuated_at.is_none()
    }

    /// Siguiente conexión de su ruta, si le queda alguna en la planta.
    pub fn next_connection(&self) -> Option<usize> {
        self.route.get(self.next_step).copied()
    }
}
