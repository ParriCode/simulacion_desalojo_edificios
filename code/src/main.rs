mod model;
mod simulation;

use model::system::Building;

fn main() {
    let graph = vec![vec![0, 1, 0], vec![1, 0, 1], vec![0, 1, 0]];
    let _building = Building::new(graph).expect("No se pudo crear el edificio");
}
