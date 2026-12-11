//! # Reproducción, edificio en 3D, plano de cada planta y resultados
//!
//! `run` contiene el bucle de Macroquad sobre el historial ya calculado de la
//! réplica 0. `Playback` gobierna la reproducción: `seek` mueve el cursor y
//! pausa, `toggle` alterna reproducción y pausa, y `advance` convierte el
//! tiempo real en fotogramas según la velocidad elegida.
//!
//! Hay dos vistas. La del edificio (`building3d`) muestra en isométrico
//! ortográfico una caja con una losa por planta, las escaleras exteriores con
//! quienes bajan por ellas y las puertas a la calle; se gira arrastrando el
//! ratón. Al hacer clic en una planta (o pulsar su número) la cámara se anima
//! (`camera`) hasta verla desde arriba y se dibuja su plano (`floor_graph`): las
//! salas con sus rectángulos reales, pegadas, con las puertas en amarillo, la
//! cola común dentro de cada sala y en blanco quien está en servicio. ESC o
//! «Volver al edificio» deshacen la animación. En las dos vistas, `hover`
//! muestra la ficha de la persona, sala, puerta, escalera o planta bajo el
//! puntero. El botón «Ayudas» (o la tecla H) despliega bajo cada tiempo de la
//! ficha su cálculo completo.
//!
//! El botón «Ajustes» (o la tecla A) abre el menú de parámetros (`settings`).
//! Al aplicarlo se vuelve a simular la réplica con la misma planta y semilla,
//! se rehacen los fotogramas y los resultados y la reproducción vuelve a
//! $t = 0$; la cabecera avisa con «parametros modificados» mientras los
//! parámetros no sean los del documento. No se escribe ningún archivo: el CSV
//! sigue siendo el de la ejecución inicial.
//!
//! `draw_header` indica el instante, el estado de la reproducción y los
//! recuentos; `draw_controls` y `draw_timeline` (con la marca de $T_95$)
//! permiten navegar; `draw_outside` reúne a los evacuados y `draw_results`
//! presenta las métricas de la réplica: las puertas a la calle y las escaleras,
//! y en una segunda columna las salas con mayor cola común y las puertas
//! interiores más usadas.

mod building3d;
mod camera;
mod floor_graph;
mod hover;
mod settings;

use crate::model::config::Parameters;
use crate::model::entitys::Location;
use crate::model::resources::DoorKind;
use crate::model::system::Building;
use crate::result::SimulationResult;
use crate::simulation::{PersonState, Simulation, SimulationFrame};
use building3d::Geometry;
use camera::{CameraAnimation, CameraPose, ease};
use hover::{Hits, Target};
use settings::SettingsForm;
use macroquad::prelude::*;
use std::collections::HashMap;

const OUTLINE: Color = Color::new(0.36, 0.38, 0.40, 1.0);
const MUTED: Color = Color::new(0.60, 0.62, 0.64, 1.0);
const ACCENT: Color = Color::new(1.0, 0.84, 0.15, 1.0);
/// Personas que aún reaccionan (mismo ocre que en la vista 3D).
const REACTING: Color = Color::new(0.62, 0.52, 0.10, 1.0);
const SPEEDS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];
/// Giro inicial de la vista isométrica (rad).
const START_YAW: f32 = 0.38;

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

/// Lo que necesitan las vistas para dibujar un fotograma.
struct Scene<'a> {
    building: &'a Building,
    frame: &'a SimulationFrame,
    /// Instante para interpolar los movimientos (fotograma más la fracción reproducida).
    time: f64,
    /// Puerta de cada conexión global de tipo puerta.
    interior_doors: &'a HashMap<usize, usize>,
}

/// Vista activa.
#[derive(Debug, Clone, Copy, PartialEq)]
enum View {
    Building,
    Floor(usize),
}

/// Vista, cámara y animación entre vistas.
struct ViewState {
    view: View,
    /// Planta abierta o que se está cerrando, para desvanecer las de encima.
    focus: Option<usize>,
    animation: Option<CameraAnimation>,
    yaw: f32,
    pose: CameraPose,
}

impl ViewState {
    fn go(&mut self, view: View) {
        if view == self.view {
            return;
        }
        if let View::Floor(floor) = view {
            self.focus = Some(floor);
        }
        self.view = view;
        self.animation = Some(CameraAnimation::new(self.pose));
    }

    /// Planta enfocada y cuánto se ha desvanecido lo de encima (0 a 1).
    fn opened(&self) -> Option<(usize, f32)> {
        let floor = self.focus?;
        let progress = self.animation.map_or(1.0, |a| ease(a.progress()));
        match self.view {
            View::Floor(_) => Some((floor, progress)),
            View::Building if self.animation.is_some() => Some((floor, 1.0 - progress)),
            View::Building => None,
        }
    }
}

fn scene_area() -> Rect {
    Rect::new(48.0, 155.0, screen_width() - 96.0, screen_height() - 420.0)
}

/// Puerta de cada conexión global de tipo puerta.
fn interior_doors(building: &Building) -> HashMap<usize, usize> {
    building
        .doors()
        .iter()
        .enumerate()
        .filter_map(|(id, door)| match door.kind {
            DoorKind::Interior { connection } => Some((connection, id)),
            DoorKind::Street(_) => None,
        })
        .collect()
}

pub async fn run(mut simulation: Simulation, mut result: SimulationResult, csv_status: String) {
    let mut geometry = Geometry::new(simulation.building().plan());
    let mut interior_doors = interior_doors(simulation.building());
    let mut playback = Playback::new(simulation.frames().len());
    let mut dragging_timeline = false;
    let mut show_results = false;
    let mut help = false;
    // Menú de ajustes abierto y si la réplica ya se ha vuelto a simular.
    let mut settings: Option<SettingsForm> = None;
    let mut rerun = false;
    let mut views = ViewState {
        view: View::Building,
        focus: None,
        animation: None,
        yaw: START_YAW,
        pose: geometry.overview_pose(scene_area(), START_YAW),
    };
    // Pulsación del ratón en la escena: punto inicial y si ya es un giro.
    let mut press: Option<(Vec2, bool)> = None;
    let mut last_mouse = Vec2::from(mouse_position());

    loop {
        if let Some(form) = &mut settings {
            clear_background(BLACK);
            match settings::draw(form, simulation.building().seed()) {
                settings::Action::Apply => {
                    if settings::apply(form, &mut simulation, &mut result) {
                        geometry = Geometry::new(simulation.building().plan());
                        interior_doors = self::interior_doors(simulation.building());
                        playback = Playback::new(simulation.frames().len());
                        rerun = true;
                        settings = None;
                    }
                }
                settings::Action::Cancel => settings = None,
                settings::Action::None => {}
            }
            next_frame().await;
            continue;
        }
        if show_results {
            clear_background(BLACK);
            if draw_results(&result, &csv_status, rerun) || is_key_pressed(KeyCode::Escape) {
                show_results = false;
            }
            next_frame().await;
            continue;
        }
        let frames = simulation.frames();
        let building = simulation.building();
        let modified = building.plan().params != Parameters::default();
        if is_key_pressed(KeyCode::Escape) {
            match views.view {
                View::Floor(_) => views.go(View::Building),
                View::Building => break,
            }
        }
        playback.advance(get_frame_time());
        handle_keys(&mut playback, &mut views, geometry.floors);
        if is_key_pressed(KeyCode::H) {
            help = !help;
        }
        let mut open_settings = is_key_pressed(KeyCode::A);

        clear_background(BLACK);
        let area = scene_area();
        let frame = &frames[playback.frame];
        let fraction = if playback.playing { playback.accumulator as f64 } else { 0.0 };
        let scene = Scene {
            building,
            frame,
            time: frame.time as f64 + fraction,
            interior_doors: &interior_doors,
        };

        // Cámara: pose de destino de la vista, interpolada si hay animación.
        let target = match views.view {
            View::Building => geometry.overview_pose(area, views.yaw),
            View::Floor(floor) => geometry.floor_pose(floor, area),
        };
        if let Some(animation) = &mut views.animation {
            animation.elapsed += get_frame_time();
        }
        views.pose = views.animation.map_or(target, |a| a.pose(&target));
        if views.animation.is_some_and(|a| a.finished()) {
            views.animation = None;
            if views.view == View::Building {
                views.focus = None;
            }
        }

        let mut hits = Hits::default();
        let mut quads = Vec::new();
        let graph_floor = match (views.view, views.animation) {
            (View::Floor(floor), None) => Some(floor),
            _ => None,
        };
        let occupancy = floor_occupancy(&scene, geometry.floors);
        if let Some(floor) = graph_floor {
            let screen = vec2(screen_width(), screen_height());
            let matrix = views.pose.matrix(screen);
            let corners = geometry.slab_corners(floor).map(|c| camera::project(&matrix, c, screen));
            let slab = Rect::new(
                corners[0].x,
                corners[0].y,
                corners[2].x - corners[0].x,
                corners[2].y - corners[0].y,
            );
            let title = if floor == 0 { "PLANTA BAJA".to_owned() } else { format!("PLANTA {floor}") };
            draw_text(
                format!("{title} · {} personas · plano visto desde arriba", occupancy[floor]),
                slab.x,
                slab.y - 10.0,
                18.0,
                WHITE,
            );
            let layout = floor_graph::plan_layout(building.plan(), slab);
            floor_graph::draw_floor(&scene, floor, &layout, &mut hits);
        } else {
            let opened = views.opened();
            let people = building3d::people_positions(&scene, &geometry);
            let screen = vec2(screen_width(), screen_height());
            set_camera(&views.pose.camera(screen));
            building3d::draw_scene(&geometry, &people, opened);
            set_default_camera();
            quads = building3d::draw_overlay(&scene, &geometry, &views.pose, &people, &mut hits, opened);
        }

        draw_outside(frame, &mut hits);
        draw_controls(&mut playback);
        if button("Ver resultados", Rect::new(448.0, screen_height() - 151.0, 152.0, 36.0)) {
            playback.playing = false;
            dragging_timeline = false;
            show_results = true;
        }
        let help_label = if help { "Ayudas: sí" } else { "Ayudas: no" };
        if button(help_label, Rect::new(608.0, screen_height() - 151.0, 132.0, 36.0)) {
            help = !help;
        }
        if button("Ajustes", Rect::new(748.0, screen_height() - 151.0, 112.0, 36.0)) {
            open_settings = true;
        }
        draw_timeline(&mut playback, &mut dragging_timeline, result.t95);
        draw_header(frame, frames.last().unwrap().time, &playback, result.t95, views.view, modified);
        if matches!(views.view, View::Floor(_))
            && button("Volver al edificio", Rect::new(screen_width() - 248.0, 62.0, 200.0, 34.0))
        {
            views.go(View::Building);
        }

        // Puntero: elemento bajo el ratón, clic en una planta o giro de la vista.
        let mouse = Vec2::from(mouse_position());
        let hovered = if dragging_timeline || press.is_some_and(|(_, orbit)| orbit) {
            None
        } else {
            hits.resolve(mouse).or_else(|| {
                let floor = camera::pick_floor(&quads, mouse)
                    .filter(|&f| building3d::floor_alpha(f, views.opened()) > 0.5)?;
                Some((Target::Floor(floor), Rect::default()))
            })
        };
        if is_mouse_button_pressed(MouseButton::Left) && area.contains(mouse) && !dragging_timeline {
            press = Some((mouse, false));
        }
        if let Some((start, orbit)) = &mut press {
            if views.view == View::Building && start.distance(mouse) > 4.0 {
                *orbit = true;
            }
            if *orbit {
                views.yaw -= (mouse.x - last_mouse.x) * 0.008;
                views.yaw = views.yaw.rem_euclid(std::f32::consts::TAU);
            }
            if !is_mouse_button_down(MouseButton::Left) {
                if !*orbit
                    && views.view == View::Building
                    && let Some((Target::Floor(floor), _)) = hovered
                {
                    views.go(View::Floor(floor));
                }
                press = None;
            }
        }
        last_mouse = mouse;
        if let Some((target, zone)) = hovered {
            draw_hover(&scene, target, zone, &quads, &occupancy, views.view, mouse, help);
        }
        if open_settings {
            // Se descartan las letras pendientes (la «a» que abre el menú).
            while get_char_pressed().is_some() {}
            playback.playing = false;
            dragging_timeline = false;
            press = None;
            settings = Some(SettingsForm::new(&building.plan().params));
        }
        next_frame().await;
    }
}

/// Teclado: reproducción y elección de planta.
fn handle_keys(playback: &mut Playback, views: &mut ViewState, floors: usize) {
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
    let digits = [
        KeyCode::Key0,
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
    ];
    for (floor, key) in digits.into_iter().enumerate() {
        if floor < floors && is_key_pressed(key) {
            views.go(View::Floor(floor));
        }
    }
    if let View::Floor(floor) = views.view {
        if is_key_pressed(KeyCode::Up) && floor + 1 < floors {
            views.go(View::Floor(floor + 1));
        }
        if is_key_pressed(KeyCode::Down) && floor > 0 {
            views.go(View::Floor(floor - 1));
        }
    }
}

/// Personas en las salas y pasos de cada planta.
fn floor_occupancy(scene: &Scene, floors: usize) -> Vec<usize> {
    let mut occupancy = vec![0; floors];
    for person in &scene.frame.people {
        if let Some(floor) = building3d::person_floor(scene, &person.location) {
            occupancy[floor] += 1;
        }
    }
    occupancy
}

/// Resalta el elemento bajo el puntero y dibuja su ficha.
#[allow(clippy::too_many_arguments)]
fn draw_hover(
    scene: &Scene,
    target: Target,
    zone: Rect,
    quads: &[[Vec2; 4]],
    occupancy: &[usize],
    view: View,
    mouse: Vec2,
    help: bool,
) {
    let card = match target {
        Target::Person(id) => hover::person_card(scene, id),
        Target::Door(door) => hover::door_card(scene, door),
        Target::Room(node) => hover::room_card(scene, node),
        Target::Stair(exit) => hover::stair_card(scene, exit),
        Target::Floor(floor) => {
            if let Some(quad) = quads.get(floor) {
                for index in 0..4 {
                    let (a, b) = (quad[index], quad[(index + 1) % 4]);
                    draw_line(a.x, a.y, b.x, b.y, 2.0, ACCENT);
                }
            }
            Some(hover::floor_card(occupancy[floor], floor, view != View::Building))
        }
    };
    if !matches!(target, Target::Floor(_)) {
        draw_rectangle_lines(zone.x - 2.0, zone.y - 2.0, zone.w + 4.0, zone.h + 4.0, 1.5, WHITE);
    }
    if let Some(card) = card {
        hover::draw_card(&card, help, mouse);
    }
}

fn draw_results(result: &SimulationResult, csv_status: &str, rerun: bool) -> bool {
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

    // Puertas interiores (canales) más usadas, debajo de las escaleras.
    y += 44.0;
    draw_text("Puertas interiores más usadas", 48.0, y, 23.0, ACCENT);
    for door in result.busiest_doors(6) {
        y += 26.0;
        draw_text(
            format!(
                "{} · {} personas · ocupada {:.1} s · flujo {} pers/s",
                door.name,
                door.served,
                door.busy_time,
                show(door.mean_flow)
            ),
            48.0,
            y,
            20.0,
            WHITE,
        );
    }

    // Columna derecha, junto al resumen: las salas con mayor cola común.
    let x = 600.0;
    let mut y = 110.0;
    draw_text(format!("Salas con mayor cola común (de {} con puertas)", result.rooms.len()), x, y, 23.0, ACCENT);
    for room in result.longest_queues(8) {
        y += 26.0;
        draw_text(
            format!(
                "{} · {} {} · cola máx. {} · espera media {} s, máx. {:.2} s",
                room.name,
                room.channels,
                if room.channels == 1 { "canal" } else { "canales" },
                room.max_queue,
                show(room.mean_wait),
                room.max_wait
            ),
            x,
            y,
            17.0,
            WHITE,
        );
    }

    if rerun {
        draw_text(
            "Réplica recalculada con los valores del menú de ajustes; el CSV es el de la ejecución inicial.",
            48.0,
            screen_height() - 113.0,
            18.0,
            ACCENT,
        );
    }
    draw_text(csv_status, 48.0, screen_height() - 89.0, 18.0, MUTED);
    button("Volver", Rect::new(48.0, screen_height() - 62.0, 100.0, 36.0))
}

fn draw_header(frame: &SimulationFrame, total_time: u64, playback: &Playback, t95: f64, view: View, modified: bool) {
    draw_text("EVACUACIÓN", 48.0, 51.0, 32.0, WHITE);
    if modified {
        // Aviso: los parámetros no son los del documento.
        let note = "parametros modificados";
        let x = 48.0 + measure_text("EVACUACIÓN", None, 32, 1.0).width + 18.0;
        let width = measure_text(note, None, 18, 1.0).width + 16.0;
        draw_rectangle(x, 31.0, width, 26.0, ACCENT);
        draw_text(note, x + 8.0, 50.0, 18.0, BLACK);
    }
    let legend = match view {
        View::Building => {
            "Losas: plantas (clic o 0-9 para abrir) · escaleras exteriores · amarillo: personas · arrastrar: girar"
        }
        View::Floor(_) => {
            "Plano · cola común en cada sala (amarillo; ocre: reaccionan) · blanco: en servicio y canal ocupado · punteado: paso · ESC: volver"
        }
    };
    draw_text(legend, 48.0, 80.0, 18.0, MUTED);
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

/// Fracción recorrida entre `start` y `end` en el instante `time`.
fn progress(time: f64, start: f64, end: f64) -> f32 {
    if end > start {
        ((time - start) / (end - start)).clamp(0.0, 1.0) as f32
    } else {
        1.0
    }
}

/// Centros de una cuadrícula de `count` celdas centrada en `area` y su separación.
fn grid_cells(count: usize, area: Rect, max_spacing: f32) -> (Vec<Vec2>, f32) {
    if count == 0 || area.w <= 0.0 || area.h <= 0.0 {
        return (Vec::new(), 0.0);
    }
    let columns = ((count as f32 * area.w / area.h).sqrt().ceil() as usize).max(1);
    let rows = count.div_ceil(columns);
    let spacing = (area.w / columns as f32).min(area.h / rows as f32).min(max_spacing);
    let cells = (0..count)
        .map(|index| {
            vec2(
                area.x
                    + (area.w - spacing * columns as f32) / 2.0
                    + spacing * ((index % columns) as f32 + 0.5),
                area.y
                    + (area.h - spacing * rows as f32) / 2.0
                    + spacing * ((index / columns) as f32 + 0.5),
            )
        })
        .collect();
    (cells, spacing)
}

fn draw_person(center: Vec2, size: f32, person_id: u32, hits: &mut Hits) {
    draw_person_colored(center, size, ACCENT, person_id, hits);
}

fn draw_person_colored(center: Vec2, size: f32, color: Color, person_id: u32, hits: &mut Hits) {
    let square = Rect::new(center.x - size / 2.0, center.y - size / 2.0, size, size);
    draw_rectangle(square.x, square.y, square.w, square.h, color);
    let reach = size.max(6.0);
    hits.push_rect(
        Rect::new(center.x - reach / 2.0, center.y - reach / 2.0, reach, reach),
        Target::Person(person_id),
    );
}

fn draw_people_grid(people: &[&PersonState], area: Rect, hits: &mut Hits) {
    let (cells, spacing) = grid_cells(people.len(), area, 18.0);
    let size = (spacing - 5.0).max(2.0);
    for (person, center) in people.iter().zip(cells) {
        draw_person(center, size, person.id, hits);
    }
}

fn draw_outside(frame: &SimulationFrame, hits: &mut Hits) {
    let area = Rect::new(48.0, screen_height() - 264.0, screen_width() - 96.0, 76.0);
    let people: Vec<_> = frame
        .people
        .iter()
        .filter(|person| person.location == Location::Outside)
        .collect();
    draw_rectangle(area.x, area.y, area.w, area.h, BLACK);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, OUTLINE);
    draw_text("FUERA DEL EDIFICIO", area.x + 16.0, area.y + 29.0, 18.0, WHITE);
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
        hits,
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
        if playback.playing { "Pausar" } else { "Reproducir" },
        Rect::new(180.0, y, 132.0, 36.0),
    ) {
        playback.toggle();
    }
    if button(">", Rect::new(320.0, y, 40.0, 36.0)) {
        playback.seek(playback.frame.saturating_add(1));
    }
    if button(&format!("{}x", SPEEDS[playback.speed]), Rect::new(368.0, y, 72.0, 36.0)) {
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
        centered_text(&playback.last_frame.to_string(), x + width, y + 32.0, 15.0, MUTED);
    }
    // Marca del 95 % de evacuados.
    let t95_x = x + width * (t95 as f32 / playback.last_frame.max(1) as f32).min(1.0);
    draw_line(t95_x, y - 14.0, t95_x, y + 14.0, 2.0, WHITE);
    centered_text("T95", t95_x, y - 18.0, 15.0, WHITE);
    draw_rectangle(x + width * progress - 5.0, y - 7.0, 10.0, 14.0, ACCENT);
    draw_text(
        "ESPACIO: reproducir / pausa     FLECHAS: avanzar / retroceder     R: inicio     FIN: último instante     H: ayudas     A: ajustes",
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
        if hover { Color::new(0.12, 0.12, 0.12, 1.0) } else { BLACK },
    );
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, if hover { ACCENT } else { OUTLINE });
    centered_text(
        label,
        area.center().x,
        area.y + area.h / 2.0 + 6.0,
        18.0,
        if hover { ACCENT } else { WHITE },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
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
    fn people_grid_fits_its_area() {
        let area = Rect::new(10.0, 20.0, 100.0, 40.0);
        let (cells, spacing) = grid_cells(12, area, 18.0);
        assert_eq!(cells.len(), 12);
        assert!(spacing > 0.0 && spacing <= 18.0);
        assert!(cells.iter().all(|&c| area.contains(c)));
        assert_eq!(grid_cells(0, area, 18.0).0.len(), 0);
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

    #[test]
    fn closing_a_floor_fades_the_upper_floors_back_in() {
        let pose = CameraPose {
            center: Vec3::ZERO,
            anchor: Vec2::ZERO,
            yaw: 0.0,
            pitch: 0.5,
            scale: 1.0,
        };
        let mut views = ViewState { view: View::Building, focus: None, animation: None, yaw: 0.0, pose };
        assert_eq!(views.opened(), None);
        views.go(View::Floor(2));
        assert_eq!(views.opened(), Some((2, 0.0)));
        views.animation = None;
        assert_eq!(views.opened(), Some((2, 1.0)));
        views.go(View::Building);
        assert_eq!(views.opened(), Some((2, 1.0)));
        assert_eq!(building3d::floor_alpha(3, views.opened()), 0.0);
        assert_eq!(building3d::floor_alpha(1, views.opened()), 1.0);
    }
}
