mod interface;
mod model;
mod simulation;
use macroquad::prelude::Conf;
use model::system::{Building, Connection, ConnectionTypes};
use simulation::Simulation;

fn window_conf() -> Conf {
    Conf {
        window_title: "Simulación desalojo edificio".to_string(),
        window_width: 1360,
        window_height: 960,
        high_dpi: true,
        ..Default::default()
    }
}

fn example_building() -> Building {
    let mut graph = vec![vec![None; 10]; 10];
    let edges = [
        (0, 1, ConnectionTypes::Door, 2),
        (1, 2, ConnectionTypes::Door, 3),
        (2, 3, ConnectionTypes::EmergencyDoor, 5),
        (4, 5, ConnectionTypes::Door, 2),
        (5, 6, ConnectionTypes::Door, 3),
        (6, 7, ConnectionTypes::Door, 2),
        (8, 9, ConnectionTypes::EmergencyDoor, 4),
        (0, 4, ConnectionTypes::Stairs, 1),
        (1, 5, ConnectionTypes::Stairs, 2),
        (2, 6, ConnectionTypes::Stairs, 1),
        (3, 7, ConnectionTypes::EmergencyDoor, 4),
        (4, 8, ConnectionTypes::Stairs, 1),
        (5, 9, ConnectionTypes::EmergencyDoor, 5),
        (0, 5, ConnectionTypes::Door, 2),
        (2, 7, ConnectionTypes::Door, 3),
        (4, 9, ConnectionTypes::EmergencyDoor, 3),
        (6, 9, ConnectionTypes::Stairs, 2),
    ];
    let mut connections = Vec::with_capacity(edges.len());
    for (from, to, connection_type, capacity) in edges {
        let connection_id = connections.len();
        graph[from][to] = Some(connection_id);
        graph[to][from] = Some(connection_id);
        connections.push(Connection::new(connection_type, capacity));
    }
    Building::new(graph, connections, &[3, 9]).expect("No se pudo crear el edificio")
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut building = example_building();
    let person_count = 120;
    building.load_persons(person_count);

    let mut simulation = Simulation::new(building);
    let elapsed_time = simulation.run();
    println!(
        "Las {} personas han evacuado el edificio en {} unidades de tiempo.",
        person_count, elapsed_time
    );

    interface::run(&simulation).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complex_example_evacuates_everyone() {
        let mut building = example_building();
        assert_eq!(building.get_adjacency_matrix().len(), 10);
        assert_eq!(building.get_connections().len(), 17);
        assert_eq!(building.get_exit_rooms(), &[3, 9]);
        building.load_persons(120);
        let mut simulation = Simulation::new(building);
        for _ in 0..2000 {
            if !simulation.step() {
                break;
            }
        }
        let people = simulation.building().get_persons();
        assert_eq!(people.len(), 120);
        assert!(people.iter().all(|person| !person.is_active()));
        assert!(!simulation.step());
    }
}
