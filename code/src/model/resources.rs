//! # Recursos del modelo: puertas, escaleras y lista de sucesos
//!
//! Las puertas son los únicos recursos con cola (D12). Cada sala atiende a
//! tantas personas a la vez como puertas tenga, y cada puerta es un canal de
//! capacidad 1 con cola FIFO: quien la cruza la ocupa un tiempo constante
//! $s = 1 / (1,03 dot W)$, con $W$ el ancho de esa puerta. Hay una `Door` por
//! cada conexión de tipo puerta de cada planta (`DoorKind::Interior`) y una por
//! cada puerta a la calle (`DoorKind::Street`), al pie de su escalera. Un mismo
//! canal sirve en los dos sentidos. No hay rachas de salida (D17): el ritmo de
//! la puerta solo depende de su ancho.
//!
//! `DoorStats` acumula lo que la réplica necesita para los resultados: personas
//! atendidas, suma y máximo de la espera en cola, tamaño máximo de la cola (sin
//! contar a quien cruza) y el primer inicio y el último fin de servicio, de los
//! que sale el flujo medio.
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

/// Tiempo de paso por una puerta, $s = 1 / ("flujo" dot W)$ (D12).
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

/// Acumuladores de una puerta durante la réplica.
#[derive(Debug, Clone, Default)]
pub struct DoorStats {
    /// Personas que han terminado de cruzar.
    pub served: usize,
    /// Suma y máximo de las esperas en cola (s).
    pub wait_sum: f64,
    pub wait_max: f64,
    /// Mayor número de personas esperando a la vez, sin contar a quien cruza.
    pub max_queue: usize,
    /// Primer inicio y último fin de servicio (s).
    pub first_start: Option<f64>,
    pub last_end: Option<f64>,
}

impl DoorStats {
    /// Espera media en cola de quienes han cruzado (s).
    pub fn mean_wait(&self) -> Option<f64> {
        (self.served > 0).then(|| self.wait_sum / self.served as f64)
    }

    /// Flujo medio: atendidos / (último fin − primer inicio), en personas/s.
    pub fn mean_flow(&self) -> Option<f64> {
        let (start, end) = (self.first_start?, self.last_end?);
        (end > start).then(|| self.served as f64 / (end - start))
    }
}

/// Canal de servicio de capacidad 1 con cola FIFO.
#[derive(Debug, Clone)]
pub struct Door {
    pub kind: DoorKind,
    /// Ancho $W$ (m).
    pub width: f64,
    /// Tiempo de paso $s$ (s).
    pub service: f64,
    /// Personas esperando, por orden de llegada.
    pub(crate) queue: VecDeque<usize>,
    /// Persona que la está cruzando.
    pub(crate) busy: Option<usize>,
    pub stats: DoorStats,
}

impl Door {
    pub fn new(kind: DoorKind, width: f64, door_flow: f64) -> Self {
        Self {
            kind,
            width,
            service: service_time(door_flow, width),
            queue: VecDeque::new(),
            busy: None,
            stats: DoorStats::default(),
        }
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
    /// La persona termina el tramo que anda dentro de su nodo: llega al punto
    /// de su siguiente conexión o al centro del rellano de su escalera.
    LegEnd { person: usize },
    /// La persona llega al punto de entrada de `to` desde `from` (tras cruzar
    /// una puerta o un paso).
    NodeArrival { person: usize, from: usize, to: usize },
    /// Termina el servicio de la puerta `door`.
    DoorServiceEnd { door: usize },
    /// La persona llega abajo y se pone ante la puerta a la calle de `exit`.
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
        queue.schedule(2.0, Event::DoorServiceEnd { door: 0 });
        queue.schedule(1.0, Event::DoorServiceEnd { door: 1 });
        queue.schedule(1.0, Event::DoorServiceEnd { door: 2 });
        let order: Vec<_> = std::iter::from_fn(|| queue.pop()).collect();
        assert_eq!(
            order,
            vec![
                (1.0, Event::DoorServiceEnd { door: 1 }),
                (1.0, Event::DoorServiceEnd { door: 2 }),
                (2.0, Event::DoorServiceEnd { door: 0 }),
            ]
        );
    }
}
