#[layout(level = 2, order = 1)]
pub struct ExitResult {
    pub exit: ExitKind,
    pub door: usize,
    pub evacuated: usize,
    pub percent: f64,
    pub mean_wait: Option<f64>,
    pub max_wait: f64,
    pub max_queue: usize,
    pub mean_flow: Option<f64>,
}
#[layout(level = 2, order = 2)]
pub struct StairResult {
    pub exit: ExitKind,
    pub users: usize,
    pub mean_interval: Option<f64>,
}
#[layout(level = 1, order = 2)]
pub struct SimulationResult {
    pub seed: u64,
    pub population: usize,
    pub evacuated: usize,
    pub t95: f64,
    pub t100: f64,
    pub mean_evacuation: f64,
    pub mean_reaction: f64,
    pub mean_wait: f64,
    pub exits: Vec<ExitResult>,
    pub stairs: Vec<StairResult>,
}
impl SimulationResult {
    pub fn from_building(building: &Building) -> Option<Self> {}
}
pub fn mean_of(results: &[SimulationResult], metric: fn(&SimulationResult) -> f64) -> f64 {}
pub fn export_csv(results: &[SimulationResult], path: impl AsRef<Path>) -> io::Result<()> {}
fn optional(value: Option<f64>) -> String {}
pub fn write_csv(results: &[SimulationResult], writer: &mut impl Write) -> io::Result<()> {}
