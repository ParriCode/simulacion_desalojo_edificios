//! # Arranque de la aplicación
//!
//! Uso: `simulacion_desalojo [ruta/edificio.toml] [--sin-interfaz]`.
//!
//! `load_plan` lee el edificio de la ruta indicada; si no se indica ninguna usa
//! `edificio.toml` del directorio de trabajo y, si tampoco existe, el ejemplo
//! incluido en el ejecutable, avisando por consola. La descripción se valida
//! con `FloorPlan::from_toml`.
//!
//! `main` ejecuta las réplicas: la réplica $i$ usa la semilla base más $i$; la
//! semilla base es la de `edificio.toml` o una al azar, y siempre se muestra
//! para poder repetir la ejecución. Cada réplica sigue hasta que salen todas
//! las personas y anota $T_95$. Imprime el resumen por réplica (con las tres
//! salas de mayor cola común) y la media,
//! escribe `resultados.csv` y, salvo con `--sin-interfaz`, abre la ventana de
//! Macroquad con la reproducción de la réplica 0.

mod interface;
mod model;
mod result;
mod simulation;

use macroquad::prelude::Conf;
use model::config::FloorPlan;
use model::system::Building;
use result::SimulationResult;
use simulation::{Simulation, run_headless};
use std::path::Path;

const EXAMPLE: &str = include_str!("../edificio.toml");

fn window_conf() -> Conf {
    Conf {
        window_title: "Simulación desalojo edificio".to_string(),
        window_width: 1360,
        window_height: 960,
        high_dpi: true,
        ..Default::default()
    }
}

/// Lee el edificio de `path`, de `edificio.toml` o del ejemplo incluido.
fn load_plan(path: Option<&str>) -> Result<FloorPlan, String> {
    let text = match path {
        Some(path) => std::fs::read_to_string(path)
            .map_err(|error| format!("No se pudo leer {path}: {error}"))?,
        None if Path::new("edificio.toml").exists() => std::fs::read_to_string("edificio.toml")
            .map_err(|error| format!("No se pudo leer edificio.toml: {error}"))?,
        None => {
            println!("Aviso: no hay edificio.toml en el directorio; se usa el ejemplo incluido.");
            EXAMPLE.to_owned()
        }
    };
    FloorPlan::from_toml(&text)
}

fn print_result(replica: usize, result: &SimulationResult) {
    println!(
        "Réplica {replica} (semilla {}): T95 = {:.2} s, T100 = {:.2} s, evacuados {}/{}, \
         retardo medio {:.2} s, espera media en colas {:.2} s",
        result.seed,
        result.t95,
        result.t100,
        result.evacuated,
        result.population,
        result.mean_reaction,
        result.mean_wait
    );
    let show = |value: Option<f64>| value.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
    for exit in &result.exits {
        println!(
            "  Puerta {}: {} personas ({:.1} %), espera media {} s, máxima {:.2} s, cola máxima {}, flujo medio {} pers/s",
            exit.exit.label(),
            exit.evacuated,
            exit.percent,
            show(exit.mean_wait),
            exit.max_wait,
            exit.max_queue,
            show(exit.mean_flow)
        );
    }
    let queues: Vec<String> = result
        .longest_queues(3)
        .iter()
        .map(|room| format!("{} {} (espera máx. {:.2} s)", room.name, room.max_queue, room.max_wait))
        .collect();
    println!("  Mayores colas comunes de sala: {}", queues.join(", "));
    for stair in &result.stairs {
        println!(
            "  Escalera {}: {} personas bajan, una cada {} s",
            stair.exit.label(),
            stair.users,
            show(stair.mean_interval)
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let headless = args.iter().any(|arg| arg == "--sin-interfaz");
    let path = args.iter().find(|arg| !arg.starts_with("--")).map(String::as_str);
    let plan = match load_plan(path) {
        Ok(plan) => plan,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    let base_seed = plan.seed.unwrap_or_else(rand::random);
    println!(
        "Edificio: {} plantas, {} personas ({:?} por planta), {} réplicas, semilla base {base_seed}",
        plan.floors,
        plan.population(),
        plan.people_per_floor,
        plan.replicas
    );

    let mut first = None;
    let mut results = Vec::with_capacity(plan.replicas);
    for replica in 0..plan.replicas {
        let building = Building::new(plan.clone(), base_seed.wrapping_add(replica as u64));
        let result = if replica == 0 && !headless {
            let mut simulation = Simulation::new(building);
            simulation.run();
            let result = SimulationResult::from_building(simulation.building());
            first = Some(simulation);
            result
        } else {
            SimulationResult::from_building(&run_headless(building))
        }
        .expect("La réplica termina cuando salen todas las personas");
        print_result(replica, &result);
        results.push(result);
    }
    println!(
        "Media de {} réplicas: T95 = {:.2} s, T100 = {:.2} s",
        results.len(),
        result::mean_of(&results, |r| r.t95),
        result::mean_of(&results, |r| r.t100)
    );
    let csv_status = match result::export_csv(&results, "resultados.csv") {
        Ok(()) => "CSV exportado a resultados.csv".to_owned(),
        Err(error) => format!("Error al exportar resultados.csv: {error}"),
    };
    println!("{csv_status}");

    if let Some(simulation) = first {
        let result = results.swap_remove(0);
        macroquad::Window::from_config(window_conf(), async move {
            interface::run(simulation, result, csv_status).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_loads_and_same_seed_gives_identical_replica() {
        let plan = FloorPlan::from_toml(EXAMPLE).unwrap();
        assert_eq!((plan.floors, plan.population()), (5, 30 * 5));
        assert_eq!(plan.seed, Some(2026));
        let run = |seed| {
            let building = run_headless(Building::new(plan.clone(), seed));
            assert!(building.is_finished());
            let exits: Vec<_> = building.people().iter().map(|p| p.evacuated_at).collect();
            (SimulationResult::from_building(&building).unwrap(), exits)
        };
        let (first, exits) = run(2026);
        assert_eq!(first.evacuated, 150);
        assert!(exits.iter().all(Option::is_some));
        assert_eq!(run(2026), (first.clone(), exits));
        assert_ne!(run(2027).0.t100, first.t100);
    }
}
