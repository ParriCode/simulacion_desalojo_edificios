#[layout(level = 2, order = 1)]
pub enum Target {
    Person(u32),
    Door(usize),
    Room(usize),
    Stair(ExitKind),
    Floor(usize),
}
impl Target {
    fn priority(self) -> u8 {}
}
#[layout(level = 3, order = 2)]
enum Shape {
    Rect(Rect),
    Circle(Vec2, f32),
}
#[layout(level = 2, order = 0)]
pub struct Hits {
    items: Vec<(Shape, Target)>,
}
impl Hits {
    pub fn push_rect(&mut self, area: Rect, target: Target) {}
    pub fn push_circle(&mut self, center: Vec2, radius: f32, target: Target) {}
    pub fn resolve(&self, point: Vec2) -> Option<(Target, Rect)> {}
}
#[layout(level = 3, order = 1)]
pub struct Line {
    pub text: String,
    pub help: Option<String>,
}
impl Line {
    fn plain(text: impl Into<String>) -> Self {}
    fn timed(text: impl Into<String>, help: String) -> Self {}
}
#[layout(level = 2, order = 2)]
pub struct Card {
    pub title: String,
    pub corner: Option<String>,
    pub hero: Option<Line>,
    pub lines: Vec<Line>,
    pub table: Vec<(String, String)>,
}
pub fn num(value: f64, decimals: usize) -> String {}
fn short(value: f64) -> String {}
pub fn service_help(flow: f64, width: f64, service: f64) -> String {}
pub fn crossing_help(params: &Parameters, width: f64, service: f64) -> String {}
pub fn street_service_help(flow: f64, width: f64, total: f64) -> String {}
pub fn busy_doors(frame: &SimulationFrame) -> HashSet<usize> {}
pub fn reaction_help(params: &Parameters, value: f64) -> String {}
fn short3(value: f64) -> String {}
pub fn stair_help(floor: usize, profile: &StairProfile, speed: f64, time: f64) -> String {}
pub fn p_main_help(params: &Parameters, d_main: Option<f64>, d_emergency: Option<f64>, p: f64) -> String {}
pub fn distance_help(plan: &FloorPlan, name: &str, from: usize, stair: Option<usize>) -> String {}
pub fn interval_help(arrivals: &[f64]) -> String {}
pub fn wait_help(done: &[f64], current: f64, total: f64) -> String {}
pub fn exit_help(arrival: f64, wait: f64, service: f64, exit: f64) -> String {}
pub fn exit_corner(exit: ExitKind) -> String {}
fn node_name(plan: &FloorPlan, node: usize) -> &str {}
fn connection_text(plan: &FloorPlan, local: usize, from_local: usize) -> String {}
pub fn door_name(building: &Building, door: usize) -> String {}
pub fn next_door_text(plan: &FloorPlan, person: &Person, state: &PersonState) -> String {}
pub fn current_floor(building: &Building, location: &Location, time: f64) -> String {}
pub fn person_card(scene: &Scene, id: u32) -> Option<Card> {}
fn service_line(prefix: &str, width: f64, service: f64, params: &Parameters) -> Line {}
pub fn room_card(scene: &Scene, node: usize) -> Option<Card> {}
pub fn door_card(scene: &Scene, door: usize) -> Option<Card> {}
pub fn arrivals_until(stats: &StairStats, time: f64) -> Vec<f64> {}
pub fn stair_card(scene: &Scene, exit: ExitKind) -> Option<Card> {}
pub fn floor_card(occupancy: usize, floor: usize, opened: bool) -> Card {}
const LINE_SIZE: f32 = 16.0;
const HELP_SIZE: f32 = 15.0;
const HERO_SIZE: f32 = 32.0;
const ICON_RADIUS: f32 = 7.0;
fn text_width(text: &str, size: f32) -> f32 {}
fn draw_help_icon(center: Vec2, active: bool) {}
pub fn draw_card(card: &Card, help: bool, mouse: Vec2) {}
