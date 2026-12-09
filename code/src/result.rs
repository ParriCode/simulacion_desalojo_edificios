//! # Resultados de las réplicas y archivo CSV
//!
//! `SimulationResult::from_building` resume una réplica terminada (todas las
//! personas fuera): semilla, población, evacuados, $T_95$ (instante en que sale
//! la persona número $ceil(0,95 N)$), $T_100$, medias de evacuación, retardo y
//! espera total en colas. Para cada puerta a la calle da los evacuados, su
//! porcentaje, la espera media y máxima en su cola, la cola máxima y el flujo
//! medio (atendidos / (último fin − primer inicio de servicio)). Para cada
//! escalera da cuántas personas bajaron desde plantas superiores y cada cuántos
//! segundos llegó una abajo, de media.
//!
//! `write_csv` escribe todas las réplicas con las columnas
//! `replica,metrica,elemento,valor` y añade filas `media` con la media de
//! $T_95$ y $T_100$ entre réplicas. Los valores ausentes (por ejemplo, el flujo
//! de una puerta que nadie usó) quedan vacíos.

use crate::model::entitys::ExitKind;
use crate::model::system::Building;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Resumen de una puerta a la calle.
#[derive(Debug, Clone, PartialEq)]
pub struct ExitResult {
    pub exit: ExitKind,
    /// Índice de la puerta en el edificio.
    pub door: usize,
    pub evacuated: usize,
    /// Porcentaje de la población que salió por ella.
    pub percent: f64,
    pub mean_wait: Option<f64>,
    pub max_wait: f64,
    pub max_queue: usize,
    /// Flujo medio en personas/s.
    pub mean_flow: Option<f64>,
}

/// Resumen de una escalera.
#[derive(Debug, Clone, PartialEq)]
pub struct StairResult {
    pub exit: ExitKind,
    /// Personas que bajaron desde una planta superior.
    pub users: usize,
    /// Intervalo medio entre llegadas abajo (s).
    pub mean_interval: Option<f64>,
}

/// Métricas de una réplica terminada.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationResult {
    pub seed: u64,
    pub population: usize,
    pub evacuated: usize,
    pub t95: f64,
    pub t100: f64,
    pub mean_evacuation: f64,
    pub mean_reaction: f64,
    /// Espera media total en colas por persona (s).
    pub mean_wait: f64,
    pub exits: Vec<ExitResult>,
    pub stairs: Vec<StairResult>,
}

impl SimulationResult {
    /// Devuelve el resumen si ya han salido todas las personas.
    pub fn from_building(building: &Building) -> Option<Self> {
        let people = building.people();
        if people.iter().any(|person| person.is_active()) {
            return None;
        }
        let population = people.len();
        let divisor = population.max(1) as f64;
        let mean = |value: &dyn Fn(&crate::model::entitys::Person) -> f64| {
            people.iter().map(value).sum::<f64>() / divisor
        };
        let exits = [ExitKind::Main, ExitKind::Emergency]
            .into_iter()
            .filter_map(|exit| {
                let door = building.street_door(exit)?;
                let stats = &building.doors()[door].stats;
                Some(ExitResult {
                    exit,
                    door,
                    evacuated: stats.served,
                    percent: 100.0 * stats.served as f64 / divisor,
                    mean_wait: stats.mean_wait(),
                    max_wait: stats.wait_max,
                    max_queue: stats.max_queue,
                    mean_flow: stats.mean_flow(),
                })
            })
            .collect();
        let stairs = building
            .stairs()
            .iter()
            .filter(|stair| building.street_door(stair.exit).is_some())
            .map(|stair| StairResult {
                exit: stair.exit,
                users: stair.arrivals.len(),
                mean_interval: stair.mean_interval(),
            })
            .collect();
        Some(Self {
            seed: building.seed(),
            population,
            evacuated: building.evacuated(),
            t95: building.t95()?,
            t100: building.t100()?,
            mean_evacuation: mean(&|p| p.evacuated_at.unwrap_or(0.0)),
            mean_reaction: mean(&|p| p.reaction),
            mean_wait: mean(&|p| p.queue_wait),
            exits,
            stairs,
        })
    }
}

/// Media de una métrica entre réplicas.
pub fn mean_of(results: &[SimulationResult], metric: fn(&SimulationResult) -> f64) -> f64 {
    results.iter().map(metric).sum::<f64>() / results.len().max(1) as f64
}

/// Escribe el CSV de todas las réplicas en `path`.
pub fn export_csv(results: &[SimulationResult], path: impl AsRef<Path>) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    write_csv(results, &mut writer)?;
    writer.flush()
}

fn optional(value: Option<f64>) -> String {
    value.map_or_else(String::new, |value| format!("{value:.6}"))
}

/// Filas `replica,metrica,elemento,valor`, más la media de T95 y T100.
pub fn write_csv(results: &[SimulationResult], writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "replica,metrica,elemento,valor")?;
    for (replica, result) in results.iter().enumerate() {
        let global = [
            ("semilla", result.seed.to_string()),
            ("poblacion", result.population.to_string()),
            ("evacuados", result.evacuated.to_string()),
            ("t95_s", format!("{:.6}", result.t95)),
            ("t100_s", format!("{:.6}", result.t100)),
            ("tiempo_medio_evacuacion_s", format!("{:.6}", result.mean_evacuation)),
            ("retardo_medio_s", format!("{:.6}", result.mean_reaction)),
            ("espera_media_colas_s", format!("{:.6}", result.mean_wait)),
        ];
        for (metric, value) in global {
            writeln!(writer, "{replica},{metric},,{value}")?;
        }
        for exit in &result.exits {
            let name = exit.exit.label();
            let rows = [
                ("evacuados_puerta", exit.evacuated.to_string()),
                ("porcentaje_puerta", format!("{:.6}", exit.percent)),
                ("espera_media_puerta_s", optional(exit.mean_wait)),
                ("espera_maxima_puerta_s", format!("{:.6}", exit.max_wait)),
                ("cola_maxima_puerta", exit.max_queue.to_string()),
                ("flujo_medio_puerta_pers_s", optional(exit.mean_flow)),
            ];
            for (metric, value) in rows {
                writeln!(writer, "{replica},{metric},{name},{value}")?;
            }
        }
        for stair in &result.stairs {
            let name = stair.exit.label();
            writeln!(writer, "{replica},usuarios_escalera,{name},{}", stair.users)?;
            writeln!(
                writer,
                "{replica},intervalo_medio_escalera_s,{name},{}",
                optional(stair.mean_interval)
            )?;
        }
    }
    writeln!(writer, "media,t95_s,,{:.6}", mean_of(results, |r| r.t95))?;
    writeln!(writer, "media,t100_s,,{:.6}", mean_of(results, |r| r.t100))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::config::FloorPlan;
    use crate::simulation::run_headless;

    #[test]
    fn results_match_the_building_and_csv_has_one_block_per_replica() {
        let plan = FloorPlan::from_toml(include_str!("../edificio.toml")).unwrap();
        let unfinished = Building::new(plan.clone(), 5);
        assert!(SimulationResult::from_building(&unfinished).is_none());

        let results: Vec<_> = [5, 6]
            .into_iter()
            .map(|seed| {
                let building = run_headless(Building::new(plan.clone(), seed));
                SimulationResult::from_building(&building).unwrap()
            })
            .collect();
        let first = &results[0];
        assert_eq!(first.seed, 5);
        assert_eq!(first.population, 150);
        assert_eq!(first.evacuated, 150);
        let by_door: usize = first.exits.iter().map(|exit| exit.evacuated).sum();
        assert_eq!(by_door, 150);
        let percent: f64 = first.exits.iter().map(|exit| exit.percent).sum();
        assert!((percent - 100.0).abs() < 1e-9);
        assert!(first.t95 <= first.t100);
        // Bajan las personas de las plantas 1 a 4.
        let users: usize = first.stairs.iter().map(|stair| stair.users).sum();
        assert_eq!(users, 120);

        let mut csv = Vec::new();
        write_csv(&results, &mut csv).unwrap();
        let csv = String::from_utf8(csv).unwrap();
        assert!(csv.starts_with("replica,metrica,elemento,valor\n"));
        assert!(csv.contains("\n0,semilla,,5\n"));
        assert!(csv.contains("\n1,semilla,,6\n"));
        assert!(csv.contains("\n0,evacuados,,150\n"));
        assert!(csv.contains(&format!("\n0,t95_s,,{:.6}\n", first.t95)));
        assert!(csv.contains(&format!(
            "\nmedia,t95_s,,{:.6}\n",
            (results[0].t95 + results[1].t95) / 2.0
        )));
        assert!(csv.contains("\n0,cola_maxima_puerta,Principal,"));
        assert!(csv.contains("\n0,intervalo_medio_escalera_s,Emergencia,"));
    }
}
