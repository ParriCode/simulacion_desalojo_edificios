mod interface;
mod model;
mod result;
mod simulation;
const EXAMPLE: &str = include_str!("../edificio.toml");
fn window_conf() -> Conf {}
fn load_plan(path: Option<&str>) -> Result<FloorPlan, String> {}
fn print_result(replica: usize, result: &SimulationResult) {}
fn main() {}
