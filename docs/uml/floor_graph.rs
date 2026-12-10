const EPS: f64 = 1e-6;
type MeterSegment = (DVec2, DVec2);
pub type Segment = (Vec2, Vec2);
#[layout(level = 2, order = 1)]
pub struct StreetDoor {
    pub exit: ExitKind,
    pub segment: Segment,
    pub outward: Vec2,
}
#[layout(level = 2, order = 0)]
pub struct PlanLayout {
    pub scale: f32,
    min: DVec2,
    origin: DVec2,
    pub rooms: Vec<Rect>,
    pub walls: Vec<Segment>,
    pub doors: Vec<Option<Segment>>,
    pub openings: Vec<Option<Segment>>,
    pub street: Vec<StreetDoor>,
}
fn corners(node: &NodeTemplate) -> (DVec2, DVec2) {}
fn meters(point: Point) -> DVec2 {}
pub fn shared_edge(a: &NodeTemplate, b: &NodeTemplate) -> Option<MeterSegment> {}
impl PlanLayout {
    pub fn point(&self, point: Point) -> Vec2 {}
}
fn centered_on(segment: MeterSegment, length: f64) -> MeterSegment {}
fn subtract(range: (f64, f64), cuts: &[(f64, f64)]) -> Vec<(f64, f64)> {}
fn wall_segments(plan: &FloorPlan, openings: &[MeterSegment]) -> Vec<MeterSegment> {}
pub fn plan_layout(plan: &FloorPlan, area: Rect) -> PlanLayout {}
fn segment_zone((a, b): Segment, reach: f32) -> Rect {}
fn middle((a, b): Segment) -> Vec2 {}
fn draw_dashed((a, b): Segment, color: Color) {}
pub fn draw_floor(scene: &Scene, floor: usize, layout: &PlanLayout, hits: &mut Hits) {}
fn queue_positions(segment: Segment, people: &[(usize, &PersonState)], layout: &PlanLayout, size: f32) -> Vec<Vec2> {}
fn landing_exit(plan: &FloorPlan, local: usize) -> Option<ExitKind> {}
