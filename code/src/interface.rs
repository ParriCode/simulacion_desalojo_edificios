//! # Reproducción, dibujo del grafo y resultados
//!
//! `run` contiene el bucle de Macroquad. Lee el teclado y el ratón, dibuja el
//! fotograma seleccionado y permite alternar entre el grafo y el resumen. Trabaja
//! sobre el historial ya calculado. `Playback::new` establece los límites de la
//! reproducción. `seek` mueve el cursor y pausa, `toggle` cambia entre reproducción
//! y pausa, y `advance` transforma el tiempo real transcurrido en avances del
//! historial según la velocidad seleccionada.
//!
//! `room_layout` recorre el grafo en anchura desde las salidas y organiza las
//! salas en columnas según el número de cruces. Así las salidas quedan a la derecha.
//! `door_layout` sitúa las puertas interiores entre sus salas, separa las
//! conexiones paralelas y reserva el extremo derecho para las salidas.
//! `draw_graph` usa esas posiciones para trazar las conexiones y resalta las
//! puertas ocupadas. `draw_person` representa a un ocupante e identifica a la
//! persona bajo el puntero. `draw_people_grid` ajusta el tamaño y la separación
//! de los símbolos al espacio de la sala. `draw_outside` reúne a los evacuados
//! del fotograma actual.
//!
//! `draw_header` indica el instante, el estado de la reproducción y los
//! recuentos. `draw_controls` gestiona los botones de navegación y velocidad,
//! y `draw_timeline` permite buscar instantes arrastrando el cursor.
//! `draw_results` presenta las métricas finales, el desglose por puerta y el
//! estado de la exportación. `button` comparte el dibujo y la detección de
//! clics. `centered_text` y `right_text` calculan la posición horizontal a partir
//! del ancho del texto para mantener consistentes las alineaciones.
//!
//! Las pruebas verifican la colocación de las puertas del ejemplo y que los
//! controles respetan los límites del historial al recorrerlo o reiniciarlo.

use crate::model::entitys::Location;
use crate::model::resources::RoomKind;
use crate::model::system::Building;
use crate::result::SimulationResult;
use crate::simulation::{PersonState, Simulation, SimulationFrame};
use macroquad::prelude::*;
use std::collections::{HashMap, VecDeque};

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
    let mut exit_offset = 0;

    loop {
        if show_results {
            clear_background(BLACK);
            if draw_results(result, csv_status, &mut exit_offset) || is_key_pressed(KeyCode::Escape)
            {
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
        draw_timeline(&mut playback, &mut dragging_timeline);

        let frame = &frames[playback.frame];
        draw_header(frame, frames.last().unwrap().time, &playback);
        let graph_area = Rect::new(48.0, 155.0, screen_width() - 96.0, screen_height() - 420.0);
        draw_graph(simulation, frame, graph_area);
        draw_outside(frame);

        next_frame().await;
    }
}

fn draw_results(result: &SimulationResult, csv_status: &str, offset: &mut usize) -> bool {
    draw_text("RESULTADOS DE EVACUACIÓN", 48.0, 58.0, 32.0, WHITE);
    let lines = [
        format!("Evacuados: {} / {}", result.evacuated, result.population),
        format!("T95: {:.2} s", result.t95),
        format!("T100: {:.2} s", result.t100),
        format!(
            "Tiempo medio de evacuación: {:.2} s",
            result.mean_evacuation
        ),
        format!("Retardo medio de reacción: {:.2} s", result.mean_reaction),
    ];
    for (row, line) in lines.iter().enumerate() {
        draw_text(line, 48.0, 110.0 + row as f32 * 32.0, 23.0, WHITE);
    }

    draw_text("Evacuados por puerta", 48.0, 298.0, 23.0, ACCENT);
    let rows = ((screen_height() - 426.0) / 28.0).max(1.0) as usize;
    let max_offset = result.exits.len().saturating_sub(rows);
    let (_, scroll) = mouse_wheel();
    *offset = offset
        .saturating_add_signed(-scroll.signum() as isize)
        .min(max_offset);
    for (row, exit) in result.exits.iter().skip(*offset).take(rows).enumerate() {
        draw_text(
            &format!(
                "Puerta {} · {} · {}",
                exit.door,
                exit.kind.label(),
                exit.evacuated
            ),
            48.0,
            328.0 + row as f32 * 28.0,
            21.0,
            WHITE,
        );
    }

    draw_text(csv_status, 48.0, screen_height() - 89.0, 18.0, MUTED);
    button(
        "Volver",
        Rect::new(48.0, screen_height() - 62.0, 100.0, 36.0),
    )
}

fn draw_header(frame: &SimulationFrame, total_time: u64, playback: &Playback) {
    draw_text("EVACUACIÓN", 48.0, 51.0, 32.0, WHITE);
    draw_text(
        "Rectángulos: salas · círculos: puertas · amarillo: personas y salidas",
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
    draw_text(
        &format!("Instante {} / {} s", frame.time, total_time),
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

/// Coloca las salas por número de cruces hasta la salida más cercana.
fn room_layout(building: &Building, area: Rect) -> Vec<Rect> {
    let count = building.rooms().len();
    let mut neighbors = vec![Vec::new(); count];
    let mut levels = vec![None; count];
    let mut pending = VecDeque::new();

    for door in building.doors() {
        if let Some(other) = door.other_room {
            neighbors[door.room].push(other);
            neighbors[other].push(door.room);
        } else if levels[door.room].is_none() {
            levels[door.room] = Some(0);
            pending.push_back(door.room);
        }
    }

    let mut columns = vec![Vec::new()];
    while let Some(room) = pending.pop_front() {
        let level = levels[room].unwrap();
        if level == columns.len() {
            columns.push(Vec::new());
        }
        columns[level].push(room);
        for &neighbor in &neighbors[room] {
            if levels[neighbor].is_none() {
                levels[neighbor] = Some(level + 1);
                pending.push_back(neighbor);
            }
        }
    }

    let column_width = area.w / (columns.len() as f32 + 0.65);
    let mut rooms = vec![Rect::default(); count];
    for (column, ids) in columns.iter().rev().enumerate() {
        let row_height = area.h / ids.len() as f32;
        let width = (column_width * 0.60).min(178.0);
        let height = (row_height * 0.57).min(106.0);
        for (row, &id) in ids.iter().enumerate() {
            let x = area.x + (column as f32 + 0.5) * column_width;
            let y = area.y + (row as f32 + 0.5) * row_height;
            rooms[id] = Rect::new(x - width / 2.0, y - height / 2.0, width, height);
        }
    }
    rooms
}

/// Centra las puertas interiores sobre sus enlaces y separa las puertas paralelas.
fn door_layout(building: &Building, rooms: &[Rect], area: Rect) -> Vec<Vec2> {
    let mut groups = HashMap::<_, Vec<usize>>::new();
    for (id, door) in building.doors().iter().enumerate() {
        let key = match door.other_room {
            Some(other) => (door.room.min(other), Some(door.room.max(other))),
            None => (door.room, None),
        };
        groups.entry(key).or_default().push(id);
    }

    let mut positions = vec![Vec2::ZERO; building.doors().len()];
    for ((room, other), ids) in groups {
        let start = rooms[room].center();
        let (center, perpendicular) = if let Some(other) = other {
            let end = rooms[other].center();
            let direction = (end - start).normalize_or_zero();
            ((start + end) / 2.0, vec2(-direction.y, direction.x))
        } else {
            (vec2(area.right() - 54.0, start.y), Vec2::Y)
        };
        let spread = 26.0;
        for (index, &door) in ids.iter().enumerate() {
            let offset = index as f32 - (ids.len() - 1) as f32 / 2.0;
            positions[door] = center + perpendicular * (offset * spread);
        }
    }
    positions
}

fn draw_graph(simulation: &Simulation, frame: &SimulationFrame, area: Rect) {
    let building = simulation.building();
    let rooms = room_layout(building, area);
    let doors = door_layout(building, &rooms, area);

    for (door, &center) in building.doors().iter().zip(&doors) {
        let start = rooms[door.room].center();
        draw_line(start.x, start.y, center.x, center.y, 1.5, OUTLINE);
        if let Some(other) = door.other_room {
            let end = rooms[other].center();
            draw_line(center.x, center.y, end.x, end.y, 1.5, OUTLINE);
        }
    }

    for (door_id, (door, &center)) in building.doors().iter().zip(&doors).enumerate() {
        let color = if door.other_room.is_some() {
            MUTED
        } else {
            ACCENT
        };
        let occupant = frame
            .people
            .iter()
            .find(|p| p.location == Location::Door(door_id));
        let fill = if occupant.is_some() { ACCENT } else { BLACK };
        draw_circle(center.x, center.y, 11.0, fill);
        draw_circle_lines(center.x, center.y, 11.0, 1.5, color);
        let text_color = if occupant.is_some() { BLACK } else { color };
        centered_text(
            &door_id.to_string(),
            center.x,
            center.y + 4.0,
            13.0,
            text_color,
        );
        if door.other_room.is_none() {
            centered_text(door.kind.label(), center.x, center.y - 17.0, 15.0, color);
        }
        if let Some(person) = occupant
            && center.distance(Vec2::from(mouse_position())) <= 11.0
        {
            draw_text(
                &format!("Persona {}", person.id),
                center.x + 14.0,
                center.y - 12.0,
                16.0,
                WHITE,
            );
        }
    }

    for (room_id, room) in rooms.iter().enumerate() {
        draw_rectangle(room.x, room.y, room.w, room.h, BLACK);
        draw_rectangle_lines(room.x, room.y, room.w, room.h, 2.0, OUTLINE);
        let kind = match building.rooms()[room_id].kind {
            RoomKind::Room => "HABITACIÓN",
            RoomKind::Corridor => "PASILLO",
            RoomKind::Stairs => "ESCALERA",
        };
        let title = format!("{kind} · {room_id}");
        draw_text(&title, room.x + 14.0, room.y + 26.0, 18.0, WHITE);
        let people: Vec<_> = frame
            .people
            .iter()
            .filter(|person| person.location == Location::Room(room_id))
            .collect();
        draw_text(
            &format!("{} personas", people.len()),
            room.x + 14.0,
            room.y + 48.0,
            16.0,
            MUTED,
        );
        draw_people_grid(
            &people,
            Rect::new(room.x + 14.0, room.y + 63.0, room.w - 28.0, room.h - 78.0),
        );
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
            &format!("Persona {}", person_id),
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
        &format!("{} personas evacuadas", people.len()),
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

fn draw_timeline(playback: &mut Playback, dragging: &mut bool) {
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
    fn example_layout_keeps_doors_between_rooms_and_exits_to_the_right() {
        let building = crate::example_building();
        let area = Rect::new(48.0, 155.0, 1264.0, 540.0);
        let rooms = room_layout(&building, area);
        let doors = door_layout(&building, &rooms, area);

        for (door, &position) in building.doors().iter().zip(&doors) {
            assert!(area.contains(position));
            assert!(rooms.iter().all(|room| !room.contains(position)));
            let origin = rooms[door.room].center();
            if let Some(other) = door.other_room {
                assert_eq!(position, (origin + rooms[other].center()) / 2.0);
            } else {
                assert!(position.x > rooms[door.room].right());
                assert_eq!(position.y, origin.y);
            }
        }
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
