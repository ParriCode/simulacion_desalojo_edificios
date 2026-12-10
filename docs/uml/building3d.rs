const SHAFT: f32 = 3.0;
const GAP: f32 = 2.0;
const PERSON: f32 = 0.55;
const STOREY_ZOOM: f32 = 1.6;
const SLAB: f32 = 0.25;
#[layout(level = 1, order = 0)]
pub struct Shaft {
    pub exit: ExitKind,
    pub center: Vec2,
    pub outward: Vec2,
    pub lateral: Vec2,
    pub edge: Vec2,
}
impl Shaft {
    pub fn point(&self, height: f32, storey: f32) -> Vec3 {}
    pub fn street_door(&self) -> Vec3 {}
}
pub fn stair_lateral(height: f32, storey: f32) -> f32 {}
pub fn stair_height(floor: usize, start: f64, end: f64, time: f64, storey: f32) -> f32 {}
#[layout(level = 1, order = 1)]
pub struct Geometry {
    pub width: f32,
    pub depth: f32,
    pub storey: f32,
    pub floors: usize,
    pub shafts: Vec<Shaft>,
}
impl Geometry {
    pub fn new(plan: &FloorPlan) -> Self {}
    pub fn floor_y(&self, floor: usize) -> f32 {}
    pub fn height(&self) -> f32 {}
    pub fn slab_corners(&self, floor: usize) -> [Vec3; 4] {
        let y = self.floor_y(floor);
        [
            vec3(0.0, y, 0.0),
            vec3(self.width, y, 0.0),
            vec3(self.width, y, self.depth),
            vec3(0.0, y, self.depth),
        ]
    }
    pub fn slab_center(&self, floor: usize) -> Vec3 {}
    pub fn shaft(&self, exit: ExitKind) -> Option<&Shaft> {}
    pub fn bounds(&self) -> Vec<Vec3> {}
    pub fn overview_pose(&self, area: Rect, yaw: f32) -> CameraPose {}
    pub fn floor_pose(&self, floor: usize, area: Rect) -> CameraPose {}
}
#[layout(level = 1, order = 2)]
pub struct Placed {
    pub id: u32,
    pub floor: Option<usize>,
    pub position: Vec3,
    pub reacting: bool,
}
pub fn person_floor(scene: &Scene, location: &Location) -> Option<usize> {}
pub fn people_positions(scene: &Scene, geometry: &Geometry) -> Vec<Placed> {}
pub fn floor_alpha(floor: usize, opened: Option<(usize, f32)>) -> f32 {}
fn with_alpha(color: Color, alpha: f32) -> Color {}
pub fn draw_scene(
    geometry: &Geometry,
    people: &[Placed],
    opened: Option<(usize, f32)>,
) {}
pub fn draw_overlay(
    scene: &Scene,
    geometry: &Geometry,
    pose: &CameraPose,
    people: &[Placed],
    hits: &mut Hits,
    opened: Option<(usize, f32)>,
) -> Vec<[Vec2; 4]> {
    let screen = vec2(screen_width(), screen_height());
    let matrix = pose.matrix(screen);
    let to_screen = |point: Vec3| project(&matrix, point, screen);
    let person_radius = (PERSON / pose.scale / 2.0).max(4.0);
    let mut occupancy = vec![0usize; geometry.floors];
    for person in people {
        if let Some(floor) = person.floor {
            occupancy[floor] += 1;
        }
        let alpha = person.floor.map_or(1.0, |floor| floor_alpha(floor, opened));
        if alpha > 0.5 {
            hits.push_circle(to_screen(person.position), person_radius, Target::Person(person.id));
        }
    }
    let quads: Vec<[Vec2; 4]> = (0..geometry.floors)
        .map(|floor| geometry.slab_corners(floor).map(to_screen))
        .collect();
    let left = geometry
        .bounds()
        .into_iter()
        .map(|corner| to_screen(corner).x)
        .fold(f32::INFINITY, f32::min);
    for (floor, quad) in quads.iter().enumerate() {
        if floor_alpha(floor, opened) < 0.5 {
            continue;
        }
        let corner = quad.iter().copied().min_by(|a, b| a.x.total_cmp(&b.x)).unwrap_or_default();
        let title = if floor == 0 { "PLANTA BAJA".to_owned() } else { format!("PLANTA {floor}") };
        let label = format!("{title} · {} pers.", occupancy[floor]);
        let size = measure_text(&label, None, 16, 1.0);
        let position = vec2(left - size.width - 24.0, corner.y + 5.0);
        draw_line(left - 18.0, corner.y, corner.x - 4.0, corner.y, 1.0, OUTLINE);
        draw_text(&label, position.x, position.y, 16.0, MUTED);
        hits.push_rect(
            Rect::new(position.x - 4.0, position.y - 16.0, size.width + 8.0, 22.0),
            Target::Floor(floor),
        );
    }
    for shaft in &geometry.shafts {
        let top = geometry.floor_y(geometry.floors.saturating_sub(1)) + geometry.storey * 0.5;
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        for dx in [-1.0, 1.0] {
            for dz in [-1.0, 1.0] {
                for y in [0.0, top] {
                    let point = to_screen(vec3(
                        shaft.center.x + dx * SHAFT / 2.0,
                        y,
                        shaft.center.y + dz * SHAFT / 2.0,
                    ));
                    min = min.min(point);
                    max = max.max(point);
                }
            }
        }
        let area = Rect::new(min.x, min.y, max.x - min.x, max.y - min.y);
        hits.push_rect(area, Target::Stair(shaft.exit));
        let name = format!("ESCALERA {}", shaft.exit.label().to_uppercase());
        centered_text(&name, area.center().x, area.y - 8.0, 15.0, MUTED);
        let door_point = to_screen(shaft.street_door() + vec3(0.0, 1.0, 0.0));
        if let Some(door) = scene.building.street_door(shaft.exit) {
            hits.push_circle(door_point, 10.0, Target::Door(door));
            let queued = scene
                .frame
                .people
                .iter()
                .filter(|p| matches!(p.location, Location::DoorQueue { door: d, .. } if d == door))
                .count();
            centered_text(
                &format!("Calle · {} · cola {queued}", shaft.exit.label()),
                door_point.x,
                door_point.y + 34.0,
                14.0,
                ACCENT,
            );
        }
    }
    quads
}
