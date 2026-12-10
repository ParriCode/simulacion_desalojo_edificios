//! # Plano de una planta, visto desde arriba
//!
//! La planta abierta se dibuja como un plano normal: cada sala de la planta tipo
//! es su rectángulo real de `edificio.toml` (`x`, `y`, `ancho`, `fondo`),
//! escalado con la misma proporción en los dos ejes para encajar en el área, así
//! que las salas contiguas quedan pegadas y un tramo de pasillo puede tener
//! varias habitaciones pegadas.
//!
//! `plan_layout` calcula en metros y pasa a píxeles:
//! - las paredes, en gris, que son los bordes de cada sala menos el borde común
//!   de los pasos (`paso`), que quedan abiertos;
//! - cada puerta (`puerta`) como un tramo amarillo sobre el borde común de sus
//!   dos salas (`shared_wall` del modelo, la misma geometría que da el punto de
//!   la conexión), centrado en lo que solapan y de largo proporcional a su
//!   ancho $W$;
//! - la puerta a la calle de cada escalera, en la pared exterior de su rellano
//!   (el lado de la caja más cercano, como el hueco de la vista 3D).
//!
//! `draw_floor` dibuja con ese plano el fotograma de una planta: el nombre de
//! cada sala con cuántas personas cuenta, en cuadrícula quienes aún reaccionan,
//! quien anda dentro de una sala interpolado en su tramo recto (centro, puntos
//! de las conexiones y centro del rellano), quien espera junto a su puerta, en
//! el lado de la sala que deja, quien cruza una puerta sobre ella, quien baja
//! por la escalera a esa altura dentro de su rellano y, en la planta baja, las
//! colas de las puertas a la calle. Registra las zonas del puntero: personas,
//! nombres de sala, puertas interiores, rellanos y puertas a la calle.

use super::building3d::stair_height;
use super::hover::{Hits, Target};
use super::{ACCENT, MUTED, OUTLINE, Scene, centered_text, draw_people_grid, draw_person, progress};
use crate::model::config::{ConnectionKind, FloorPlan, NodeKind, NodeTemplate, Point, shared_wall};
use crate::model::entitys::{ExitKind, Location};
use crate::model::resources::DoorKind;
use crate::simulation::PersonState;
use macroquad::prelude::*;
use std::collections::HashMap;

/// Tolerancia para decidir que dos bordes coinciden (m).
const EPS: f64 = 1e-6;

/// Tramo recto en metros del plano.
type MeterSegment = (DVec2, DVec2);
/// Tramo recto en píxeles.
pub type Segment = (Vec2, Vec2);

/// Puerta a la calle en la pared exterior de un rellano.
#[derive(Debug, Clone, Copy)]
pub struct StreetDoor {
    pub exit: ExitKind,
    pub segment: Segment,
    /// Dirección hacia fuera del edificio.
    pub outward: Vec2,
}

/// Plano de la planta tipo en pantalla.
#[derive(Debug, Clone)]
pub struct PlanLayout {
    /// Píxeles por metro (igual en los dos ejes).
    pub scale: f32,
    /// Esquina mínima del plano (m) y su posición en pantalla.
    min: DVec2,
    origin: DVec2,
    /// Rectángulo de cada sala local.
    pub rooms: Vec<Rect>,
    /// Paredes: bordes de las salas sin los pasos abiertos.
    pub walls: Vec<Segment>,
    /// Tramo amarillo de cada conexión local de tipo puerta.
    pub doors: Vec<Option<Segment>>,
    /// Borde abierto de cada conexión local de tipo paso entre salas contiguas.
    pub openings: Vec<Option<Segment>>,
    pub street: Vec<StreetDoor>,
}

fn corners(node: &NodeTemplate) -> (DVec2, DVec2) {
    (dvec2(node.x, node.y), dvec2(node.x + node.width, node.y + node.depth))
}

fn meters(point: Point) -> DVec2 {
    dvec2(point.x, point.y)
}

/// Borde común de dos salas contiguas, en metros (geometría del modelo).
pub fn shared_edge(a: &NodeTemplate, b: &NodeTemplate) -> Option<MeterSegment> {
    shared_wall(a, b).map(|(p, q)| (meters(p), meters(q)))
}

impl PlanLayout {
    /// Punto del plano (m) en pantalla.
    pub fn point(&self, point: Point) -> Vec2 {
        let p = self.origin + (meters(point) - self.min) * self.scale as f64;
        vec2(p.x as f32, p.y as f32)
    }
}

/// Tramo de largo `length` centrado en `segment` (recortado a su longitud).
fn centered_on(segment: MeterSegment, length: f64) -> MeterSegment {
    let (p, q) = segment;
    let middle = (p + q) / 2.0;
    let half = (q - p).normalize_or_zero() * length.min(p.distance(q)) / 2.0;
    (middle - half, middle + half)
}

/// Resta a `range` los intervalos `cuts`.
fn subtract(range: (f64, f64), cuts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut cuts = cuts.to_vec();
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut pieces = Vec::new();
    let mut start = range.0;
    for (from, to) in cuts {
        if from > start + EPS {
            pieces.push((start, from.min(range.1)));
        }
        start = start.max(to);
        if start >= range.1 - EPS {
            return pieces;
        }
    }
    if range.1 > start + EPS {
        pieces.push((start, range.1));
    }
    pieces
}

/// Paredes de las salas (en metros): sus cuatro bordes menos los pasos abiertos.
fn wall_segments(plan: &FloorPlan, openings: &[MeterSegment]) -> Vec<MeterSegment> {
    let mut walls = Vec::new();
    for node in &plan.nodes {
        let (p, q) = corners(node);
        let edges = [
            (dvec2(p.x, p.y), dvec2(q.x, p.y)),
            (dvec2(p.x, q.y), dvec2(q.x, q.y)),
            (dvec2(p.x, p.y), dvec2(p.x, q.y)),
            (dvec2(q.x, p.y), dvec2(q.x, q.y)),
        ];
        for (a, b) in edges {
            let horizontal = (a.y - b.y).abs() < EPS;
            // Coordenada fija del borde y recorrido sobre el eje libre.
            let (fixed, range) = if horizontal { (a.y, (a.x, b.x)) } else { (a.x, (a.y, b.y)) };
            let cuts: Vec<(f64, f64)> = openings
                .iter()
                .filter(|(o, e)| {
                    let same_axis = ((o.y - e.y).abs() < EPS) == horizontal;
                    let line = if horizontal { o.y } else { o.x };
                    same_axis && (line - fixed).abs() < EPS
                })
                .map(|(o, e)| if horizontal { (o.x.min(e.x), o.x.max(e.x)) } else { (o.y.min(e.y), o.y.max(e.y)) })
                .collect();
            for (from, to) in subtract(range, &cuts) {
                walls.push(if horizontal {
                    (dvec2(from, fixed), dvec2(to, fixed))
                } else {
                    (dvec2(fixed, from), dvec2(fixed, to))
                });
            }
        }
    }
    walls
}

/// Coloca el plano de la planta tipo en `area`, conservando la proporción.
pub fn plan_layout(plan: &FloorPlan, area: Rect) -> PlanLayout {
    let min = plan.nodes.iter().map(|n| corners(n).0).fold(DVec2::INFINITY, DVec2::min);
    let max = plan.nodes.iter().map(|n| corners(n).1).fold(DVec2::NEG_INFINITY, DVec2::max);
    let size = (max - min).max(DVec2::splat(EPS));
    let scale = (area.w as f64 / size.x).min(area.h as f64 / size.y);
    let origin = dvec2(area.center().x as f64, area.center().y as f64) - size * scale / 2.0;
    let to_screen = |point: DVec2| {
        let p = origin + (point - min) * scale;
        vec2(p.x as f32, p.y as f32)
    };
    let segment = |(a, b): MeterSegment| (to_screen(a), to_screen(b));

    let rooms = plan
        .nodes
        .iter()
        .map(|node| {
            let (p, q) = corners(node);
            let (a, b) = (to_screen(p), to_screen(q));
            Rect::new(a.x, a.y, b.x - a.x, b.y - a.y)
        })
        .collect();

    let mut doors = vec![None; plan.connections.len()];
    let mut openings = vec![None; plan.connections.len()];
    let mut open_edges = Vec::new();
    for (id, link) in plan.connections.iter().enumerate() {
        let (a, b) = (&plan.nodes[link.a], &plan.nodes[link.b]);
        // La configuración garantiza que toda conexión tiene pared común.
        let edge = shared_edge(a, b);
        match (link.kind, link.width) {
            (ConnectionKind::Puerta, Some(width)) => {
                doors[id] = edge.map(|e| segment(centered_on(e, width)));
            }
            _ => {
                if let Some(edge) = edge {
                    open_edges.push(edge);
                    openings[id] = Some(segment(edge));
                }
            }
        }
    }
    let walls = wall_segments(plan, &open_edges).into_iter().map(segment).collect();

    let mut street = Vec::new();
    for (exit, landing, width) in [
        (ExitKind::Main, plan.main_stair, plan.params.ancho_principal),
        (ExitKind::Emergency, plan.emergency_stair, plan.params.ancho_emergencia),
    ] {
        let Some(landing) = landing else { continue };
        let (p, q) = corners(&plan.nodes[landing]);
        let center = (p + q) / 2.0;
        // Lado de la caja más cercano al centro del rellano (mismo criterio que en 3D).
        let sides = [
            (center.x - min.x, vec2(-1.0, 0.0), (dvec2(p.x, p.y), dvec2(p.x, q.y))),
            (max.x - center.x, vec2(1.0, 0.0), (dvec2(q.x, p.y), dvec2(q.x, q.y))),
            (center.y - min.y, vec2(0.0, -1.0), (dvec2(p.x, p.y), dvec2(q.x, p.y))),
            (max.y - center.y, vec2(0.0, 1.0), (dvec2(p.x, q.y), dvec2(q.x, q.y))),
        ];
        let (_, outward, edge) = sides
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("Cuatro lados");
        street.push(StreetDoor { exit, segment: segment(centered_on(edge, width)), outward });
    }

    PlanLayout { scale: scale as f32, min, origin, rooms, walls, doors, openings, street }
}

/// Zona del puntero alrededor de un tramo.
fn segment_zone((a, b): Segment, reach: f32) -> Rect {
    let (min, max) = (a.min(b), a.max(b));
    Rect::new(min.x - reach, min.y - reach, max.x - min.x + 2.0 * reach, max.y - min.y + 2.0 * reach)
}

fn middle((a, b): Segment) -> Vec2 {
    (a + b) / 2.0
}

/// Línea discontinua (borde abierto de un paso).
fn draw_dashed((a, b): Segment, color: Color) {
    let length = a.distance(b);
    let steps = (length / 6.0).floor() as usize;
    for step in (0..steps).step_by(2) {
        let p = a.lerp(b, step as f32 / steps as f32);
        let q = a.lerp(b, ((step + 1) as f32 / steps as f32).min(1.0));
        draw_line(p.x, p.y, q.x, q.y, 1.0, color);
    }
}

/// Dibuja el plano de la planta `floor` con las personas del fotograma.
pub fn draw_floor(scene: &Scene, floor: usize, layout: &PlanLayout, hits: &mut Hits) {
    let building = scene.building;
    let plan = building.plan();
    let (n, m) = (plan.nodes.len(), plan.connections.len());

    // Reparto del fotograma en la planta. \`count\` es cuántas personas cuenta
    // cada sala (las que la densidad del modelo tiene en ella).
    let mut count = vec![0usize; n];
    let mut reacting: Vec<Vec<&PersonState>> = vec![Vec::new(); n];
    let mut in_stair: HashMap<ExitKind, Vec<&PersonState>> = HashMap::new();
    let mut street_queue: HashMap<ExitKind, Vec<&PersonState>> = HashMap::new();
    let mut queued = vec![0usize; building.doors().len()];
    // Cola de cada puerta interior de la planta, por orden de llegada, con la sala que dejan.
    let mut door_queue: HashMap<usize, Vec<(usize, &PersonState)>> = HashMap::new();
    let mut crossing: Vec<(usize, &PersonState)> = Vec::new();
    let mut walking = Vec::new();
    for person in &scene.frame.people {
        let here = |node: usize| node / n == floor;
        match person.location {
            Location::Reacting { node } if here(node) => {
                count[node % n] += 1;
                reacting[node % n].push(person);
            }
            Location::DoorQueue { door, node } => {
                queued[door] += 1;
                match (node, building.doors()[door].kind) {
                    (Some(node), _) if here(node) => {
                        count[node % n] += 1;
                        door_queue.entry(door).or_default().push((node % n, person));
                    }
                    (None, DoorKind::Street(exit)) if floor == 0 => {
                        street_queue.entry(exit).or_default().push(person)
                    }
                    _ => {}
                }
            }
            Location::Crossing { door, node, .. } => {
                if let Some(node) = node.filter(|&node| here(node)) {
                    count[node % n] += 1;
                }
                if node.map_or(floor == 0, here) {
                    crossing.push((door, person));
                }
            }
            Location::Walking { node, from, to, start, end } if here(node) => {
                count[node % n] += 1;
                let (a, b) = (layout.point(from), layout.point(to));
                walking.push((a.lerp(b, progress(scene.time, start, end)), person));
            }
            Location::Stairs { exit, floor: from, start, end }
                if stair_height(from, start, end, scene.time, 1.0).round() as usize == floor =>
            {
                in_stair.entry(exit).or_default().push(person);
            }
            _ => {}
        }
    }

    // Suelo de las salas, paredes, pasos abiertos y puertas.
    for (local, room) in layout.rooms.iter().enumerate() {
        let landing = landing_exit(plan, local).is_some();
        let fill = if landing { Color::new(0.16, 0.16, 0.17, 1.0) } else { Color::new(0.06, 0.06, 0.07, 1.0) };
        draw_rectangle(room.x, room.y, room.w, room.h, fill);
    }
    for &(a, b) in &layout.walls {
        draw_line(a.x, a.y, b.x, b.y, 2.0, OUTLINE);
    }
    for opening in layout.openings.iter().flatten() {
        draw_dashed(*opening, Color::new(OUTLINE.r, OUTLINE.g, OUTLINE.b, 0.45));
    }
    for (local, door) in layout.doors.iter().enumerate() {
        let Some(segment) = *door else { continue };
        let Some(&id) = scene.interior_doors.get(&(floor * m + local)) else { continue };
        draw_line(segment.0.x, segment.0.y, segment.1.x, segment.1.y, 4.0, ACCENT);
        if queued[id] > 0 {
            let at = middle(segment);
            draw_text(queued[id].to_string(), at.x + 5.0, at.y - 5.0, 14.0, WHITE);
        }
        hits.push_rect(segment_zone(segment, 6.0), Target::Door(id));
    }

    // Nombres de las salas con cuántas personas cuentan; en cuadrícula quienes
    // reaccionan y, en los rellanos, quien baja por la escalera.
    for (local, room) in layout.rooms.iter().enumerate() {
        let node = &plan.nodes[local];
        let exit = landing_exit(plan, local);
        let mut people = reacting[local].clone();
        let mut total = count[local];
        if let Some(exit) = exit {
            let stairs = in_stair.get(&exit).map(Vec::as_slice).unwrap_or_default();
            people.extend(stairs);
            total += stairs.len();
            hits.push_rect(*room, Target::Stair(exit));
        }
        let count = total.to_string();
        let count_width = measure_text(&count, None, 14, 1.0).width;
        let title = super::fit_text(&node.name, room.w - count_width - 18.0, 15.0);
        let size = measure_text(&title, None, 15, 1.0);
        draw_text(&title, room.x + 6.0, room.y + 16.0, 15.0, WHITE);
        draw_text(&count, room.right() - count_width - 6.0, room.y + 16.0, 14.0, MUTED);
        let label = Rect::new(room.x + 3.0, room.y + 2.0, size.width + 6.0, 18.0);
        hits.push_rect(label, exit.map_or(Target::Room(floor * n + local), Target::Stair));
        draw_people_grid(
            &people,
            Rect::new(room.x + 5.0, room.y + 22.0, room.w - 10.0, room.h - 27.0),
            hits,
        );
    }

    // Puertas a la calle, en la planta baja, con su cola fuera del edificio.
    if floor == 0 {
        for street in &layout.street {
            let Some(door) = building.street_door(street.exit) else { continue };
            let (a, b) = street.segment;
            draw_line(a.x, a.y, b.x, b.y, 5.0, ACCENT);
            hits.push_rect(segment_zone(street.segment, 7.0), Target::Door(door));
            let center = middle(street.segment) + street.outward * 52.0;
            let queue = Rect::new(center.x - 40.0, center.y - 30.0, 80.0, 60.0);
            centered_text("Calle", center.x, queue.y - 6.0, 15.0, ACCENT);
            let label_width = measure_text("Calle", None, 15, 1.0).width;
            hits.push_rect(
                Rect::new(center.x - label_width / 2.0 - 3.0, queue.y - 20.0, label_width + 6.0, 18.0),
                Target::Door(door),
            );
            let people = street_queue.get(&street.exit).map(Vec::as_slice).unwrap_or_default();
            draw_people_grid(people, queue, hits);
        }
    }

    // Colas de las puertas interiores, junto a la puerta en el lado de la sala
    // que dejan; quien cruza una puerta, sobre ella; quien anda, en su tramo.
    let size = (layout.scale * 0.25).clamp(6.0, 10.0);
    for (door, people) in &door_queue {
        let DoorKind::Interior { connection } = building.doors()[*door].kind else { continue };
        let Some(segment) = layout.doors[connection % m] else { continue };
        for (index, position) in queue_positions(segment, people, layout, size).into_iter().enumerate() {
            draw_person(position, size, people[index].1.id, hits);
        }
    }
    for (door, person) in crossing {
        let at = match building.doors()[door].kind {
            DoorKind::Interior { connection } => layout.doors[connection % m].map(middle),
            DoorKind::Street(exit) => layout.street.iter().find(|s| s.exit == exit).map(|s| middle(s.segment)),
        };
        if let Some(at) = at {
            draw_person(at, size, person.id, hits);
        }
    }
    for (position, person) in walking {
        draw_person(position, size, person.id, hits);
    }
}

/// Posiciones de quienes esperan en la cola de una puerta: en filas de cuatro
/// paralelas a la puerta, empezando junto a ella y entrando en la sala que deja
/// cada uno.
fn queue_positions(segment: Segment, people: &[(usize, &PersonState)], layout: &PlanLayout, size: f32) -> Vec<Vec2> {
    let center = middle(segment);
    let along = (segment.1 - segment.0).normalize_or_zero();
    let normal = vec2(-along.y, along.x);
    let spacing = size * 1.35;
    let mut totals: HashMap<usize, usize> = HashMap::new();
    for &(room, _) in people {
        *totals.entry(room).or_default() += 1;
    }
    let mut ranks: HashMap<usize, usize> = HashMap::new();
    people
        .iter()
        .map(|&(room, _)| {
            // Lado de la puerta en que está la sala.
            let inward = if normal.dot(layout.rooms[room].center() - center) >= 0.0 { normal } else { -normal };
            let rank = ranks.entry(room).or_default();
            let (row, column) = (*rank / 4, *rank % 4);
            *rank += 1;
            // Cada fila, centrada en la puerta.
            let in_row = (totals[&room] - row * 4).min(4);
            let offset = column as f32 - (in_row as f32 - 1.0) / 2.0;
            center + inward * spacing * (row as f32 + 1.0) + along * spacing * offset
        })
        .collect()
}

/// Salida cuyo rellano es la sala local `local`.
fn landing_exit(plan: &FloorPlan, local: usize) -> Option<ExitKind> {
    match plan.nodes[local].kind {
        NodeKind::EscaleraPrincipal => Some(ExitKind::Main),
        NodeKind::EscaleraEmergencia => Some(ExitKind::Emergency),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> FloorPlan {
        FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap()
    }

    fn index(plan: &FloorPlan, name: &str) -> usize {
        plan.nodes.iter().position(|n| n.name == name).unwrap()
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    /// ¿Está `point` sobre el tramo (a, b)?
    fn on_segment(point: Vec2, (a, b): Segment) -> bool {
        (a.distance(point) + point.distance(b) - a.distance(b)).abs() < 1e-3
    }

    #[test]
    fn rooms_fill_the_area_keeping_positions_and_aspect_ratio() {
        let plan = example();
        let area = Rect::new(60.0, 200.0, 1200.0, 600.0);
        let layout = plan_layout(&plan, area);
        // 32 x 14 m: manda el ancho (1200 / 32 = 37,5 px/m).
        assert!(near(layout.scale, 37.5));
        for (room, node) in layout.rooms.iter().zip(&plan.nodes) {
            assert!(room.x >= area.x - 1e-3 && room.right() <= area.right() + 1e-3);
            assert!(room.y >= area.y - 1e-3 && room.bottom() <= area.bottom() + 1e-3);
            assert!(near(room.w, node.width as f32 * 37.5) && near(room.h, node.depth as f32 * 37.5));
        }
        // Posiciones relativas: mismo desplazamiento en metros por la misma escala.
        let first = layout.rooms[0];
        for (room, node) in layout.rooms.iter().zip(&plan.nodes) {
            assert!(near(room.x - first.x, (node.x - plan.nodes[0].x) as f32 * 37.5));
            assert!(near(room.y - first.y, (node.y - plan.nodes[0].y) as f32 * 37.5));
        }
        // Salas contiguas quedan pegadas y el plano está centrado en el área.
        let room = |name: &str| layout.rooms[index(&plan, name)];
        assert!(near(room("Despacho 1").right(), room("Despacho 2").x));
        assert!(near(room("Despacho 1").bottom(), room("Pasillo").y));
        assert!(near(room("Escalera principal").x, area.x));
        assert!(near(room("Escalera de emergencia").right(), area.right()));
        let top = layout.rooms.iter().map(|r| r.y).fold(f32::MAX, f32::min);
        let bottom = layout.rooms.iter().map(|r| r.bottom()).fold(f32::MIN, f32::max);
        assert!(near(top - area.y, area.bottom() - bottom));
    }

    #[test]
    fn doors_lie_on_the_shared_edge_with_length_proportional_to_w() {
        let plan = example();
        let layout = plan_layout(&plan, Rect::new(0.0, 0.0, 640.0, 280.0));
        let mut doors = 0;
        for (id, link) in plan.connections.iter().enumerate() {
            let Some(width) = link.width else {
                assert!(layout.doors[id].is_none());
                continue;
            };
            doors += 1;
            let (a, b) = layout.doors[id].unwrap();
            let edge = shared_edge(&plan.nodes[link.a], &plan.nodes[link.b]).expect("Salas contiguas");
            let edge = (
                vec2(edge.0.x as f32, edge.0.y as f32) * layout.scale,
                vec2(edge.1.x as f32, edge.1.y as f32) * layout.scale,
            );
            assert!(on_segment(a, edge) && on_segment(b, edge), "puerta {id}");
            assert!(near(a.distance(b), width as f32 * layout.scale));
            // Centrada en el solape de los dos rectángulos.
            assert!(near(middle((a, b)).distance(middle(edge)), 0.0));
        }
        assert_eq!(doors, 10);
        // La puerta se dibuja centrada en el punto de la conexión del modelo.
        for (id, link) in plan.connections.iter().enumerate() {
            let door = layout.doors[id].unwrap();
            assert!(near(middle(door).distance(layout.point(link.point)), 0.0), "puerta {id}");
        }
        // Sala de reuniones -> Despacho 6: pared x = 20 m, solape y de 8 a 14 m.
        let (a, b) = layout.doors[8].unwrap();
        assert!(near(a.x, 20.0 * 20.0) && near(b.x, 20.0 * 20.0));
        assert!(near(middle((a, b)).y, 11.0 * 20.0));
    }

    #[test]
    fn meters_map_to_screen_with_the_room_rectangles() {
        let plan = example();
        let layout = plan_layout(&plan, Rect::new(60.0, 200.0, 1200.0, 600.0));
        for (room, node) in layout.rooms.iter().zip(&plan.nodes) {
            let corner = layout.point(Point::new(node.x, node.y));
            assert!(near(corner.x, room.x) && near(corner.y, room.y));
            assert!(near(layout.point(node.center()).distance(room.center()), 0.0));
        }
    }

    #[test]
    fn queued_people_wait_next_to_their_door_inside_the_room_they_leave() {
        let plan = example();
        let layout = plan_layout(&plan, Rect::new(0.0, 0.0, 640.0, 280.0));
        let office = index(&plan, "Despacho 2");
        // Puerta Despacho 2 -> Pasillo (conexión 3), en la pared y = 6 m.
        let door = layout.doors[3].unwrap();
        let state = |id| PersonState { id, location: Location::Outside, next_step: 0, queue_wait: 0.0 };
        let people: Vec<PersonState> = (0..6).map(state).collect();
        let queue: Vec<(usize, &PersonState)> = people.iter().map(|p| (office, p)).collect();
        let positions = queue_positions(door, &queue, &layout, 8.0);
        assert_eq!(positions.len(), 6);
        let room = layout.rooms[office];
        for position in &positions {
            // Dentro del despacho (por encima de la pared) y cerca de la puerta.
            assert!(position.y < door.0.y && room.contains(*position), "{position:?}");
            assert!(position.distance(middle(door)) < 40.0);
        }
        // Los cuatro primeros, en la primera fila, junto a la puerta.
        assert!(positions[..4].iter().all(|p| near(p.y, door.0.y - 8.0 * 1.35)));
        assert!(near(positions[4].y, door.0.y - 2.0 * 8.0 * 1.35));
        // Cada fila va centrada en la puerta: una persona sola, justo delante.
        let alone = queue_positions(door, &queue[..1], &layout, 8.0);
        assert!(near(alone[0].x, middle(door).x));
        assert!(near((positions[4].x + positions[5].x) / 2.0, middle(door).x));
    }

    #[test]
    fn passages_leave_their_shared_edge_open() {
        let plan = crate::model::system::tests::plan("", 1, 1, crate::model::system::tests::ROOM_TO_STAIR);
        let layout = plan_layout(&plan, Rect::new(0.0, 0.0, 640.0, 320.0));
        let mut passages = 0;
        for (id, link) in plan.connections.iter().enumerate() {
            if link.kind != ConnectionKind::Paso {
                continue;
            }
            passages += 1;
            let opening = layout.openings[id].expect("Tramos de pasillo contiguos");
            for t in [0.1, 0.5, 0.9] {
                let point = opening.0.lerp(opening.1, t);
                assert!(!layout.walls.iter().any(|&wall| on_segment(point, wall)), "paso {id}");
            }
        }
        assert_eq!(passages, 1);
        // El ejemplo no tiene pasos: todas las paredes comunes llevan muro.
        let plan = example();
        let layout = plan_layout(&plan, Rect::new(0.0, 0.0, 640.0, 280.0));
        assert!(layout.openings.iter().all(Option::is_none));
        // Muro entre Despacho 1 y Despacho 2.
        let wall_point = vec2(10.0, 3.0) * 20.0;
        assert!(layout.walls.iter().any(|&wall| on_segment(wall_point, wall)));
        // Bajo la puerta del Despacho 2 también hay pared (la puerta se pinta encima).
        let door = layout.doors[3].unwrap();
        assert!(layout.walls.iter().any(|&wall| on_segment(middle(door), wall)));
    }

    #[test]
    fn street_doors_sit_on_the_outer_wall_of_their_landing() {
        let plan = example();
        let layout = plan_layout(&plan, Rect::new(0.0, 0.0, 640.0, 280.0));
        assert_eq!(layout.street.len(), 2);
        let main = layout.street.iter().find(|s| s.exit == ExitKind::Main).unwrap();
        let emergency = layout.street.iter().find(|s| s.exit == ExitKind::Emergency).unwrap();
        assert_eq!(main.outward, vec2(-1.0, 0.0));
        assert_eq!(emergency.outward, vec2(1.0, 0.0));
        assert!(near(main.segment.0.x, 0.0) && near(main.segment.1.x, 0.0));
        assert!(near(emergency.segment.0.x, 640.0));
        assert!(near(middle(main.segment).y, 7.0 * 20.0));
        assert!(near(main.segment.0.distance(main.segment.1), 0.8 * 20.0));
    }

    #[test]
    fn interval_subtraction_and_separate_rooms() {
        assert_eq!(subtract((0.0, 10.0), &[(2.0, 4.0), (6.0, 7.0)]), vec![(0.0, 2.0), (4.0, 6.0), (7.0, 10.0)]);
        assert_eq!(subtract((0.0, 10.0), &[(0.0, 10.0)]), vec![]);
        assert_eq!(subtract((0.0, 10.0), &[]), vec![(0.0, 10.0)]);
        let room = |x: f64, y: f64| NodeTemplate {
            name: String::new(),
            kind: NodeKind::Habitacion,
            x,
            y,
            width: 2.0,
            depth: 2.0,
        };
        assert_eq!(shared_edge(&room(0.0, 0.0), &room(2.0, 1.0)), Some((dvec2(2.0, 1.0), dvec2(2.0, 2.0))));
        assert_eq!(shared_edge(&room(0.0, 0.0), &room(1.0, 2.0)), Some((dvec2(1.0, 2.0), dvec2(2.0, 2.0))));
        assert_eq!(shared_edge(&room(0.0, 0.0), &room(5.0, 0.0)), None);
        // Solo se tocan en una esquina: no hay borde común.
        assert_eq!(shared_edge(&room(0.0, 0.0), &room(2.0, 2.0)), None);
    }
}
