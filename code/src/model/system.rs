//! # Grafo y ejecución de la evacuación
//!
//! ## Construcción y pesos
//!
//! `Building::new` valida los tiempos de recorrido, los extremos de las puertas
//! y que todas las salas tengan acceso al exterior. Construye la lista de puertas
//! incidentes en cada sala. `destination` resuelve qué hay al otro lado de una
//! puerta desde la sala actual. `calculate_door_costs` aplica Dijkstra en sentido
//! inverso desde cada puerta y guarda el menor peso por sala de origen. Cada paso
//! suma el tiempo de recorrido de la sala y un segundo fijo de cruce. Ese segundo
//! permite distinguir los pasos incluso con salas de longitud cero. Los pesos se
//! reutilizan durante toda la réplica y la duración efectiva del paso se sortea
//! con Hawkes.
//!
//! ## Preparación de una réplica
//!
//! `load_persons` reinicia reloj, colas, servicios e historial de puertas.
//! Distribuye a los ocupantes entre las salas y usa `choose_exit` para asignarles
//! una salida fija. Esa función toma la puerta accesible de menor peso de cada
//! tipo. Cuando hay dos candidatas, `main_exit_probability` pondera la razón
//! entre el peso de emergencia y el principal, con una probabilidad del 70 %
//! para la principal si coinciden. Para cada persona, tres Bernoulli determinan
//! el número de acciones X y el retardo de 103 + 58 X segundos. Los finales de
//! reacción se ordenan para incorporar a cada persona cuando le corresponde.
//!
//! ## Sucesos y encaminamiento
//!
//! `update` procesa en orden los finales de reacción, las llegadas a puertas y
//! los cruces que ocurren hasta el instante solicitado. Al terminar el recorrido
//! de una sala, sortea el tiempo de paso en la puerta. Tras cruzarla, la persona
//! se incorpora a la sala siguiente o queda evacuada con su tiempo exacto.
//!
//! `start_services` recorre las colas en orden de llegada. Para cada ocupante
//! elige la puerta libre que deja el menor peso restante de las que reducen el
//! coste hacia su salida asignada. El descenso de peso evita los ciclos. Si una
//! persona queda bloqueada, sigue esperando y se examina a quienes vienen detrás
//! para aprovechar otras puertas libres. Cada puerta tiene una sola plaza
//! compartida entre sus extremos, reservada desde que comienza el recorrido.
//!
//! `get_persons`, `rooms` y `doors` exponen consultas del estado y la topología
//! para capturar fotogramas, dibujar el grafo y calcular el resumen. Las pruebas
//! cubren los pesos, el sorteo según la distancia, las plazas en paralelo y el
//! respeto de la salida asignada cuando otra está libre.

use super::entitys::{Location, Person};
use super::resources::{Door, DoorKind, Room};
use rand::RngExt;
use std::collections::{HashMap, VecDeque};

/// Servicio de una persona reservado en una puerta.
#[derive(Clone, Copy)]
struct Service {
    /// Persona que ocupa la plaza.
    person_id: u32,
    /// Sala que recibirá a la persona, o exterior si no hay destino interior.
    destination: Option<usize>,
    /// Hora del siguiente suceso del servicio, en segundos desde la alarma.
    time: f64,
    /// Indica que el próximo suceso es la llegada a la puerta tras recorrer la sala.
    crossing_room: bool,
}

/// Edificio y estado mutable de una réplica.
pub struct Building {
    /// Salas, identificadas por su posición en el vector.
    rooms: Vec<Room>,
    /// Nodos de puerta, identificados por su posición en el vector.
    doors: Vec<Door>,
    /// Lista de puertas incidentes para cada sala.
    room_doors: Vec<Vec<usize>>,
    /// Cola de personas listas para caminar, por sala y orden de llegada.
    room_queues: Vec<VecDeque<u32>>,
    /// Servicio activo de cada puerta, si está ocupada.
    services: Vec<Option<Service>>,
    /// Ocupantes de la réplica, indexados por identificador.
    people_by_id: HashMap<u32, Person>,
    /// Pesos estáticos indexados por puerta objetivo y sala de origen.
    door_costs: Vec<Vec<f64>>,
    /// Finales de reacción pendientes, ordenados por instante e identificador.
    reactions: VecDeque<(u64, u32)>,
    /// Reloj en segundos, con fracciones para los sucesos entre fotogramas.
    time: f64,
}

impl Building {
    pub fn new(rooms: Vec<Room>, doors: Vec<Door>) -> Result<Self, String> {
        if rooms.is_empty()
            || rooms.iter().any(|room| {
                let duration = room.traversal_time();
                !duration.is_finite() || duration < 0.0
            })
        {
            return Err(
                "Se necesitan salas con tiempos de recorrido finitos y no negativos".into(),
            );
        }

        let mut room_doors = vec![Vec::new(); rooms.len()];
        for (id, door) in doors.iter().enumerate() {
            if door.room >= rooms.len() {
                return Err(format!("Sala de origen inválida en la puerta {id}"));
            }
            room_doors[door.room].push(id);
            match (door.kind, door.other_room) {
                (DoorKind::Interior, Some(other)) if other < rooms.len() && other != door.room => {
                    room_doors[other].push(id);
                }
                (DoorKind::MainExit | DoorKind::EmergencyExit, None) => {}
                _ => return Err(format!("Destino inválido en la puerta {id}")),
            }
        }

        let mut building = Self {
            room_queues: vec![VecDeque::new(); rooms.len()],
            services: vec![None; doors.len()],
            rooms,
            doors,
            room_doors,
            people_by_id: HashMap::new(),
            door_costs: Vec::new(),
            reactions: VecDeque::new(),
            time: 0.0,
        };
        building.door_costs = (0..building.doors.len())
            .map(|door| building.calculate_door_costs(door))
            .collect();
        if (0..building.rooms.len()).any(|room| {
            !building.doors.iter().enumerate().any(|(id, door)| {
                door.other_room.is_none() && building.door_costs[id][room].is_finite()
            })
        }) {
            return Err("Todas las salas deben tener un camino al exterior".into());
        }
        Ok(building)
    }

    fn destination(&self, door_id: usize, room_id: usize) -> Option<usize> {
        let door = &self.doors[door_id];
        if door.room == room_id {
            door.other_room
        } else {
            Some(door.room)
        }
    }

    /// Dijkstra inverso desde una puerta, con tiempo de recorrido y un segundo
    /// de coste fijo por cruce. Ese coste mantiene el descenso incluso en salas de longitud cero.
    fn calculate_door_costs(&self, door_id: usize) -> Vec<f64> {
        let mut costs = vec![f64::INFINITY; self.rooms.len()];
        let mut visited = vec![false; self.rooms.len()];
        let door = &self.doors[door_id];
        costs[door.room] = self.rooms[door.room].traversal_time() + 1.0;
        if let Some(other) = door.other_room {
            costs[other] = self.rooms[other].traversal_time() + 1.0;
        }

        while let Some(room) = (0..costs.len())
            .filter(|&room| !visited[room] && costs[room].is_finite())
            .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
        {
            visited[room] = true;
            for &door in &self.room_doors[room] {
                if let Some(neighbor) = self.destination(door, room) {
                    let cost = costs[room] + self.rooms[neighbor].traversal_time() + 1.0;
                    costs[neighbor] = costs[neighbor].min(cost);
                }
            }
        }
        costs
    }

    pub fn load_persons(&mut self, person_count: u32) {
        self.people_by_id.clear();
        self.time = 0.0;
        self.services.fill(None);
        for queue in &mut self.room_queues {
            queue.clear();
        }
        for door in &mut self.doors {
            door.reset();
        }

        let mut rng = rand::rng();
        let mut reactions = Vec::new();
        for person_id in 0..person_count {
            let room = rng.random_range(0..self.rooms.len());
            let exit = self.choose_exit(room, &mut rng);
            let actions = [0.46, 0.16, 0.06]
                .into_iter()
                .filter(|&probability| rng.random_bool(probability))
                .count() as u64;
            let reaction_delay = 103 + 58 * actions;
            reactions.push((reaction_delay, person_id));
            self.people_by_id.insert(
                person_id,
                Person::new(person_id, room, exit, reaction_delay),
            );
        }
        reactions.sort_unstable();
        self.reactions = reactions.into();
    }

    /// Sortea el tipo de salida y fija la puerta más cercana de ese tipo.
    fn choose_exit(&self, room: usize, rng: &mut impl RngExt) -> usize {
        let nearest = |kind| {
            self.doors
                .iter()
                .enumerate()
                .filter(|(id, door)| door.kind == kind && self.door_costs[*id][room].is_finite())
                .map(|(id, _)| (id, self.door_costs[id][room]))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        match (
            nearest(DoorKind::MainExit),
            nearest(DoorKind::EmergencyExit),
        ) {
            (Some((main, main_cost)), Some((emergency, emergency_cost))) => {
                if rng.random_bool(main_exit_probability(main_cost, emergency_cost)) {
                    main
                } else {
                    emergency
                }
            }
            (Some((exit, _)), None) | (None, Some((exit, _))) => exit,
            (None, None) => unreachable!("El constructor valida el acceso al exterior"),
        }
    }

    pub fn get_persons(&self) -> Vec<&Person> {
        self.people_by_id.values().collect()
    }

    pub fn rooms(&self) -> &[Room] {
        &self.rooms
    }

    pub fn doors(&self) -> &[Door] {
        &self.doors
    }

    pub fn update(&mut self, simulation_time: u64) {
        while let Some(time) = self
            .services
            .iter()
            .flatten()
            .map(|service| service.time)
            .chain(self.reactions.front().map(|&(time, _)| time as f64))
            .min_by(f64::total_cmp)
            .filter(|&time| time <= simulation_time as f64)
        {
            self.time = time;
            while let Some(&(reaction_time, id)) = self.reactions.front() {
                if reaction_time as f64 != time {
                    break;
                }
                self.reactions.pop_front();
                if let Location::Room(room) = self.people_by_id[&id].location() {
                    self.room_queues[room].push_back(id);
                }
            }
            for (door_id, slot) in self.services.iter_mut().enumerate() {
                let Some(service) = slot.filter(|service| service.time == time) else {
                    continue;
                };
                let person = self.people_by_id.get_mut(&service.person_id).unwrap();
                if service.crossing_room {
                    person.set_door(door_id);
                    *slot = Some(Service {
                        time: self.doors[door_id].next_departure(time),
                        crossing_room: false,
                        ..service
                    });
                } else {
                    self.doors[door_id].record_departure(time);
                    *slot = None;
                    if let Some(room) = service.destination {
                        person.set_room(room);
                        self.room_queues[room].push_back(service.person_id);
                    } else {
                        person.evacuate(time);
                    }
                }
            }
            self.start_services();
        }
        self.time = simulation_time as f64;
    }

    fn start_services(&mut self) {
        for room in 0..self.rooms.len() {
            let mut waiting = VecDeque::new();
            while let Some(person_id) = self.room_queues[room].pop_front() {
                let exit = self.people_by_id[&person_id].exit();
                let costs = &self.door_costs[exit];
                let next_door = self.room_doors[room]
                    .iter()
                    .copied()
                    .filter(|&door| self.services[door].is_none())
                    .filter_map(|door| {
                        let destination = self.destination(door, room);
                        let cost = match destination {
                            Some(next) if costs[next] < costs[room] => costs[next],
                            None if door == exit => 0.0,
                            _ => return None,
                        };
                        Some((door, destination, cost))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                let Some((door, destination, _)) = next_door else {
                    waiting.push_back(person_id);
                    continue;
                };
                self.services[door] = Some(Service {
                    person_id,
                    destination,
                    time: self.time + self.rooms[room].traversal_time(),
                    crossing_room: true,
                });
            }
            self.room_queues[room] = waiting;
        }
    }
}

/// Pondera el 70 % de referencia por la razón entre los costes de emergencia y principal.
fn main_exit_probability(main_cost: f64, emergency_cost: f64) -> f64 {
    let ratio = emergency_cost / main_cost;
    1.0 / (1.0 + (0.3 / 0.7) / ratio)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::resources::RoomKind;

    #[test]
    fn probability_favors_the_shorter_route_and_keeps_equal_cost_baseline() {
        assert!((main_exit_probability(10.0, 10.0) - 0.7).abs() < 1e-12);
        assert!(main_exit_probability(5.0, 10.0) > 0.7);
        assert!(main_exit_probability(10.0, 5.0) < 0.7);
    }

    #[test]
    fn waits_for_assigned_exit_when_the_other_exit_is_free() {
        let mut building = Building::new(
            vec![Room::new(RoomKind::Room, 12.0)],
            vec![
                Door::new(DoorKind::MainExit, 0, None),
                Door::new(DoorKind::EmergencyExit, 0, None),
            ],
        )
        .unwrap();

        for person in 0..2 {
            building
                .people_by_id
                .insert(person, Person::new(person, 0, 0, 103));
            building.reactions.push_back((103, person));
        }
        building.update(103);
        assert!(building.services[0].is_some());
        assert!(building.services[1].is_none());
        assert_eq!(building.room_queues[0].front(), Some(&1));
    }

    #[test]
    fn dijkstra_and_greedy_use_the_selected_exit_and_parallel_doors() {
        let mut building = Building::new(
            vec![
                Room::new(RoomKind::Room, 12.0),
                Room::new(RoomKind::Room, 12.0),
                Room::new(RoomKind::Stairs, 44.0),
            ],
            vec![
                Door::new(DoorKind::Interior, 0, Some(1)),
                Door::new(DoorKind::Interior, 0, Some(2)),
                Door::new(DoorKind::MainExit, 1, None),
                Door::new(DoorKind::EmergencyExit, 2, None),
            ],
        )
        .unwrap();
        assert_eq!(building.door_costs[2][0], 22.0);
        assert_eq!(building.door_costs[3][0], 112.0);

        for (person, exit) in [(0, 2), (1, 3)] {
            building
                .people_by_id
                .insert(person, Person::new(person, 0, exit, 103));
            building.reactions.push_back((103, person));
        }
        building.update(102);
        assert!(building.services.iter().all(Option::is_none));
        building.update(103);
        assert_eq!(building.services[0].unwrap().person_id, 0);
        assert_eq!(building.services[1].unwrap().person_id, 1);
        assert!(
            building
                .people_by_id
                .values()
                .all(|person| person.location() == Location::Room(0))
        );
        building.update(10_000);
        assert!(
            building
                .people_by_id
                .values()
                .all(|person| person.evacuated_at().is_some())
        );
        let result = crate::result::SimulationResult::from_building(&building).unwrap();
        assert_eq!(result.exits[0].evacuated, 1);
        assert_eq!(result.exits[1].evacuated, 1);
    }
}
