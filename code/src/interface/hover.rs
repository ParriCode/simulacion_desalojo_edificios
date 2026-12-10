//! # Elementos bajo el puntero y sus fichas
//!
//! Al dibujar, cada vista registra en `Hits` la zona de pantalla de las
//! personas, puertas, escaleras y plantas. `Hits::resolve` elige el elemento
//! bajo el puntero, con prioridad para las personas, luego puertas, escaleras y
//! plantas; entre dos del mismo tipo gana el último dibujado (el de encima).
//!
//! `person_lines`, `door_lines`, `stair_lines` y `floor_lines` componen la ficha
//! de cada elemento en el instante del fotograma. Los atributos que la persona
//! decide al acabar su retardo (salida, $d_P$, $d_E$, $p_"princ"$, tiempo de
//! escalera) salen de la persona al final de la réplica y solo se muestran
//! cuando el instante ya ha alcanzado su retardo. La siguiente conexión de su
//! ruta sale del `next_step` capturado en cada fotograma. `draw_tooltip` dibuja
//! la ficha junto al puntero con la estética de la interfaz. Las flechas se
//! escriben «->» porque la fuente por defecto de Macroquad no tiene «→».

use super::{ACCENT, MUTED, OUTLINE, Scene};
use crate::model::config::{ConnectionKind, FloorPlan};
use crate::model::entitys::{ExitKind, Location, Person};
use crate::model::resources::{DoorKind, StairStats};
use crate::model::system::Building;
use crate::simulation::PersonState;
use macroquad::prelude::*;

/// Elemento que puede estar bajo el puntero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Person(u32),
    Door(usize),
    Stair(ExitKind),
    Floor(usize),
}

impl Target {
    fn priority(self) -> u8 {
        match self {
            Target::Person(_) => 3,
            Target::Door(_) => 2,
            Target::Stair(_) => 1,
            Target::Floor(_) => 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Shape {
    Rect(Rect),
    Circle(Vec2, f32),
}

/// Zonas de pantalla registradas durante el dibujo de un fotograma.
#[derive(Default)]
pub struct Hits {
    items: Vec<(Shape, Target)>,
}

impl Hits {
    pub fn push_rect(&mut self, area: Rect, target: Target) {
        self.items.push((Shape::Rect(area), target));
    }

    pub fn push_circle(&mut self, center: Vec2, radius: f32, target: Target) {
        self.items.push((Shape::Circle(center, radius), target));
    }

    /// Elemento bajo `point` y su zona (para resaltarla).
    pub fn resolve(&self, point: Vec2) -> Option<(Target, Rect)> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, (shape, _))| match *shape {
                Shape::Rect(area) => area.contains(point),
                Shape::Circle(center, radius) => center.distance(point) <= radius,
            })
            .max_by_key(|(index, (_, target))| (target.priority(), *index))
            .map(|(_, (shape, target))| {
                let area = match *shape {
                    Shape::Rect(area) => area,
                    Shape::Circle(c, r) => Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r),
                };
                (*target, area)
            })
    }
}

fn show(value: Option<f64>, unit: &str) -> String {
    value.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}{unit}"))
}

fn node_name(plan: &FloorPlan, node: usize) -> &str {
    &plan.nodes[node % plan.nodes.len()].name
}

/// Nombre de una conexión local recorrida desde `from_local`.
fn connection_text(plan: &FloorPlan, local: usize, from_local: usize) -> String {
    let link = &plan.connections[local];
    let (from, to) = (&plan.nodes[from_local].name, &plan.nodes[link.other(from_local)].name);
    match link.kind {
        ConnectionKind::Puerta => format!("puerta «{from}» -> «{to}»"),
        ConnectionKind::Paso => format!("paso «{from}» -> «{to}» ({:.1} m)", link.length),
    }
}

/// Nombre de una puerta sin sentido.
pub fn door_name(building: &Building, door: usize) -> String {
    let plan = building.plan();
    match building.doors()[door].kind {
        DoorKind::Interior { connection } => {
            let link = &plan.connections[connection % plan.connections.len()];
            format!("«{}» <-> «{}»", plan.nodes[link.a].name, plan.nodes[link.b].name)
        }
        kind @ DoorKind::Street(_) => format!("a la calle ({})", kind.label()),
    }
}

/// Nombre de una puerta en el sentido en que la cruza quien está en `node`.
fn door_from(building: &Building, door: usize, node: Option<usize>) -> String {
    let plan = building.plan();
    match (building.doors()[door].kind, node) {
        (DoorKind::Interior { connection }, Some(node)) => {
            let local = connection % plan.connections.len();
            let other = plan.connections[local].other(node % plan.nodes.len());
            format!("«{}» -> «{}»", node_name(plan, node), plan.nodes[other].name)
        }
        _ => door_name(building, door),
    }
}

/// Qué está haciendo la persona en el fotograma.
pub fn state_text(building: &Building, location: &Location) -> String {
    let plan = building.plan();
    match *location {
        Location::Reacting { .. } => "reaccionando".to_owned(),
        Location::DoorQueue { door, node } => format!("en cola de la puerta {}", door_from(building, door, node)),
        Location::Crossing { door, node, .. } => format!("cruzando la puerta {}", door_from(building, door, node)),
        Location::Walking { from, to, .. } => {
            format!("andando «{}» -> «{}»", node_name(plan, from), node_name(plan, to))
        }
        Location::Stairs { exit, .. } => format!("bajando la escalera {}", exit.label().to_lowercase()),
        Location::Outside => "fuera".to_owned(),
    }
}

/// Siguiente conexión que tomará la persona en el instante `time`.
pub fn next_door_text(plan: &FloorPlan, person: &Person, state: &PersonState, time: f64) -> String {
    if time < person.reaction {
        return "se decide al acabar el retardo".to_owned();
    }
    let exit = person.exit.map_or("", |exit| exit.label());
    match state.location {
        Location::Outside => return "ninguna: ya ha salido".to_owned(),
        Location::Stairs { .. } => return format!("puerta a la calle ({exit})"),
        Location::DoorQueue { node: None, .. } | Location::Crossing { node: None, .. } => {
            return "ninguna: es la última puerta".to_owned();
        }
        _ => {}
    }
    let (n, m) = (plan.nodes.len(), plan.connections.len());
    // Nodo en que tomará la siguiente conexión: se recorre la ruta desde el inicio.
    let mut node = person.start_node % n;
    for &connection in person.route.iter().take(state.next_step) {
        node = plan.connections[connection % m].other(node);
    }
    match person.route.get(state.next_step) {
        Some(&connection) => connection_text(plan, connection % m, node),
        None => format!("bajar por la escalera {}", exit.to_lowercase()),
    }
}

/// Ficha de una persona.
pub fn person_lines(scene: &Scene, id: u32) -> Option<(String, Vec<String>)> {
    let building = scene.building;
    let plan = building.plan();
    let person = building.people().get(id as usize)?;
    let state = scene.frame.people.get(id as usize)?;
    let time = scene.frame.time as f64;
    let decided = time >= person.reaction;
    let pending = || "se decide al acabar el retardo".to_owned();
    let mut lines = vec![
        format!("Planta: {} · habitación inicial: {}", person.floor, node_name(plan, person.start_node)),
        format!("Retardo R_i: {:.2} s", person.reaction),
        format!("Estado: {}", state_text(building, &state.location)),
        format!(
            "Salida elegida: {}",
            if decided { person.exit.map_or("-", |e| e.label()).to_owned() } else { pending() }
        ),
    ];
    if decided {
        lines.push(format!(
            "d_P = {} · d_E = {} · p_princ = {}",
            show(person.d_main, " m"),
            show(person.d_emergency, " m"),
            show(person.p_main, "")
        ));
        lines.push(format!(
            "Tiempo de escalera: {} (v = {})",
            show(person.stair_time, " s"),
            show(person.stair_speed, " m/s")
        ));
    } else {
        lines.push(format!("d_P, d_E, p_princ y tiempo de escalera: {}", pending()));
    }
    lines.push(format!("Siguiente puerta: {}", next_door_text(plan, person, state, time)));
    lines.push(format!("Espera acumulada en colas: {:.2} s", state.queue_wait));
    if let Some(exit_time) = person.evacuated_at.filter(|&t| t <= time) {
        lines.push(format!("Salida al exterior t_sal: {exit_time:.2} s"));
    }
    Some((format!("PERSONA {id}"), lines))
}

/// Ficha de una puerta.
pub fn door_lines(scene: &Scene, door: usize) -> Option<(String, Vec<String>)> {
    let building = scene.building;
    let data = building.doors().get(door)?;
    let queued = scene
        .frame
        .people
        .iter()
        .filter(|p| matches!(p.location, Location::DoorQueue { door: d, .. } if d == door))
        .count();
    let busy = scene
        .frame
        .people
        .iter()
        .any(|p| matches!(p.location, Location::Crossing { door: d, .. } if d == door));
    let kind = match data.kind {
        DoorKind::Interior { connection } => {
            format!("interior · planta {}", building.split_connection(connection).0)
        }
        DoorKind::Street(exit) => format!("a la calle · escalera {}", exit.label().to_lowercase()),
    };
    let flow = building.plan().params.flujo_puerta;
    let lines = vec![
        format!("Tipo: {kind}"),
        format!("Ancho W: {:.2} m", data.width),
        format!("Tiempo de salida s = 1/(flujo·W) = 1/({flow:.2}·{:.2}) = {:.2} s", data.width, data.service),
        format!("En cola ahora: {queued} · cruzando: {}", if busy { "sí" } else { "no" }),
        format!(
            "Atendidas hasta ahora: {} (en toda la réplica: {})",
            scene.frame.door_served.get(door).copied().unwrap_or(0),
            data.stats.served
        ),
    ];
    Some((format!("PUERTA {}", door_name(building, door)), lines))
}

/// Intervalo medio entre llegadas abajo hasta `time`, con las llegadas usadas.
pub fn stair_interval_until(stats: &StairStats, time: f64) -> (Option<f64>, usize) {
    let partial = StairStats {
        exit: stats.exit,
        arrivals: stats.arrivals.iter().copied().filter(|&t| t <= time).collect(),
    };
    (partial.mean_interval(), partial.arrivals.len())
}

/// Ficha de una escalera.
pub fn stair_lines(scene: &Scene, exit: ExitKind) -> Option<(String, Vec<String>)> {
    let building = scene.building;
    let stats = building.stairs().iter().find(|stair| stair.exit == exit)?;
    let time = scene.frame.time as f64;
    let inside = scene
        .frame
        .people
        .iter()
        .filter(|p| matches!(p.location, Location::Stairs { exit: e, .. } if e == exit))
        .count();
    let (until_now, arrivals) = stair_interval_until(stats, time);
    let lines = vec![
        format!("Personas dentro ahora: {inside}"),
        format!("Sale una persona cada {} (hasta ahora, {arrivals} llegadas)", show(until_now, " s")),
        format!(
            "Sale una persona cada {} (réplica completa, {} llegadas)",
            show(stats.mean_interval(), " s"),
            stats.arrivals.len()
        ),
        "Sin cola: cada persona baja a su velocidad (t_esc = f·l/v)".to_owned(),
    ];
    Some((format!("ESCALERA {}", exit.label().to_uppercase()), lines))
}

/// Ficha de una planta.
pub fn floor_lines(occupancy: usize, floor: usize, opened: bool) -> (String, Vec<String>) {
    let title = if floor == 0 { "PLANTA BAJA".to_owned() } else { format!("PLANTA {floor}") };
    let mut lines = vec![format!("Personas en la planta: {occupancy}")];
    if !opened {
        lines.push("Clic para ver su grafo desde arriba".to_owned());
    }
    (title, lines)
}

/// Dibuja una ficha junto al puntero, sin salirse de la pantalla.
pub fn draw_tooltip(title: &str, lines: &[String], mouse: Vec2) {
    let width = lines
        .iter()
        .map(|line| measure_text(line, None, 16, 1.0).width)
        .chain([measure_text(title, None, 18, 1.0).width])
        .fold(0.0, f32::max)
        + 28.0;
    let height = 38.0 + lines.len() as f32 * 21.0;
    let mut x = mouse.x + 18.0;
    let mut y = mouse.y + 18.0;
    if x + width > screen_width() - 8.0 {
        x = (mouse.x - 18.0 - width).max(8.0);
    }
    if y + height > screen_height() - 8.0 {
        y = (mouse.y - 18.0 - height).max(8.0);
    }
    draw_rectangle(x, y, width, height, BLACK);
    draw_rectangle_lines(x, y, width, height, 2.0, OUTLINE);
    draw_text(title, x + 14.0, y + 25.0, 18.0, ACCENT);
    for (row, line) in lines.iter().enumerate() {
        let color = if row % 2 == 0 { WHITE } else { MUTED };
        draw_text(line, x + 14.0, y + 48.0 + row as f32 * 21.0, 16.0, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::run_headless;

    fn finished() -> Building {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        run_headless(Building::new(plan, 2026))
    }

    #[test]
    fn next_door_follows_the_route_of_the_person() {
        let building = finished();
        let plan = building.plan();
        let person = building
            .people()
            .iter()
            .find(|p| node_name(plan, p.start_node) == "Despacho 1" && p.floor > 0)
            .expect("Alguien empieza en el Despacho 1");
        let mut state = PersonState {
            id: person.id,
            location: Location::Reacting { node: person.start_node },
            next_step: 0,
            queue_wait: 0.0,
        };
        assert_eq!(
            next_door_text(plan, person, &state, person.reaction - 1.0),
            "se decide al acabar el retardo"
        );
        let time = person.reaction;
        assert_eq!(next_door_text(plan, person, &state, time), "puerta «Despacho 1» -> «Pasillo 0»");
        state.next_step = 1;
        let expected = match person.exit.unwrap() {
            ExitKind::Main => "puerta «Pasillo 0» -> «Escalera principal»",
            ExitKind::Emergency => "paso «Pasillo 0» -> «Pasillo 1» (6.0 m)",
        };
        assert_eq!(next_door_text(plan, person, &state, time), expected);
        state.next_step = person.route.len();
        assert!(next_door_text(plan, person, &state, time).starts_with("bajar por la escalera"));
        state.location = Location::Outside;
        assert_eq!(next_door_text(plan, person, &state, time), "ninguna: ya ha salido");
    }

    #[test]
    fn hits_prefer_people_over_doors_stairs_and_floors() {
        let mut hits = Hits::default();
        hits.push_rect(Rect::new(0.0, 0.0, 100.0, 100.0), Target::Floor(1));
        hits.push_rect(Rect::new(0.0, 0.0, 50.0, 50.0), Target::Stair(ExitKind::Main));
        hits.push_circle(vec2(10.0, 10.0), 5.0, Target::Person(3));
        hits.push_circle(vec2(10.0, 10.0), 8.0, Target::Door(2));
        assert_eq!(hits.resolve(vec2(10.0, 10.0)).unwrap().0, Target::Person(3));
        assert_eq!(hits.resolve(vec2(16.0, 10.0)).unwrap().0, Target::Door(2));
        assert_eq!(hits.resolve(vec2(40.0, 40.0)).unwrap().0, Target::Stair(ExitKind::Main));
        assert_eq!(hits.resolve(vec2(90.0, 90.0)).unwrap().0, Target::Floor(1));
        assert_eq!(hits.resolve(vec2(200.0, 90.0)), None);
    }

    #[test]
    fn stair_interval_counts_only_arrivals_until_now() {
        let stats = StairStats { exit: ExitKind::Main, arrivals: vec![10.0, 12.0, 14.0, 30.0] };
        assert_eq!(stair_interval_until(&stats, 5.0), (None, 0));
        assert_eq!(stair_interval_until(&stats, 14.0), (Some(2.0), 3));
        assert_eq!(stair_interval_until(&stats, 99.0), (Some(20.0 / 3.0), 4));
    }
}
