//! # Entidad Persona y su ubicación
//!
//! `Person` guarda los atributos de la entidad del modelo (tabla de elementos):
//! planta $f$, habitación inicial, retardo $R_i$, distancias $d_P$ y $d_E$ a las
//! dos escaleras, probabilidad $p_"princ"$, salida elegida, ruta (lista de
//! conexiones), velocidad y tiempo de escalera $t_"esc,i"$, llegada a la puerta
//! de la calle $t_"ll,i"$, salida $t_"sal,i"$ y espera acumulada en colas.
//! La salida, la ruta, $p_"princ"$ y el tiempo de escalera se deciden en el
//! «Inicio de la simulación» ($t = 0$) y llegan a `Person::new` en un `Decision`.
//! `waits` guarda cada espera en cola para poder explicar la espera acumulada.
//!
//! `Location` dice dónde está la persona en cada instante: reaccionando, en la
//! cola común de su sala o de la calle (`InQueue`), en servicio en un canal
//! (`InService`: anda hasta la puerta y la cruza), andando sin canal hacia un
//! paso o el centro del rellano, bajando la escalera o fuera. Las variantes con
//! `start` y `end` permiten a la interfaz interpolar la posición entre sucesos
//! con sus puntos de partida y llegada (`Location::point_at`).

use super::config::Point;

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
/// globales del edificio (ver `Building`); los puntos, metros de la planta tipo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Location {
    /// En su habitación inicial, antes de terminar el retardo.
    Reacting { node: usize },
    /// En la cola común del servidor `server`, lista para salir. `node` es la
    /// sala en que espera (`None` en la calle, ante la puerta de salida tras
    /// bajar la escalera) y `at`, el punto desde el que saldrá: el centro de su
    /// habitación inicial o el punto por el que entró en la sala.
    InQueue {
        server: usize,
        node: Option<usize>,
        at: Point,
    },
    /// En servicio en el canal `door` de su sala: anda en línea recta de `from`
    /// hasta el punto de la puerta `to` a `speed` ($v(D)$ al empezar) y la
    /// cruza en $s$. Ocupa el canal de `start` a `end`. En la calle `from` y
    /// `to` coinciden (d = 0) y `node` es `None`.
    InService {
        door: usize,
        node: Option<usize>,
        from: Point,
        to: Point,
        speed: f64,
        start: f64,
        end: f64,
    },
    /// Andando sin canal en línea recta dentro del nodo `node`, de `from` a
    /// `to`, a la velocidad $v(D)$ del nodo: hacia un paso o, en el rellano de
    /// su escalera, hacia su centro. Al cruzar un paso con `largo` > 0, `from`
    /// y `to` son el mismo punto (el del paso) y `node` es la sala que deja.
    Walking {
        node: usize,
        from: Point,
        to: Point,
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

impl Location {
    /// Posición en el plano en el instante `time` mientras se anda o se está
    /// en servicio: interpolada en el tramo y, en servicio, quieta en la
    /// puerta mientras la cruza. `None` en el resto de ubicaciones.
    pub fn point_at(&self, time: f64) -> Option<Point> {
        let (from, to, start, arrive) = match *self {
            Location::Walking { from, to, start, end, .. } => (from, to, start, end),
            Location::InService { from, to, speed, start, .. } => {
                (from, to, start, start + from.distance(to) / speed)
            }
            _ => return None,
        };
        let fraction = if arrive > start { ((time - start) / (arrive - start)).clamp(0.0, 1.0) } else { 1.0 };
        Some(Point::new(from.x + (to.x - from.x) * fraction, from.y + (to.y - from.y) * fraction))
    }
}

/// Decisiones que se toman en $t = 0$ para una persona (ver `Building::new`).
#[derive(Debug, Clone)]
pub struct Decision {
    pub d_main: Option<f64>,
    pub d_emergency: Option<f64>,
    pub p_main: f64,
    pub exit: ExitKind,
    pub route: Vec<usize>,
    pub stair_speed: f64,
    pub stair_time: f64,
}

/// Espera en una cola común, anotada al empezar el servicio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueueWait {
    /// Puerta (canal) que la atendió.
    pub door: usize,
    /// Instante en que empieza el servicio (fin de la espera).
    pub start: f64,
    pub wait: f64,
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
    pub p_main: f64,
    /// Salida sorteada en el inicio de la simulación.
    pub exit: ExitKind,
    /// Ruta fija hasta la escalera, como conexiones globales.
    pub route: Vec<usize>,
    /// Índice en `route` de la siguiente conexión que cruzará: hacia la que
    /// anda, por la que espera en la cola de su sala o en cuyo servicio está.
    /// Avanza al llegar al nodo siguiente.
    pub next_step: usize,
    /// Velocidad en escalera $v$ (m/s) y tiempo de bajada $t_"esc,i"$ (s).
    pub stair_speed: f64,
    pub stair_time: f64,
    /// Llegada a la puerta de la calle $t_"ll,i"$ (s).
    pub door_arrival: Option<f64>,
    /// Salida al exterior $t_"sal,i"$ (s).
    pub evacuated_at: Option<f64>,
    /// Suma de las esperas en las colas comunes de las salas y de la calle (s).
    pub queue_wait: f64,
    /// Cada espera terminada, en orden.
    pub waits: Vec<QueueWait>,
    pub location: Location,
    /// Instante en que entró en la cola actual.
    pub(crate) queued_at: f64,
}

impl Person {
    pub fn new(id: u32, floor: usize, start_node: usize, reaction: f64, decision: Decision) -> Self {
        Self {
            id,
            floor,
            start_node,
            reaction,
            d_main: decision.d_main,
            d_emergency: decision.d_emergency,
            p_main: decision.p_main,
            exit: decision.exit,
            route: decision.route,
            next_step: 0,
            stair_speed: decision.stair_speed,
            stair_time: decision.stair_time,
            door_arrival: None,
            evacuated_at: None,
            queue_wait: 0.0,
            waits: Vec::new(),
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
