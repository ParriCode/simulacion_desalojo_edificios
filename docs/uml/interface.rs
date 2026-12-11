mod building3d;
mod camera;
mod floor_graph;
mod hover;
mod settings;
const OUTLINE: Color = Color::new(0.36, 0.38, 0.40, 1.0);
const MUTED: Color = Color::new(0.60, 0.62, 0.64, 1.0);
const ACCENT: Color = Color::new(1.0, 0.84, 0.15, 1.0);
const REACTING: Color = Color::new(0.62, 0.52, 0.10, 1.0);
const SPEEDS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];
const START_YAW: f32 = 0.38;
#[layout(level = 1, order = 0)]
struct Playback {
    frame: usize,
    last_frame: usize,
    playing: bool,
    accumulator: f32,
    speed: usize,
}
impl Playback {
    fn new(frame_count: usize) -> Self {}
    fn seek(&mut self, frame: usize) {}
    fn toggle(&mut self) {}
    fn advance(&mut self, delta: f32) {}
}
#[layout(level = 1, order = 1)]
struct Scene<'a> {
    building: &'a Building,
    frame: &'a SimulationFrame,
    time: f64,
    interior_doors: &'a HashMap<usize, usize>,
}
#[layout(level = 1, order = 2)]
enum View {
    Building,
    Floor(usize),
}
#[layout(level = 0, order = 1)]
struct ViewState {
    view: View,
    focus: Option<usize>,
    animation: Option<CameraAnimation>,
    yaw: f32,
    pose: CameraPose,
}
impl ViewState {
    fn go(&mut self, view: View) {}
    fn opened(&self) -> Option<(usize, f32)> {}
}
fn scene_area() -> Rect {}
fn interior_doors(building: &Building) -> HashMap<usize, usize> {}
pub async fn run(mut simulation: Simulation, mut result: SimulationResult, csv_status: String) {}
fn handle_keys(playback: &mut Playback, views: &mut ViewState, floors: usize) {}
fn floor_occupancy(scene: &Scene, floors: usize) -> Vec<usize> {}
fn draw_hover(
    scene: &Scene,
    target: Target,
    zone: Rect,
    quads: &[[Vec2; 4]],
    occupancy: &[usize],
    view: View,
    mouse: Vec2,
    help: bool,
) {
    let card = match target {
        Target::Person(id) => hover::person_card(scene, id),
        Target::Door(door) => hover::door_card(scene, door),
        Target::Room(node) => hover::room_card(scene, node),
        Target::Stair(exit) => hover::stair_card(scene, exit),
        Target::Floor(floor) => {
            if let Some(quad) = quads.get(floor) {
                for index in 0..4 {
                    let (a, b) = (quad[index], quad[(index + 1) % 4]);
                    draw_line(a.x, a.y, b.x, b.y, 2.0, ACCENT);
                }
            }
            Some(hover::floor_card(occupancy[floor], floor, view != View::Building))
        }
    };
    if !matches!(target, Target::Floor(_)) {
        draw_rectangle_lines(zone.x - 2.0, zone.y - 2.0, zone.w + 4.0, zone.h + 4.0, 1.5, WHITE);
    }
    if let Some(card) = card {
        hover::draw_card(&card, help, mouse);
    }
}
fn draw_results(result: &SimulationResult, csv_status: &str, rerun: bool) -> bool {}
fn draw_header(frame: &SimulationFrame, total_time: u64, playback: &Playback, t95: f64, view: View, modified: bool) {}
fn progress(time: f64, start: f64, end: f64) -> f32 {}
fn grid_cells(count: usize, area: Rect, max_spacing: f32) -> (Vec<Vec2>, f32) {}
fn draw_person(center: Vec2, size: f32, person_id: u32, hits: &mut Hits) {}
fn draw_person_colored(center: Vec2, size: f32, color: Color, person_id: u32, hits: &mut Hits) {}
fn draw_people_grid(people: &[&PersonState], area: Rect, hits: &mut Hits) {}
fn draw_outside(frame: &SimulationFrame, hits: &mut Hits) {}
fn draw_controls(playback: &mut Playback) {}
fn draw_timeline(playback: &mut Playback, dragging: &mut bool, t95: f64) {}
fn button(label: &str, area: Rect) -> bool {}
fn fit_text(text: &str, width: f32, size: f32) -> String {}
fn centered_text(text: &str, x: f32, y: f32, size: f32, color: Color) {}
fn right_text(text: &str, x: f32, y: f32, size: f32, color: Color) {}
