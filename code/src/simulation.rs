//! # Reloj de captura e historial de la réplica
//!
//! `Simulation::new` toma una instantánea en el segundo cero y programa la
//! primera captura si hay personas dentro. `step` toma el siguiente segundo,
//! pide al edificio que resuelva todos los sucesos hasta ese instante y guarda
//! el estado resultante. Si todavía hay ocupantes activos, programa otro segundo.
//! `run` repite ese procedimiento hasta agotar las capturas y devuelve el último
//! segundo entero registrado.
//!
//! `SimulationFrame::capture` copia los identificadores y las ubicaciones en
//! objetos `PersonState`, ordenados por identificador. Cada captura conserva sus
//! datos aunque el edificio siga cambiando. `frames` facilita a la interfaz ese
//! historial para navegar a cualquier instante y `building` expone el estado de
//! la réplica, que los resultados usan para tomar los tiempos exactos. Así, la
//! reproducción se actualiza cada segundo y las métricas conservan las fracciones
//! de segundo de los sucesos del edificio.
//!
//! Las pruebas usan edificios pequeños para comprobar la réplica vacía, el
//! retardo de reacción, la duración del recorrido, el reinicio de una réplica
//! y la validación del acceso a una salida.

use super::model::{entitys::Location, system::Building};
use std::collections::VecDeque;

/// Posición de una persona inmovilizada en un fotograma.
#[derive(Debug, Clone, Copy)]
pub struct PersonState {
    /// Identificador estable para reconocer a la persona durante la reproducción.
    pub id: u32,
    /// Sala, puerta o exterior en el instante capturado.
    pub location: Location,
}

/// Estado del edificio observado en un segundo entero.
pub struct SimulationFrame {
    /// Segundos transcurridos desde la alarma.
    pub time: u64,
    /// Estados de los ocupantes, ordenados por identificador.
    pub people: Vec<PersonState>,
}

impl SimulationFrame {
    fn capture(building: &Building, time: u64) -> Self {
        let mut people: Vec<PersonState> = building
            .get_persons()
            .into_iter()
            .map(|person| PersonState {
                id: person.get_id(),
                location: person.location(),
            })
            .collect();
        people.sort_by_key(|person| person.id);
        Self { time, people }
    }
}

/// Ejecución completa de una réplica y su historial de reproducción.
pub struct Simulation {
    /// Instantes de captura pendientes en segundos enteros.
    events_queue: VecDeque<u64>,
    /// Edificio que resuelve las reacciones y los servicios entre capturas.
    building: Building,
    /// Último segundo capturado. Las métricas exactas se toman de los sucesos.
    elapsed_time: u64,
    /// Historial cronológico, con una instantánea inicial en cero.
    frames: Vec<SimulationFrame>,
}

impl Simulation {
    /// Captura el estado inicial y programa el primer segundo si hay ocupantes.
    pub fn new(building: Building) -> Self {
        let persons = building.get_persons();
        let mut events_queue = VecDeque::new();
        if persons.iter().any(|person| person.is_active()) {
            events_queue.push_back(1);
        }

        let frames = vec![SimulationFrame::capture(&building, 0)];
        Self {
            events_queue,
            building,
            elapsed_time: 0,
            frames,
        }
    }

    pub fn run(&mut self) -> u64 {
        while self.step() {}
        self.elapsed_time
    }

    pub fn step(&mut self) -> bool {
        let Some(simulation_time) = self.events_queue.pop_front() else {
            return false;
        };
        self.building.update(simulation_time);
        self.elapsed_time = simulation_time;
        self.frames
            .push(SimulationFrame::capture(&self.building, simulation_time));

        if self
            .building
            .get_persons()
            .iter()
            .any(|person| person.is_active())
        {
            self.events_queue.push_back(simulation_time + 1);
        }
        true
    }

    pub fn frames(&self) -> &[SimulationFrame] {
        &self.frames
    }

    pub fn building(&self) -> &Building {
        &self.building
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::resources::{Door, DoorKind, Room, RoomKind};

    fn single_room(distance: f64) -> Building {
        Building::new(
            vec![Room::new(RoomKind::Room, distance)],
            vec![Door::new(DoorKind::EmergencyExit, 0, None)],
        )
        .unwrap()
    }

    #[test]
    fn empty_building_takes_zero_time() {
        let mut simulation = Simulation::new(single_room(0.0));
        assert_eq!(simulation.run(), 0);
    }

    #[test]
    fn traversal_precedes_door_service_and_preserves_previous_frames() {
        let mut building = single_room(6.6);
        building.load_persons(1);
        let mut simulation = Simulation::new(building);

        let delay = simulation.building().get_persons()[0].reaction_delay();
        assert!([103, 161, 219, 277].contains(&delay));
        assert!(simulation.run() >= delay + 6);
        let frames = simulation.frames();
        assert!(
            frames[..(delay as usize + 6)]
                .iter()
                .all(|frame| frame.people[0].location == Location::Room(0))
        );
        assert_eq!(frames.last().unwrap().people[0].location, Location::Outside);
    }

    #[test]
    fn reloading_clears_services_and_restarts_the_clock() {
        let mut building = single_room(6.6);
        building.load_persons(9);
        building.update(300);
        building.load_persons(3);
        let mut simulation = Simulation::new(building);

        let total = simulation.run();
        assert!(total >= 120);
        assert_eq!(simulation.building.get_persons().len(), 3);
        assert!(
            simulation
                .building
                .get_persons()
                .iter()
                .all(|person| !person.is_active())
        );
        assert_eq!(simulation.run(), total);
    }

    #[test]
    fn rejects_rooms_without_access_to_an_exit() {
        assert!(
            Building::new(
                vec![
                    Room::new(RoomKind::Room, 0.0),
                    Room::new(RoomKind::Stairs, 0.0)
                ],
                vec![Door::new(DoorKind::MainExit, 0, None)],
            )
            .is_err()
        );
    }
}
