//! # Cámara ortográfica de la vista 3D
//!
//! `CameraPose` describe la cámara con pocos números fáciles de interpolar: el
//! punto del mundo que se mira (`center`), el píxel de pantalla en que aparece
//! (`anchor`), el giro horizontal (`yaw`), la inclinación (`pitch`, 90° es la
//! vista cenital) y los metros por píxel (`scale`). `camera` la convierte en un
//! `Camera3D` ortográfico de Macroquad y `matrix` reproduce la misma matriz sin
//! ventana, para proyectar puntos (`project`) y elegir plantas con el ratón.
//!
//! `CameraAnimation` anima el paso entre dos poses en `ANIMATION_TIME` segundos
//! con una curva suave; `pick_floor` devuelve la planta más alta cuyo
//! cuadrilátero proyectado contiene el puntero.

use macroquad::prelude::*;

/// Duración de la animación entre la vista del edificio y la de una planta (s).
pub const ANIMATION_TIME: f32 = 0.6;
/// Distancia de la cámara al punto mirado (en ortográfica solo evita el recorte).
const DISTANCE: f32 = 500.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    pub center: Vec3,
    pub anchor: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub scale: f32,
}

impl CameraPose {
    /// Dirección del punto mirado hacia la cámara.
    pub fn direction(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        vec3(cp * sy, sp, cp * cy)
    }

    /// Vector «arriba» de la pantalla, perpendicular a la dirección de vista.
    pub fn up(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        vec3(-sp * sy, cp, -sp * cy)
    }

    /// Vector «derecha» de la pantalla.
    pub fn right(&self) -> Vec3 {
        self.up().cross(self.direction())
    }

    /// Punto que queda en el centro de la pantalla.
    fn target(&self, screen: Vec2) -> Vec3 {
        let offset = (self.anchor - screen / 2.0) * self.scale;
        self.center - self.right() * offset.x + self.up() * offset.y
    }

    pub fn camera(&self, screen: Vec2) -> Camera3D {
        let target = self.target(screen);
        Camera3D {
            position: target + self.direction() * DISTANCE,
            target,
            up: self.up(),
            fovy: screen.y * self.scale,
            aspect: Some(screen.x / screen.y),
            projection: Projection::Orthographics,
            z_near: 1.0,
            z_far: 2.0 * DISTANCE,
            ..Default::default()
        }
    }

    /// Misma matriz que `Camera3D::matrix` para esta pose.
    pub fn matrix(&self, screen: Vec2) -> Mat4 {
        let camera = self.camera(screen);
        let top = camera.fovy / 2.0;
        let right = top * screen.x / screen.y;
        Mat4::orthographic_rh_gl(-right, right, -top, top, camera.z_near, camera.z_far)
            * Mat4::look_at_rh(camera.position, camera.target, camera.up)
    }

    /// Interpolación lineal de todos los parámetros.
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            center: self.center.lerp(other.center, t),
            anchor: self.anchor.lerp(other.anchor, t),
            yaw: mix(self.yaw, other.yaw),
            pitch: mix(self.pitch, other.pitch),
            scale: mix(self.scale, other.scale),
        }
    }
}

/// Píxel de pantalla de un punto del mundo con la matriz de la cámara.
pub fn project(matrix: &Mat4, point: Vec3, screen: Vec2) -> Vec2 {
    let ndc = matrix.project_point3(point);
    vec2((ndc.x + 1.0) / 2.0 * screen.x, (1.0 - ndc.y) / 2.0 * screen.y)
}

/// Curva suave de 0 a 1.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Animación desde una pose fija hacia la pose de destino de cada fotograma.
#[derive(Debug, Clone, Copy)]
pub struct CameraAnimation {
    pub from: CameraPose,
    pub elapsed: f32,
}

impl CameraAnimation {
    pub fn new(from: CameraPose) -> Self {
        Self { from, elapsed: 0.0 }
    }

    /// Fracción completada, de 0 a 1.
    pub fn progress(&self) -> f32 {
        (self.elapsed / ANIMATION_TIME).clamp(0.0, 1.0)
    }

    pub fn finished(&self) -> bool {
        self.elapsed >= ANIMATION_TIME
    }

    pub fn pose(&self, to: &CameraPose) -> CameraPose {
        self.from.lerp(to, ease(self.progress()))
    }
}

/// ¿Está `point` dentro del cuadrilátero convexo `quad`?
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

/// Planta más alta (la más cercana a la cámara) cuyo suelo proyectado contiene el punto.
pub fn pick_floor(quads: &[[Vec2; 4]], point: Vec2) -> Option<usize> {
    quads.iter().rposition(|quad| quad_contains(quad, point))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(1360.0, 960.0);

    fn iso() -> CameraPose {
        CameraPose {
            center: vec3(16.0, 10.0, 7.0),
            anchor: vec2(600.0, 400.0),
            yaw: 0.4,
            pitch: 0.5,
            scale: 0.05,
        }
    }

    fn top_down() -> CameraPose {
        CameraPose {
            center: vec3(16.0, 5.0, 7.0),
            anchor: vec2(680.0, 420.0),
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            scale: 0.025,
        }
    }

    #[test]
    fn center_projects_to_anchor_and_top_down_keeps_plan_axes() {
        for pose in [iso(), top_down()] {
            let matrix = pose.matrix(SCREEN);
            let point = project(&matrix, pose.center, SCREEN);
            assert!(point.distance(pose.anchor) < 0.05, "{point:?}");
        }
        let pose = top_down();
        let matrix = pose.matrix(SCREEN);
        let corner = |x: f32, z: f32| project(&matrix, vec3(x, 5.0, z), SCREEN);
        let (a, b, c) = (corner(0.0, 0.0), corner(32.0, 0.0), corner(0.0, 14.0));
        // x del plano hacia la derecha, y del plano hacia abajo, 40 px por metro.
        assert!((b.x - a.x - 32.0 / 0.025).abs() < 0.5 && (b.y - a.y).abs() < 0.05);
        assert!((c.y - a.y - 14.0 / 0.025).abs() < 0.5 && (c.x - a.x).abs() < 0.05);
    }

    #[test]
    fn animation_starts_and_ends_on_its_poses() {
        let mut animation = CameraAnimation::new(iso());
        assert_eq!(animation.pose(&top_down()), iso());
        animation.elapsed = ANIMATION_TIME * 0.5;
        let middle = animation.pose(&top_down());
        assert!(middle.pitch > iso().pitch && middle.pitch < top_down().pitch);
        assert!(!animation.finished());
        animation.elapsed = ANIMATION_TIME;
        assert!(animation.finished());
        assert_eq!(animation.pose(&top_down()), top_down());
        assert_eq!((ease(0.0), ease(1.0), ease(2.0)), (0.0, 1.0, 1.0));
    }

    #[test]
    fn picking_returns_the_highest_floor_under_the_pointer() {
        let square = |y: f32| {
            [vec2(0.0, y), vec2(100.0, y), vec2(100.0, y + 50.0), vec2(0.0, y + 50.0)]
        };
        // Planta 0 abajo en pantalla; la 1 la solapa en parte por encima.
        let quads = [square(100.0), square(70.0)];
        assert_eq!(pick_floor(&quads, vec2(50.0, 140.0)), Some(0));
        assert_eq!(pick_floor(&quads, vec2(50.0, 110.0)), Some(1));
        assert_eq!(pick_floor(&quads, vec2(50.0, 80.0)), Some(1));
        assert_eq!(pick_floor(&quads, vec2(150.0, 110.0)), None);
        // El orden de los vértices no importa.
        let mut reversed = square(0.0);
        reversed.reverse();
        assert!(quad_contains(&reversed, vec2(10.0, 10.0)));
    }
}
