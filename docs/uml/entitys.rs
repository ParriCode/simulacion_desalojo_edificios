#[layout(level = 3, order = 0)]
pub enum ExitKind {
    Main,
    Emergency,
}
impl ExitKind {
    pub fn label(self) -> &'static str {}
}
#[layout(level = 2, order = 0)]
pub enum Location {
    Reacting { node: usize },
    DoorQueue { door: usize, node: Option<usize> },
    Crossing {
        door: usize,
        node: Option<usize>,
        start: f64,
        end: f64,
    },
    Walking {
        connection: usize,
        from: usize,
        to: usize,
        start: f64,
        end: f64,
    },
    Stairs {
        exit: ExitKind,
        floor: usize,
        start: f64,
        end: f64,
    },
    Outside,
}
#[layout(level = 3, order = 1)]
pub struct Decision {
    pub d_main: Option<f64>,
    pub d_emergency: Option<f64>,
    pub p_main: f64,
    pub exit: ExitKind,
    pub route: Vec<usize>,
    pub stair_speed: f64,
    pub stair_time: f64,
}
#[layout(level = 3, order = 2)]
pub struct QueueWait {
    pub door: usize,
    pub start: f64,
    pub wait: f64,
}
#[layout(level = 1, order = 0)]
pub struct Person {
    pub id: u32,
    pub floor: usize,
    pub start_node: usize,
    pub reaction: f64,
    pub d_main: Option<f64>,
    pub d_emergency: Option<f64>,
    pub p_main: f64,
    pub exit: ExitKind,
    pub route: Vec<usize>,
    pub next_step: usize,
    pub stair_speed: f64,
    pub stair_time: f64,
    pub door_arrival: Option<f64>,
    pub evacuated_at: Option<f64>,
    pub queue_wait: f64,
    pub waits: Vec<QueueWait>,
    pub location: Location,
    pub(crate) queued_at: f64,
}
impl Person {
    pub fn new(id: u32, floor: usize, start_node: usize, reaction: f64, decision: Decision) -> Self {}
    pub fn is_active(&self) -> bool {}
    pub fn next_connection(&self) -> Option<usize> {}
}
