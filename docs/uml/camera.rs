pub const ANIMATION_TIME: f32 = 0.6;
const DISTANCE: f32 = 500.0;
#[layout(level = 0, order = 1)]
pub struct CameraPose {
    pub center: Vec3,
    pub anchor: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub scale: f32,
}
impl CameraPose {
    pub fn direction(&self) -> Vec3 {}
    pub fn up(&self) -> Vec3 {}
    pub fn right(&self) -> Vec3 {}
    fn target(&self, screen: Vec2) -> Vec3 {}
    pub fn camera(&self, screen: Vec2) -> Camera3D {}
    pub fn matrix(&self, screen: Vec2) -> Mat4 {}
    pub fn lerp(&self, other: &Self, t: f32) -> Self {}
}
pub fn project(matrix: &Mat4, point: Vec3, screen: Vec2) -> Vec2 {}
pub fn ease(t: f32) -> f32 {}
#[layout(level = 0, order = 0)]
pub struct CameraAnimation {
    pub from: CameraPose,
    pub elapsed: f32,
}
impl CameraAnimation {
    pub fn new(from: CameraPose) -> Self {}
    pub fn progress(&self) -> f32 {}
    pub fn finished(&self) -> bool {}
    pub fn pose(&self, to: &CameraPose) -> CameraPose {}
}
pub fn quad_contains(quad: &[Vec2; 4], point: Vec2) -> bool {
    let mut sign = 0.0f32;
    for index in 0..4 {
        let (a, b) = (quad[index], quad[(index + 1) % 4]);
        let cross = (b - a).perp_dot(point - a);
        if cross.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    true
}
pub fn pick_floor(quads: &[[Vec2; 4]], point: Vec2) -> Option<usize> {
    quads.iter().rposition(|quad| quad_contains(quad, point))
}
