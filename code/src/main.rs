//! # Arranque de la aplicación
//!
//! Este archivo reúne la configuración del ejemplo y coordina las demás partes.
//! `window_conf` fija el título, el tamaño inicial y la alta densidad de píxeles
//! de la ventana de Macroquad. `example_building` declara las salas con sus
//! longitudes y las puertas con los índices de las salas que conectan. Entrega
//! esa topología a `Building::new` para validarla y calcular los pesos.
//!
//! `main` carga a 120 personas, ejecuta la réplica completa y obtiene el resumen
//! a partir del edificio final. Intenta escribir `resultados.csv` en el directorio
//! de trabajo e informa del resultado de la exportación en la consola y en la
//! ventana. Después entrega a la interfaz el historial y el resumen, de modo que
//! el usuario pueda retroceder o repetir la reproducción de la misma réplica.
//!
//! La prueba del ejemplo comprueba que todos los ocupantes llegan al exterior y
//! que la simulación deja de añadir fotogramas al terminar.

mod interface;
mod model;
mod result;
mod simulation;
use macroquad::prelude::Conf;
use model::resources::{Door, DoorKind, Room, RoomKind};
use model::system::Building;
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
    use DoorKind::{EmergencyExit, Interior, MainExit};
    use RoomKind::{Corridor, Stairs};

    let rooms = vec![
        Room::new(RoomKind::Room, 8.0),
        Room::new(RoomKind::Room, 12.0),
        Room::new(Corridor, 15.0),
        Room::new(Stairs, 7.0),
        Room::new(Stairs, 7.0),
        Room::new(RoomKind::Room, 9.0),
        Room::new(Corridor, 10.0),
    ];
    let doors = vec![
        Door::new(Interior, 0, Some(2)),
        Door::new(Interior, 1, Some(2)),
        Door::new(Interior, 2, Some(3)),
        Door::new(Interior, 2, Some(4)),
        Door::new(Interior, 3, Some(5)),
        Door::new(Interior, 4, Some(6)),
        Door::new(Interior, 5, Some(6)),
        Door::new(MainExit, 5, None),
        Door::new(EmergencyExit, 6, None),
    ];
    Building::new(rooms, doors).expect("No se pudo crear el edificio")
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut building = example_building();
    let person_count = 120;
    building.load_persons(person_count);

    let mut simulation = Simulation::new(building);
    simulation.run();
    let result = result::SimulationResult::from_building(simulation.building())
        .expect("La réplica debe haber terminado");
    let csv_status = match result.export_csv("resultados.csv") {
        Ok(()) => "CSV exportado a resultados.csv".to_owned(),
        Err(error) => format!("Error al exportar resultados.csv: {error}"),
    };
    println!(
        "{} personas evacuadas en {:.2} segundos.",
        result.evacuated, result.t100
    );
    println!("{csv_status}");
    interface::run(&simulation, &result, &csv_status).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complex_example_evacuates_everyone() {
        let mut building = example_building();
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
