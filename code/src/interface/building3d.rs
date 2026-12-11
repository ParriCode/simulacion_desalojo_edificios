//! # Edificio en 3D: plantas, escaleras exteriores y personas
//!
//! `Geometry` traduce la planta tipo a metros del mundo: el plano $(x, y)$ de
//! `edificio.toml` pasa a $(x, z)$ y cada planta $f$ es una losa a la altura
//! $f dot$ `storey`. El edificio es una caja con una losa por planta. Cada
//! escalera (principal o de emergencia, las que existan) es un hueco exterior
//! pegado al lado de la caja más cercano a su rellano, con tramos en zigzag que
//! bajan desde la planta más alta hasta la calle y, al pie, su puerta a la calle.
//!
//! `stair_height` da la altura de quien baja según sus instantes de inicio y fin
//! y `Shaft::point` su posición en el zigzag. `people_positions` coloca a cada
//! persona del fotograma: en una cuadrícula sobre la losa de su planta, en la
//! escalera o, por orden, en la cola común de la puerta a la calle.
//!
//! `draw_scene` dibuja con la cámara 3D y `draw_overlay` añade, ya en 2D, las
//! etiquetas de planta, las zonas para el puntero y los cuadriláteros que
//! `pick_floor` usa para abrir una planta.

use super::camera::{CameraPose, project};
use super::hover::{Hits, Target};
use super::{ACCENT, MUTED, OUTLINE, Scene, centered_text, progress};
use crate::model::config::FloorPlan;
use crate::model::entitys::{ExitKind, Location};
use crate::model::resources::{DoorKind, ServerKind};
use macroquad::prelude::*;

/// Lado del hueco de escalera (m).
const SHAFT: f32 = 3.0;
/// Separación entre la caja y el hueco (m).
const GAP: f32 = 2.0;
/// Lado del cubo de una persona (m).
const PERSON: f32 = 0.55;
/// Exageración de la altura entre plantas para que se lean las losas.
const STOREY_ZOOM: f32 = 1.6;
const SLAB: f32 = 0.25;

/// Hueco exterior de una escalera.
#[derive(Debug, Clone, Copy)]
pub struct Shaft {
    pub exit: ExitKind,
    /// Centro del hueco en el plano del suelo (x, z).
    pub center: Vec2,
    /// Dirección hacia fuera de la caja.
    pub outward: Vec2,
    /// Dirección en que se mueve el zigzag.
    pub lateral: Vec2,
    /// Punto del borde de la caja frente al rellano.
    pub edge: Vec2,
}

impl Shaft {
    /// Punto del zigzag a la altura `height`.
    pub fn point(&self, height: f32, storey: f32) -> Vec3 {
        let flat = self.center + self.lateral * stair_lateral(height, storey) * (SHAFT * 0.35);
        vec3(flat.x, height, flat.y)
    }

    /// Puerta a la calle, al pie del hueco por el lado de fuera.
    pub fn street_door(&self) -> Vec3 {
        let flat = self.center + self.outward * (SHAFT / 2.0 + 0.4);
        vec3(flat.x, 0.0, flat.y)
    }
}

/// Desplazamiento lateral del zigzag, entre -1 y 1, continuo en cada rellano.
pub fn stair_lateral(height: f32, storey: f32) -> f32 {
    if storey <= 0.0 {
        return 0.0;
    }
    let segment = (height / storey).ceil().max(1.0);
    let fraction = (height - (segment - 1.0) * storey) / storey;
    if segment as i64 % 2 == 0 { -1.0 + 2.0 * fraction } else { 1.0 - 2.0 * fraction }
}

/// Altura de quien baja desde `floor` entre `start` y `end`, en el instante `time`.
pub fn stair_height(floor: usize, start: f64, end: f64, time: f64, storey: f32) -> f32 {
    floor as f32 * storey * (1.0 - progress(time, start, end))
}

/// Medidas del edificio en el mundo 3D.
pub struct Geometry {
    pub width: f32,
    pub depth: f32,
    pub storey: f32,
    pub floors: usize,
    pub shafts: Vec<Shaft>,
}

impl Geometry {
    pub fn new(plan: &FloorPlan) -> Self {
        let min_x = plan.nodes.iter().map(|n| n.x).fold(f64::INFINITY, f64::min);
        let min_y = plan.nodes.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
        let max_x = plan.nodes.iter().map(|n| n.x + n.width).fold(f64::NEG_INFINITY, f64::max);
        let max_y = plan.nodes.iter().map(|n| n.y + n.depth).fold(f64::NEG_INFINITY, f64::max);
        let (width, depth) = ((max_x - min_x) as f32, (max_y - min_y) as f32);
        // La losa se separa la altura entre plantas h_p, no el recorrido ell.
        let storey = plan.params.escalera.altura_planta as f32 * STOREY_ZOOM;
        let mut shafts = Vec::new();
        for (exit, landing) in [(ExitKind::Main, plan.main_stair), (ExitKind::Emergency, plan.emergency_stair)] {
            let Some(landing) = landing else { continue };
            let node = &plan.nodes[landing];
            let (x, z) = (
                (node.x + node.width / 2.0 - min_x) as f32,
                (node.y + node.depth / 2.0 - min_y) as f32,
            );
            // Lado de la caja más cercano al rellano: izquierda, derecha, fondo o frente.
            let sides = [
                (x, vec2(-1.0, 0.0), vec2(0.0, z)),
                (width - x, vec2(1.0, 0.0), vec2(width, z)),
                (z, vec2(0.0, -1.0), vec2(x, 0.0)),
                (depth - z, vec2(0.0, 1.0), vec2(x, depth)),
            ];
            let (_, outward, edge) = sides
                .into_iter()
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .expect("Cuatro lados");
            shafts.push(Shaft {
                exit,
                center: edge + outward * (GAP + SHAFT / 2.0),
                outward,
                lateral: vec2(-outward.y, outward.x),
                edge,
            });
        }
        Self {
            width,
            depth,
            storey,
            floors: plan.floors,
            shafts,
        }
    }

    /// Altura del suelo de la planta `floor`.
    pub fn floor_y(&self, floor: usize) -> f32 {
        floor as f32 * self.storey
    }

    pub fn height(&self) -> f32 {
        self.floors as f32 * self.storey
    }

    /// Esquinas del suelo de una planta.
    pub fn slab_corners(&self, floor: usize) -> [Vec3; 4] {
        let y = self.floor_y(floor);
        [
            vec3(0.0, y, 0.0),
            vec3(self.width, y, 0.0),
            vec3(self.width, y, self.depth),
            vec3(0.0, y, self.depth),
        ]
    }

    pub fn slab_center(&self, floor: usize) -> Vec3 {
        vec3(self.width / 2.0, self.floor_y(floor), self.depth / 2.0)
    }

    pub fn shaft(&self, exit: ExitKind) -> Option<&Shaft> {
        self.shafts.iter().find(|shaft| shaft.exit == exit)
    }

    /// Esquinas de la caja que encierra el edificio, las escaleras y las colas de la calle.
    pub fn bounds(&self) -> Vec<Vec3> {
        let (mut min, mut max) = (vec2(0.0, 0.0), vec2(self.width, self.depth));
        for shaft in &self.shafts {
            let reach = shaft.center + shaft.outward * (SHAFT / 2.0 + 6.0);
            for point in [shaft.center - Vec2::splat(SHAFT / 2.0), shaft.center + Vec2::splat(SHAFT / 2.0), reach] {
                min = min.min(point);
                max = max.max(point);
            }
        }
        let mut corners = Vec::new();
        for y in [0.0, self.height()] {
            for (x, z) in [(min.x, min.y), (max.x, min.y), (max.x, max.y), (min.x, max.y)] {
                corners.push(vec3(x, y, z));
            }
        }
        corners
    }

    /// Pose isométrica que encaja todo el edificio en `area`.
    pub fn overview_pose(&self, area: Rect, yaw: f32) -> CameraPose {
        let mut pose = CameraPose {
            center: Vec3::ZERO,
            anchor: area.center(),
            yaw,
            pitch: 0.5,
            scale: 1.0,
        };
        let corners = self.bounds();
        let (right, up) = (pose.right(), pose.up());
        let (mut min, mut max) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
        for corner in &corners {
            let flat = vec2(corner.dot(right), corner.dot(up));
            min = min.min(flat);
            max = max.max(flat);
        }
        let middle = (min + max) / 2.0;
        // Punto del mundo que cae en el centro del encuadre.
        pose.center = right * middle.x + up * middle.y;
        let size = max - min;
        pose.scale = (size.x / (area.w - 320.0).max(1.0)).max(size.y / area.h) * 1.06;
        pose
    }

    /// Pose cenital que encaja el suelo de `floor` en `area`, dejando márgenes
    /// para el título de la planta y para las puertas a la calle con su cola.
    pub fn floor_pose(&self, floor: usize, area: Rect) -> CameraPose {
        let inner = Rect::new(area.x + 110.0, area.y + 30.0, area.w - 220.0, area.h - 40.0);
        CameraPose {
            center: self.slab_center(floor),
            anchor: inner.center(),
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            scale: (self.width / inner.w.max(1.0)).max(self.depth / inner.h.max(1.0)),
        }
    }

}

/// Posición de una persona en la vista 3D.
pub struct Placed {
    pub id: u32,
    pub floor: Option<usize>,
    pub position: Vec3,
    pub reacting: bool,
}

/// Planta en que está una persona del fotograma, si está en una sala o paso.
pub fn person_floor(scene: &Scene, location: &Location) -> Option<usize> {
    let n = scene.building.plan().nodes.len();
    match *location {
        Location::Reacting { node }
        | Location::InQueue { node: Some(node), .. }
        | Location::InService { node: Some(node), .. }
        | Location::Walking { node, .. } => Some(node / n),
        _ => None,
    }
}

/// Reparte a las personas del fotograma en la vista 3D.
pub fn people_positions(scene: &Scene, geometry: &Geometry) -> Vec<Placed> {
    let mut per_floor: Vec<Vec<(u32, bool)>> = vec![Vec::new(); geometry.floors];
    let mut placed = Vec::new();
    for person in &scene.frame.people {
        if let Some(floor) = person_floor(scene, &person.location) {
            let reacting = matches!(person.location, Location::Reacting { .. });
            per_floor[floor].push((person.id, reacting));
            continue;
        }
        let position = match person.location {
            Location::Stairs { exit, floor, start, end } => {
                let Some(shaft) = geometry.shaft(exit) else { continue };
                let height = stair_height(floor, start, end, scene.time, geometry.storey);
                let spread = (person.id % 3) as f32 - 1.0;
                let flat = shaft.outward * spread * 0.7;
                shaft.point(height, geometry.storey) + vec3(flat.x, PERSON / 2.0, flat.y)
            }
            Location::InQueue { server, node: None, .. } => {
                let ServerKind::Street(exit) = scene.building.servers()[server].kind else { continue };
                let Some(shaft) = geometry.shaft(exit) else { continue };
                // Puesto en la cola común de la calle (0 es quien cruza la puerta).
                let rank = scene.frame.queues[server].iter().position(|&id| id == person.id).unwrap_or(0) + 1;
                street_cell(shaft, rank)
            }
            Location::InService { door, node: None, .. } => {
                let DoorKind::Street(exit) = scene.building.doors()[door].kind else { continue };
                let Some(shaft) = geometry.shaft(exit) else { continue };
                street_cell(shaft, 0)
            }
            _ => continue,
        };
        placed.push(Placed { id: person.id, floor: None, position, reacting: false });
    }
    for (floor, people) in per_floor.iter().enumerate() {
        let area = Rect::new(0.6, 0.6, geometry.width - 1.2, geometry.depth - 1.2);
        let (cells, _) = super::grid_cells(people.len(), area, 1.6);
        let y = geometry.floor_y(floor) + PERSON / 2.0;
        for (&(id, reacting), cell) in people.iter().zip(cells) {
            placed.push(Placed {
                id,
                floor: Some(floor),
                position: vec3(cell.x, y, cell.y),
                reacting,
            });
        }
    }
    placed
}

/// Posición del puesto `rank` de la cola de la calle, en filas de seis hacia fuera.
fn street_cell(shaft: &Shaft, rank: usize) -> Vec3 {
    let (column, row) = (rank % 6, rank / 6);
    let flat = shaft.center
        + shaft.outward * (SHAFT / 2.0 + 0.4 + 0.8 * column as f32)
        + shaft.lateral * (0.8 * row as f32);
    vec3(flat.x, PERSON / 2.0, flat.y)
}

/// Visibilidad de cada planta: con una planta abierta se desvanecen las de encima.
pub fn floor_alpha(floor: usize, opened: Option<(usize, f32)>) -> f32 {
    match opened {
        Some((selected, progress)) if floor > selected => 1.0 - progress,
        _ => 1.0,
    }
}

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, color.a * alpha)
}

/// Dibuja la escena con la cámara 3D ya activa.
pub fn draw_scene(
    geometry: &Geometry,
    people: &[Placed],
    opened: Option<(usize, f32)>,
) {
    let (w, d) = (geometry.width, geometry.depth);
    // Aristas verticales de la caja.
    for (x, z) in [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)] {
        draw_line_3d(vec3(x, 0.0, z), vec3(x, geometry.height(), z), OUTLINE);
    }
    let roof = geometry.height();
    draw_cube_wires(vec3(w / 2.0, roof, d / 2.0), vec3(w, 0.0, d), with_alpha(OUTLINE, floor_alpha(geometry.floors, opened)));

    // Escaleras exteriores.
    let top = geometry.floor_y(geometry.floors.saturating_sub(1));
    for shaft in &geometry.shafts {
        let size = vec3(SHAFT, top + geometry.storey * 0.5, SHAFT);
        draw_cube_wires(vec3(shaft.center.x, size.y / 2.0, shaft.center.y), size, OUTLINE);
        let steps = (geometry.floors.max(1) * 12).max(2);
        let mut previous = shaft.point(top, geometry.storey);
        for step in 1..=steps {
            let height = top * (1.0 - step as f32 / steps as f32);
            let point = shaft.point(height, geometry.storey);
            draw_line_3d(previous, point, MUTED);
            previous = point;
        }
        for floor in 0..geometry.floors {
            let alpha = floor_alpha(floor, opened);
            let y = geometry.floor_y(floor);
            let near = shaft.center - shaft.outward * (SHAFT / 2.0);
            draw_line_3d(
                vec3(shaft.edge.x, y, shaft.edge.y),
                vec3(near.x, y, near.y),
                with_alpha(MUTED, alpha),
            );
        }
        let door = shaft.street_door();
        draw_cube(door + vec3(0.0, 1.0, 0.0), vec3(0.5, 2.0, 0.5), None, ACCENT);
    }

    // Personas.
    for person in people {
        let alpha = person.floor.map_or(1.0, |floor| floor_alpha(floor, opened));
        if alpha < 0.05 {
            continue;
        }
        let color = if person.reacting { Color::new(0.62, 0.52, 0.10, 1.0) } else { ACCENT };
        draw_cube(person.position, Vec3::splat(PERSON), None, with_alpha(color, alpha));
    }

    // Losas translúcidas, de abajo arriba, después de lo opaco.
    for floor in 0..geometry.floors {
        let alpha = floor_alpha(floor, opened);
        if alpha < 0.05 {
            continue;
        }
        let center = geometry.slab_center(floor) - vec3(0.0, SLAB / 2.0, 0.0);
        draw_cube_wires(center, vec3(w, SLAB, d), with_alpha(MUTED, alpha));
        draw_cube(center, vec3(w, SLAB, d), None, Color::new(0.55, 0.58, 0.62, 0.07 * alpha));
    }
}

/// Etiquetas y zonas del puntero de la vista 3D. Devuelve el suelo proyectado de cada planta.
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
    // Las etiquetas van a la izquierda de todo lo dibujado, a la altura de cada suelo.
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
                .building
                .street_server(shaft.exit)
                .map_or(0, |server| scene.frame.queues[server].len());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> FloorPlan {
        FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap()
    }

    #[test]
    fn stair_height_goes_from_start_floor_to_ground() {
        assert_eq!(stair_height(3, 10.0, 40.0, 10.0, 5.0), 15.0);
        assert_eq!(stair_height(3, 10.0, 40.0, 25.0, 5.0), 7.5);
        assert_eq!(stair_height(3, 10.0, 40.0, 40.0, 5.0), 0.0);
        assert_eq!(stair_height(3, 10.0, 40.0, 99.0, 5.0), 0.0);
        assert_eq!(stair_height(0, 10.0, 10.0, 10.0, 5.0), 0.0);
    }

    #[test]
    fn zigzag_is_continuous_and_bounded() {
        let storey = 4.0;
        for floor in 1..5 {
            let landing = floor as f32 * storey;
            let below = stair_lateral(landing - 1e-3, storey);
            let above = stair_lateral(landing + 1e-3, storey);
            assert!((below - above).abs() < 1e-2, "rellano {floor}");
        }
        for step in 0..=100 {
            let lateral = stair_lateral(step as f32 * 0.2, storey);
            assert!((-1.0..=1.0).contains(&lateral));
        }
    }

    #[test]
    fn stairs_are_outside_the_box_next_to_their_landing() {
        let geometry = Geometry::new(&example());
        assert_eq!(geometry.shafts.len(), 2);
        assert_eq!((geometry.width, geometry.depth), (32.0, 14.0));
        let main = geometry.shaft(ExitKind::Main).unwrap();
        let emergency = geometry.shaft(ExitKind::Emergency).unwrap();
        // La principal está a la izquierda (x = 0) y la de emergencia a la derecha.
        assert!(main.center.x + SHAFT / 2.0 < 0.0);
        assert!(emergency.center.x - SHAFT / 2.0 > geometry.width);
        assert_eq!(main.center.y, 7.0);
        let door = main.street_door();
        assert_eq!(door.y, 0.0);
        assert!(door.x < main.center.x);
        assert!((geometry.storey - 3.5 * STOREY_ZOOM).abs() < 1e-5);
    }
}
