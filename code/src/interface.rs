use crate::model::entitys::Location;
use crate::model::system::ConnectionTypes;
use crate::simulation::{PersonState, Simulation, SimulationFrame};
use macroquad::prelude::*;

const OUTLINE: Color = Color::new(0.36, 0.38, 0.40, 1.0);
const MUTED: Color = Color::new(0.60, 0.62, 0.64, 1.0);
const ACCENT: Color = Color::new(1.0, 0.84, 0.15, 1.0);
const SPEEDS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

struct Playback {
    frame: usize,
    last_frame: usize,
    playing: bool,
    accumulator: f32,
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

pub async fn run(simulation: &Simulation) {
    let frames = simulation.frames();
    let mut playback = Playback::new(frames.len());
    let mut dragging_timeline = false;

    loop {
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
        draw_timeline(&mut playback, &mut dragging_timeline);

        let frame = &frames[playback.frame];
        draw_header(frame, frames.last().unwrap().time, &playback);
        let graph_area = Rect::new(48.0, 155.0, screen_width() - 96.0, screen_height() - 420.0);
        draw_graph(simulation, frame, graph_area);
        draw_outside(frame);

        next_frame().await;
    }
}

fn draw_header(frame: &SimulationFrame, total_time: u64, playback: &Playback) {
    draw_text("EVACUACIÓN", 48.0, 51.0, 32.0, WHITE);
    draw_text(
        "Habitaciones y conexiones · cada cuadrado amarillo es una persona",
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
        &format!("Instante {} / {} u.t.", frame.time, total_time),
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

fn room_layout(room_count: usize, area: Rect) -> Vec<Rect> {
    let columns = if room_count <= 4 {
        room_count
    } else {
        (room_count as f32).sqrt().ceil() as usize
    }
    .max(1);
    let rows = room_count.div_ceil(columns).max(1);
    let cell_width = area.w / columns as f32;
    let cell_height = area.h.max(120.0) / rows as f32;
    let width = (cell_width * 0.60).clamp(60.0, 194.0);
    let height = (cell_height * 0.70).clamp(90.0, 176.0);
    (0..room_count)
        .map(|room| {
            let center = vec2(
                area.x + cell_width * ((room % columns) as f32 + 0.5),
                area.y + cell_height * ((room / columns) as f32 + 0.5),
            );
            Rect::new(
                center.x - width / 2.0,
                center.y - height / 2.0,
                width,
                height,
            )
        })
        .collect()
}

fn draw_graph(simulation: &Simulation, frame: &SimulationFrame, area: Rect) {
    let building = simulation.building();
    let matrix = building.get_adjacency_matrix();
    let rooms = room_layout(matrix.len(), area);

    for from in 0..matrix.len() {
        for to in (from + 1)..matrix.len() {
            let Some(connection_id) = matrix[from][to] else {
                continue;
            };
            let start = rooms[from].center();
            let end = rooms[to].center();
            draw_line(start.x, start.y, end.x, end.y, 34.0, OUTLINE);
            draw_line(start.x, start.y, end.x, end.y, 31.0, BLACK);
            let center = (start + end) / 2.0;
            let connection = &building.get_connections()[connection_id];
            let connection_type = match connection.get_type() {
                ConnectionTypes::Door => "Puerta",
                ConnectionTypes::EmergencyDoor => "Emerg.",
                ConnectionTypes::Stairs => "Escalera",
            };
            let label = format!("{} · c{}", connection_type, connection.get_capacity());
            if (end.x - start.x).abs() < 1.0 {
                draw_text(&label, center.x + 24.0, center.y + 5.0, 15.0, MUTED);
            } else {
                centered_text(&label, center.x, center.y - 27.0, 15.0, MUTED);
            }
            let people: Vec<_> = frame.people.iter().filter(|person| {
                matches!(person.location, Location::Connection { from: a, to: b } if (a == from && b == to) || (a == to && b == from))
            }).collect();
            let direction = (end - start).normalize_or_zero();
            let normal = vec2(-direction.y, direction.x);
            let columns = people.len().clamp(1, 5);
            let rows = people.len().div_ceil(columns);
            for (index, person) in people.iter().enumerate() {
                let along = ((index % columns) as f32 - (columns - 1) as f32 / 2.0) * 15.0;
                let across =
                    ((index / columns) as f32 - rows.saturating_sub(1) as f32 / 2.0) * 15.0;
                draw_person(
                    center + direction * along + normal * across,
                    10.0,
                    person.id,
                );
            }
        }
    }

    for (room_id, room) in rooms.iter().enumerate() {
        let exit = building.get_exit_rooms().contains(&room_id);
        draw_rectangle(room.x, room.y, room.w, room.h, BLACK);
        draw_rectangle_lines(
            room.x,
            room.y,
            room.w,
            room.h,
            2.0,
            if exit { ACCENT } else { OUTLINE },
        );
        let title = if exit {
            format!("SALIDA · {}", room_id)
        } else {
            format!("HABITACIÓN · {}", room_id)
        };
        draw_text(
            &title,
            room.x + 14.0,
            room.y + 26.0,
            18.0,
            if exit { ACCENT } else { WHITE },
        );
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
    if people.is_empty() {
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
        "1 u.t. por segundo a velocidad 1x",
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
