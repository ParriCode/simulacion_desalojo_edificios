//! # Reproducción, dibujo de las plantas y resultados
//!
//! `run` contiene el bucle de Macroquad. Lee el teclado y el ratón, dibuja el
//! fotograma seleccionado y permite alternar entre las plantas y el resumen.
//! Trabaja sobre el historial ya calculado de la réplica 0. `Playback::new`
//! establece los límites de la reproducción. `seek` mueve el cursor y pausa,
//! `toggle` cambia entre reproducción y pausa, y `advance` transforma el tiempo
//! real transcurrido en avances del historial según la velocidad elegida.
//!
//! `floor_layout` reparte el área en un panel por planta (la más alta arriba) y
//! escala en cada uno las salas de la planta tipo con sus `x`, `y`, `ancho` y
//! `fondo`. `draw_floors` dibuja las salas con las personas que cuentan en cada
//! nodo, los pasos como líneas, las puertas como círculos (rellenos mientras
//! alguien las cruza, con el tamaño de su cola) y las puertas a la calle junto
//! a las escaleras de la planta baja. Quien recorre un paso se dibuja
//! interpolado entre los dos nodos, y quien baja una escalera, en el rellano de
//! la planta por la que va.
//!
//! `draw_header` indica el instante, el estado de la reproducción, los
//! recuentos y si ya se ha alcanzado $T_95$. `draw_controls` gestiona los
//! botones, y `draw_timeline` permite buscar instantes arrastrando el cursor y
//! marca $T_95$. `draw_results` presenta las métricas de la réplica, las de
//! cada puerta a la calle y escalera, y el estado de la exportación.
//!
//! Las pruebas comprueban que las salas quedan dentro de su panel y que los
//! controles respetan los límites del historial.

use crate::model::config::{ConnectionKind, FloorPlan, NodeKind};
use crate::model::entitys::{ExitKind, Location};
use crate::model::resources::DoorKind;
use crate::model::system::Building;
use crate::result::SimulationResult;
use crate::simulation::{PersonState, Simulation, SimulationFrame};
use macroquad::prelude::*;

const OUTLINE: Color = Color::new(0.36, 0.38, 0.40, 1.0);
const MUTED: Color = Color::new(0.60, 0.62, 0.64, 1.0);
const ACCENT: Color = Color::new(1.0, 0.84, 0.15, 1.0);
const SPEEDS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

/// Estado de la reproducción del historial ya calculado.
struct Playback {
    /// Índice del fotograma visible.
    frame: usize,
    /// Último índice disponible para la navegación.
    last_frame: usize,
    /// Indica si el reloj de reproducción avanza.
    playing: bool,
    /// Segundos de reproducción pendientes de convertir en fotogramas.
    accumulator: f32,
    /// Índice del multiplicador elegido en SPEEDS.
    speed: usize,
}

impl Playback {
    fn new(frame_count: usize) -> Self {
        Self {
            frame: 0,
            last_frame: frame_count.saturating_sub(1),
            playing: false,
            accumulator: 0.0,
            speed: 1,
        }
    }

    fn seek(&mut self, frame: usize) {
        self.frame = frame.min(self.last_frame);
        self.accumulator = 0.0;
        self.playing = false;
    }

    fn toggle(&mut self) {
        if self.last_frame == 0 {
            return;
        }
        if self.frame == self.last_frame {
            self.seek(0);
        }
        self.playing = !self.playing;
    }

    fn advance(&mut self, delta: f32) {
        if !self.playing {
            return;
        }
        self.accumulator += delta * SPEEDS[self.speed];
        while self.accumulator >= 1.0 && self.frame < self.last_frame {
            self.frame += 1;
            self.accumulator -= 1.0;
        }
        if self.frame == self.last_frame {
            self.playing = false;
            self.accumulator = 0.0;
        }
    }
}

pub async fn run(simulation: &Simulation, result: &SimulationResult, csv_status: &str) {
    let frames = simulation.frames();
    let mut playback = Playback::new(frames.len());
    let mut dragging_timeline = false;
    let mut show_results = false;

    loop {
        if show_results {
            clear_background(BLACK);
            if draw_results(result, csv_status) || is_key_pressed(KeyCode::Escape) {
                show_results = false;
            }
            next_frame().await;
            continue;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        playback.advance(get_frame_time());
        if is_key_pressed(KeyCode::Space) {
            playback.toggle();
        }
        if is_key_pressed(KeyCode::Left) {
            playback.seek(playback.frame.saturating_sub(1));
        }
        if is_key_pressed(KeyCode::Right) {
            playback.seek(playback.frame.saturating_add(1));
        }
        if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Home) {
            playback.seek(0);
        }
        if is_key_pressed(KeyCode::End) {
            playback.seek(playback.last_frame);
        }

        clear_background(BLACK);
        draw_controls(&mut playback);
        if button(
            "Ver resultados",
            Rect::new(448.0, screen_height() - 151.0, 152.0, 36.0),
        ) {
            playback.playing = false;
            dragging_timeline = false;
            show_results = true;
        }
        draw_timeline(&mut playback, &mut dragging_timeline, result.t95);

        let frame = &frames[playback.frame];
        draw_header(frame, frames.last().unwrap().time, &playback, result.t95);
        let area = Rect::new(48.0, 155.0, screen_width() - 96.0, screen_height() - 420.0);
        draw_floors(simulation.building(), frame, area);
        draw_outside(frame);

        next_frame().await;
    }
}

fn draw_results(result: &SimulationResult, csv_status: &str) -> bool {
    draw_text("RESULTADOS DE EVACUACIÓN", 48.0, 58.0, 32.0, WHITE);
    let show = |value: Option<f64>| value.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
    let lines = [
        format!("Semilla: {}", result.seed),
        format!("Evacuados: {} / {}", result.evacuated, result.population),
        format!("T95 (sale el 95 %): {:.2} s", result.t95),
        format!("T100: {:.2} s", result.t100),
        format!("Tiempo medio de evacuación: {:.2} s", result.mean_evacuation),
        format!("Retardo medio de reacción: {:.2} s", result.mean_reaction),
        format!("Espera media en colas: {:.2} s", result.mean_wait),
    ];
    for (row, line) in lines.iter().enumerate() {
        let color = if row == 2 { ACCENT } else { WHITE };
        draw_text(line, 48.0, 110.0 + row as f32 * 30.0, 23.0, color);
    }

    let mut y = 110.0 + lines.len() as f32 * 30.0 + 20.0;
    draw_text("Puertas a la calle", 48.0, y, 23.0, ACCENT);
    for exit in &result.exits {
        y += 28.0;
        draw_text(
            format!(
                "{} · {} personas ({:.1} %) · espera media {} s, máx. {:.2} s · cola máx. {} · flujo {} pers/s",
                exit.exit.label(),
                exit.evacuated,
                exit.percent,
                show(exit.mean_wait),
                exit.max_wait,
                exit.max_queue,
                show(exit.mean_flow)
            ),
            48.0,
            y,
            20.0,
            WHITE,
        );
    }
    y += 44.0;
    draw_text("Escaleras", 48.0, y, 23.0, ACCENT);
    for stair in &result.stairs {
        y += 28.0;
        draw_text(
            format!(
                "{} · {} personas bajan · una cada {} s",
                stair.exit.label(),
                stair.users,
                show(stair.mean_interval)
            ),
            48.0,
            y,
            20.0,
            WHITE,
        );
    }

    draw_text(csv_status, 48.0, screen_height() - 89.0, 18.0, MUTED);
    button(
        "Volver",
        Rect::new(48.0, screen_height() - 62.0, 100.0, 36.0),
    )
}

fn draw_header(frame: &SimulationFrame, total_time: u64, playback: &Playback, t95: f64) {
    draw_text("EVACUACIÓN", 48.0, 51.0, 32.0, WHITE);
    draw_text(
        "Rectángulos: salas · líneas: pasos · círculos: puertas (número: cola) · amarillo: personas",
        48.0,
        80.0,
        18.0,
        MUTED,
    );
    let state = if playback.frame == playback.last_frame {
        "FINALIZADA"
    } else if playback.playing {
        "REPRODUCIENDO"
    } else {
        "EN PAUSA"
    };
    right_text(state, screen_width() - 48.0, 51.0, 18.0, ACCENT);
    let t95_state = if frame.time as f64 >= t95 {
        format!("T95 = {t95:.2} s alcanzado")
    } else {
        format!("T95 = {t95:.2} s")
    };
    draw_text(
        format!("Instante {} / {} s     {t95_state}", frame.time, total_time),
        48.0,
        125.0,
        24.0,
        WHITE,
    );
    let outside = frame
        .people
        .iter()
        .filter(|person| person.location == Location::Outside)
        .count();
    right_text(
        &format!(
            "Dentro: {}     Fuera: {} / {}",
            frame.people.len() - outside,
            outside,
            frame.people.len()
        ),
        screen_width() - 48.0,
        125.0,
        22.0,
        ACCENT,
    );
}

/// Panel de cada planta y rectángulo de cada sala dentro de él, por planta.
fn floor_layout(plan: &FloorPlan, area: Rect) -> Vec<(Rect, Vec<Rect>)> {
    let min_x = plan.nodes.iter().map(|n| n.x).fold(f64::INFINITY, f64::min);
    let min_y = plan.nodes.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
    let max_x = plan.nodes.iter().map(|n| n.x + n.width).fold(f64::NEG_INFINITY, f64::max);
    let max_y = plan.nodes.iter().map(|n| n.y + n.depth).fold(f64::NEG_INFINITY, f64::max);
    let (plan_w, plan_h) = ((max_x - min_x) as f32, (max_y - min_y) as f32);
    let floors = plan.floors.max(1);
    const PAD: f32 = 10.0;
    const TITLE: f32 = 22.0;

    // Número de columnas que da la mayor escala.
    let (columns, scale) = (1..=floors)
        .map(|columns| {
            let rows = floors.div_ceil(columns);
            let w = area.w / columns as f32 - 2.0 * PAD;
            let h = area.h / rows as f32 - 2.0 * PAD - TITLE;
            (columns, (w / plan_w).min(h / plan_h).max(0.0))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let rows = floors.div_ceil(columns);
    let (cell_w, cell_h) = (area.w / columns as f32, area.h / rows as f32);

    (0..floors)
        .map(|floor| {
            let slot = floors - 1 - floor;
            let panel = Rect::new(
                area.x + (slot % columns) as f32 * cell_w,
                area.y + (slot / columns) as f32 * cell_h,
                cell_w,
                cell_h,
            );
            let origin = vec2(
                panel.x + (panel.w - plan_w * scale) / 2.0,
                panel.y + TITLE + PAD + (panel.h - TITLE - 2.0 * PAD - plan_h * scale) / 2.0,
            );
            let rooms = plan
                .nodes
                .iter()
                .map(|node| {
                    Rect::new(
                        origin.x + (node.x - min_x) as f32 * scale,
                        origin.y + (node.y - min_y) as f32 * scale,
                        node.width as f32 * scale,
                        node.depth as f32 * scale,
                    )
                })
                .collect();
            (panel, rooms)
        })
        .collect()
}

/// Punto de una puerta: el centro de la zona en que se tocan las dos salas.
fn door_point(a: Rect, b: Rect) -> Vec2 {
    let to_b = a.center().clamp(b.point(), b.point() + b.size());
    let to_a = b.center().clamp(a.point(), a.point() + a.size());
    (to_a + to_b) / 2.0
}

/// Fracción recorrida entre `start` y `end` en el instante `time`.
fn progress(time: f64, start: f64, end: f64) -> f32 {
    if end > start {
        ((time - start) / (end - start)).clamp(0.0, 1.0) as f32
    } else {
        1.0
    }
}

fn draw_floors(building: &Building, frame: &SimulationFrame, area: Rect) {
    let plan = building.plan();
    let layout = floor_layout(plan, area);
    let n = plan.nodes.len();
    let time = frame.time as f64;
    let room_rect = |node: usize| {
        let (floor, local) = building.split_node(node);
        layout[floor].1[local]
    };
    let stair_of = |exit| match exit {
        ExitKind::Main => plan.main_stair,
        ExitKind::Emergency => plan.emergency_stair,
    };

    // Reparto del fotograma: personas por nodo, en cola y cruzando cada puerta.
    let mut in_node: Vec<Vec<&PersonState>> = vec![Vec::new(); plan.floors * n];
    let mut queued = vec![0; building.doors().len()];
    let mut crossing = vec![false; building.doors().len()];
    let mut walking = Vec::new();
    for person in &frame.people {
        match person.location {
            Location::Reacting { node } => in_node[node].push(person),
            Location::DoorQueue { door, node } => {
                queued[door] += 1;
                if let Some(node) = node {
                    in_node[node].push(person);
                }
            }
            Location::Crossing { door, node, .. } => {
                crossing[door] = true;
                if let Some(node) = node {
                    in_node[node].push(person);
                }
            }
            Location::Walking { from, to, start, end, .. } => {
                let (a, b) = (room_rect(from).center(), room_rect(to).center());
                walking.push((a.lerp(b, progress(time, start, end)), person.id));
            }
            Location::Stairs { exit, floor, start, end } => {
                let current = (floor as f32 * (1.0 - progress(time, start, end))).round();
                if let Some(stair) = stair_of(exit) {
                    in_node[current as usize * n + stair].push(person);
                }
            }
            Location::Outside => {}
        }
    }

    for (floor, (panel, rooms)) in layout.iter().enumerate() {
        draw_rectangle_lines(panel.x + 4.0, panel.y + 4.0, panel.w - 8.0, panel.h - 8.0, 1.0, OUTLINE);
        let title = if floor == 0 { "PLANTA BAJA".to_owned() } else { format!("PLANTA {floor}") };
        draw_text(&title, panel.x + 12.0, panel.y + 22.0, 16.0, MUTED);
        for connection in plan.connections.iter().filter(|c| c.kind == ConnectionKind::Paso) {
            let (a, b) = (rooms[connection.a].center(), rooms[connection.b].center());
            draw_line(a.x, a.y, b.x, b.y, 1.5, OUTLINE);
        }
        for (local, room) in rooms.iter().enumerate() {
            let node = &plan.nodes[local];
            let stair = matches!(node.kind, NodeKind::EscaleraPrincipal | NodeKind::EscaleraEmergencia);
            draw_rectangle_lines(room.x, room.y, room.w, room.h, 2.0, if stair { MUTED } else { OUTLINE });
            let people = &in_node[floor * n + local];
            if room.w > 40.0 && room.h > 24.0 {
                draw_text(format!("{}", people.len()), room.x + 4.0, room.y + 13.0, 14.0, MUTED);
            }
            draw_people_grid(
                people,
                Rect::new(room.x + 3.0, room.y + 16.0, room.w - 6.0, room.h - 19.0),
            );
        }
    }

    for (door_id, door) in building.doors().iter().enumerate() {
        let center = match door.kind {
            DoorKind::Interior { connection } => {
                let (floor, local) = building.split_connection(connection);
                let link = &plan.connections[local];
                let rooms = &layout[floor].1;
                door_point(rooms[link.a], rooms[link.b])
            }
            DoorKind::Street(exit) => {
                let Some(stair) = stair_of(exit) else { continue };
                let room = layout[0].1[stair];
                vec2(room.center().x, room.bottom() + 10.0)
            }
        };
        let street = matches!(door.kind, DoorKind::Street(_));
        let radius = if street { 8.0 } else { 5.0 };
        let fill = if crossing[door_id] { ACCENT } else { BLACK };
        draw_circle(center.x, center.y, radius, fill);
        draw_circle_lines(center.x, center.y, radius, 1.5, if street { ACCENT } else { MUTED });
        if queued[door_id] > 0 {
            draw_text(queued[door_id].to_string(), center.x + radius + 2.0, center.y - 2.0, 14.0, WHITE);
        }
        if street {
            centered_text(&format!("Calle · {}", door.kind.label()), center.x, center.y + 22.0, 14.0, ACCENT);
        }
        if center.distance(Vec2::from(mouse_position())) <= radius + 2.0 {
            draw_text(
                format!(
                    "{} · W = {:.2} m · s = {:.2} s · cola {}",
                    door.kind.label(),
                    door.width,
                    door.service,
                    queued[door_id]
                ),
                center.x + 12.0,
                center.y - 12.0,
                16.0,
                WHITE,
            );
        }
    }

    for (position, id) in walking {
        draw_person(position, 5.0, id);
    }
}

fn draw_person(center: Vec2, size: f32, person_id: u32) {
    let square = Rect::new(center.x - size / 2.0, center.y - size / 2.0, size, size);
    draw_rectangle(square.x, square.y, square.w, square.h, ACCENT);
    if square.contains(Vec2::from(mouse_position())) {
        draw_rectangle_lines(
            square.x - 2.0,
            square.y - 2.0,
            square.w + 4.0,
            square.h + 4.0,
            1.0,
            WHITE,
        );
        draw_text(
            format!("Persona {}", person_id),
            center.x + 12.0,
            center.y - 10.0,
            16.0,
            WHITE,
        );
    }
}

fn draw_people_grid(people: &[&PersonState], area: Rect) {
    if people.is_empty() || area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    let columns = ((people.len() as f32 * area.w / area.h).sqrt().ceil() as usize).max(1);
    let rows = people.len().div_ceil(columns);
    let spacing = (area.w / columns as f32)
        .min(area.h / rows as f32)
        .min(18.0);
    let size = (spacing - 5.0).max(2.0);
    for (index, person) in people.iter().enumerate() {
        let center = vec2(
            area.x
                + (area.w - spacing * columns as f32) / 2.0
                + spacing * ((index % columns) as f32 + 0.5),
            area.y
                + (area.h - spacing * rows as f32) / 2.0
                + spacing * ((index / columns) as f32 + 0.5),
        );
        draw_person(center, size, person.id);
    }
}

fn draw_outside(frame: &SimulationFrame) {
    let area = Rect::new(48.0, screen_height() - 264.0, screen_width() - 96.0, 76.0);
    let people: Vec<_> = frame
        .people
        .iter()
        .filter(|person| person.location == Location::Outside)
        .collect();
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, OUTLINE);
    draw_text(
        "FUERA DEL EDIFICIO",
        area.x + 16.0,
        area.y + 29.0,
        18.0,
        WHITE,
    );
    draw_text(
        format!("{} personas evacuadas", people.len()),
        area.x + 16.0,
        area.y + 53.0,
        16.0,
        MUTED,
    );
    draw_people_grid(
        &people,
        Rect::new(area.x + 238.0, area.y + 12.0, area.w - 254.0, 52.0),
    );
}

fn draw_controls(playback: &mut Playback) {
    let y = screen_height() - 151.0;
    if button("Inicio", Rect::new(48.0, y, 76.0, 36.0)) {
        playback.seek(0);
    }
    if button("<", Rect::new(132.0, y, 40.0, 36.0)) {
        playback.seek(playback.frame.saturating_sub(1));
    }
    if button(
        if playback.playing {
            "Pausar"
        } else {
            "Reproducir"
        },
        Rect::new(180.0, y, 132.0, 36.0),
    ) {
        playback.toggle();
    }
    if button(">", Rect::new(320.0, y, 40.0, 36.0)) {
        playback.seek(playback.frame.saturating_add(1));
    }
    if button(
        &format!("{}x", SPEEDS[playback.speed]),
        Rect::new(368.0, y, 72.0, 36.0),
    ) {
        playback.speed = (playback.speed + 1) % SPEEDS.len();
    }
    right_text(
        "1 s simulado por segundo a velocidad 1x",
        screen_width() - 48.0,
        y + 24.0,
        17.0,
        MUTED,
    );
}

fn draw_timeline(playback: &mut Playback, dragging: &mut bool, t95: f64) {
    let x = 48.0;
    let y = screen_height() - 80.0;
    let width = screen_width() - 96.0;
    let mouse = Vec2::from(mouse_position());
    let hitbox = Rect::new(x - 8.0, y - 16.0, width + 16.0, 32.0);
    if is_mouse_button_pressed(MouseButton::Left) && hitbox.contains(mouse) {
        *dragging = true;
    }
    if !is_mouse_button_down(MouseButton::Left) {
        *dragging = false;
    }
    if *dragging {
        let fraction = ((mouse.x - x) / width).clamp(0.0, 1.0);
        playback.seek((fraction * playback.last_frame as f32).round() as usize);
    }
    let progress = playback.frame as f32 / playback.last_frame.max(1) as f32;
    draw_line(x, y, x + width, y, 3.0, OUTLINE);
    draw_line(x, y, x + width * progress, y, 3.0, ACCENT);
    let interval = playback.last_frame.div_ceil(10).max(1);
    for tick in (0..=playback.last_frame).step_by(interval) {
        let tick_x = x + width * tick as f32 / playback.last_frame.max(1) as f32;
        draw_line(tick_x, y + 8.0, tick_x, y + 13.0, 1.0, OUTLINE);
        centered_text(&tick.to_string(), tick_x, y + 32.0, 15.0, MUTED);
    }
    if !playback.last_frame.is_multiple_of(interval) {
        centered_text(
            &playback.last_frame.to_string(),
            x + width,
            y + 32.0,
            15.0,
            MUTED,
        );
    }
    // Marca del 95 % de evacuados.
    let t95_x = x + width * (t95 as f32 / playback.last_frame.max(1) as f32).min(1.0);
    draw_line(t95_x, y - 14.0, t95_x, y + 14.0, 2.0, WHITE);
    centered_text("T95", t95_x, y - 18.0, 15.0, WHITE);
    draw_rectangle(x + width * progress - 5.0, y - 7.0, 10.0, 14.0, ACCENT);
    draw_text(
        "ESPACIO: reproducir / pausa     FLECHAS: avanzar / retroceder     R: inicio     FIN: último instante",
        48.0,
        screen_height() - 15.0,
        15.0,
        MUTED,
    );
}

fn button(label: &str, area: Rect) -> bool {
    let hover = area.contains(Vec2::from(mouse_position()));
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        if hover {
            Color::new(0.12, 0.12, 0.12, 1.0)
        } else {
            BLACK
        },
    );
    draw_rectangle_lines(
        area.x,
        area.y,
        area.w,
        area.h,
        2.0,
        if hover { ACCENT } else { OUTLINE },
    );
    centered_text(
        label,
        area.center().x,
        area.y + 24.0,
        18.0,
        if hover { ACCENT } else { WHITE },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}

fn centered_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, x - width / 2.0, y, size, color);
}

fn right_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, x - width, y, size, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_layout_keeps_rooms_inside_their_panel_with_highest_floor_on_top() {
        let plan = FloorPlan::from_toml(include_str!("../edificio.toml")).unwrap();
        let area = Rect::new(48.0, 155.0, 1264.0, 540.0);
        let layout = floor_layout(&plan, area);
        assert_eq!(layout.len(), plan.floors);
        for (panel, rooms) in &layout {
            assert_eq!(rooms.len(), plan.nodes.len());
            for room in rooms {
                assert!(room.x >= panel.x - 1e-3 && room.right() <= panel.right() + 1e-3);
                assert!(room.y >= panel.y - 1e-3 && room.bottom() <= panel.bottom() + 1e-3);
            }
        }
        assert!(layout[plan.floors - 1].0.y <= layout[0].0.y);
        // Puerta entre dos salas que se tocan: sobre el borde común.
        let point = door_point(Rect::new(0.0, 0.0, 10.0, 10.0), Rect::new(10.0, 2.0, 5.0, 4.0));
        assert_eq!(point, vec2(10.0, 4.5));
    }

    #[test]
    fn playback_seeks_and_replays_the_same_history() {
        let mut playback = Playback::new(4);
        playback.toggle();
        playback.advance(2.5);
        assert_eq!(playback.frame, 2);
        playback.seek(1);
        assert!(!playback.playing);
        playback.advance(10.0);
        assert_eq!(playback.frame, 1);
        playback.toggle();
        playback.advance(2.0);
        assert_eq!(playback.frame, 3);
        assert!(!playback.playing);
        playback.toggle();
        assert_eq!(playback.frame, 0);
        assert!(playback.playing);
    }

    #[test]
    fn speed_and_empty_simulation_respect_timeline_bounds() {
        let mut playback = Playback::new(10);
        playback.speed = 2;
        playback.toggle();
        playback.advance(1.0);
        assert_eq!(playback.frame, 2);
        playback.seek(usize::MAX);
        assert_eq!(playback.frame, 9);

        let mut empty = Playback::new(1);
        empty.toggle();
        empty.advance(10.0);
        assert_eq!(empty.frame, 0);
        assert!(!empty.playing);
    }
}
