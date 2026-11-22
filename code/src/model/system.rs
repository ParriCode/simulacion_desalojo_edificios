use super::entitys::{Location, Person};
use super::resources::Door;
use rand::Rng;
use rand::RngExt;
use rand::distr::slice::Choose;
use serde::Serialize;
use serde_toml;
use std::any::type_name;
use std::arch::x86_64::_MM_ROUND_MASK;
use std::cmp::min;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::fs::exists;
use std::io::Error;
use strum::EnumCount;
#[derive(EnumCount)]
pub enum ConnectionTypes {
    EmergencyDoor = 1,
    Door = 2,
    Stairs = 3,
}

pub struct Connection {
    connection_type: ConnectionTypes,
    capacity: u32,
    queue: VecDeque<u32>,
}

impl Connection {
    pub fn new(connection_type: ConnectionTypes, capacity: u32) -> Self {
        Self {
            connection_type,
            capacity,
            queue: VecDeque::new(),
        }
    }

    pub fn get_type(&self) -> &ConnectionTypes {
        &self.connection_type
    }

    pub fn get_capacity(&self) -> u32 {
        self.capacity
    }
}
/// Capacidad  máxima de las conexiones
fn max_capacity(connections: &[Connection]) -> u32 {
    connections
        .iter()
        .map(|connection| connection.capacity)
        .max()
        .unwrap_or(0)
}

//un edificio es un conjunto de pisos
//
pub struct Building {
    adjacency_matrix: Vec<Vec<Option<usize>>>, //> Cada nodo representa una habitación , los pesos representan (id conexion )
    room_queues: Vec<VecDeque<u32>>,
    connections: Vec<Connection>,

    people_by_id: HashMap<u32, Person>, //> Personas
    exit_rooms: Vec<usize>,
    min_exit_costs: Vec<u32>, // Representa el coste (logitud + conexiones) de los nodos (Este valos es estático en toda la simulación por eso se calcula ahora)
}

impl Building {
    pub fn new(
        adjacency_matrix: Vec<Vec<Option<usize>>>,
        connections: Vec<Connection>,
        exit_rooms: &[usize],
    ) -> Result<Self, String> {
        //Validar la matriz de adyacencia del grafo
        //
        Self::validate_building(&adjacency_matrix, &connections, exit_rooms)?;

        let room_count = adjacency_matrix.len();
        let mut building = Self {
            adjacency_matrix,
            room_queues: vec![VecDeque::new(); room_count],
            connections,
            people_by_id: HashMap::new(),
            exit_rooms: exit_rooms.to_vec(),
            min_exit_costs: Vec::new(),
        };

        building.min_exit_costs = building.calculate_exit_lengths();

        Ok(building)

        //Test de grafo conexo
        //
    }

    /// Obtener la lontigud de la salida para cada nodo
    /// Es la suma del coste de las conexiones más la de la cantidad de nodos
    fn calculate_exit_lengths(&self) -> Vec<u32> {
        let mut min_exit_costs = vec![u32::MAX; self.adjacency_matrix.len()];
        let mut visited = vec![false; self.adjacency_matrix.len()];
        let max_connection_capacity = max_capacity(&self.connections);

        for current_room in 0..self.adjacency_matrix.len() {
            min_exit_costs[current_room] = Self::searching(
                &self.adjacency_matrix,
                current_room,
                0,
                &mut visited,
                &self.exit_rooms,
                &self.connections,
                max_connection_capacity,
            );
        }

        min_exit_costs
    }

    fn searching(
        adjacency_matrix: &[Vec<Option<usize>>],
        current_room: usize,
        accumulated_cost: u32,
        visited: &mut [bool],
        exit_rooms: &[usize],
        connections: &[Connection],
        max_connection_capacity: u32,
    ) -> u32 {
        if exit_rooms.contains(&current_room) {
            return accumulated_cost;
        }
        visited[current_room] = true;
        let mut min_cost = u32::MAX;
        for neighbor_room in 0..adjacency_matrix.len() {
            if let Some(connection_id) = adjacency_matrix[current_room][neighbor_room]
                && !visited[neighbor_room]
            {
                min_cost = min(
                    min_cost,
                    //Se suma 1 de la habitación y lo demás de es dela conexión
                    Self::searching(
                        adjacency_matrix,
                        neighbor_room,
                        accumulated_cost
                            + (max_connection_capacity - connections[connection_id].capacity)
                            + 1,
                        visited,
                        exit_rooms,
                        connections,
                        max_connection_capacity,
                    ),
                );
            }
        }

        visited[current_room] = false;
        min_cost
    }
    ///BFS para comprobar el grafo
    fn validate_building(
        adjacency_matrix: &[Vec<Option<usize>>],
        connections: &[Connection],
        exit_rooms: &[usize],
    ) -> Result<(), String> {
        let node_count = adjacency_matrix.len();
        if node_count == 0 {
            return Err("El grafo tiene longitud 0 de matriz".to_string());
        }
        if exit_rooms.is_empty() {
            return Err("El grafo tiene que tener al menos una salida".to_string());
        }

        // if exit_rooms.iter().for_each();
        if exit_rooms.iter().any(|&room_id| room_id >= node_count) {
            return Err("El grafo contiene una salida que no es una habitación válida".to_string());
        }

        let mut visited = vec![false; node_count]; // Nodos visitados Y DENTRO DE LAS CLAVES DEL HASHMAP
        let mut queue = VecDeque::new();

        for row in adjacency_matrix {
            if node_count != row.len() {
                return Err("La matriz del grafo de adyacencia no es cuadrada".to_string());
            }
        }

        let mut used_connections = HashSet::new();
        for current_room in 0..node_count {
            for neighbor_room in 0..node_count {
                if adjacency_matrix[current_room][neighbor_room]
                    != adjacency_matrix[neighbor_room][current_room]
                {
                    return Err("La matriz del grafo no dirigido debe ser simétrica".to_string());
                }

                if let Some(connection_id) = adjacency_matrix[current_room][neighbor_room] {
                    let Some(connection) = connections.get(connection_id) else {
                        return Err(format!("Índice de conexión {} no válido", connection_id));
                    };
                    if connection.capacity == 0 {
                        return Err(format!(
                            "La conexión {} tiene capacidad cero",
                            connection_id
                        ));
                    }
                    if current_room == neighbor_room {
                        return Err("Una conexión debe unir dos habitaciones distintas".to_string());
                    }
                    if current_room < neighbor_room && !used_connections.insert(connection_id) {
                        return Err(format!(
                            "La conexión {} está asignada a más de un par de habitaciones",
                            connection_id
                        ));
                    }
                }
            }
        }

        queue.push_back(0);
        visited[0] = true;

        while let Some(current_room) = queue.pop_front() {
            for neighbor_room in 0..node_count {
                if adjacency_matrix[current_room][neighbor_room].is_none() {
                    // No tiene conexión , continuar con el grafo
                    continue;
                }

                if !visited[neighbor_room] {
                    visited[neighbor_room] = true;
                    queue.push_back(neighbor_room);
                }
            }
        }

        if visited.iter().all(|&v| v) {
            Ok(())
        } else {
            Err("El grafo no es conexo".to_string())
        }
    }
    ///Cargar las personas dentro del edificio con una distribución uniforme TODO , PENDIENTE DE ADMINTIR MEJORA
    pub fn load_persons(&mut self, person_count: u32) {
        self.people_by_id.clear();
        for room_queue in &mut self.room_queues {
            room_queue.clear();
        }
        for connection in &mut self.connections {
            connection.queue.clear();
        }

        let starting_rooms: Vec<usize> = (0..self.room_queues.len())
            .filter(|room_id| !self.exit_rooms.contains(room_id))
            .collect();
        let mut rng = rand::rng();
        for person_id in 0..person_count {
            let room_id = if starting_rooms.is_empty() {
                self.exit_rooms[0]
            } else {
                starting_rooms[rng.random_range(0..starting_rooms.len())]
            };
            let mut person = Person::new(person_id, room_id);
            if self.exit_rooms.contains(&room_id) {
                person.set_inactive();
            } else {
                self.room_queues[room_id].push_back(person_id);
            }
            self.people_by_id.insert(person_id, person);
        }
    }
    /// Esta función está pensada para ejecutarse al inicio de la simulación
    pub fn get_persons(&self) -> Vec<&Person> {
        self.people_by_id.values().collect()
    }

    pub fn get_adjacency_matrix(&self) -> &[Vec<Option<usize>>] {
        &self.adjacency_matrix
    }

    pub fn get_exit_rooms(&self) -> &[usize] {
        &self.exit_rooms
    }

    pub fn get_connections(&self) -> &[Connection] {
        &self.connections
    }

    ///Obtener las personas que están activas
    fn get_active_persons(&self) -> Vec<&Person> {
        self.people_by_id
            .values()
            .filter(|person| person.is_active())
            .collect()
    }

    /// El coste será la suma de la cola que hay en una interesección
    /// junto con la longitud de la salida , es un greedy por lo que se escogerá el camino con menor coste
    pub fn get_cost_vec(&self) -> Vec<u32> {
        Self::calculate_exit_lengths(&self)
            .into_iter()
            .map(|exit_cost| exit_cost + self.room_queues.len() as u32)
            .collect()
    }

    pub fn update(&mut self, simulation_time: u64) {
        let exit_costs = self.get_cost_vec();
        let active_people = self.get_active_persons();
        //1. CONEXIONES
        //Primero las personas en las conexiones a los nodos
        for connection in &mut self.connections {
            for _ in 0..connection.capacity {
                // Se supone que aquí se carga toda la conexión IMPORTATNE
                //Repetir el bucle en función del tipo de conexión
                // ej las de tipo 2 echarán a dos personas de su cola
                let Some(person_id) = connection.queue.pop_front() else {
                    break;
                };

                let Some(person) = self.people_by_id.get_mut(&person_id) else {
                    continue;
                };

                if let Location::Connection { to, .. } = person.get_localtion() {
                    if self.exit_rooms.contains(&to) {
                        person.set_inactive();
                    } else {
                        person.set_room(to);
                        self.room_queues[to].push_back(person.get_id());
                    }
                } else {
                    println!("ERROR");
                }
            }
        }
        //2. HABITACIONES
        //Luegp personas en los nodos
        for current_room in 0..self.adjacency_matrix.len() {
            //Por cada nodo , obtener el menor coste, las personas se dirigirán
            let mut min_cost = u32::MAX;
            let mut next_room = None;
            for (neighbor_room, &connection_id) in
                self.adjacency_matrix[current_room].iter().enumerate()
            {
                let Some(connection_id) = connection_id else {
                    continue;
                };
                //Distancia desde el nodo a la salida
                let exit_cost = self.min_exit_costs[neighbor_room];
                if exit_cost == u32::MAX {
                    continue;
                }

                let candidate_cost = exit_cost
                    + self.room_queues[neighbor_room].len() as u32
                    + self.connections[connection_id].queue.len() as u32;

                if candidate_cost < min_cost {
                    min_cost = candidate_cost;
                    next_room = Some(neighbor_room);
                }
            }
            //Un vez determinado el coste se llena la pila de la conexión
            // AQUI SE DESCARGA TODA LA CONEXIÓN
            let Some(next_room) = next_room else {
                continue;
            };
            let Some(connection_id) = self.adjacency_matrix[current_room][next_room] else {
                continue;
            };
            for _ in 0..self.connections[connection_id].capacity {
                //Vaciar la pila
                if let Some(person_id) = self.room_queues[current_room].pop_front() {
                    if let Some(person) = self.people_by_id.get_mut(&person_id) {
                        person.set_connection(current_room, next_room);
                        self.connections[connection_id].queue.push_back(person_id);
                    }
                } else {
                    break; // Ya no quedaría más gente en la pila
                }
            }
        }
    }
}
