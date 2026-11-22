mod interface;
mod model;
mod simulation;

use model::system::{Building, Connection, ConnectionTypes};
use simulation::Simulation;

fn main() {
    let graph = vec![
        vec![None, Some(0), None],
        vec![Some(0), None, Some(1)],
        vec![None, Some(1), None],
    ];
    let connections = vec![
        Connection::new(ConnectionTypes::EmergencyDoor, 1),
        Connection::new(ConnectionTypes::EmergencyDoor, 1),
    ];
    let mut building =
        Building::new(graph, connections, &[2]).expect("No se pudo crear el edificio");
    let person_count = 30;
    building.load_persons(person_count);

    let mut simulation = Simulation::new(building);
    let elapsed_time = simulation.run();
    println!(
        "Las {} personas han evacuado el edificio en {} unidades de tiempo.",
        person_count, elapsed_time
    );
}
