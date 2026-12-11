pub fn service_time(door_flow: f64, width: f64) -> f64 {}
#[layout(level = 3, order = 3)]
pub enum DoorKind {
    Interior { connection: usize },
    Street(ExitKind),
}
#[layout(level = 2, order = 1)]
pub struct DoorStats {
    pub served: usize,
    pub busy_time: f64,
    pub first_start: Option<f64>,
    pub last_end: Option<f64>,
}
impl DoorStats {
    pub fn mean_flow(&self) -> Option<f64> {}
}
#[layout(level = 1, order = 1)]
pub struct Door {
    pub kind: DoorKind,
    pub width: f64,
    pub service: f64,
    pub(crate) busy: Option<usize>,
    pub stats: DoorStats,
}
impl Door {
    pub fn new(kind: DoorKind, width: f64, door_flow: f64, crossing: Option<f64>) -> Self {}
}
pub enum ServerKind {
    Node(usize),
    Street(ExitKind),
}
pub struct QueueStats {
    pub served: usize,
    pub wait_sum: f64,
    pub wait_max: f64,
    pub max_queue: usize,
}
impl QueueStats {
    pub fn mean_wait(&self) -> Option<f64> {}
}
pub struct Server {
    pub kind: ServerKind,
    pub channels: Vec<usize>,
    pub(crate) queue: VecDeque<usize>,
    pub stats: QueueStats,
}
impl Server {
    pub fn new(kind: ServerKind, channels: Vec<usize>) -> Self {}
    pub fn queue(&self) -> impl ExactSizeIterator<Item = usize> + '_ {}
}
#[layout(level = 1, order = 3)]
pub struct StairStats {
    pub exit: ExitKind,
    pub arrivals: Vec<f64>,
}
impl StairStats {
    pub fn new(exit: ExitKind) -> Self {}
    pub fn mean_interval(&self) -> Option<f64> {}
}
#[layout(level = 2, order = 2)]
pub enum Event {
    ReactionEnd { person: usize },
    LegEnd { person: usize },
    NodeArrival { person: usize, from: usize, to: usize },
    ServiceEnd { door: usize },
    StreetArrival { person: usize, exit: ExitKind },
}
#[layout(level = 2, order = 3)]
struct Scheduled {
    time: f64,
    sequence: u64,
    event: Event,
}
#[layout(level = 1, order = 2)]
pub struct EventQueue {
    heap: BinaryHeap<Scheduled>,
    sequence: u64,
}
impl EventQueue {
    pub fn schedule(&mut self, time: f64, event: Event) {}
    pub fn peek_time(&self) -> Option<f64> {}
    pub fn pop(&mut self) -> Option<(f64, Event)> {}
}
