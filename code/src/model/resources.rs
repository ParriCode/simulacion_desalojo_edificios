//! # Recursos del modelo: salas con su cola común, puertas, escaleras y lista de sucesos
//!
//! Cada sala (habitación, pasillo o rellano) es un servidor (`Server`) con una
//! cola común FIFO y $c$ canales en paralelo, sus puertas (D12). Como en una
//! heladería, la sala es el mostrador, quienes están en ella listos para salir
//! forman una única cola y cada puerta es un empleado que atiende a una persona
//! a la vez; no hace falta usar todas. La cola se ordena por el instante en que
//! cada persona quedó lista para salir: al acabar el retardo en su habitación
//! inicial o al llegar al punto de entrada de la sala. Se atiende al primero de
//! la cola cuya puerta de ruta esté libre; quien tiene su puerta ocupada no
//! pierde su puesto.
//!
//! El servicio es solo cruzar la puerta: $s = 1 / ("flujo" dot W)$, o el
//! `tiempo_cruce` fijo si se da. Hasta la puerta se anda antes, sin ocupar
//! canal (la persona entra en la cola al llegar a ella). Una puerta une dos salas y es
//! canal de la que se deja, sea cual sea el sentido, con un solo indicador de
//! ocupación (`Door::busy`). Hay una `Door` por cada conexión de tipo puerta de
//! cada planta (`DoorKind::Interior`) y una por cada puerta a la calle
//! (`DoorKind::Street`). Al pie de cada escalera, la calle es otro servidor con
//! un único canal, su puerta, y servicio $s = 1 / ("flujo" dot W)$ ($d = 0$).
//! Los pasos no son canales. No hay rachas de salida (D17).
//!
//! `QueueStats` acumula, por servidor, cuántas personas han empezado a ser
//! atendidas, la suma y el máximo de la espera en cola y el tamaño máximo de
//! la cola (sin contar a quien está en servicio). `DoorStats` acumula, por
//! puerta, las personas que la han cruzado, el tiempo que ha estado ocupada y
//! el primer inicio y el último fin de servicio, de los que sale el flujo medio.
//!
//! La escalera no tiene cola (D9): cada persona tarda $f dot ell / v$ en bajar.
//! `StairStats` guarda los instantes en que llegan abajo quienes bajan desde una
//! planta superior, para saber cada cuántos segundos sale una persona.
//!
//! `EventQueue` es la lista de sucesos: un montículo de mínimos ordenado por
//! instante y, a igualdad de instante, por orden de programación, lo que hace la
//! réplica determinista para una semilla dada.

use super::entitys::ExitKind;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

/// Tiempo de cruce de una puerta, $s = 1 / ("flujo" dot W)$ (D12).
pub fn service_time(door_flow: f64, width: f64) -> f64 {
    1.0 / (door_flow * width)
}

/// Clase de puerta según lo que hay al otro lado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    /// Puerta entre dos salas de una planta; guarda la conexión global.
    Interior { connection: usize },
    /// Puerta a la calle al pie de la escalera de esa salida.
    Street(ExitKind),
}

/// Acumuladores de una puerta (canal) durante la réplica.
#[derive(Debug, Clone, Default)]
pub struct DoorStats {
    /// Personas que han terminado su servicio en la puerta.
    pub served: usize,
    /// Tiempo total ocupada (s): suma de los servicios.
    pub busy_time: f64,
    /// Primer inicio y último fin de servicio (s).
    pub first_start: Option<f64>,
    pub last_end: Option<f64>,
}

impl DoorStats {
    /// Flujo medio: atendidos / (último fin − primer inicio), en personas/s.
    pub fn mean_flow(&self) -> Option<f64> {
        let (start, end) = (self.first_start?, self.last_end?);
        (end > start).then(|| self.served as f64 / (end - start))
    }
}

/// Canal de servicio de capacidad 1: una puerta.
#[derive(Debug, Clone)]
pub struct Door {
    pub kind: DoorKind,
    /// Ancho $W$ (m).
    pub width: f64,
    /// Tiempo de cruce $s = 1 / ("flujo" dot W)$ (s), la parte fija del servicio.
    pub service: f64,
    /// Persona en servicio en este canal.
    pub(crate) busy: Option<usize>,
    pub stats: DoorStats,
}

impl Door {
    /// `crossing` fija el tiempo de cruce (s); si es `None`, $1 / (flujo dot W)$.
    pub fn new(kind: DoorKind, width: f64, door_flow: f64, crossing: Option<f64>) -> Self {
        Self {
            kind,
            width,
            service: crossing.unwrap_or_else(|| service_time(door_flow, width)),
            busy: None,
            stats: DoorStats::default(),
        }
    }
}

/// Qué atiende un servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerKind {
    /// Sala (nodo global): sus canales son sus puertas.
    Node(usize),
    /// Calle al pie de la escalera de esa salida: un canal, su puerta.
    Street(ExitKind),
}

/// Acumuladores de la cola común de un servidor.
#[derive(Debug, Clone, Default)]
pub struct QueueStats {
    /// Personas que han empezado a ser atendidas.
    pub served: usize,
    /// Suma y máximo de las esperas en la cola (s).
    pub wait_sum: f64,
    pub wait_max: f64,
    /// Mayor número de personas esperando a la vez, sin contar a quien está en servicio.
    pub max_queue: usize,
}

impl QueueStats {
    /// Espera media en la cola de quienes ya han sido atendidos (s).
    pub fn mean_wait(&self) -> Option<f64> {
        (self.served > 0).then(|| self.wait_sum / self.served as f64)
    }
}

/// Servidor con cola común FIFO y $c$ canales (puertas) en paralelo.
#[derive(Debug, Clone)]
pub struct Server {
    pub kind: ServerKind,
    /// Puertas que son canales del servidor, por índice de puerta.
    pub channels: Vec<usize>,
    /// Personas esperando, por el instante en que quedaron listas para salir.
    pub(crate) queue: VecDeque<usize>,
    pub stats: QueueStats,
}

impl Server {
    pub fn new(kind: ServerKind, channels: Vec<usize>) -> Self {
        Self { kind, channels, queue: VecDeque::new(), stats: QueueStats::default() }
    }

    /// Personas en la cola común, empezando por la cabeza.
    pub fn queue(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.queue.iter().copied()
    }
}

/// Llegadas abajo por una escalera.
#[derive(Debug, Clone)]
pub struct StairStats {
    pub exit: ExitKind,
    /// Instantes en que llegan a la puerta de la calle quienes bajan (f > 0).
    pub arrivals: Vec<f64>,
}

impl StairStats {
    pub fn new(exit: ExitKind) -> Self {
        Self { exit, arrivals: Vec::new() }
    }

    /// Intervalo medio entre llegadas abajo (s): cada cuántos segundos sale una persona.
    pub fn mean_interval(&self) -> Option<f64> {
        let first = self.arrivals.iter().copied().min_by(f64::total_cmp)?;
        let last = self.arrivals.iter().copied().max_by(f64::total_cmp)?;
        (self.arrivals.len() > 1).then(|| (last - first) / (self.arrivals.len() - 1) as f64)
    }
}

/// Sucesos del modelo (tabla de sucesos).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Fin del retardo $R_i$ de la persona.
    ReactionEnd { person: usize },
    /// La persona termina el tramo que anda sin canal dentro de su nodo: llega
    /// al punto de un paso o al centro del rellano de su escalera.
    LegEnd { person: usize },
    /// La persona llega al punto de entrada de `to` desde `from` (tras cruzar
    /// una puerta o un paso).
    NodeArrival { person: usize, from: usize, to: usize },
    /// Termina el servicio del canal (puerta) `door`: quien lo ocupaba la ha
    /// cruzado.
    ServiceEnd { door: usize },
    /// La persona llega abajo y se pone en la cola de la puerta a la calle de `exit`.
    StreetArrival { person: usize, exit: ExitKind },
}

#[derive(Debug, Clone, Copy)]
struct Scheduled {
    time: f64,
    sequence: u64,
    event: Event,
}

impl PartialEq for Scheduled {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Scheduled {}

impl PartialOrd for Scheduled {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Scheduled {
    /// Orden invertido: el montículo de máximos devuelve el suceso más temprano.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .time
            .total_cmp(&self.time)
            .then(other.sequence.cmp(&self.sequence))
    }
}

/// Lista de sucesos ordenada por (instante, orden de programación).
#[derive(Debug, Default)]
pub struct EventQueue {
    heap: BinaryHeap<Scheduled>,
    sequence: u64,
}

impl EventQueue {
    pub fn schedule(&mut self, time: f64, event: Event) {
        self.heap.push(Scheduled { time, sequence: self.sequence, event });
        self.sequence += 1;
    }

    /// Instante del siguiente suceso.
    pub fn peek_time(&self) -> Option<f64> {
        self.heap.peek().map(|scheduled| scheduled.time)
    }

    pub fn pop(&mut self) -> Option<(f64, Event)> {
        self.heap.pop().map(|scheduled| (scheduled.time, scheduled.event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_time_is_inverse_of_flow_times_width() {
        assert!((service_time(1.03, 0.8) - 1.0 / 0.824).abs() < 1e-12);
        assert!((service_time(1.03, 0.8) - 1.2136).abs() < 1e-4);
    }

    #[test]
    fn events_leave_in_time_order_and_fifo_on_ties() {
        let mut queue = EventQueue::default();
        queue.schedule(2.0, Event::ServiceEnd { door: 0 });
        queue.schedule(1.0, Event::ServiceEnd { door: 1 });
        queue.schedule(1.0, Event::ServiceEnd { door: 2 });
        let order: Vec<_> = std::iter::from_fn(|| queue.pop()).collect();
        assert_eq!(
            order,
            vec![
                (1.0, Event::ServiceEnd { door: 1 }),
                (1.0, Event::ServiceEnd { door: 2 }),
                (2.0, Event::ServiceEnd { door: 0 }),
            ]
        );
    }
}
