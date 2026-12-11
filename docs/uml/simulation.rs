#[layout(level = 2, order = 0)]
pub struct PersonState {
    pub id: u32,
    pub location: Location,
    pub next_step: usize,
    pub queue_wait: f64,
}
#[layout(level = 1, order = 0)]
pub struct SimulationFrame {
    pub time: u64,
    pub people: Vec<PersonState>,
    pub door_served: Vec<usize>,
    pub queues: Vec<Vec<u32>>,
}
impl SimulationFrame {
    fn capture(building: &Building, time: u64) -> Self {}
}
#[layout(level = 0, order = 1)]
pub struct Simulation {
    building: Building,
    frames: Vec<SimulationFrame>,
}
impl Simulation {
    pub fn new(building: Building) -> Self {}
    pub fn step(&mut self) -> bool {}
    pub fn run(&mut self) -> u64 {}
    pub fn frames(&self) -> &[SimulationFrame] {}
    pub fn building(&self) -> &Building {}
}
pub fn run_headless(mut building: Building) -> Building {}
