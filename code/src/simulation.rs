use super::model::system::Building;
use std::collections::VecDeque;
pub struct Simulation {
    events_queue: VecDeque<u64>, //> Cola de eventos
    building: Building,
    elapsed_time: u64,
}

impl Simulation {
    ///
    /// 1. Obtener grafo inicial de coste dinámico
    /// 2. Correr la simulación mientras se ejecutan los eventos
    pub fn new(building: Building) -> Self {
        let persons = building.get_persons();
        let mut events_queue = VecDeque::new();
        if persons.iter().any(|person| person.is_active()) {
            events_queue.push_back(1);
        }

        //  personas.into_iter(|&p| {});
        Self {
            events_queue,
            building,
            elapsed_time: 0,
        }
    }

    pub fn run(&mut self) -> u64 {
        while let Some(simulation_time) = self.events_queue.pop_front() {
            self.building.update(simulation_time);
            self.elapsed_time = simulation_time;

            if self
                .building
                .get_persons()
                .iter()
                .any(|person| person.is_active())
            {
                self.events_queue.push_back(simulation_time + 1);
            }
        }

        self.elapsed_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::system::{Connection, ConnectionTypes};

    fn two_room_building(capacity: u32) -> Building {
        Building::new(
            vec![vec![None, Some(0)], vec![Some(0), None]],
            vec![Connection::new(ConnectionTypes::Door, capacity)],
            &[0],
        )
        .unwrap()
    }

    #[test]
    fn empty_building_takes_zero_time() {
        let mut building = two_room_building(1);
        building.load_persons(0);
        let mut simulation = Simulation::new(building);

        assert_eq!(simulation.run(), 0);
    }

    #[test]
    fn evacuation_time_respects_connection_capacity() {
        for (capacity, expected_time) in [(1, 8), (3, 4)] {
            let mut building = two_room_building(capacity);
            building.load_persons(7);
            assert_eq!(building.get_persons().len(), 7);
            assert!(
                building
                    .get_persons()
                    .iter()
                    .all(|person| person.is_active())
            );

            let mut simulation = Simulation::new(building);
            assert_eq!(simulation.run(), expected_time);
            assert!(
                simulation
                    .building
                    .get_persons()
                    .iter()
                    .all(|person| !person.is_active())
            );
            assert_eq!(simulation.run(), expected_time);
        }
    }

    #[test]
    fn people_cross_multiple_rooms_before_evacuating() {
        let mut building = Building::new(
            vec![
                vec![None, Some(0), None],
                vec![Some(0), None, Some(1)],
                vec![None, Some(1), None],
            ],
            vec![
                Connection::new(ConnectionTypes::Door, 1),
                Connection::new(ConnectionTypes::Door, 1),
            ],
            &[0],
        )
        .unwrap();
        building.load_persons(30);
        let mut simulation = Simulation::new(building);

        assert!((31..=32).contains(&simulation.run()));
        assert_eq!(simulation.building.get_persons().len(), 30);
        assert!(
            simulation
                .building
                .get_persons()
                .iter()
                .all(|person| !person.is_active())
        );
    }

    #[test]
    fn people_already_at_an_exit_take_zero_time() {
        let mut building = Building::new(vec![vec![None]], vec![], &[0]).unwrap();
        building.load_persons(5);
        let mut simulation = Simulation::new(building);

        assert_eq!(simulation.run(), 0);
        assert_eq!(simulation.building.get_persons().len(), 5);
        assert!(
            simulation
                .building
                .get_persons()
                .iter()
                .all(|person| !person.is_active())
        );
    }

    #[test]
    fn reloading_people_clears_previous_room_and_connection_queues() {
        let mut building = two_room_building(1);
        building.load_persons(9);
        building.update(1);
        building.load_persons(3);
        let mut simulation = Simulation::new(building);

        assert_eq!(simulation.building.get_persons().len(), 3);
        assert_eq!(simulation.run(), 4);
        assert!(
            simulation
                .building
                .get_persons()
                .iter()
                .all(|person| !person.is_active())
        );
    }
}
