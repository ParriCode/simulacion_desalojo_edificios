//! # Elementos bajo el puntero y sus fichas
//!
//! Al dibujar, cada vista registra en `Hits` la zona de pantalla de las
//! personas, puertas, nombres de sala, escaleras y plantas. `Hits::resolve`
//! elige el elemento bajo el puntero, con prioridad para las personas, luego
//! puertas, salas, escaleras y plantas; entre dos del mismo tipo gana el último
//! dibujado (el de encima).
//!
//! `person_card`, `room_card`, `door_card`, `stair_card` y `floor_card`
//! componen la ficha (`Card`) de cada elemento en el instante del fotograma, sin
//! dibujar nada, para poder probarlas. La salida, la ruta, $p_"princ"$ y el
//! tiempo de escalera se deciden en $t = 0$, así que se muestran desde el
//! principio. Cada valor de tiempo (y $p_"princ"$, $d_P$ y $d_E$) lleva su
//! ayuda: el cálculo completo con los números de la réplica, que componen las
//! funciones `*_help`. La de $d_P$ y $d_E$ suma los tramos rectos del camino
//! más corto (centro de la habitación, puntos de las puertas y centro del
//! rellano) y el largo de los pasos.
//! Los números usan coma decimal.
//!
//! `draw_card` dibuja la ficha junto al puntero: título, esquina con la salida
//! elegida (solo la puerta; $p_"princ"$ va en su propia línea), valor destacado, líneas con su icono «?» y, si las ayudas están
//! activas, el cálculo debajo de cada tiempo. La fuente por defecto de Macroquad
//! solo tiene Latin-1 (y su «·» se ve como un cuadrado), así que en los
//! cálculos se escribe «*», «->», «theta», «l» y «-» en lugar del punto de
//! multiplicar, flechas, letras griegas o el signo menos.

use super::building3d::stair_height;
use super::{ACCENT, MUTED, OUTLINE, Scene};
use crate::model::config::{ConnectionKind, FloorPlan, Leg, Parameters, StairProfile};
use crate::model::entitys::{ExitKind, Location, Person};
use crate::model::resources::{DoorKind, StairStats};
use crate::model::system::Building;
use crate::simulation::{PersonState, SimulationFrame};
use macroquad::prelude::*;
use std::collections::HashSet;

/// Elemento que puede estar bajo el puntero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Person(u32),
    Door(usize),
    /// Sala (nodo global), al pasar por su nombre.
    Room(usize),
    Stair(ExitKind),
    Floor(usize),
}

impl Target {
    fn priority(self) -> u8 {
        match self {
            Target::Person(_) => 4,
            Target::Door(_) => 3,
            Target::Room(_) => 2,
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

/// Línea de una ficha. Las que muestran un tiempo llevan su cálculo en `help`.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    pub help: Option<String>,
}

impl Line {
    fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), help: None }
    }

    fn timed(text: impl Into<String>, help: String) -> Self {
        Self { text: text.into(), help: Some(help) }
    }
}

/// Ficha de un elemento.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub title: String,
    /// Texto destacado arriba a la derecha (salida elegida).
    pub corner: Option<String>,
    /// Valor principal, en grande.
    pub hero: Option<Line>,
    pub lines: Vec<Line>,
    /// Tabla de una fila: cabecera y valor de cada columna.
    pub table: Vec<(String, String)>,
}

/// Número con coma decimal y `decimals` cifras.
pub fn num(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
}

/// Número con coma decimal sin ceros sobrantes (hasta 2 decimales).
fn short(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

/// Cálculo del tiempo de salida de una puerta.
pub fn service_help(flow: f64, width: f64, service: f64) -> String {
    format!("s = 1/(flujo*W) = 1/({}*{}) = {} s", num(flow, 2), num(width, 2), num(service, 2))
}

/// Cálculo del tiempo de cruce de una puerta: el fijo (`tiempo_cruce`) o $s$.
pub fn crossing_help(params: &Parameters, width: f64, service: f64) -> String {
    match params.tiempo_cruce {
        Some(fixed) => format!("s = tiempo_cruce = {} s", num(fixed, 2)),
        None => service_help(params.flujo_puerta, width, service),
    }
}

/// Cálculo del servicio de la puerta a la calle: no se anda (d = 0).
pub fn street_service_help(flow: f64, width: f64, total: f64) -> String {
    format!(
        "t = 1/({}*W) = 1/({}*{}) = {} s (en la calle d = 0)",
        num(flow, 2),
        num(flow, 2),
        num(width, 2),
        num(total, 2)
    )
}

/// Puertas cuyo canal está ocupado en el fotograma.
pub fn busy_doors(frame: &SimulationFrame) -> HashSet<usize> {
    frame
        .people
        .iter()
        .filter_map(|person| match person.location {
            Location::InService { door, .. } => Some(door),
            _ => None,
        })
        .collect()
}

/// Cálculo del retardo: Gamma de forma k y escala media/k.
pub fn reaction_help(params: &Parameters, value: f64) -> String {
    let theta = params.retardo_media / params.retardo_k;
    format!(
        "R ~ Gamma(k = {}; theta = media/k = {}/{} = {} s) -> R_i = {} s",
        short(params.retardo_k),
        short(params.retardo_media),
        short(params.retardo_k),
        num(theta, 1),
        num(value, 2)
    )
}

/// Número con coma decimal sin ceros sobrantes (hasta 3 decimales).
fn short3(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Cálculo del tiempo de escalera $t_"esc" = f dot ell / v$, con
/// $ell = n sqrt((h_p / n)^2 + H^2) + pi w$ y $n = ceil(h_p / c)$.
pub fn stair_help(floor: usize, profile: &StairProfile, speed: f64, time: f64) -> String {
    let n = profile.steps();
    let length = profile.length_per_floor();
    let base = format!(
        "l = n*sqrt((h_p/n)^2+H^2)+pi*w = {n}*sqrt(({}/{n})^2+{}^2)+pi*{} = {} m, \
         n = ceil(h_p/c) = ceil({}/{}); t_esc = f*l/v = {floor}*{}/{} = {} s",
        short3(profile.altura_planta),
        short3(profile.huella),
        short3(profile.ancho),
        num(length, 2),
        short3(profile.altura_planta),
        short3(profile.contrahuella),
        num(length, 2),
        num(speed, 2),
        num(time, 2)
    );
    if floor == 0 { format!("{base} (planta baja: no baja)") } else { base }
}

/// Cálculo de $p_"princ"$ con sus casos límite.
pub fn p_main_help(params: &Parameters, d_main: Option<f64>, d_emergency: Option<f64>, p: f64) -> String {
    if let Some(fixed) = params.probabilidad_principal {
        return format!("p_princ fijo = {} (probabilidad_principal)", short(fixed));
    }
    let formula = format!(
        "p_princ = 1/(1+e^-({}+{}*ln R))",
        short(params.logistica_a),
        short(params.logistica_b)
    );
    match (d_main, d_emergency) {
        (Some(_), None) => "Solo es accesible la escalera principal: p_princ = 1".to_owned(),
        (None, Some(_)) => "Solo es accesible la escalera de emergencia: p_princ = 0".to_owned(),
        (None, None) => "Ninguna escalera accesible".to_owned(),
        (Some(0.0), Some(0.0)) => {
            format!("{formula} con d_P = d_E = 0: R = 1 -> {}", num(p, 2))
        }
        (Some(0.0), Some(_)) => "d_P = 0: ya está en la principal, p_princ = 1".to_owned(),
        (Some(_), Some(0.0)) => "d_E = 0: ya está en la de emergencia, p_princ = 0".to_owned(),
        (Some(dp), Some(de)) => format!(
            "{formula} con R = d_E/d_P = {}/{} = {} -> {}",
            num(de, 2),
            num(dp, 2),
            num(de / dp, 2),
            num(p, 2)
        ),
    }
}

/// Cálculo de $d_P$ o $d_E$ (`name`): suma de los tramos del camino más corto
/// de la habitación `from` (local) al rellano `stair`.
pub fn distance_help(plan: &FloorPlan, name: &str, from: usize, stair: Option<usize>) -> String {
    let Some(route) = stair.and_then(|stair| plan.route(from, stair)) else {
        return format!("{name}: escalera no accesible desde la habitación");
    };
    let legs = plan.path_legs(from, &route);
    let terms: Vec<String> = legs
        .iter()
        .map(|leg| match *leg {
            Leg::Walk(length) => num(length, 2),
            Leg::Passage(length) => format!("{} (largo del paso)", num(length, 2)),
        })
        .collect();
    let total: f64 = legs.iter().map(|leg| leg.length()).sum();
    format!(
        "{name} = {} = {} m (rectas: centro -> {} puerta(s) -> centro del rellano)",
        terms.join(" + "),
        num(total, 2),
        route.len()
    )
}

/// Cálculo del intervalo entre llegadas abajo por la escalera.
pub fn interval_help(arrivals: &[f64]) -> String {
    let first = arrivals.iter().copied().min_by(f64::total_cmp);
    let last = arrivals.iter().copied().max_by(f64::total_cmp);
    match (first, last) {
        (Some(first), Some(last)) if arrivals.len() > 1 => {
            let n = arrivals.len();
            format!(
                "intervalo = (última - primera llegada)/(n-1) = ({} - {})/({n}-1) = {} s",
                num(last, 2),
                num(first, 2),
                num((last - first) / (n - 1) as f64, 2)
            )
        }
        _ => format!("Hacen falta 2 llegadas abajo para medirlo; hay {}", arrivals.len()),
    }
}

/// Cálculo de la espera acumulada: esperas terminadas más la cola actual.
pub fn wait_help(done: &[f64], current: f64, total: f64) -> String {
    let mut parts: Vec<String> = done.iter().map(|&w| num(w, 2)).collect();
    if current > 1e-9 {
        parts.push(format!("{} (cola actual)", num(current, 2)));
    }
    if parts.is_empty() {
        return "espera = 0,00 s: aún no ha esperado en ninguna cola".to_owned();
    }
    format!("espera = {} = {} s", parts.join(" + "), num(total, 2))
}

/// Cálculo de la salida al exterior: llegada a la puerta, espera y cruce.
pub fn exit_help(arrival: f64, wait: f64, service: f64, exit: f64) -> String {
    format!(
        "t_sal = t_ll + espera + s = {} + {} + {} = {} s",
        num(arrival, 2),
        num(wait, 2),
        num(service, 2),
        num(exit, 2)
    )
}

/// Salida elegida, para la esquina de la ficha (sin probabilidad: $p_"princ"$
/// tiene su propia línea).
pub fn exit_corner(exit: ExitKind) -> String {
    format!("SALIDA {}", exit.label().to_uppercase())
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
        ConnectionKind::Paso if link.length > 0.0 => {
            format!("paso «{from}» -> «{to}» (+{} m de largo)", num(link.length, 1))
        }
        ConnectionKind::Paso => format!("paso «{from}» -> «{to}»"),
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
        DoorKind::Street(exit) => format!("a la calle · {}", exit.label().to_lowercase()),
    }
}

/// Siguiente conexión que tomará la persona según el progreso de su ruta y,
/// si espera o está en servicio, en qué cola común o canal.
pub fn next_door_text(plan: &FloorPlan, person: &Person, state: &PersonState) -> String {
    let exit = person.exit.label().to_lowercase();
    match state.location {
        Location::Outside => return "ninguna: ya ha salido".to_owned(),
        Location::Stairs { .. } => return format!("puerta a la calle ({exit})"),
        Location::InQueue { node: None, .. } => {
            return format!("puerta a la calle ({exit}) · En cola de la calle");
        }
        Location::InService { node: None, .. } => {
            return format!("puerta a la calle ({exit}) · cruzándola (canal ocupado)");
        }
        _ => {}
    }
    let (n, m) = (plan.nodes.len(), plan.connections.len());
    // Nodo en que tomará la siguiente conexión: se recorre la ruta desde el inicio.
    let mut node = person.start_node % n;
    for &connection in person.route.iter().take(state.next_step) {
        node = plan.connections[connection % m].other(node);
    }
    let text = match person.route.get(state.next_step) {
        Some(&connection) => connection_text(plan, connection % m, node),
        None => format!("bajar por la escalera {exit}"),
    };
    match state.location {
        Location::InQueue { .. } => format!("{text} · En cola de «{}»", plan.nodes[node].name),
        Location::InService { .. } => format!("{text} · en servicio (canal ocupado)"),
        _ => text,
    }
}

/// Planta en que está la persona en el instante `time`.
pub fn current_floor(building: &Building, location: &Location, time: f64) -> String {
    let n = building.plan().nodes.len();
    match *location {
        Location::Reacting { node }
        | Location::InQueue { node: Some(node), .. }
        | Location::InService { node: Some(node), .. }
        | Location::Walking { node, .. } => (node / n).to_string(),
        Location::Stairs { floor, start, end, .. } => {
            format!("{} (en la escalera)", num(stair_height(floor, start, end, time, 1.0) as f64, 1))
        }
        Location::InQueue { node: None, .. } | Location::InService { node: None, .. } => {
            "0 (ante la puerta a la calle)".to_owned()
        }
        Location::Outside => "fuera".to_owned(),
    }
}

/// Ficha de una persona.
pub fn person_card(scene: &Scene, id: u32) -> Option<Card> {
    let building = scene.building;
    let plan = building.plan();
    let params = &plan.params;
    let person = building.people().get(id as usize)?;
    let state = scene.frame.people.get(id as usize)?;
    let time = scene.frame.time as f64;
    let distance = |d: Option<f64>| d.map_or_else(|| "no accesible".to_owned(), |d| format!("{} m", num(d, 2)));

    // Esperas terminadas hasta el fotograma y la de la cola actual.
    let done: Vec<f64> = person.waits.iter().filter(|w| w.start <= time).map(|w| w.wait).collect();
    let current = (state.queue_wait - done.iter().sum::<f64>()).max(0.0);
    let mut lines = vec![
        Line::plain(format!("Planta: {}", current_floor(building, &state.location, scene.time))),
        Line::plain(format!("Habitación inicial: {}", node_name(plan, person.start_node))),
        Line::timed(
            format!("Distancia a la principal d_P = {}", distance(person.d_main)),
            distance_help(plan, "d_P", person.start_node % plan.nodes.len(), plan.main_stair),
        ),
        Line::timed(
            format!("Distancia a la de emergencia d_E = {}", distance(person.d_emergency)),
            distance_help(plan, "d_E", person.start_node % plan.nodes.len(), plan.emergency_stair),
        ),
        Line::timed(
            format!("p_princ = {}", num(person.p_main, 2)),
            p_main_help(params, person.d_main, person.d_emergency, person.p_main),
        ),
        Line::plain(format!("Siguiente puerta: {}", next_door_text(plan, person, state))),
    ];
    if let Location::InService { door, node, start, end, .. } = state.location {
        let width = building.doors()[door].width;
        // Andar hasta la puerta es un tramo aparte: el servicio es solo el cruce.
        let help = match node {
            Some(_) => crossing_help(params, width, end - start),
            None if params.tiempo_cruce.is_some() => crossing_help(params, width, end - start),
            None => street_service_help(params.flujo_puerta, width, end - start),
        };
        lines.push(Line::timed(
            format!(
                "En servicio: t = {} s (canal ocupado de {} a {} s)",
                num(end - start, 2),
                num(start, 2),
                num(end, 2)
            ),
            help,
        ));
    }
    lines.extend([
        Line::timed(
            format!("Espera acumulada en colas: {} s", num(state.queue_wait, 2)),
            wait_help(&done, current, state.queue_wait),
        ),
        Line::timed(
            format!(
                "Tiempo de escalera t_esc = {} s (v = {} m/s)",
                num(person.stair_time, 2),
                num(person.stair_speed, 2)
            ),
            stair_help(person.floor, &params.escalera, person.stair_speed, person.stair_time),
        ),
    ]);
    if let Some(exit_time) = person.evacuated_at.filter(|&t| t <= time) {
        let arrival = person.door_arrival.unwrap_or(exit_time);
        let wait = person.waits.last().map_or(0.0, |w| w.wait);
        let service = building
            .street_door(person.exit)
            .map_or(0.0, |door| building.doors()[door].service);
        lines.push(Line::timed(
            format!("Salida al exterior t_sal = {} s", num(exit_time, 2)),
            exit_help(arrival, wait, service, exit_time),
        ));
    }
    Some(Card {
        title: format!("PERSONA {id}"),
        corner: Some(exit_corner(person.exit)),
        hero: Some(Line::timed(
            format!("Retardo R_i = {} s", num(person.reaction, 2)),
            reaction_help(params, person.reaction),
        )),
        lines,
        table: Vec::new(),
    })
}

/// Línea de una puerta: ancho y tiempo de salida con su cálculo.
fn service_line(prefix: &str, width: f64, service: f64, params: &Parameters) -> Line {
    Line::timed(
        format!("{prefix}W = {} m · s = {} s", num(width, 2), num(service, 2)),
        crossing_help(params, width, service),
    )
}

/// Ficha de una sala (nodo global): servidor con su cola común y sus puertas,
/// cada una un canal de salida.
pub fn room_card(scene: &Scene, node: usize) -> Option<Card> {
    let building = scene.building;
    let plan = building.plan();
    let (n, m) = (plan.nodes.len(), plan.connections.len());
    let (floor, local) = (node / n, node % n);
    let template = plan.nodes.get(local)?;
    let params = &plan.params;
    let doors: Vec<Line> = plan
        .connections
        .iter()
        .enumerate()
        .filter(|(_, link)| link.kind == ConnectionKind::Puerta && (link.a == local || link.b == local))
        .filter_map(|(id, link)| {
            let door = &building.doors()[*scene.interior_doors.get(&(floor * m + id))?];
            let other = &plan.nodes[link.other(local)].name;
            Some(service_line(&format!("Puerta a «{other}»: "), door.width, door.service, params))
        })
        .collect();
    let mut lines = vec![Line::plain(format!(
        "{} · planta {floor} · {} puertas (canales)",
        template.kind.label(),
        doors.len()
    ))];
    if doors.is_empty() {
        lines.push(Line::plain("Sin puertas: solo pasos abiertos"));
    } else {
        // Cola común y canales ocupados en el fotograma.
        let queued = scene.frame.queues.get(node).map_or(0, Vec::len);
        let busy = busy_doors(scene.frame);
        let channels = &building.servers()[node].channels;
        let occupied = channels.iter().filter(|door| busy.contains(door)).count();
        lines.push(Line::plain(format!(
            "Cola común: {queued} personas · canales ocupados {occupied}/{}",
            channels.len()
        )));
    }
    lines.extend(doors);
    Some(Card { title: template.name.to_uppercase(), lines, ..Card::default() })
}

/// Ficha de una puerta: interior (ancho y tiempo de salida) o a la calle
/// (además, su cola común y los huidos).
pub fn door_card(scene: &Scene, door: usize) -> Option<Card> {
    let building = scene.building;
    let data = building.doors().get(door)?;
    let params = &building.plan().params;
    let lines = vec![
        Line::plain(format!("Ancho W = {} m", num(data.width, 2))),
        Line::timed(
            format!("Tiempo de salida s = {} s", num(data.service, 2)),
            crossing_help(params, data.width, data.service),
        ),
    ];
    let (title, table) = match data.kind {
        DoorKind::Interior { .. } => (format!("PUERTA {}", door_name(building, door)), Vec::new()),
        DoorKind::Street(exit) => {
            let queued = building
                .street_server(exit)
                .and_then(|server| scene.frame.queues.get(server))
                .map_or(0, Vec::len);
            let served = scene.frame.door_served.get(door).copied().unwrap_or(0);
            (
                format!("PUERTA A LA CALLE · {}", exit.label().to_uppercase()),
                vec![("cola".to_owned(), queued.to_string()), ("huidos".to_owned(), served.to_string())],
            )
        }
    };
    Some(Card { title, lines, table, ..Card::default() })
}

/// Llegadas abajo por la escalera hasta `time`.
pub fn arrivals_until(stats: &StairStats, time: f64) -> Vec<f64> {
    stats.arrivals.iter().copied().filter(|&t| t <= time).collect()
}

/// Ficha de una escalera: quién está dentro y cada cuánto sale una persona.
pub fn stair_card(scene: &Scene, exit: ExitKind) -> Option<Card> {
    let stats = scene.building.stairs().iter().find(|stair| stair.exit == exit)?;
    let inside = scene
        .frame
        .people
        .iter()
        .filter(|p| matches!(p.location, Location::Stairs { exit: e, .. } if e == exit))
        .count();
    let arrivals = arrivals_until(stats, scene.frame.time as f64);
    let partial = StairStats { exit, arrivals: arrivals.clone() };
    let interval = partial.mean_interval().map_or_else(|| "-".to_owned(), |v| format!("{} s", num(v, 2)));
    Some(Card {
        title: format!("ESCALERA {}", exit.label().to_uppercase()),
        lines: vec![
            Line::plain(format!("Personas dentro: {inside}")),
            Line::timed(format!("Sale una persona cada {interval}"), interval_help(&arrivals)),
        ],
        ..Card::default()
    })
}

/// Ficha de una planta.
pub fn floor_card(occupancy: usize, floor: usize, opened: bool) -> Card {
    let title = if floor == 0 { "PLANTA BAJA".to_owned() } else { format!("PLANTA {floor}") };
    let mut lines = vec![Line::plain(format!("Personas en la planta: {occupancy}"))];
    if !opened {
        lines.push(Line::plain("Clic para ver su plano desde arriba"));
    }
    Card { title, lines, ..Card::default() }
}

const LINE_SIZE: f32 = 16.0;
const HELP_SIZE: f32 = 15.0;
const HERO_SIZE: f32 = 32.0;
const ICON_RADIUS: f32 = 7.0;

fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

/// Icono «?» de una ayuda; relleno cuando las ayudas están activas.
fn draw_help_icon(center: Vec2, active: bool) {
    if active {
        draw_circle(center.x, center.y, ICON_RADIUS, ACCENT);
    } else {
        draw_circle_lines(center.x, center.y, ICON_RADIUS, 1.5, ACCENT);
    }
    let width = text_width("?", 14.0);
    draw_text("?", center.x - width / 2.0, center.y + 5.0, 14.0, if active { BLACK } else { ACCENT });
}

/// Dibuja una ficha junto al puntero, sin salirse de la pantalla.
pub fn draw_card(card: &Card, help: bool, mouse: Vec2) {
    let icon = 2.0 * ICON_RADIUS + 8.0;
    let line_width = |line: &Line, size: f32| text_width(&line.text, size) + if line.help.is_some() { icon } else { 0.0 };
    let helps = |line: &Line| if help { line.help.as_deref().map(|h| text_width(h, HELP_SIZE) + 14.0) } else { None };
    let corner_width = card.corner.as_deref().map_or(0.0, |c| text_width(c, 18.0) + 16.0);
    let column = 96.0;
    let mut width = text_width(&card.title, 18.0) + corner_width + 24.0;
    for line in card.hero.iter().chain(&card.lines) {
        let size = if Some(line) == card.hero.as_ref() { HERO_SIZE } else { LINE_SIZE };
        width = width.max(line_width(line, size)).max(helps(line).unwrap_or(0.0));
    }
    width = width.max(card.table.len() as f32 * column) + 28.0;
    let help_rows = |line: &Line| if help && line.help.is_some() { 19.0 } else { 0.0 };
    let mut height = 40.0;
    if let Some(hero) = &card.hero {
        height += 40.0 + help_rows(hero);
    }
    height += card.lines.iter().map(|line| 21.0 + help_rows(line)).sum::<f32>();
    if !card.table.is_empty() {
        height += 54.0;
    }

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
    draw_text(&card.title, x + 14.0, y + 25.0, 18.0, ACCENT);
    if let Some(corner) = &card.corner {
        let w = text_width(corner, 18.0) + 12.0;
        draw_rectangle(x + width - w - 8.0, y + 8.0, w, 24.0, ACCENT);
        draw_text(corner, x + width - w - 2.0, y + 26.0, 18.0, BLACK);
    }

    let mut baseline = y + 48.0;
    let draw_line_with_help = |line: &Line, size: f32, color: Color, step: f32, baseline: &mut f32| {
        draw_text(&line.text, x + 14.0, *baseline, size, color);
        if let Some(text) = &line.help {
            let center = vec2(x + 14.0 + text_width(&line.text, size) + 8.0 + ICON_RADIUS, *baseline - size * 0.3);
            draw_help_icon(center, help);
            if help {
                draw_text(text, x + 26.0, *baseline + step - 2.0, HELP_SIZE, MUTED);
                *baseline += 19.0;
            }
        }
        *baseline += step;
    };
    if let Some(hero) = &card.hero {
        baseline += 16.0;
        draw_line_with_help(hero, HERO_SIZE, ACCENT, 24.0, &mut baseline);
        baseline += 3.0;
    }
    for (row, line) in card.lines.iter().enumerate() {
        let color = if row % 2 == 0 { WHITE } else { Color::new(0.82, 0.83, 0.85, 1.0) };
        draw_line_with_help(line, LINE_SIZE, color, 21.0, &mut baseline);
    }
    if !card.table.is_empty() {
        let top = baseline - 10.0;
        for (index, (header, value)) in card.table.iter().enumerate() {
            let cell = Rect::new(x + 14.0 + index as f32 * column, top, column - 6.0, 48.0);
            draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, 1.0, OUTLINE);
            draw_line(cell.x, cell.y + 20.0, cell.right(), cell.y + 20.0, 1.0, OUTLINE);
            super::centered_text(header, cell.center().x, cell.y + 15.0, 15.0, MUTED);
            super::centered_text(value, cell.center().x, cell.y + 42.0, 22.0, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::system::tests::plan;
    use crate::simulation::Simulation;
    use std::collections::HashMap;

    fn simulation(text: &str, seed: u64) -> Simulation {
        let plan = FloorPlan::from_toml(text).unwrap();
        let mut simulation = Simulation::new(Building::new(plan, seed));
        simulation.run();
        simulation
    }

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

    fn texts(card: &Card) -> Vec<&str> {
        card.lines.iter().map(|line| line.text.as_str()).collect()
    }

    #[test]
    fn help_expansions_show_the_numbers() {
        let p = Parameters::default();
        assert_eq!(service_help(1.03, 0.8, 1.0 / (1.03 * 0.8)), "s = 1/(flujo*W) = 1/(1,03*0,80) = 1,21 s");
        assert_eq!(
            reaction_help(&p, 87.321),
            "R ~ Gamma(k = 2,3; theta = media/k = 101/2,3 = 43,9 s) -> R_i = 87,32 s"
        );
        let profile = StairProfile::default();
        let length = profile.length_per_floor();
        assert_eq!(
            stair_help(4, &profile, 0.44, 4.0 * length / 0.44),
            "l = n*sqrt((h_p/n)^2+H^2)+pi*w = 20*sqrt((3,5/20)^2+0,28^2)+pi*1 = 9,75 m, \
             n = ceil(h_p/c) = ceil(3,5/0,175); t_esc = f*l/v = 4*9,75/0,44 = 88,59 s"
        );
        assert!(stair_help(0, &profile, 0.5, 0.0).ends_with("= 0*9,75/0,50 = 0,00 s (planta baja: no baja)"));
        let fixed = Parameters { probabilidad_principal: Some(1.0), tiempo_cruce: Some(0.93), ..Parameters::default() };
        assert_eq!(p_main_help(&fixed, Some(12.0), Some(24.0), 1.0), "p_princ fijo = 1 (probabilidad_principal)");
        assert_eq!(crossing_help(&fixed, 0.8, 0.93), "s = tiempo_cruce = 0,93 s");
        assert_eq!(
            p_main_help(&p, Some(12.0), Some(24.0), 0.95),
            "p_princ = 1/(1+e^-(1,18+2,45*ln R)) con R = d_E/d_P = 24,00/12,00 = 2,00 -> 0,95"
        );
        assert_eq!(p_main_help(&p, Some(5.0), None, 1.0), "Solo es accesible la escalera principal: p_princ = 1");
        assert_eq!(p_main_help(&p, Some(0.0), Some(3.0), 1.0), "d_P = 0: ya está en la principal, p_princ = 1");
        assert_eq!(
            interval_help(&[120.4, 150.0, 300.12]),
            "intervalo = (última - primera llegada)/(n-1) = (300,12 - 120,40)/(3-1) = 89,86 s"
        );
        assert_eq!(interval_help(&[]), "Hacen falta 2 llegadas abajo para medirlo; hay 0");
        assert_eq!(wait_help(&[0.0, 2.43], 1.21, 3.64), "espera = 0,00 + 2,43 + 1,21 (cola actual) = 3,64 s");
        assert_eq!(wait_help(&[], 0.0, 0.0), "espera = 0,00 s: aún no ha esperado en ninguna cola");
        assert_eq!(
            exit_help(300.0, 11.19, 1.21, 312.4),
            "t_sal = t_ll + espera + s = 300,00 + 11,19 + 1,21 = 312,40 s"
        );
    }

    #[test]
    fn distance_help_sums_the_straight_legs_of_the_example() {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let office = plan.nodes.iter().position(|n| n.name == "Despacho 1").unwrap();
        // Centro (7, 3) -> puerta (7, 6): 3 m; -> puerta del rellano (4, 7): sqrt(10);
        // -> centro del rellano (2, 7): 2 m.
        let total = 3.0 + 10f64.sqrt() + 2.0;
        assert!((plan.distances_to(plan.main_stair)[office].unwrap() - total).abs() < 1e-12);
        assert_eq!(
            distance_help(&plan, "d_P", office, plan.main_stair),
            "d_P = 3,00 + 3,16 + 2,00 = 8,16 m (rectas: centro -> 2 puerta(s) -> centro del rellano)"
        );
        assert_eq!(distance_help(&plan, "d_E", office, None), "d_E: escalera no accesible desde la habitación");
    }

    #[test]
    fn exit_corner_shows_only_the_chosen_door() {
        assert_eq!(exit_corner(ExitKind::Main), "SALIDA PRINCIPAL");
        assert_eq!(exit_corner(ExitKind::Emergency), "SALIDA EMERGENCIA");
    }

    #[test]
    fn person_card_has_floor_delay_corner_and_no_state() {
        let simulation = simulation(include_str!("../../edificio.toml"), 2026);
        let building = simulation.building();
        let doors = interior_doors(building);
        let person = building.people().iter().find(|p| p.floor == 4).unwrap();
        let scene_at = |index: usize| Scene {
            building,
            frame: &simulation.frames()[index],
            time: simulation.frames()[index].time as f64,
            interior_doors: &doors,
        };
        let card = person_card(&scene_at(0), person.id).unwrap();
        assert_eq!(card.title, format!("PERSONA {}", person.id));
        let expected = match person.exit {
            ExitKind::Main => "SALIDA PRINCIPAL",
            ExitKind::Emergency => "SALIDA EMERGENCIA",
        };
        assert_eq!(card.corner.as_deref(), Some(expected));
        assert!(!expected.contains('%'));
        // p_princ sigue en su propia línea, con su ayuda.
        let p = card.lines.iter().find(|l| l.text.starts_with("p_princ = ")).unwrap();
        assert_eq!(p.text, format!("p_princ = {}", num(person.p_main, 2)));
        assert!(p.help.is_some());
        let hero = card.hero.as_ref().unwrap();
        assert_eq!(hero.text, format!("Retardo R_i = {} s", num(person.reaction, 2)));
        assert_eq!(hero.help, Some(reaction_help(&building.plan().params, person.reaction)));
        let lines = texts(&card);
        assert_eq!(lines[0], "Planta: 4");
        assert_eq!(lines[1], format!("Habitación inicial: {}", node_name(building.plan(), person.start_node)));
        assert!(lines.iter().all(|line| !line.starts_with("Estado")));
        // Desde t = 0 ya se conoce la primera puerta de su ruta.
        assert!(lines.iter().any(|line| line.starts_with("Siguiente puerta: puerta «")));
        assert!(lines.iter().all(|line| !line.contains("se decide")));
        // d_P y d_E: su ayuda suma los tramos rectos y da la misma distancia.
        for (prefix, distance) in [("Distancia a la principal", person.d_main), ("Distancia a la de emergencia", person.d_emergency)] {
            let line = card.lines.iter().find(|l| l.text.starts_with(prefix)).unwrap();
            let total = format!("= {} m (rectas", num(distance.unwrap(), 2));
            assert!(line.help.as_ref().unwrap().contains(&total), "{prefix}: {:?}", line.help);
        }
        // Cada tiempo lleva su ayuda; t_sal solo cuando ya ha salido.
        for prefix in ["p_princ", "Espera acumulada", "Tiempo de escalera"] {
            let line = card.lines.iter().find(|l| l.text.starts_with(prefix)).unwrap();
            assert!(line.help.is_some(), "{prefix}");
        }
        assert!(lines.iter().all(|line| !line.starts_with("Salida al exterior")));

        let last = simulation.frames().len() - 1;
        let card = person_card(&scene_at(last), person.id).unwrap();
        assert_eq!(card.lines[0].text, "Planta: fuera");
        let exit_line = card.lines.last().unwrap();
        let t_sal = person.evacuated_at.unwrap();
        assert_eq!(exit_line.text, format!("Salida al exterior t_sal = {} s", num(t_sal, 2)));
        assert!(exit_line.help.as_ref().unwrap().ends_with(&format!("= {} s", num(t_sal, 2))));
        let waits = card.lines.iter().find(|l| l.text.starts_with("Espera acumulada")).unwrap();
        assert!(waits.help.as_ref().unwrap().ends_with(&format!("= {} s", num(person.queue_wait, 2))));
    }

    #[test]
    fn stair_floor_is_interpolated_while_going_down() {
        let simulation = simulation(include_str!("../../edificio.toml"), 2026);
        let building = simulation.building();
        let location = Location::Stairs { exit: ExitKind::Main, floor: 4, start: 10.0, end: 30.0 };
        assert_eq!(current_floor(building, &location, 15.0), "3,0 (en la escalera)");
        assert_eq!(current_floor(building, &location, 20.0), "2,0 (en la escalera)");
        assert_eq!(current_floor(building, &Location::Outside, 20.0), "fuera");
    }

    #[test]
    fn door_room_stair_and_street_cards_show_only_what_was_asked() {
        let simulation = simulation(include_str!("../../edificio.toml"), 2026);
        let building = simulation.building();
        let doors = interior_doors(building);
        let frame = &simulation.frames()[200.min(simulation.frames().len() - 1)];
        let scene = Scene { building, frame, time: frame.time as f64, interior_doors: &doors };
        let plan = building.plan();

        // Puerta interior: solo W y s.
        let card = door_card(&scene, 0).unwrap();
        assert!(card.title.starts_with("PUERTA «"));
        assert_eq!(texts(&card), vec!["Ancho W = 1,00 m", "Tiempo de salida s = 0,97 s"]);
        assert_eq!(card.lines[1].help.as_deref(), Some("s = 1/(flujo*W) = 1/(1,03*1,00) = 0,97 s"));
        assert!(card.table.is_empty() && card.corner.is_none());

        // Sala de reuniones (planta 2): su cola común y sus dos puertas con W y s.
        let room = plan.nodes.iter().position(|n| n.name == "Sala de reuniones").unwrap();
        let node = 2 * plan.nodes.len() + room;
        let card = room_card(&scene, node).unwrap();
        assert_eq!(card.title, "SALA DE REUNIONES");
        let busy = busy_doors(frame);
        let occupied = building.servers()[node].channels.iter().filter(|d| busy.contains(d)).count();
        assert_eq!(
            texts(&card),
            vec![
                "Habitación · planta 2 · 2 puertas (canales)".to_owned(),
                format!("Cola común: {} personas · canales ocupados {occupied}/2", frame.queues[node].len()),
                "Puerta a «Pasillo»: W = 0,80 m · s = 1,21 s".to_owned(),
                "Puerta a «Despacho 6»: W = 0,80 m · s = 1,21 s".to_owned(),
            ]
        );
        assert_eq!(card.lines[2].help.as_deref(), Some("s = 1/(flujo*W) = 1/(1,03*0,80) = 1,21 s"));

        // Puerta a la calle: W, s y la tabla cola / huidos del fotograma.
        let street = building.street_door(ExitKind::Main).unwrap();
        let card = door_card(&scene, street).unwrap();
        assert_eq!(card.title, "PUERTA A LA CALLE · PRINCIPAL");
        assert_eq!(texts(&card), vec!["Ancho W = 0,80 m", "Tiempo de salida s = 1,21 s"]);
        let queued = frame.queues[building.street_server(ExitKind::Main).unwrap()].len();
        assert_eq!(
            card.table,
            vec![("cola".to_owned(), queued.to_string()), ("huidos".to_owned(), frame.door_served[street].to_string())]
        );

        // Escalera: personas dentro y cada cuánto sale una, hasta el fotograma.
        let card = stair_card(&scene, ExitKind::Main).unwrap();
        assert_eq!(card.lines.len(), 2);
        assert!(card.lines[0].text.starts_with("Personas dentro: "));
        let stats = &building.stairs()[0];
        let arrivals = arrivals_until(stats, frame.time as f64);
        assert_eq!(card.lines[1].help, Some(interval_help(&arrivals)));
        let start = Scene { frame: &simulation.frames()[0], ..scene };
        let card = stair_card(&start, ExitKind::Main).unwrap();
        assert_eq!(texts(&card), vec!["Personas dentro: 0", "Sale una persona cada -"]);
    }

    #[test]
    fn next_door_follows_the_route_from_time_zero() {
        let simulation = simulation(include_str!("../../edificio.toml"), 2026);
        let building = simulation.building();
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
        assert_eq!(next_door_text(plan, person, &state), "puerta «Despacho 1» -> «Pasillo»");
        state.next_step = 1;
        let expected = match person.exit {
            ExitKind::Main => "puerta «Pasillo» -> «Escalera principal»",
            ExitKind::Emergency => "puerta «Pasillo» -> «Escalera de emergencia»",
        };
        assert_eq!(next_door_text(plan, person, &state), expected);
        state.next_step = person.route.len();
        assert!(next_door_text(plan, person, &state).starts_with("bajar por la escalera"));
        state.location = Location::Outside;
        assert_eq!(next_door_text(plan, person, &state), "ninguna: ya ha salido");
    }

    #[test]
    fn cards_show_the_common_queue_and_the_service_time_with_its_numbers() {
        // Sala de 10 x 10 m con una puerta de 0,8 m a 5 m del centro: andan 5/1,2 =
        // 4,17 s hasta ella; en t = 5 s el primero la cruza (1/(1,03*0,8) = 1,21 s)
        // y los otros dos esperan en la cola común de la sala.
        let rooms = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "puerta"
"#;
        let mut simulation = Simulation::new(Building::new(plan("retardo_media = 0.001", 3, 1, rooms), 4));
        simulation.run();
        let building = simulation.building();
        let doors = interior_doors(building);
        let frame = &simulation.frames()[5];
        let scene = Scene { building, frame, time: 5.0, interior_doors: &doors };
        let serving = frame.people.iter().find(|p| matches!(p.location, Location::InService { .. })).unwrap();
        let queued: Vec<u32> = frame.queues[0].clone();
        assert_eq!(queued.len(), 2);
        assert_eq!(busy_doors(frame), HashSet::from([0]));

        // Persona en servicio: su tiempo con la fórmula y los números.
        let card = person_card(&scene, serving.id).unwrap();
        let line = card.lines.iter().find(|l| l.text.starts_with("En servicio: ")).unwrap();
        assert!(line.text.starts_with("En servicio: t = 1,21 s (canal ocupado de 4,17 a 5,38 s)"), "{}", line.text);
        assert_eq!(
            line.help.as_deref(),
            Some("s = 1/(flujo*W) = 1/(1,03*0,80) = 1,21 s")
        );
        assert!(texts(&card).contains(&"Siguiente puerta: puerta «Sala» -> «Escalera» · en servicio (canal ocupado)"));

        // Persona en la cola común: «En cola de «Sala»» y su espera en curso.
        let head = &building.people()[queued[0] as usize];
        let card = person_card(&scene, head.id).unwrap();
        assert!(texts(&card).contains(&"Siguiente puerta: puerta «Sala» -> «Escalera» · En cola de «Sala»"));
        assert!(card.lines.iter().all(|l| !l.text.starts_with("En servicio")));
        let wait = card.lines.iter().find(|l| l.text.starts_with("Espera acumulada")).unwrap();
        assert!(wait.help.as_ref().unwrap().contains("(cola actual)"));

        // Sala: cola común y canales ocupados.
        let card = room_card(&scene, 0).unwrap();
        assert_eq!(texts(&card)[1], "Cola común: 2 personas · canales ocupados 1/1");
        assert_eq!(street_service_help(1.03, 0.8, 1.0 / (1.03 * 0.8)), "t = 1/(1,03*W) = 1/(1,03*0,80) = 1,21 s (en la calle d = 0)");
    }

    #[test]
    fn single_stair_person_shows_the_main_exit_in_the_corner() {
        let rooms = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 10.0
y = 0.0
ancho = 2.0
fondo = 2.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "puerta"
"#;
        let plan = plan("", 1, 2, rooms);
        let building = Building::new(plan, 1);
        let simulation = Simulation::new(building);
        let doors = interior_doors(simulation.building());
        let frame = &simulation.frames()[0];
        let scene = Scene { building: simulation.building(), frame, time: 0.0, interior_doors: &doors };
        let card = person_card(&scene, 0).unwrap();
        assert_eq!(card.corner.as_deref(), Some("SALIDA PRINCIPAL"));
        let p = card.lines.iter().find(|l| l.text.starts_with("p_princ")).unwrap();
        assert_eq!(p.text, "p_princ = 1,00");
        assert_eq!(p.help.as_deref(), Some("Solo es accesible la escalera principal: p_princ = 1"));
    }

    #[test]
    fn hits_prefer_people_over_doors_rooms_stairs_and_floors() {
        let mut hits = Hits::default();
        hits.push_rect(Rect::new(0.0, 0.0, 100.0, 100.0), Target::Floor(1));
        hits.push_rect(Rect::new(0.0, 0.0, 50.0, 50.0), Target::Stair(ExitKind::Main));
        hits.push_rect(Rect::new(0.0, 0.0, 30.0, 30.0), Target::Room(7));
        hits.push_circle(vec2(10.0, 10.0), 5.0, Target::Person(3));
        hits.push_circle(vec2(10.0, 10.0), 8.0, Target::Door(2));
        assert_eq!(hits.resolve(vec2(10.0, 10.0)).unwrap().0, Target::Person(3));
        assert_eq!(hits.resolve(vec2(16.0, 10.0)).unwrap().0, Target::Door(2));
        assert_eq!(hits.resolve(vec2(25.0, 25.0)).unwrap().0, Target::Room(7));
        assert_eq!(hits.resolve(vec2(40.0, 40.0)).unwrap().0, Target::Stair(ExitKind::Main));
        assert_eq!(hits.resolve(vec2(90.0, 90.0)).unwrap().0, Target::Floor(1));
        assert_eq!(hits.resolve(vec2(200.0, 90.0)), None);
    }
}
