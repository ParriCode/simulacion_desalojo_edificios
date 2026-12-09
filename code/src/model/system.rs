//! # Edificio y motor de sucesos
//!
//! `Building` reúne la planta tipo validada (`FloorPlan`), repetida en las $N_f$
//! plantas, con el estado de una réplica. Los nodos y las conexiones se numeran
//! de forma global: nodo = planta · n + local y conexión = planta · m + local,
//! con n y m los nodos y conexiones de la planta tipo.
//!
//! ## Inicio de la simulación
//!
//! `Building::new` crea las $N_f dot N_p$ personas en $t = 0$, cada una en una
//! habitación de su planta elegida de forma uniforme (D3), y sortea su retardo
//! $R tilde "Gamma"(k, theta)$ con media 101 s (D5); las acciones previas ya
//! están dentro de ese retardo (D4). Crea las puertas (una por conexión de tipo
//! puerta de cada planta y una a la calle por cada escalera) y programa un «Fin
//! de reacción» por persona. Todo el azar sale de un `StdRng` con la semilla de
//! la réplica, así que la misma semilla da la misma réplica.
//!
//! ## Sucesos
//!
//! - *Fin de reacción*: calcula $d_P$ y $d_E$ con Dijkstra por longitudes $L$
//!   (D7) y sortea la salida con $p_"princ" = 1 / (1 + e^(-(a + b ln R)))$,
//!   $R = d_E / d_P$ (D10), sin penalización de la principal (D11). Si solo una
//!   escalera es accesible se usa esa. Fija la ruta más corta hasta su escalera,
//!   sortea la velocidad de escalera, Normal truncada en $[0,07; 1,7]$ m/s, y su
//!   tiempo $t_"esc" = f dot ell / v$ (D9; 0 en la planta baja). Después decide
//!   en su habitación.
//! - *Decidir en un nodo*: si es el rellano de su escalera deja de contar en el
//!   nodo y baja; si la siguiente conexión de su ruta es una puerta, se pone en
//!   su cola; si es un paso, lo recorre a $v(D)$ según la densidad del nodo que
//!   deja (D8) y programa la Llegada a nodo.
//! - *Llegada a nodo*: resta a la persona del nodo que deja, la suma al nuevo y
//!   vuelve a decidir. La densidad cuenta a todos los presentes, también a
//!   quienes aún reaccionan.
//! - *Fin de servicio de puerta*: tras $s$ segundos, quien cruza una puerta
//!   interior llega al otro lado; quien cruza una puerta a la calle queda
//!   evacuado. Al llegar a $ceil(0,95 N)$ evacuados se anota $T_95$ y la réplica
//!   sigue hasta el 100 % ($T_100$). La puerta atiende a la siguiente de la cola.
//! - *Llegada a la puerta de la calle*: tras $t_"esc"$, anota $t_"ll"$ y se pone
//!   en la cola de la puerta a la calle de su salida.

use super::config::{ConnectionKind, FloorPlan, NodeKind, Parameters};
use super::entitys::{ExitKind, Location, Person};
use super::resources::{Door, DoorKind, Event, EventQueue, StairStats};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use rand_distr::{Distribution, Gamma, Normal};

/// Distribución del retardo de reacción: Gamma de forma $k$ y media dada (D5).
pub fn reaction_distribution(params: &Parameters) -> Gamma<f64> {
    Gamma::new(params.retardo_k, params.retardo_media / params.retardo_k)
        .expect("Parámetros de la Gamma validados al leer la configuración")
}

/// Probabilidad de elegir la principal (D10) con distancias $d_P$ y $d_E$.
/// Casos límite: $d_P = d_E = 0$ da $R = 1$; $d_P = 0$ da 1; $d_E = 0$ da 0.
pub fn main_exit_probability(params: &Parameters, d_main: f64, d_emergency: f64) -> f64 {
    let ratio = match (d_main == 0.0, d_emergency == 0.0) {
        (true, true) => 1.0,
        (true, false) => return 1.0,
        (false, true) => return 0.0,
        (false, false) => d_emergency / d_main,
    };
    1.0 / (1.0 + (-(params.logistica_a + params.logistica_b * ratio.ln())).exp())
}

/// Velocidad en planta según la densidad del nodo (D8), con un mínimo.
pub fn walking_speed(params: &Parameters, density: f64) -> f64 {
    if density <= params.umbral_densidad {
        params.velocidad_libre
    } else {
        (params.velocidad_densidad * (1.0 - params.coeficiente_densidad * density))
            .max(params.velocidad_minima)
    }
}

/// Velocidad en escalera: Normal truncada por rechazo en [min, max] (D9).
pub fn sample_stair_speed(params: &Parameters, rng: &mut StdRng) -> f64 {
    let normal = Normal::new(params.escalera_media, params.escalera_desviacion)
        .expect("Parámetros de la Normal validados al leer la configuración");
    loop {
        let speed = normal.sample(rng);
        if (params.escalera_min..=params.escalera_max).contains(&speed) {
            return speed;
        }
    }
}

/// Tiempo de bajada $f dot ell / v$ (D9).
pub fn stair_time(floors_down: usize, length_per_floor: f64, speed: f64) -> f64 {
    floors_down as f64 * length_per_floor / speed
}

/// Número de evacuados que marca $T_95$: $ceil(0,95 N)$.
pub fn t95_rank(population: usize) -> usize {
    (95 * population).div_ceil(100)
}

/// Edificio y estado de una réplica.
pub struct Building {
    plan: FloorPlan,
    seed: u64,
    rng: StdRng,
    /// Distancias de cada nodo local a cada escalera (Dijkstra).
    d_main: Vec<Option<f64>>,
    d_emergency: Vec<Option<f64>>,
    people: Vec<Person>,
    doors: Vec<Door>,
    /// Puerta de cada conexión global, si es de tipo puerta.
    connection_door: Vec<Option<usize>>,
    /// Puerta a la calle de la principal y de la emergencia.
    street_doors: [Option<usize>; 2],
    stairs: [StairStats; 2],
    /// Personas en cada nodo global.
    occupancy: Vec<usize>,
    events: EventQueue,
    time: f64,
    evacuated: usize,
    t95: Option<f64>,
    t100: Option<f64>,
}

impl Building {
    /// Prepara la réplica con la semilla dada (suceso «Inicio de la simulación»).
    pub fn new(plan: FloorPlan, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let (n, m) = (plan.nodes.len(), plan.connections.len());
        let params = plan.params.clone();

        let mut doors = Vec::new();
        let mut connection_door = vec![None; plan.floors * m];
        for floor in 0..plan.floors {
            for (local, connection) in plan.connections.iter().enumerate() {
                if let (ConnectionKind::Puerta, Some(width)) = (connection.kind, connection.width) {
                    let global = floor * m + local;
                    connection_door[global] = Some(doors.len());
                    doors.push(Door::new(
                        DoorKind::Interior { connection: global },
                        width,
                        params.flujo_puerta,
                    ));
                }
            }
        }
        let mut street_doors = [None, None];
        for (slot, exit, stair, width) in [
            (0, ExitKind::Main, plan.main_stair, params.ancho_principal),
            (1, ExitKind::Emergency, plan.emergency_stair, params.ancho_emergencia),
        ] {
            if stair.is_some() {
                street_doors[slot] = Some(doors.len());
                doors.push(Door::new(DoorKind::Street(exit), width, params.flujo_puerta));
            }
        }

        let rooms: Vec<usize> = (0..n)
            .filter(|&node| plan.nodes[node].kind == NodeKind::Habitacion)
            .collect();
        let reaction = reaction_distribution(&params);
        let mut people = Vec::with_capacity(plan.floors * plan.people_per_floor);
        let mut occupancy = vec![0; plan.floors * n];
        let mut events = EventQueue::default();
        for floor in 0..plan.floors {
            for _ in 0..plan.people_per_floor {
                let node = floor * n + rooms[rng.random_range(0..rooms.len())];
                let delay = reaction.sample(&mut rng);
                let id = people.len();
                occupancy[node] += 1;
                events.schedule(delay, Event::ReactionEnd { person: id });
                people.push(Person::new(id as u32, floor, node, delay));
            }
        }

        let (d_main, d_emergency) = (
            plan.distances_to(plan.main_stair),
            plan.distances_to(plan.emergency_stair),
        );
        let empty = people.is_empty();
        Self {
            plan,
            seed,
            rng,
            d_main,
            d_emergency,
            people,
            doors,
            connection_door,
            street_doors,
            stairs: [StairStats::new(ExitKind::Main), StairStats::new(ExitKind::Emergency)],
            occupancy,
            events,
            time: 0.0,
            evacuated: 0,
            t95: empty.then_some(0.0),
            t100: empty.then_some(0.0),
        }
    }

    pub fn plan(&self) -> &FloorPlan {
        &self.plan
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Personas ordenadas por identificador.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    pub fn doors(&self) -> &[Door] {
        &self.doors
    }

    /// Puerta a la calle de una salida, si existe.
    pub fn street_door(&self, exit: ExitKind) -> Option<usize> {
        self.street_doors[exit_slot(exit)]
    }

    pub fn stairs(&self) -> &[StairStats] {
        &self.stairs
    }

    pub fn evacuated(&self) -> usize {
        self.evacuated
    }

    /// Instante en que salió la persona número $ceil(0,95 N)$.
    pub fn t95(&self) -> Option<f64> {
        self.t95
    }

    /// Instante en que salió la última persona.
    pub fn t100(&self) -> Option<f64> {
        self.t100
    }

    pub fn is_finished(&self) -> bool {
        self.evacuated == self.people.len()
    }

    /// Planta y nodo local de un nodo global.
    pub fn split_node(&self, node: usize) -> (usize, usize) {
        let n = self.plan.nodes.len();
        (node / n, node % n)
    }

    /// Planta y conexión local de una conexión global.
    pub fn split_connection(&self, connection: usize) -> (usize, usize) {
        let m = self.plan.connections.len();
        (connection / m, connection % m)
    }

    /// Procesa los sucesos con instante <= `time` y deja el reloj en `time`.
    pub fn advance_to(&mut self, time: f64) {
        while let Some(next) = self.events.peek_time().filter(|&next| next <= time) {
            let (_, event) = self.events.pop().expect("Suceso consultado");
            self.time = next;
            self.handle(event);
        }
        self.time = self.time.max(time);
    }

    /// Procesa todos los sucesos hasta que sale la última persona.
    pub fn run_to_end(&mut self) {
        while let Some((time, event)) = self.events.pop() {
            self.time = time;
            self.handle(event);
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::ReactionEnd { person } => self.reaction_end(person),
            Event::NodeArrival { person, from, to } => {
                self.occupancy[from] -= 1;
                self.occupancy[to] += 1;
                self.decide(person, to);
            }
            Event::DoorServiceEnd { door } => self.door_service_end(door),
            Event::StreetArrival { person, exit } => {
                let floor = self.people[person].floor;
                if floor > 0 {
                    self.stairs[exit_slot(exit)].arrivals.push(self.time);
                }
                self.people[person].door_arrival = Some(self.time);
                let door = self.street_doors[exit_slot(exit)].expect("Escalera con puerta");
                self.enqueue(person, door, None);
            }
        }
    }

    fn reaction_end(&mut self, id: usize) {
        let (floor, local) = self.split_node(self.people[id].start_node);
        let (d_main, d_emergency) = (self.d_main[local], self.d_emergency[local]);
        let (exit, p_main) = match (d_main, d_emergency) {
            (Some(main), Some(emergency)) => {
                let p = main_exit_probability(&self.plan.params, main, emergency);
                let draw: f64 = self.rng.random();
                (if draw < p { ExitKind::Main } else { ExitKind::Emergency }, p)
            }
            (Some(_), None) => (ExitKind::Main, 1.0),
            (None, Some(_)) => (ExitKind::Emergency, 0.0),
            (None, None) => unreachable!("La configuración valida el acceso a una escalera"),
        };
        let stair = self.stair_of(exit);
        let m = self.plan.connections.len();
        let route = self
            .plan
            .route(local, stair)
            .expect("Escalera accesible")
            .into_iter()
            .map(|connection| floor * m + connection)
            .collect();
        let speed = sample_stair_speed(&self.plan.params, &mut self.rng);
        let time = stair_time(floor, self.plan.stair_length_per_floor(), speed);

        let person = &mut self.people[id];
        person.d_main = d_main;
        person.d_emergency = d_emergency;
        person.p_main = Some(p_main);
        person.exit = Some(exit);
        person.route = route;
        person.next_step = 0;
        person.stair_speed = Some(speed);
        person.stair_time = Some(time);
        let start = person.start_node;
        self.decide(id, start);
    }

    fn stair_of(&self, exit: ExitKind) -> usize {
        match exit {
            ExitKind::Main => self.plan.main_stair,
            ExitKind::Emergency => self.plan.emergency_stair,
        }
        .expect("Salida con escalera")
    }

    /// Decide qué hace la persona `id` al estar en el nodo global `node`.
    fn decide(&mut self, id: usize, node: usize) {
        let now = self.time;
        let (floor, local) = self.split_node(node);
        let exit = self.people[id].exit.expect("Salida elegida");
        if local == self.stair_of(exit) {
            self.occupancy[node] -= 1;
            let person = &mut self.people[id];
            let end = now + person.stair_time.expect("Tiempo de escalera");
            person.location = Location::Stairs { exit, floor, start: now, end };
            self.events.schedule(end, Event::StreetArrival { person: id, exit });
            return;
        }
        let person = &mut self.people[id];
        let connection = person.next_connection().expect("Ruta hasta la escalera");
        person.next_step += 1;
        if let Some(door) = self.connection_door[connection] {
            self.enqueue(id, door, Some(node));
            return;
        }
        let (_, local_connection) = self.split_connection(connection);
        let link = &self.plan.connections[local_connection];
        let to = floor * self.plan.nodes.len() + link.other(local);
        let density = self.occupancy[node] as f64 / self.plan.nodes[local].area();
        let end = now + link.length / walking_speed(&self.plan.params, density);
        self.people[id].location = Location::Walking {
            connection,
            from: node,
            to,
            start: now,
            end,
        };
        self.events.schedule(end, Event::NodeArrival { person: id, from: node, to });
    }

    fn enqueue(&mut self, id: usize, door: usize, node: Option<usize>) {
        let person = &mut self.people[id];
        person.queued_at = self.time;
        person.location = Location::DoorQueue { door, node };
        self.doors[door].queue.push_back(id);
        self.start_service(door);
        let door = &mut self.doors[door];
        door.stats.max_queue = door.stats.max_queue.max(door.queue.len());
    }

    fn start_service(&mut self, door_id: usize) {
        let now = self.time;
        let door = &mut self.doors[door_id];
        if door.busy.is_some() {
            return;
        }
        let Some(id) = door.queue.pop_front() else {
            return;
        };
        let person = &mut self.people[id];
        let wait = now - person.queued_at;
        person.queue_wait += wait;
        let Location::DoorQueue { node, .. } = person.location else {
            unreachable!("Solo se atiende a quien está en la cola");
        };
        let end = now + door.service;
        person.location = Location::Crossing { door: door_id, node, start: now, end };
        door.busy = Some(id);
        door.stats.wait_sum += wait;
        door.stats.wait_max = door.stats.wait_max.max(wait);
        door.stats.first_start.get_or_insert(now);
        self.events.schedule(end, Event::DoorServiceEnd { door: door_id });
    }

    fn door_service_end(&mut self, door_id: usize) {
        let now = self.time;
        let door = &mut self.doors[door_id];
        let id = door.busy.take().expect("Puerta ocupada");
        door.stats.served += 1;
        door.stats.last_end = Some(now);
        match door.kind {
            DoorKind::Interior { connection } => {
                let Location::Crossing { node: Some(from), .. } = self.people[id].location else {
                    unreachable!("Cruce interior con nodo de origen");
                };
                let (floor, local) = self.split_node(from);
                let (_, local_connection) = self.split_connection(connection);
                let other = self.plan.connections[local_connection].other(local);
                let to = floor * self.plan.nodes.len() + other;
                self.events.schedule(now, Event::NodeArrival { person: id, from, to });
            }
            DoorKind::Street(_) => {
                let person = &mut self.people[id];
                person.evacuated_at = Some(now);
                person.location = Location::Outside;
                self.evacuated += 1;
                if self.evacuated == t95_rank(self.people.len()) {
                    self.t95 = Some(now);
                }
                if self.evacuated == self.people.len() {
                    self.t100 = Some(now);
                }
            }
        }
        self.start_service(door_id);
    }
}

fn exit_slot(exit: ExitKind) -> usize {
    match exit {
        ExitKind::Main => 0,
        ExitKind::Emergency => 1,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Planta de una sola habitación unida a la escalera principal.
    pub(crate) fn plan(extra_params: &str, people: usize, floors: usize, rooms: &str) -> FloorPlan {
        let text = format!(
            "[edificio]\nplantas = {floors}\npersonas_por_planta = {people}\naltura = 7.0\n\
             [parametros]\n{extra_params}\n{rooms}"
        );
        FloorPlan::from_toml(&text).unwrap()
    }

    const ROOM_TO_STAIR: &str = r#"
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
tipo = "paso"
largo = 0.0
"#;

    fn sorted_exits(building: &Building) -> Vec<f64> {
        let mut times: Vec<f64> = building
            .people()
            .iter()
            .map(|person| person.evacuated_at.unwrap())
            .collect();
        times.sort_by(f64::total_cmp);
        times
    }

    #[test]
    fn reaction_gamma_has_mean_101_and_shape_2_3() {
        let params = Parameters::default();
        let gamma = reaction_distribution(&params);
        let mut rng = StdRng::seed_from_u64(7);
        let samples: Vec<f64> = (0..200_000).map(|_| gamma.sample(&mut rng)).collect();
        let mean = samples.iter().sum::<f64>() / samples.len() as f64;
        let var = samples.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / samples.len() as f64;
        assert!((mean - 101.0).abs() < 1.0, "media {mean}");
        // Desviación = media / sqrt(k) ≈ 66,6 s.
        assert!((var.sqrt() - 101.0 / 2.3f64.sqrt()).abs() < 1.5, "desviación {}", var.sqrt());
        assert!(samples.iter().all(|&x| x > 0.0));
    }

    #[test]
    fn logistic_reproduces_sagun_points_and_edge_cases() {
        let p = Parameters::default();
        assert!((main_exit_probability(&p, 2.0, 1.0) - 0.37).abs() < 0.01);
        assert!((main_exit_probability(&p, 1.0, 1.0) - 0.77).abs() < 0.01);
        assert!((main_exit_probability(&p, 1.0, 2.0) - 0.95).abs() < 0.01);
        assert_eq!(main_exit_probability(&p, 0.0, 5.0), 1.0);
        assert_eq!(main_exit_probability(&p, 5.0, 0.0), 0.0);
        let equal = 1.0 / (1.0 + (-1.18f64).exp());
        assert_eq!(main_exit_probability(&p, 0.0, 0.0), equal);
        assert_eq!(main_exit_probability(&p, 3.0, 3.0), equal);
    }

    #[test]
    fn street_door_serves_one_person_every_s_seconds() {
        // Retardo casi nulo y paso de 0 m: todos llegan juntos a la puerta.
        let plan = plan("retardo_media = 0.001\nancho_principal = 0.5", 20, 1, ROOM_TO_STAIR);
        let mut building = Building::new(plan, 1);
        building.run_to_end();
        let s = 1.0 / (1.03 * 0.5);
        let times = sorted_exits(&building);
        for pair in times.windows(2) {
            assert!((pair[1] - pair[0] - s).abs() < 1e-9, "{pair:?}");
        }
        let door = &building.doors()[building.street_door(ExitKind::Main).unwrap()];
        assert_eq!(door.service, s);
        assert_eq!(door.stats.served, 20);
        assert_eq!(door.stats.max_queue, 19);
        assert!((door.stats.mean_flow().unwrap() - 1.0 / s).abs() < 1e-9);
    }

    #[test]
    fn interior_door_is_a_server_with_its_own_width() {
        let rooms = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Pasillo"
tipo = "pasillo"
x = 10.0
y = 0.0
ancho = 2.0
fondo = 2.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 12.0
y = 0.0
ancho = 2.0
fondo = 2.0
[[conexion]]
desde = "Sala"
hasta = "Pasillo"
tipo = "puerta"
ancho = 0.6
[[conexion]]
desde = "Pasillo"
hasta = "Escalera"
tipo = "paso"
largo = 0.0
"#;
        let plan = plan("retardo_media = 0.001\nancho_principal = 100.0", 10, 1, rooms);
        let mut building = Building::new(plan, 3);
        building.run_to_end();
        let s = 1.0 / (1.03 * 0.6);
        let times = sorted_exits(&building);
        for pair in times.windows(2) {
            assert!((pair[1] - pair[0] - s).abs() < 1e-9, "{pair:?}");
        }
        assert!(building.people().iter().all(|p| p.queue_wait >= 0.0));
    }

    #[test]
    fn walking_speed_depends_on_node_density() {
        let p = Parameters::default();
        assert_eq!(walking_speed(&p, 0.0), 1.2);
        assert_eq!(walking_speed(&p, 0.54), 1.2);
        assert!((walking_speed(&p, 1.0) - 1.4 * (1.0 - 0.266)).abs() < 1e-12);
        assert!((walking_speed(&p, 3.0) - 1.4 * (1.0 - 0.266 * 3.0)).abs() < 1e-12);
        assert_eq!(walking_speed(&p, 4.0), 0.1);
    }

    #[test]
    fn a_lone_walker_moves_at_free_speed() {
        let rooms = ROOM_TO_STAIR.replace("largo = 0.0", "largo = 12.0");
        let mut building = Building::new(plan("", 1, 1, &rooms), 5);
        building.run_to_end();
        let person = &building.people()[0];
        let s = 1.0 / (1.03 * 0.8);
        let expected = person.reaction + 12.0 / 1.2 + s;
        assert!((person.evacuated_at.unwrap() - expected).abs() < 1e-9);
    }

    #[test]
    fn crowded_room_slows_walkers_down() {
        // 100 personas en 10 m²: D = 10 > 0,54 → velocidad mínima 0,1 m/s.
        let rooms = ROOM_TO_STAIR
            .replacen("ancho = 10.0", "ancho = 1.0", 1)
            .replace("largo = 0.0", "largo = 1.0");
        let mut building = Building::new(plan("retardo_media = 0.001", 100, 1, &rooms), 9);
        building.run_to_end();
        let first = building
            .people()
            .iter()
            .min_by(|a, b| a.reaction.total_cmp(&b.reaction))
            .unwrap();
        let arrival = first.door_arrival.unwrap() - first.reaction;
        assert!((arrival - 1.0 / 0.1).abs() < 1e-9, "llegada {arrival}");
    }

    #[test]
    fn stair_time_is_floors_times_length_over_truncated_speed() {
        assert!((stair_time(3, 3.5, 0.5) - 21.0).abs() < 1e-12);
        let params = Parameters::default();
        let mut rng = StdRng::seed_from_u64(11);
        let speeds: Vec<f64> = (0..50_000).map(|_| sample_stair_speed(&params, &mut rng)).collect();
        assert!(speeds.iter().all(|v| (0.07..=1.7).contains(v)));
        let mean = speeds.iter().sum::<f64>() / speeds.len() as f64;
        assert!((mean - 0.44).abs() < 0.02, "media {mean}");

        // 3 plantas, h = 7 m → ℓ = 3,5 m.
        let mut building = Building::new(plan("", 10, 3, ROOM_TO_STAIR), 13);
        building.run_to_end();
        for person in building.people() {
            let (v, t) = (person.stair_speed.unwrap(), person.stair_time.unwrap());
            assert!((0.07..=1.7).contains(&v));
            if person.floor == 0 {
                assert_eq!(t, 0.0);
            } else {
                assert!((t - person.floor as f64 * 3.5 / v).abs() < 1e-12);
            }
        }
        assert_eq!(building.stairs()[0].arrivals.len(), 20);
    }

    #[test]
    fn route_is_the_dijkstra_shortest_path_by_length() {
        let rooms = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 4.0
fondo = 4.0
[[sala]]
nombre = "A"
tipo = "pasillo"
x = 4.0
y = 0.0
ancho = 2.0
fondo = 2.0
[[sala]]
nombre = "B"
tipo = "pasillo"
x = 4.0
y = 2.0
ancho = 2.0
fondo = 2.0
[[sala]]
nombre = "C"
tipo = "pasillo"
x = 6.0
y = 2.0
ancho = 2.0
fondo = 2.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 8.0
y = 0.0
ancho = 2.0
fondo = 2.0
[[sala]]
nombre = "Emergencia"
tipo = "escalera_emergencia"
x = 8.0
y = 4.0
ancho = 2.0
fondo = 2.0
[[conexion]]
desde = "Sala"
hasta = "A"
tipo = "paso"
largo = 1.0
[[conexion]]
desde = "A"
hasta = "Escalera"
tipo = "paso"
largo = 10.0
[[conexion]]
desde = "Sala"
hasta = "B"
tipo = "paso"
largo = 1.0
[[conexion]]
desde = "B"
hasta = "C"
tipo = "paso"
largo = 3.0
[[conexion]]
desde = "C"
hasta = "Escalera"
tipo = "paso"
largo = 3.0
[[conexion]]
desde = "C"
hasta = "Emergencia"
tipo = "paso"
largo = 20.0
"#;
        let mut building = Building::new(plan("", 30, 2, rooms), 17);
        building.run_to_end();
        let m = 6;
        for person in building.people() {
            assert_eq!(person.d_main, Some(7.0));
            assert_eq!(person.d_emergency, Some(24.0));
            let offset = person.floor * m;
            let expected = match person.exit.unwrap() {
                ExitKind::Main => vec![offset + 2, offset + 3, offset + 4],
                ExitKind::Emergency => vec![offset + 2, offset + 3, offset + 5],
            };
            assert_eq!(person.route, expected);
        }
    }

    #[test]
    fn t95_marks_the_ceil_95_percent_exit_and_run_reaches_100_percent() {
        let mut building = Building::new(plan("", 21, 1, ROOM_TO_STAIR), 19);
        building.run_to_end();
        assert!(building.is_finished());
        assert_eq!(building.evacuated(), 21);
        let times = sorted_exits(&building);
        assert_eq!(t95_rank(21), 20);
        assert_eq!(t95_rank(100), 95);
        assert_eq!(building.t95(), Some(times[19]));
        assert_eq!(building.t100(), Some(times[20]));
        assert!(building.people().iter().all(|p| p.location == Location::Outside));
        assert!(building.occupancy.iter().all(|&count| count == 0));
    }
}
