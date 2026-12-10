//! # Grafo de una planta, visto desde arriba
//!
//! `graph_layout` recorre el grafo de la planta tipo en anchura desde los
//! rellanos de las escaleras y coloca las salas en columnas según el número de
//! conexiones hasta la escalera más cercana, con las escaleras a la derecha.
//! Dentro de cada columna ordena las salas por la posición media de sus vecinas
//! de la columna anterior, para que se crucen pocas líneas. Cada conexión es una
//! polilínea entre los centros de sus salas: si une salas de la misma columna
//! que no son contiguas, rodea la columna por la derecha. Las conexiones
//! paralelas entre las mismas salas se separan. A la derecha de cada rellano va
//! el hueco de la escalera (por donde se baja) y, en la planta baja, la puerta a
//! la calle.
//!
//! `draw_floor` dibuja con ese esquema el fotograma de una planta: los pasos
//! como líneas con su longitud, las puertas como círculos (rellenos mientras
//! alguien las cruza, con el tamaño de su cola), las salas con sus ocupantes y a
//! quien recorre un paso, interpolado sobre su línea.

use super::building3d::stair_height;
use super::hover::{Hits, Target};
use super::{ACCENT, MUTED, OUTLINE, Scene, centered_text, draw_people_grid, draw_person, progress};
use crate::model::config::{ConnectionKind, FloorPlan, NodeKind};
use crate::model::entitys::{ExitKind, Location};
use crate::model::resources::DoorKind;
use crate::simulation::PersonState;
use macroquad::prelude::*;
use std::collections::{HashMap, VecDeque};

/// Ancho reservado a la derecha para los huecos de escalera y las puertas a la calle.
const RIGHT_MARGIN: f32 = 150.0;
const DOOR_RADIUS: f32 = 11.0;
const STREET_RADIUS: f32 = 13.0;

/// Posiciones del grafo de una planta en pantalla.
#[derive(Debug, Clone)]
pub struct GraphLayout {
    /// Caja de cada nodo local.
    pub rooms: Vec<Rect>,
    /// Polilínea de cada conexión local, del extremo `a` al `b`.
    pub links: Vec<Vec<Vec2>>,
    /// Puerta o etiqueta de longitud de cada conexión local.
    pub anchors: Vec<Vec2>,
    /// Hueco de cada escalera, a la derecha de su rellano.
    pub stairs: Vec<(ExitKind, Rect)>,
    /// Puerta a la calle de cada escalera.
    pub street: Vec<(ExitKind, Vec2)>,
}

/// Coloca el grafo de la planta tipo en `area`.
pub fn graph_layout(plan: &FloorPlan, area: Rect) -> GraphLayout {
    let count = plan.nodes.len();
    let adjacency = plan.adjacency();
    let center_y = |node: usize| plan.nodes[node].y + plan.nodes[node].depth / 2.0;

    // Niveles en anchura desde los rellanos.
    let mut levels: Vec<Option<usize>> = vec![None; count];
    let mut pending = VecDeque::new();
    let mut landings: Vec<usize> = [plan.main_stair, plan.emergency_stair].into_iter().flatten().collect();
    landings.sort_by(|&a, &b| center_y(a).total_cmp(&center_y(b)));
    for &landing in &landings {
        levels[landing] = Some(0);
        pending.push_back(landing);
    }
    while let Some(node) = pending.pop_front() {
        let level = levels[node].expect("Nodo con nivel");
        for &connection in &adjacency[node] {
            let other = plan.connections[connection].other(node);
            if levels[other].is_none() {
                levels[other] = Some(level + 1);
                pending.push_back(other);
            }
        }
    }
    let reached = levels.iter().flatten().copied().max().unwrap_or(0);
    let columns: Vec<usize> = levels.iter().map(|level| level.unwrap_or(reached + 1)).collect();
    let column_count = columns.iter().copied().max().unwrap_or(0) + 1;

    // Orden dentro de cada columna: media de las filas de las vecinas de la anterior.
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); column_count];
    let mut row_fraction = vec![0.5f64; count];
    for (column, group) in groups.iter_mut().enumerate() {
        let mut members: Vec<(f64, f64, usize)> = (0..count)
            .filter(|&node| columns[node] == column)
            .map(|node| {
                let previous: Vec<f64> = adjacency[node]
                    .iter()
                    .map(|&c| plan.connections[c].other(node))
                    .filter(|&other| column > 0 && columns[other] + 1 == column)
                    .map(|other| row_fraction[other])
                    .collect();
                let key = if previous.is_empty() {
                    f64::INFINITY
                } else {
                    previous.iter().sum::<f64>() / previous.len() as f64
                };
                (key, center_y(node), node)
            })
            .collect();
        members.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let len = members.len() as f64;
        for (row, &(_, _, node)) in members.iter().enumerate() {
            row_fraction[node] = (row as f64 + 0.5) / len;
            group.push(node);
        }
    }

    let graph_w = (area.w - RIGHT_MARGIN).max(1.0);
    let column_width = graph_w / column_count as f32;
    let width = (column_width * 0.62).min(190.0);
    let mut rooms = vec![Rect::default(); count];
    let mut rows = vec![0usize; count];
    for (column, group) in groups.iter().enumerate() {
        let row_height = area.h / group.len().max(1) as f32;
        let height = (row_height * 0.64).min(120.0);
        let x = area.x + graph_w - (column as f32 + 0.5) * column_width;
        for (row, &node) in group.iter().enumerate() {
            let y = area.y + (row as f32 + 0.5) * row_height;
            rooms[node] = Rect::new(x - width / 2.0, y - height / 2.0, width, height);
            rows[node] = row;
        }
    }

    // Conexiones: rectas, rodeando la columna o separadas si son paralelas.
    let mut parallel = HashMap::<(usize, usize), Vec<usize>>::new();
    for (id, link) in plan.connections.iter().enumerate() {
        parallel.entry((link.a.min(link.b), link.a.max(link.b))).or_default().push(id);
    }
    let mut links = vec![Vec::new(); plan.connections.len()];
    let mut anchors = vec![Vec2::ZERO; plan.connections.len()];
    for ids in parallel.values() {
        for (index, &id) in ids.iter().enumerate() {
            let link = &plan.connections[id];
            let (start, end) = (rooms[link.a].center(), rooms[link.b].center());
            let offset = index as f32 - (ids.len() - 1) as f32 / 2.0;
            let same_column = columns[link.a] == columns[link.b];
            if same_column && rows[link.a].abs_diff(rows[link.b]) > 1 {
                let side = rooms[link.a].right() + (column_width - width) * 0.25 + offset * 18.0;
                links[id] = vec![start, vec2(side, start.y), vec2(side, end.y), end];
                anchors[id] = vec2(side, (start.y + end.y) / 2.0);
            } else {
                let direction = (end - start).normalize_or_zero();
                let middle = (start + end) / 2.0 + vec2(-direction.y, direction.x) * offset * 26.0;
                links[id] = vec![start, middle, end];
                anchors[id] = middle;
            }
        }
    }

    let mut stairs = Vec::new();
    let mut street = Vec::new();
    for (exit, landing) in [(ExitKind::Main, plan.main_stair), (ExitKind::Emergency, plan.emergency_stair)] {
        let Some(landing) = landing else { continue };
        let room = rooms[landing];
        let shaft = Rect::new(area.x + graph_w + 16.0, room.y, 58.0, room.h);
        street.push((exit, vec2(shaft.right() + 40.0, shaft.center().y)));
        stairs.push((exit, shaft));
    }

    GraphLayout { rooms, links, anchors, stairs, street }
}

/// Punto a una fracción `t` del recorrido de una polilínea.
pub fn along(points: &[Vec2], t: f32) -> Vec2 {
    let total: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let mut remaining = total * t.clamp(0.0, 1.0);
    for pair in points.windows(2) {
        let length = pair[0].distance(pair[1]);
        if remaining <= length && length > 0.0 {
            return pair[0].lerp(pair[1], remaining / length);
        }
        remaining -= length;
    }
    points.last().copied().unwrap_or_default()
}

/// Dibuja el grafo de la planta `floor` con las personas del fotograma.
pub fn draw_floor(scene: &Scene, floor: usize, layout: &GraphLayout, hits: &mut Hits) {
    let building = scene.building;
    let plan = building.plan();
    let (n, m) = (plan.nodes.len(), plan.connections.len());

    // Reparto del fotograma en la planta.
    let mut in_node: Vec<Vec<&PersonState>> = vec![Vec::new(); n];
    let mut in_stair: HashMap<ExitKind, Vec<&PersonState>> = HashMap::new();
    let mut street_queue: HashMap<ExitKind, Vec<&PersonState>> = HashMap::new();
    let mut queued = vec![0usize; building.doors().len()];
    let mut crossing: Vec<(usize, &PersonState)> = Vec::new();
    let mut walking = Vec::new();
    for person in &scene.frame.people {
        match person.location {
            Location::Reacting { node } if node / n == floor => in_node[node % n].push(person),
            Location::DoorQueue { door, node } => {
                queued[door] += 1;
                match (node, building.doors()[door].kind) {
                    (Some(node), _) if node / n == floor => in_node[node % n].push(person),
                    (None, DoorKind::Street(exit)) if floor == 0 => {
                        street_queue.entry(exit).or_default().push(person)
                    }
                    _ => {}
                }
            }
            Location::Crossing { door, node, .. } => {
                let here = node.map_or(floor == 0, |node| node / n == floor);
                if here {
                    crossing.push((door, person));
                }
            }
            Location::Walking { connection, from, start, end, .. } if from / n == floor => {
                let local = connection % m;
                let mut points = layout.links[local].clone();
                if plan.connections[local].a != from % n {
                    points.reverse();
                }
                walking.push((along(&points, progress(scene.time, start, end)), person));
            }
            Location::Stairs { exit, floor: from, start, end } => {
                let height = stair_height(from, start, end, scene.time, 1.0);
                if height.round() as usize == floor {
                    in_stair.entry(exit).or_default().push(person);
                }
            }
            _ => {}
        }
    }

    // Conexiones.
    for (local, link) in plan.connections.iter().enumerate() {
        for pair in layout.links[local].windows(2) {
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 1.5, OUTLINE);
        }
        if link.kind == ConnectionKind::Paso {
            let anchor = layout.anchors[local];
            let label = format!("{} m", trim_number(link.length));
            let size = measure_text(&label, None, 14, 1.0);
            draw_rectangle(anchor.x - size.width / 2.0 - 3.0, anchor.y - 11.0, size.width + 6.0, 16.0, BLACK);
            centered_text(&label, anchor.x, anchor.y + 2.0, 14.0, MUTED);
        }
    }

    // Salas.
    for (local, room) in layout.rooms.iter().enumerate() {
        let node = &plan.nodes[local];
        let stair = matches!(node.kind, NodeKind::EscaleraPrincipal | NodeKind::EscaleraEmergencia);
        draw_rectangle(room.x, room.y, room.w, room.h, BLACK);
        draw_rectangle_lines(room.x, room.y, room.w, room.h, 2.0, if stair { MUTED } else { OUTLINE });
        let title = match node.kind {
            NodeKind::EscaleraPrincipal => "ESCALERA PRINCIPAL".to_owned(),
            NodeKind::EscaleraEmergencia => "ESCALERA EMERGENCIA".to_owned(),
            _ => node.name.clone(),
        };
        let people = &in_node[local];
        let count = people.len().to_string();
        let count_width = measure_text(&count, None, 15, 1.0).width;
        draw_text(fit_text(&title, room.w - count_width - 22.0, 15.0), room.x + 8.0, room.y + 18.0, 15.0, WHITE);
        draw_text(&count, room.right() - count_width - 8.0, room.y + 18.0, 15.0, MUTED);
        draw_people_grid(
            people,
            Rect::new(room.x + 6.0, room.y + 24.0, room.w - 12.0, room.h - 28.0),
            hits,
        );
    }

    // Puertas interiores.
    for (local, link) in plan.connections.iter().enumerate() {
        if link.kind != ConnectionKind::Puerta {
            continue;
        }
        let Some(&door) = scene.interior_doors.get(&(floor * m + local)) else { continue };
        let center = layout.anchors[local];
        let busy = crossing.iter().any(|&(d, _)| d == door);
        draw_circle(center.x, center.y, DOOR_RADIUS, if busy { ACCENT } else { BLACK });
        draw_circle_lines(center.x, center.y, DOOR_RADIUS, 1.5, MUTED);
        if queued[door] > 0 {
            draw_text(queued[door].to_string(), center.x + DOOR_RADIUS + 3.0, center.y - 6.0, 14.0, WHITE);
        }
        hits.push_circle(center, DOOR_RADIUS, Target::Door(door));
    }

    // Huecos de escalera y puertas a la calle.
    for &(exit, shaft) in &layout.stairs {
        draw_rectangle(shaft.x, shaft.y, shaft.w, shaft.h, BLACK);
        draw_rectangle_lines(shaft.x, shaft.y, shaft.w, shaft.h, 2.0, MUTED);
        if let Some((_, room)) = plan_landing(layout, plan, exit) {
            draw_line(room.right(), room.center().y, shaft.x, shaft.center().y, 1.5, OUTLINE);
        }
        centered_text(if floor == 0 { "SALE" } else { "BAJA" }, shaft.center().x, shaft.y + 16.0, 13.0, MUTED);
        let people = in_stair.get(&exit).map(Vec::as_slice).unwrap_or_default();
        draw_people_grid(people, Rect::new(shaft.x + 4.0, shaft.y + 22.0, shaft.w - 8.0, shaft.h - 26.0), hits);
        hits.push_rect(shaft, Target::Stair(exit));
    }
    if floor == 0 {
        for &(exit, center) in &layout.street {
            let Some(door) = building.street_door(exit) else { continue };
            if let Some(&(_, shaft)) = layout.stairs.iter().find(|(e, _)| *e == exit) {
                draw_line(shaft.right(), center.y, center.x - STREET_RADIUS, center.y, 1.5, OUTLINE);
            }
            let busy = crossing.iter().any(|&(d, _)| d == door);
            draw_circle(center.x, center.y, STREET_RADIUS, if busy { ACCENT } else { BLACK });
            draw_circle_lines(center.x, center.y, STREET_RADIUS, 1.5, ACCENT);
            centered_text("Calle", center.x, center.y - STREET_RADIUS - 6.0, 14.0, ACCENT);
            if queued[door] > 0 {
                centered_text(&format!("cola {}", queued[door]), center.x, center.y + STREET_RADIUS + 16.0, 14.0, WHITE);
            }
            hits.push_circle(center, STREET_RADIUS, Target::Door(door));
            let people = street_queue.get(&exit).map(Vec::as_slice).unwrap_or_default();
            draw_people_grid(
                people,
                Rect::new(center.x - 28.0, center.y + STREET_RADIUS + 22.0, 56.0, 60.0),
                hits,
            );
        }
    }

    // Quien cruza una puerta o recorre un paso.
    for (door, person) in crossing {
        let center = match building.doors()[door].kind {
            DoorKind::Interior { connection } => layout.anchors[connection % m],
            DoorKind::Street(exit) => {
                let Some(&(_, center)) = layout.street.iter().find(|(e, _)| *e == exit) else { continue };
                center
            }
        };
        draw_person(center, 7.0, person.id, hits);
    }
    for (position, person) in walking {
        draw_person(position, 7.0, person.id, hits);
    }
}

fn plan_landing(layout: &GraphLayout, plan: &FloorPlan, exit: ExitKind) -> Option<(usize, Rect)> {
    let landing = match exit {
        ExitKind::Main => plan.main_stair,
        ExitKind::Emergency => plan.emergency_stair,
    }?;
    Some((landing, layout.rooms[landing]))
}

/// Número sin decimales innecesarios.
fn trim_number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Recorta un texto con «...» para que quepa en `width` píxeles.
fn fit_text(text: &str, width: f32, size: f32) -> String {
    if measure_text(text, None, size as u16, 1.0).width <= width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "...";
        if measure_text(&candidate, None, size as u16, 1.0).width <= width {
            return candidate;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> FloorPlan {
        FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap()
    }

    #[test]
    fn layout_keeps_doors_between_rooms_and_stairs_to_the_right() {
        let plan = example();
        let area = Rect::new(60.0, 200.0, 1230.0, 520.0);
        let layout = graph_layout(&plan, area);
        let inside = |rect: Rect| {
            rect.x >= area.x - 1e-3
                && rect.right() <= area.right() + 1e-3
                && rect.y >= area.y - 1e-3
                && rect.bottom() <= area.bottom() + 1e-3
        };
        assert!(layout.rooms.iter().all(|&room| inside(room)));
        for (local, anchor) in layout.anchors.iter().enumerate() {
            assert!(area.contains(*anchor), "conexión {local}");
            for (node, room) in layout.rooms.iter().enumerate() {
                assert!(!room.contains(*anchor), "conexión {local} dentro de la sala {node}");
            }
        }
        // Los rellanos están en la columna 0, la de más a la derecha.
        let main = plan.main_stair.unwrap();
        let emergency = plan.emergency_stair.unwrap();
        let right = layout.rooms.iter().map(|room| room.right()).fold(f32::MIN, f32::max);
        assert_eq!(layout.rooms[main].right(), right);
        assert_eq!(layout.rooms[emergency].right(), right);
        // Hueco y puerta a la calle a la derecha de su rellano y dentro del área.
        for (exit, shaft) in &layout.stairs {
            let landing = if *exit == ExitKind::Main { main } else { emergency };
            assert!(shaft.x > layout.rooms[landing].right());
            assert!(inside(*shaft));
        }
        for (exit, door) in &layout.street {
            let (_, shaft) = layout.stairs.iter().find(|(e, _)| e == exit).unwrap();
            assert!(door.x - STREET_RADIUS > shaft.right() && door.x + STREET_RADIUS <= area.right());
        }
        // Los despachos quedan a la izquierda de los pasillos que llevan a la escalera.
        let x = |name: &str| layout.rooms[plan.nodes.iter().position(|n| n.name == name).unwrap()].x;
        assert!(x("Despacho 2") < x("Pasillo 1") && x("Pasillo 1") < x("Pasillo 0"));
    }

    #[test]
    fn walkers_follow_the_polyline() {
        let points = [vec2(0.0, 0.0), vec2(10.0, 0.0), vec2(10.0, 10.0)];
        assert_eq!(along(&points, 0.0), vec2(0.0, 0.0));
        assert_eq!(along(&points, 0.25), vec2(5.0, 0.0));
        assert_eq!(along(&points, 0.75), vec2(10.0, 5.0));
        assert_eq!(along(&points, 1.0), vec2(10.0, 10.0));
        assert_eq!(trim_number(6.0), "6");
        assert_eq!(trim_number(2.5), "2.5");
    }
}
