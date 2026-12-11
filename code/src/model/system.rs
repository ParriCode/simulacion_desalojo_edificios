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
//! están dentro de ese retardo (D4). En ese mismo instante decide su salida:
//! toma $d_P$ y $d_E$ de Dijkstra sobre los puntos de conexión, con rectas
//! dentro de cada nodo desde el centro de su habitación hasta el centro del
//! rellano (D7, ver `config`), y sortea la salida con
//! $p_"princ" = 1 / (1 + e^(-(a + b ln R)))$, $R = d_E / d_P$ (D10), sin
//! penalización de la principal (D11); si solo una escalera es accesible se usa
//! esa. Fija la ruta más corta hasta su escalera (así se conoce ya la primera
//! puerta), sortea la velocidad de escalera, Normal truncada en $[0,07; 1,7]$
//! m/s, y su tiempo $t_"esc" = f dot ell / v$ (D9; 0 en la planta baja). Como
//! las distancias del grafo no cambian durante la réplica, decidir en $t = 0$ o
//! al acabar el retardo es estadísticamente equivalente.
//!
//! Crea las puertas (una por conexión de tipo puerta de cada planta y una a la
//! calle por cada escalera) y los servidores: uno por sala de cada planta, con
//! sus puertas como canales, y uno por puerta a la calle (ver `resources`).
//! Programa un «Fin de reacción» por persona. Todo el azar sale de un `StdRng`
//! con la semilla de la réplica, así que la misma semilla da la misma réplica.
//! Orden de los sorteos: planta a planta y persona a persona, (1) habitación,
//! (2) retardo $R_i$, (3) un uniforme para la salida, solo si las dos escaleras
//! son accesibles, y (4) la velocidad de escalera (que, por el rechazo, puede
//! consumir varios números). Los sucesos posteriores no consumen azar.
//!
//! ## Sucesos
//!
//! Cada sala es un servidor con una cola común y un canal por puerta (D12).
//! Una persona queda *lista para salir* de una sala al acabar su retardo (en el
//! centro de su habitación inicial) o al llegar a su punto de entrada (`ready`):
//!
//! - si su siguiente conexión es una puerta, entra en la cola común de la sala
//!   (`join_queue`) y se intenta atenderla (`dispatch`);
//! - si es un paso, no hay canal ni cola: anda hasta el paso a $v(D)$ y lo cruza
//!   en `largo` / $v(D)$ (Fin de tramo y Llegada a nodo);
//! - si ya no le quedan conexiones está en el rellano de su escalera: anda sin
//!   canal hasta su centro a $v(D)$ y, en el Fin de tramo, empieza a bajar.
//!
//! `dispatch` recorre la cola en orden y atiende al primero cuya puerta de ruta
//! esté libre; quien tiene la puerta ocupada conserva su puesto. Se repite con
//! el resto de la cola hasta que nadie más puede empezar, así que nunca hay más
//! de $c$ personas en servicio en una sala. *Inicio de servicio* (`start_service`):
//! ocupa el canal durante $s = 1 / ("flujo" dot W)$ (o `tiempo_cruce`, si se
//! fija): andar hasta la puerta ya se hizo en el tramo anterior, sin canal, así
//! que el servicio es solo cruzarla; anota su espera. *Fin de servicio* (`service_end`): la
//! persona ha cruzado; tras una puerta interior se programa su Llegada a nodo
//! al otro lado y, tras la puerta a la calle, queda evacuada. Al quedar libre
//! la puerta se atiende de nuevo la cola de la sala que dejó y la de la sala
//! del otro lado, en ese orden (la puerta es canal de las dos según el
//! sentido). Al llegar a $ceil(0,95 N)$ evacuados se anota $T_95$ y la réplica
//! sigue hasta el 100 % ($T_100$).
//!
//! *Llegada a nodo*: resta a la persona del nodo que deja, la suma al nuevo y
//! queda lista para salir desde el punto de entrada. Una persona cuenta en un
//! nodo mientras está en él (también en la cola y en servicio). La densidad
//! cuenta a todos los presentes, también a quienes aún reaccionan.
//! *Llegada a la puerta de la calle*: tras $t_"esc"$, anota $t_"ll"$ y entra en
//! la cola común de la calle de su salida, con un único canal y $d = 0$.

use super::config::{ConnectionKind, FloorPlan, NodeKind, Parameters, Point};
use super::entitys::{Decision, ExitKind, Location, Person, QueueWait};
use super::resources::{Door, DoorKind, Event, EventQueue, Server, ServerKind, StairStats};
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
/// Si `probabilidad_principal` está fijada, es esa constante.
pub fn main_exit_probability(params: &Parameters, d_main: f64, d_emergency: f64) -> f64 {
    if let Some(fixed) = params.probabilidad_principal {
        return fixed;
    }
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
    people: Vec<Person>,
    doors: Vec<Door>,
    /// Puerta de cada conexión global, si es de tipo puerta.
    connection_door: Vec<Option<usize>>,
    /// Puerta a la calle de la principal y de la emergencia.
    street_doors: [Option<usize>; 2],
    /// Servidores: uno por nodo global (mismo índice) y, detrás, uno por
    /// puerta a la calle.
    servers: Vec<Server>,
    /// Servidor de la calle de la principal y de la emergencia.
    street_servers: [Option<usize>; 2],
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
                        params.tiempo_cruce,
                    ));
                }
            }
        }
        // Una sala por nodo global; sus canales son las puertas que la tocan.
        let mut servers: Vec<Server> = (0..plan.floors * n)
            .map(|node| Server::new(ServerKind::Node(node), Vec::new()))
            .collect();
        for (door, data) in doors.iter().enumerate() {
            if let DoorKind::Interior { connection } = data.kind {
                let (floor, local) = (connection / m, connection % m);
                let link = &plan.connections[local];
                servers[floor * n + link.a].channels.push(door);
                servers[floor * n + link.b].channels.push(door);
            }
        }
        let mut street_doors = [None, None];
        let mut street_servers = [None, None];
        for (slot, exit, stair, width) in [
            (0, ExitKind::Main, plan.main_stair, params.ancho_principal),
            (1, ExitKind::Emergency, plan.emergency_stair, params.ancho_emergencia),
        ] {
            if stair.is_some() {
                street_doors[slot] = Some(doors.len());
                street_servers[slot] = Some(servers.len());
                servers.push(Server::new(ServerKind::Street(exit), vec![doors.len()]));
                doors.push(Door::new(DoorKind::Street(exit), width, params.flujo_puerta, params.tiempo_cruce));
            }
        }

        let rooms: Vec<usize> = (0..n)
            .filter(|&node| plan.nodes[node].kind == NodeKind::Habitacion)
            .collect();
        // Distancias (Dijkstra sobre los puntos de conexión) y rutas locales de
        // cada habitación a cada escalera.
        let (d_main, d_emergency) = (
            plan.distances_to(plan.main_stair),
            plan.distances_to(plan.emergency_stair),
        );
        let routes_to = |stair: Option<usize>| -> Vec<Option<Vec<usize>>> {
            (0..n).map(|node| plan.route(node, stair?)).collect()
        };
        let routes = [routes_to(plan.main_stair), routes_to(plan.emergency_stair)];
        let length_per_floor = plan.stair_length_per_floor();

        let reaction = reaction_distribution(&params);
        let mut people = Vec::with_capacity(plan.population());
        let mut occupancy = vec![0; plan.floors * n];
        let mut events = EventQueue::default();
        for floor in 0..plan.floors {
            for _ in 0..plan.people_per_floor[floor] {
                // Sorteos (1) y (2): habitación y retardo.
                let local = rooms[rng.random_range(0..rooms.len())];
                let node = floor * n + local;
                let delay = reaction.sample(&mut rng);
                // Sorteo (3): salida, solo si las dos escaleras son accesibles.
                let (main, emergency) = (d_main[local], d_emergency[local]);
                let (exit, p_main) = match (main, emergency) {
                    (Some(main), Some(emergency)) => {
                        let p = main_exit_probability(&params, main, emergency);
                        let draw: f64 = rng.random();
                        (if draw < p { ExitKind::Main } else { ExitKind::Emergency }, p)
                    }
                    (Some(_), None) => (ExitKind::Main, 1.0),
                    (None, Some(_)) => (ExitKind::Emergency, 0.0),
                    (None, None) => unreachable!("La configuración valida el acceso a una escalera"),
                };
                let route = routes[exit_slot(exit)][local]
                    .as_ref()
                    .expect("Escalera accesible")
                    .iter()
                    .map(|&connection| floor * m + connection)
                    .collect();
                // Sorteo (4): velocidad en escalera (también en la planta baja).
                let speed = sample_stair_speed(&params, &mut rng);
                let decision = Decision {
                    d_main: main,
                    d_emergency: emergency,
                    p_main,
                    exit,
                    route,
                    stair_speed: speed,
                    stair_time: stair_time(floor, length_per_floor, speed),
                };
                let id = people.len();
                occupancy[node] += 1;
                events.schedule(delay, Event::ReactionEnd { person: id });
                people.push(Person::new(id as u32, floor, node, delay, decision));
            }
        }

        let empty = people.is_empty();
        Self {
            plan,
            seed,
            people,
            doors,
            connection_door,
            street_doors,
            servers,
            street_servers,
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

    /// Servidores: los primeros, uno por nodo global con el mismo índice;
    /// después, los de las puertas a la calle.
    pub fn servers(&self) -> &[Server] {
        &self.servers
    }

    /// Servidor de la calle de una salida, si existe.
    pub fn street_server(&self, exit: ExitKind) -> Option<usize> {
        self.street_servers[exit_slot(exit)]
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
            Event::ReactionEnd { person } => {
                // Todo se decidió en t = 0: queda lista para salir desde el centro.
                let start = self.people[person].start_node;
                let center = self.plan.nodes[self.split_node(start).1].center();
                self.ready(person, start, center);
            }
            Event::LegEnd { person } => self.leg_end(person),
            Event::NodeArrival { person, from, to } => {
                self.occupancy[from] -= 1;
                self.occupancy[to] += 1;
                // Entra por el punto de la conexión que acaba de cruzar.
                let connection = self.people[person].next_connection().expect("Conexión cruzada");
                let entry = self.plan.connections[self.split_connection(connection).1].point;
                self.people[person].next_step += 1;
                self.ready(person, to, entry);
            }
            Event::ServiceEnd { door } => self.service_end(door),
            Event::StreetArrival { person, exit } => {
                let floor = self.people[person].floor;
                if floor > 0 {
                    self.stairs[exit_slot(exit)].arrivals.push(self.time);
                }
                self.people[person].door_arrival = Some(self.time);
                let server = self.street_servers[exit_slot(exit)].expect("Escalera con puerta");
                self.join_queue(person, server, None, Point::default());
            }
        }
    }

    fn stair_of(&self, exit: ExitKind) -> usize {
        match exit {
            ExitKind::Main => self.plan.main_stair,
            ExitKind::Emergency => self.plan.emergency_stair,
        }
        .expect("Salida con escalera")
    }

    /// Velocidad $v(D)$ con la densidad actual del nodo global `node` (D8).
    fn node_speed(&self, node: usize) -> f64 {
        let area = self.plan.nodes[self.split_node(node).1].area();
        walking_speed(&self.plan.params, self.occupancy[node] as f64 / area)
    }

    /// La persona `id` queda lista para salir del nodo global `node` desde
    /// `from`: anda sin canal en línea recta hasta su próxima conexión (puerta
    /// o paso) o, en su rellano, hasta el centro. Si el tramo acaba en una
    /// puerta, entra en su cola al terminar de andar (`leg_end`).
    fn ready(&mut self, id: usize, node: usize, from: Point) {
        let local = self.split_node(node).1;
        let to = match self.people[id].next_connection() {
            Some(connection) => self.plan.connections[self.split_connection(connection).1].point,
            None => {
                debug_assert_eq!(local, self.stair_of(self.people[id].exit));
                self.plan.nodes[local].center()
            }
        };
        let now = self.time;
        let end = now + from.distance(to) / self.node_speed(node);
        self.people[id].location = Location::Walking { node, from, to, start: now, end };
        self.events.schedule(end, Event::LegEnd { person: id });
    }

    /// Fin de tramo sin canal: en el centro del rellano empieza a bajar; ante
    /// un paso lo cruza en `largo` / $v(D)$ (al momento si no tiene largo).
    fn leg_end(&mut self, id: usize) {
        let now = self.time;
        let Location::Walking { node, to: point, .. } = self.people[id].location else {
            unreachable!("Solo termina un tramo quien anda");
        };
        let (floor, local) = self.split_node(node);
        let Some(connection) = self.people[id].next_connection() else {
            // Centro del rellano: deja el nodo y empieza a bajar.
            self.occupancy[node] -= 1;
            let person = &mut self.people[id];
            let exit = person.exit;
            let end = now + person.stair_time;
            person.location = Location::Stairs { exit, floor, start: now, end };
            self.events.schedule(end, Event::StreetArrival { person: id, exit });
            return;
        };
        if self.connection_door[connection].is_some() {
            // Ante la puerta: se pone en la cola común, ya sin distancia que andar.
            self.join_queue(id, node, Some(node), point);
            return;
        }
        let link = &self.plan.connections[self.split_connection(connection).1];
        let to = floor * self.plan.nodes.len() + link.other(local);
        let length = link.length;
        let end = if length > 0.0 { now + length / self.node_speed(node) } else { now };
        self.people[id].location = Location::Walking { node, from: point, to: point, start: now, end };
        self.events.schedule(end, Event::NodeArrival { person: id, from: node, to });
    }

    /// Pone a la persona al final de la cola común del servidor y la atiende
    /// si su puerta de ruta está libre.
    fn join_queue(&mut self, id: usize, server: usize, node: Option<usize>, at: Point) {
        let person = &mut self.people[id];
        person.queued_at = self.time;
        person.location = Location::InQueue { server, node, at };
        self.servers[server].queue.push_back(id);
        self.dispatch(server);
        let server = &mut self.servers[server];
        server.stats.max_queue = server.stats.max_queue.max(server.queue.len());
    }

    /// Puerta por la que sale la persona `id` del servidor `server`.
    fn route_door(&self, id: usize, server: usize) -> usize {
        match self.servers[server].kind {
            ServerKind::Street(_) => self.servers[server].channels[0],
            ServerKind::Node(_) => {
                let connection = self.people[id].next_connection().expect("En cola con ruta");
                self.connection_door[connection].expect("Solo hace cola quien sale por una puerta")
            }
        }
    }

    /// Recorre la cola común en orden y atiende a cada persona cuya puerta de
    /// ruta esté libre; quien la tiene ocupada conserva su puesto.
    fn dispatch(&mut self, server: usize) {
        let mut index = 0;
        while index < self.servers[server].queue.len() {
            let id = self.servers[server].queue[index];
            let door = self.route_door(id, server);
            if self.doors[door].busy.is_some() {
                index += 1;
                continue;
            }
            self.servers[server].queue.remove(index);
            self.start_service(id, server, door);
        }
    }

    /// Inicio de servicio: ocupa el canal `door` durante $s$. La persona ya está
    /// en el punto de la puerta (el tramo anterior no ocupa canal), así que
    /// `walk` es 0.
    fn start_service(&mut self, id: usize, server: usize, door: usize) {
        let now = self.time;
        let Location::InQueue { node, at, .. } = self.people[id].location else {
            unreachable!("Solo se atiende a quien está en la cola");
        };
        let (to, speed) = match node {
            Some(node) => {
                let connection = self.people[id].next_connection().expect("En cola con ruta");
                (self.plan.connections[self.split_connection(connection).1].point, self.node_speed(node))
            }
            // En la calle no se anda: d = 0.
            None => (at, self.plan.params.velocidad_libre),
        };
        let walk = at.distance(to) / speed;
        let end = now + walk + self.doors[door].service;
        let wait = now - self.people[id].queued_at;
        let person = &mut self.people[id];
        person.queue_wait += wait;
        person.waits.push(QueueWait { door, start: now, wait });
        person.location = Location::InService { door, node, from: at, to, speed, start: now, end };
        let channel = &mut self.doors[door];
        channel.busy = Some(id);
        channel.stats.busy_time += end - now;
        channel.stats.first_start.get_or_insert(now);
        let stats = &mut self.servers[server].stats;
        stats.served += 1;
        stats.wait_sum += wait;
        stats.wait_max = stats.wait_max.max(wait);
        self.events.schedule(end, Event::ServiceEnd { door });
    }

    /// Fin de servicio: la persona ha cruzado la puerta, que queda libre.
    fn service_end(&mut self, door_id: usize) {
        let now = self.time;
        let door = &mut self.doors[door_id];
        let id = door.busy.take().expect("Puerta ocupada");
        door.stats.served += 1;
        door.stats.last_end = Some(now);
        match door.kind {
            DoorKind::Interior { connection } => {
                let Location::InService { node: Some(from), .. } = self.people[id].location else {
                    unreachable!("Servicio interior con nodo de origen");
                };
                let (floor, local) = self.split_node(from);
                let (_, local_connection) = self.split_connection(connection);
                let other = self.plan.connections[local_connection].other(local);
                let to = floor * self.plan.nodes.len() + other;
                self.events.schedule(now, Event::NodeArrival { person: id, from, to });
                // La puerta es canal de las dos salas: primero la que se deja.
                self.dispatch(from);
                self.dispatch(to);
            }
            DoorKind::Street(exit) => {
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
                let server = self.street_servers[exit_slot(exit)].expect("Calle con servidor");
                self.dispatch(server);
            }
        }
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
            "[edificio]\nplantas = {floors}\npersonas_por_planta = {people}\n\
             [parametros]\n{extra_params}\n{rooms}"
        );
        FloorPlan::from_toml(&text).unwrap()
    }

    /// Sala de 10 x 10 m unida por un paso sin largo a un rellano de 10 x 10 m:
    /// paso en (10, 5), 5 m desde el centro de la sala y 5 m hasta el del rellano.
    pub(crate) const ROOM_TO_STAIR: &str = r#"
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
tipo = "paso"
"#;

    /// Sala, pasillo y rellano de 10 x 10 m en fila: puerta de 0,6 m en (10, 5)
    /// y paso de 2 m de largo en (20, 5). Tramos: 5 + 10 + 2 (largo) + 5 m.
    const ROOM_CORRIDOR_STAIR: &str = r#"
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
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 20.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Pasillo"
tipo = "puerta"
ancho = 0.6
[[conexion]]
desde = "Pasillo"
hasta = "Escalera"
tipo = "paso"
largo = 2.0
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
        // Retardo casi nulo y los mismos 10 m para todos: llegan juntos a la puerta.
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
        assert!((door.stats.busy_time - 20.0 * s).abs() < 1e-9);
        assert!((door.stats.mean_flow().unwrap() - 1.0 / s).abs() < 1e-9);
        // Un único canal con su cola común: llegan casi a la vez y esperan 19.
        let street = &building.servers()[building.street_server(ExitKind::Main).unwrap()];
        assert_eq!(street.channels, vec![building.street_door(ExitKind::Main).unwrap()]);
        assert_eq!(street.stats.served, 20);
        assert_eq!(street.stats.max_queue, 19);
        assert_eq!(street.queue().len(), 0);
        // Por el paso nadie hace cola en la sala.
        assert_eq!(building.servers()[0].stats.served, 0);
    }

    /// Sala de 10 x 10 m entre los rellanos de las dos escaleras: puerta a la
    /// principal en (10, 5) y a la de emergencia en (0, 5), las dos a 5 m del
    /// centro (5, 5) y a 5 m del centro de su rellano ($R = 1$).
    const TWO_EXITS: &str = r#"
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
[[sala]]
nombre = "Emergencia"
tipo = "escalera_emergencia"
x = -10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "puerta"
[[conexion]]
desde = "Sala"
hasta = "Emergencia"
tipo = "puerta"
"#;

    /// Sala de 10 x 10 m con una sola puerta de 0,8 m en (10, 5) a su rellano.
    const ROOM_DOOR_STAIR: &str = r#"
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

    /// Personas por orden de fin de retardo (todas quedan listas en el centro).
    fn by_reaction(building: &Building) -> Vec<usize> {
        let mut order: Vec<usize> = (0..building.people().len()).collect();
        order.sort_by(|&a, &b| building.people()[a].reaction.total_cmp(&building.people()[b].reaction));
        order
    }

    /// Inicio y fin del primer servicio de cada persona (el de su sala).
    fn first_service(building: &Building, id: usize) -> f64 {
        building.people()[id].waits[0].start
    }

    #[test]
    fn common_queue_serves_the_first_whose_route_door_is_free_and_keeps_the_order() {
        // p_princ = 0,5 (a = 0, R = 1). Se busca, entre semillas fijas, una en que
        // por orden de retardo las salidas sean principal x3 y emergencia.
        let params = "retardo_media = 0.001\nlogistica_a = 0.0";
        let pattern = [ExitKind::Main, ExitKind::Main, ExitKind::Main, ExitKind::Emergency];
        let (seed, order) = (0..200)
            .find_map(|seed| {
                let building = Building::new(plan(params, 4, 1, TWO_EXITS), seed);
                let order = by_reaction(&building);
                let exits: Vec<_> = order.iter().map(|&id| building.people()[id].exit).collect();
                (exits == pattern).then_some((seed, order))
            })
            .expect("Alguna semilla da ese orden");
        let [first, second, third, last] = [order[0], order[1], order[2], order[3]];
        let mut building = Building::new(plan(params, 4, 1, TWO_EXITS), seed);
        let main_door = building.connection_door[0].unwrap();
        let emergency_door = building.connection_door[1].unwrap();
        assert_eq!(building.servers()[0].channels, vec![main_door, emergency_door]);

        // Con todos listos: el primero ocupa la principal; los dos siguientes
        // esperan su puerta ocupada y el último, cuya puerta está libre, pasa
        // delante. La cabeza de la cola sigue siendo el segundo.
        // Primero andan 5 m hasta la puerta, sin ocupar canal; se ponen en la cola
        // al llegar a ella.
        let walk = 5.0 / 1.2;
        let ready = building.people()[last].reaction + walk;
        building.advance_to(ready + 0.01);
        assert_eq!(building.doors()[main_door].busy, Some(first));
        assert_eq!(building.doors()[emergency_door].busy, Some(last));
        assert_eq!(building.servers()[0].queue().collect::<Vec<_>>(), vec![second, third]);
        assert!(matches!(building.people()[second].location, Location::InQueue { server: 0, node: Some(0), .. }));
        assert!(matches!(building.people()[last].location, Location::InService { door, .. } if door == emergency_door));

        building.run_to_end();
        let start = |id| first_service(&building, id);
        assert!(start(last) < start(second));
        // Al liberarse la principal entra el segundo (no el tercero), y luego el tercero.
        let s = 1.0 / (1.03 * 0.8);
        let end_first = start(first) + s;
        assert!((start(first) - (building.people()[first].reaction + walk)).abs() < 1e-9);
        assert!((start(second) - end_first).abs() < 1e-9);
        assert!((start(third) - (start(second) + s)).abs() < 1e-9);
        // El último no esperó nada; el segundo esperó desde que llegó a la puerta
        // hasta que acabó el primero (la caminata no cuenta como espera).
        assert_eq!(building.people()[last].waits[0].wait, 0.0);
        let arrived = building.people()[second].reaction + walk;
        assert!((building.people()[second].waits[0].wait - (end_first - arrived)).abs() < 1e-9);
        assert_eq!(building.servers()[0].stats.max_queue, 2);
    }

    #[test]
    fn walking_to_the_door_is_apart_and_the_channel_is_only_busy_while_crossing() {
        let mut building = Building::new(plan("retardo_media = 0.001", 3, 1, ROOM_DOOR_STAIR), 4);
        let order = by_reaction(&building);
        let door = building.connection_door[0].unwrap();
        // Caminata: 5 m a 1,2 m/s (D = 0,03), sin canal. Servicio: solo el cruce.
        let walk = 5.0 / 1.2;
        let service = 1.0 / (1.03 * 0.8);
        let reaction = building.people()[order[0]].reaction;
        let start = reaction + walk;
        let end = start + service;

        // A mitad de la caminata anda hacia la puerta y no ocupa ningún canal.
        building.advance_to(reaction + walk / 2.0);
        assert_eq!(building.doors()[door].busy, None);
        let location = building.people()[order[0]].location;
        let Location::Walking { from, to, .. } = location else {
            panic!("Andando: {location:?}");
        };
        assert_eq!((from, to), (Point::new(5.0, 5.0), Point::new(10.0, 5.0)));
        assert_eq!(location.point_at(reaction + walk / 2.0), Some(Point::new(7.5, 5.0)));

        // Justo antes del fin, el primero sigue ocupando el canal, ya en la
        // puerta (está cruzándola), y el segundo espera en la cola.
        building.advance_to(end - 1e-6);
        assert_eq!(building.doors()[door].busy, Some(order[0]));
        let location = building.people()[order[0]].location;
        let Location::InService { from, to, start: s0, end: e0, .. } = location else {
            panic!("En servicio: {location:?}");
        };
        assert_eq!((from, to), (Point::new(10.0, 5.0), Point::new(10.0, 5.0)));
        assert!((s0 - start).abs() < 1e-9 && (e0 - end).abs() < 1e-9);
        assert!(matches!(building.people()[order[1]].location, Location::InQueue { .. }));

        building.run_to_end();
        // Cada uno empieza exactamente cuando acaba el anterior.
        for pair in order.windows(2) {
            let (a, b) = (first_service(&building, pair[0]), first_service(&building, pair[1]));
            assert!((b - (a + service)).abs() < 1e-9, "{a} {b}");
        }
        let stats = &building.doors()[door].stats;
        assert_eq!(stats.served, 3);
        assert!((stats.busy_time - 3.0 * service).abs() < 1e-9);
        assert!((stats.mean_flow().unwrap() - 1.0 / service).abs() < 1e-9);
        let room = &building.servers()[0].stats;
        assert_eq!((room.served, room.max_queue), (3, 2));
        assert!((room.wait_max - (2.0 * service - (building.people()[order[2]].reaction - reaction))).abs() < 1e-9);
    }

    #[test]
    fn a_room_never_has_more_people_in_service_than_doors() {
        let mut building = Building::new(plan("retardo_media = 5.0\nlogistica_a = 0.0", 20, 1, TWO_EXITS), 8);
        let channels = building.servers()[0].channels.len();
        assert_eq!(channels, 2);
        let mut most = 0;
        let mut time = 0.0;
        while !building.is_finished() {
            time += 0.05;
            building.advance_to(time);
            let in_service = building
                .people()
                .iter()
                .filter(|p| matches!(p.location, Location::InService { node: Some(0), .. }))
                .count();
            assert!(in_service <= channels, "{in_service} en servicio en t = {time}");
            most = most.max(in_service);
            // Nadie espera con su puerta libre.
            for id in building.servers()[0].queue() {
                assert!(building.doors()[building.route_door(id, 0)].busy.is_some());
            }
        }
        // Los dos canales llegan a atender a la vez.
        assert_eq!(most, 2);
        let served: usize = building.servers()[0].channels.iter().map(|&d| building.doors()[d].stats.served).sum();
        assert_eq!(served, 20);
    }

    #[test]
    fn leaving_through_a_passage_needs_no_channel_nor_queue() {
        // Paso con 2 m de largo: 5 m hasta el paso + 2 m de largo + 5 m hasta el
        // centro del rellano, todos a la vez y sin esperar.
        let rooms = ROOM_TO_STAIR.replace("tipo = \"paso\"", "tipo = \"paso\"\nlargo = 2.0");
        let mut building = Building::new(plan("retardo_media = 0.001\nancho_principal = 100.0", 5, 1, &rooms), 6);
        assert!(building.servers()[0].channels.is_empty());
        building.run_to_end();
        for person in building.people() {
            let arrival = person.door_arrival.unwrap() - person.reaction;
            assert!((arrival - 12.0 / 1.2).abs() < 1e-9, "{arrival}");
            // Su única espera es la de la calle.
            assert_eq!(person.waits.len(), 1);
            assert_eq!(person.waits[0].door, building.street_door(ExitKind::Main).unwrap());
        }
        let room = &building.servers()[0].stats;
        assert_eq!((room.served, room.max_queue), (0, 0));
    }

    #[test]
    fn same_seed_gives_the_same_replica_and_stats() {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let run = |seed| {
            let mut building = Building::new(plan.clone(), seed);
            building.run_to_end();
            let people: Vec<_> = building
                .people()
                .iter()
                .map(|p| (p.evacuated_at, p.queue_wait, p.waits.clone()))
                .collect();
            let doors: Vec<_> = building.doors().iter().map(|d| (d.stats.served, d.stats.busy_time)).collect();
            let rooms: Vec<_> = building
                .servers()
                .iter()
                .map(|s| (s.stats.served, s.stats.max_queue, s.stats.wait_sum))
                .collect();
            (people, doors, rooms, building.t95(), building.t100())
        };
        let first = run(2026);
        assert_eq!(run(2026), first);
        assert_ne!(run(2027).4, first.4);
    }

    #[test]
    fn example_runs_to_100_percent_with_empty_queues_and_free_doors() {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let mut building = Building::new(plan, 2026);
        building.run_to_end();
        assert!(building.is_finished());
        assert_eq!(building.evacuated(), 150);
        let last = building.people().iter().filter_map(|p| p.evacuated_at).fold(0.0, f64::max);
        assert_eq!(building.t100(), Some(last));
        assert!(building.servers().iter().all(|s| s.queue().len() == 0));
        assert!(building.doors().iter().all(|d| d.busy.is_none()));
        // Cada servicio de sala acaba en una puerta: los atendidos coinciden.
        let started: usize = building.servers().iter().map(|s| s.stats.served).sum();
        let finished: usize = building.doors().iter().map(|d| d.stats.served).sum();
        assert_eq!(started, finished);
        let street: usize = [ExitKind::Main, ExitKind::Emergency]
            .iter()
            .filter_map(|&exit| building.street_door(exit))
            .map(|door| building.doors()[door].stats.served)
            .sum();
        assert_eq!(street, 150);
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
    fn a_lone_walker_takes_the_sum_of_legs_over_free_speed_plus_door_times() {
        let mut building = Building::new(plan("", 1, 1, ROOM_CORRIDOR_STAIR), 5);
        let route = building.people()[0].route.clone();
        let legs = building.plan().path_legs(0, &route);
        let length: f64 = legs.iter().map(|leg| leg.length()).sum();
        assert_eq!(length, 5.0 + 10.0 + 2.0 + 5.0);
        assert_eq!(building.people()[0].d_main, Some(length));
        building.run_to_end();
        let person = &building.people()[0];
        let (s_door, s_street) = (1.0 / (1.03 * 0.6), 1.0 / (1.03 * 0.8));
        let expected = person.reaction + length / 1.2 + s_door + s_street;
        assert!((person.evacuated_at.unwrap() - expected).abs() < 1e-9);
        // Llega a la puerta de la calle tras los tramos y la puerta interior.
        let arrival = person.reaction + length / 1.2 + s_door;
        assert!((person.door_arrival.unwrap() - arrival).abs() < 1e-9);
    }

    #[test]
    fn walkers_carry_their_points_inside_the_room() {
        let mut building = Building::new(plan("", 1, 1, ROOM_CORRIDOR_STAIR), 5);
        let reaction = building.people()[0].reaction;
        building.advance_to(reaction + 1.0);
        // Sola en la sala: anda del centro a la puerta sin canal.
        let Location::Walking { node, from, to, start, end } = building.people()[0].location else {
            panic!("Debe estar andando hacia la puerta");
        };
        assert_eq!(node, 0);
        assert_eq!((from, to), (Point::new(5.0, 5.0), Point::new(10.0, 5.0)));
        assert!((start - reaction).abs() < 1e-12 && (end - (reaction + 5.0 / 1.2)).abs() < 1e-9);
        // Ante la puerta, su servicio dura solo el cruce.
        building.advance_to(end + 0.1);
        let Location::InService { node, from, to, start, end, .. } = building.people()[0].location else {
            panic!("Debe estar en servicio");
        };
        assert_eq!(node, Some(0));
        assert_eq!((from, to), (Point::new(10.0, 5.0), Point::new(10.0, 5.0)));
        assert!((start - (reaction + 5.0 / 1.2)).abs() < 1e-9);
        assert!((end - (start + 1.0 / (1.03 * 0.6))).abs() < 1e-9);
        // Tras la puerta anda sin canal por el pasillo hasta el paso.
        building.advance_to(reaction + 5.0 / 1.2 + 1.0 / (1.03 * 0.6) + 1.0);
        let Location::Walking { node, from, to, .. } = building.people()[0].location else {
            panic!("Debe estar andando por el pasillo");
        };
        assert_eq!(node, 1);
        assert_eq!((from, to), (Point::new(10.0, 5.0), Point::new(20.0, 5.0)));
        assert_eq!(building.people()[0].next_step, 1);
    }

    #[test]
    fn crowded_room_slows_its_leg_down() {
        // Sala de 2 x 5 m (10 m²), 1 m del centro al paso, y rellano grande.
        let rooms = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 2.0
fondo = 5.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 2.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "paso"
"#;
        let landing = Point::new(2.0, 2.5).distance(Point::new(7.0, 5.0));
        let first_leg = |people: usize| {
            let mut building = Building::new(plan("retardo_media = 0.001", people, 1, rooms), 9);
            building.run_to_end();
            let first = building
                .people()
                .iter()
                .min_by(|a, b| a.reaction.total_cmp(&b.reaction))
                .unwrap();
            first.door_arrival.unwrap() - first.reaction - landing / 1.2
        };
        // Sola: 1 m a 1,2 m/s. Con 100 personas en 10 m², D = 10 > 0,54: 0,1 m/s.
        assert!((first_leg(1) - 1.0 / 1.2).abs() < 1e-9);
        assert!((first_leg(100) - 1.0 / 0.1).abs() < 1e-9);
    }

    #[test]
    fn stair_time_is_floors_times_length_over_truncated_speed() {
        assert!((stair_time(3, 3.5, 0.5) - 21.0).abs() < 1e-12);
        let params = Parameters::default();
        let mut rng = StdRng::seed_from_u64(11);
        let speeds: Vec<f64> = (0..50_000).map(|_| sample_stair_speed(&params, &mut rng)).collect();
        assert!(speeds.iter().all(|v| (0.07..=1.7).contains(v)));
        // Normal(0,51; 0,18) truncada: media armónica 0,44 m/s (D9) y aritmética 0,51.
        let n = speeds.len() as f64;
        let harmonic = n / speeds.iter().map(|v| 1.0 / v).sum::<f64>();
        let mean = speeds.iter().sum::<f64>() / n;
        assert!((harmonic - 0.44).abs() < 0.02, "media armónica {harmonic}");
        assert!((mean - 0.51).abs() < 0.02, "media aritmética {mean}");

        // Perfil español por defecto: ℓ ≈ 9,75 m por planta.
        let length = 20.0 * (3.5f64 / 20.0).hypot(0.28) + std::f64::consts::PI;
        let mut building = Building::new(plan("", 10, 3, ROOM_TO_STAIR), 13);
        assert!((building.plan().stair_length_per_floor() - length).abs() < 1e-12);
        building.run_to_end();
        for person in building.people() {
            let (v, t) = (person.stair_speed, person.stair_time);
            assert!((0.07..=1.7).contains(&v));
            if person.floor == 0 {
                assert_eq!(t, 0.0);
            } else {
                assert!((t - person.floor as f64 * length / v).abs() < 1e-12);
            }
        }
        assert_eq!(building.stairs()[0].arrivals.len(), 20);
    }

    #[test]
    fn people_route_around_a_meeting_room_that_used_to_be_a_free_shortcut() {
        // Con puertas de 0 m, la sala de reuniones (dos puertas, a A y a B)
        // unía A y B gratis y ganaba al paso de 1 m. Ahora cruzarla cuesta 10 m.
        let rooms = r#"
[[sala]]
nombre = "Despacho"
tipo = "habitacion"
x = 0.0
y = -4.0
ancho = 4.0
fondo = 4.0
[[sala]]
nombre = "A"
tipo = "pasillo"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 4.0
[[sala]]
nombre = "B"
tipo = "pasillo"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 4.0
[[sala]]
nombre = "Reuniones"
tipo = "pasillo"
x = 0.0
y = 4.0
ancho = 20.0
fondo = 6.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 20.0
y = 0.0
ancho = 4.0
fondo = 4.0
[[conexion]]
desde = "Despacho"
hasta = "A"
tipo = "puerta"
[[conexion]]
desde = "A"
hasta = "B"
tipo = "paso"
largo = 1.0
[[conexion]]
desde = "Reuniones"
hasta = "A"
tipo = "puerta"
[[conexion]]
desde = "Reuniones"
hasta = "B"
tipo = "puerta"
[[conexion]]
desde = "B"
hasta = "Escalera"
tipo = "puerta"
"#;
        let mut building = Building::new(plan("", 4, 2, rooms), 17);
        building.run_to_end();
        let expected = 2.0 + 68f64.sqrt() + 1.0 + 10.0 + 2.0;
        for person in building.people() {
            assert!((person.d_main.unwrap() - expected).abs() < 1e-12);
            let offset = person.floor * 5;
            assert_eq!(person.route, vec![offset, offset + 1, offset + 4]);
        }
        // Las puertas de la sala de reuniones no atienden a nadie.
        for door in building.doors() {
            if let DoorKind::Interior { connection } = door.kind
                && matches!(connection % 5, 2 | 3)
            {
                assert_eq!(door.stats.served, 0);
            }
        }
    }

    #[test]
    fn every_person_has_exit_route_and_p_main_at_time_zero() {
        // Edificio de ejemplo sin procesar ningún suceso: todo se decide en t = 0.
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let building = Building::new(plan, 2026);
        assert_eq!(building.time, 0.0);
        assert_eq!(building.evacuated(), 0);
        let plan = building.plan();
        let (n, m) = (plan.nodes.len(), plan.connections.len());
        for person in building.people() {
            assert!(matches!(person.location, Location::Reacting { node } if node == person.start_node));
            let (floor, local) = building.split_node(person.start_node);
            let (d_main, d_emergency) = (person.d_main.unwrap(), person.d_emergency.unwrap());
            let p = main_exit_probability(&plan.params, d_main, d_emergency);
            assert_eq!(person.p_main, p);
            // La ruta sale de su habitación y acaba en la escalera de la salida elegida.
            let stair = match person.exit {
                ExitKind::Main => plan.main_stair,
                ExitKind::Emergency => plan.emergency_stair,
            }
            .unwrap();
            assert!(!person.route.is_empty());
            let mut node = local;
            for &connection in &person.route {
                assert_eq!(connection / m, floor);
                node = plan.connections[connection % m].other(node);
            }
            assert_eq!(node, stair);
            assert!(node < n);
            assert!((0.07..=1.7).contains(&person.stair_speed));
            let expected = stair_time(floor, plan.stair_length_per_floor(), person.stair_speed);
            assert_eq!(person.stair_time, expected);
        }
        // Una sola escalera accesible: sin sorteo, p_princ = 1 y salida principal.
        let single = Building::new(super::tests::plan("", 5, 2, ROOM_TO_STAIR), 3);
        for person in single.people() {
            assert_eq!((person.exit, person.p_main), (ExitKind::Main, 1.0));
            assert_eq!(person.d_emergency, None);
            assert_eq!(person.route.len(), 1);
        }
    }

    #[test]
    fn deciding_at_time_zero_keeps_the_draw_order_reproducible() {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let decisions = |building: &Building| -> Vec<_> {
            building
                .people()
                .iter()
                .map(|p| (p.start_node, p.reaction, p.exit, p.route.clone(), p.stair_speed))
                .collect()
        };
        let before = Building::new(plan.clone(), 99);
        let mut after = Building::new(plan, 99);
        after.run_to_end();
        // Recorrer la réplica no cambia lo decidido en t = 0.
        assert_eq!(decisions(&before), decisions(&after));
    }

    #[test]
    fn fixed_main_probability_sends_everyone_to_the_main_exit() {
        let sample = |extra: &str| Building::new(plan(extra, 40, 2, TWO_EXITS), 5);
        let fixed = sample("probabilidad_principal = 1.0");
        assert!(fixed.people().iter().all(|p| p.exit == ExitKind::Main && p.p_main == 1.0));
        let none = sample("probabilidad_principal = 0.0");
        assert!(none.people().iter().all(|p| p.exit == ExitKind::Emergency && p.p_main == 0.0));
        // Sin fijar, la logística reparte entre las dos salidas.
        let logistic = sample("");
        assert!(logistic.people().iter().any(|p| p.exit == ExitKind::Emergency));
        assert!(logistic.people().iter().all(|p| p.p_main > 0.0 && p.p_main < 1.0));
    }

    #[test]
    fn fixed_crossing_time_replaces_the_door_service_time() {
        let building = Building::new(plan("tiempo_cruce = 0.93", 5, 1, TWO_EXITS), 5);
        assert!(!building.doors().is_empty());
        assert!(building.doors().iter().all(|door| door.service == 0.93));
        assert!(building.street_door(ExitKind::Main).is_some());
        // Sin fijar: 1/(flujo·W).
        let normal = Building::new(plan("", 5, 1, TWO_EXITS), 5);
        assert!(normal.doors().iter().all(|door| (door.service - 1.0 / (1.03 * door.width)).abs() < 1e-12));
    }

    #[test]
    fn per_floor_population_creates_that_many_people_on_each_floor() {
        let text = format!(
            "[edificio]\nplantas = 3\npersonas_por_planta = [4, 0, 2]\n{}",
            "[[sala]]\nnombre = \"Sala\"\ntipo = \"habitacion\"\nx = 0.0\ny = 0.0\nancho = 10.0\nfondo = 10.0\n\
             [[sala]]\nnombre = \"E\"\ntipo = \"escalera_principal\"\nx = 10.0\ny = 0.0\nancho = 10.0\nfondo = 10.0\n\
             [[conexion]]\ndesde = \"Sala\"\nhasta = \"E\"\ntipo = \"paso\"\n"
        );
        let plan = FloorPlan::from_toml(&text).unwrap();
        assert_eq!(plan.population(), 6);
        let mut building = Building::new(plan, 4);
        let count = |floor| building.people().iter().filter(|p| p.floor == floor).count();
        assert_eq!((count(0), count(1), count(2)), (4, 0, 2));
        building.run_to_end();
        // T95 usa el total: persona ceil(0,95 · 6) = 6.
        assert_eq!(building.t95(), building.t100());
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
