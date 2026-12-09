//! # Resumen final y archivo CSV
//!
//! `SimulationResult::from_building` comprueba que todos los ocupantes tienen un
//! instante de evacuación. Ordena esos tiempos para obtener el instante en que se
//! alcanza al menos el 95 % de evacuados (T95) y el del último cruce (T100).
//! También calcula los tiempos medios de reacción y evacuación y produce un
//! `ExitResult` por puerta exterior, incluidas las salidas que nadie usó. Una
//! réplica vacía tiene recuentos y tiempos iguales a cero. Las métricas se toman
//! del estado del edificio porque los fotogramas solo tienen resolución de un
//! segundo.
//!
//! `export_csv` abre o sustituye el archivo indicado y vacía el búfer antes de
//! comunicar el éxito. `write_csv` escribe el mismo resumen que se muestra en
//! pantalla con las columnas `metrica,puerta,tipo,valor`. Las métricas globales
//! dejan vacíos los campos de puerta y tipo. Las filas por salida identifican su
//! nodo y su categoría. La prueba comprueba los percentiles, el uso de los tiempos
//! exactos y los recuentos escritos en el CSV.

use crate::model::{resources::DoorKind, system::Building};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Recuento de evacuados por un nodo de salida.
pub struct ExitResult {
    /// Identificador de la puerta, igual al mostrado en el grafo.
    pub door: usize,
    /// Categoría de la salida exterior.
    pub kind: DoorKind,
    /// Personas que cruzaron esta puerta.
    pub evacuated: usize,
}

/// Métricas finales calculadas con los instantes exactos de evacuación.
pub struct SimulationResult {
    /// Ocupantes inicialmente presentes.
    pub population: usize,
    /// Ocupantes que alcanzaron el exterior.
    pub evacuated: usize,
    /// Instante en el que evacuó al menos el 95 % de los ocupantes.
    pub t95: f64,
    /// Instante en el que evacuó el último ocupante.
    pub t100: f64,
    /// Media de los tiempos individuales desde la alarma hasta alcanzar el exterior.
    pub mean_evacuation: f64,
    /// Media de los retardos de reacción iniciales.
    pub mean_reaction: f64,
    /// Desglose de evacuados por puerta exterior, incluidas las que nadie utilizó.
    pub exits: Vec<ExitResult>,
}

impl SimulationResult {
    /// Devuelve el resumen cuando ya han evacuado todos los ocupantes.
    pub fn from_building(building: &Building) -> Option<Self> {
        let people = building.get_persons();
        let mut times: Vec<_> = people
            .iter()
            .map(|person| person.evacuated_at())
            .collect::<Option<_>>()?;
        times.sort_by(f64::total_cmp);

        let population = people.len();
        let t95_rank = population - population / 20;
        let t95 = times
            .get(t95_rank.saturating_sub(1))
            .copied()
            .unwrap_or(0.0);
        let exits = building
            .doors()
            .iter()
            .enumerate()
            .filter(|(_, door)| door.other_room.is_none())
            .map(|(door, node)| ExitResult {
                door,
                kind: node.kind,
                evacuated: people.iter().filter(|person| person.exit() == door).count(),
            })
            .collect();
        let divisor = population.max(1) as f64;

        Some(Self {
            population,
            evacuated: times.len(),
            t95,
            t100: times.last().copied().unwrap_or(0.0),
            mean_evacuation: times.iter().sum::<f64>() / divisor,
            mean_reaction: people
                .iter()
                .map(|person| person.reaction_delay() as f64)
                .sum::<f64>()
                / divisor,
            exits,
        })
    }

    /// Escribe una fila por métrica global o por puerta. Los tiempos se expresan en segundos.
    pub fn export_csv(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut writer = BufWriter::new(File::create(path)?);
        self.write_csv(&mut writer)?;
        writer.flush()
    }

    fn write_csv(&self, writer: &mut impl Write) -> io::Result<()> {
        writeln!(writer, "metrica,puerta,tipo,valor")?;
        writeln!(writer, "poblacion,,,{}", self.population)?;
        writeln!(writer, "evacuados,,,{}", self.evacuated)?;
        writeln!(writer, "t95_s,,,{:.6}", self.t95)?;
        writeln!(writer, "t100_s,,,{:.6}", self.t100)?;
        writeln!(
            writer,
            "tiempo_medio_evacuacion_s,,,{:.6}",
            self.mean_evacuation
        )?;
        writeln!(writer, "retardo_medio_s,,,{:.6}", self.mean_reaction)?;
        for exit in &self.exits {
            let kind = exit.kind.label();
            writeln!(
                writer,
                "evacuados_por_puerta,{},{kind},{}",
                exit.door, exit.evacuated
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::resources::{Door, Room, RoomKind};
    use crate::simulation::Simulation;

    #[test]
    fn completed_results_use_exact_events_and_export_the_same_counts() {
        let mut building = Building::new(
            vec![Room::new(RoomKind::Room, 0.0)],
            vec![Door::new(DoorKind::MainExit, 0, None)],
        )
        .unwrap();
        building.load_persons(20);
        assert!(SimulationResult::from_building(&building).is_none());
        let mut simulation = Simulation::new(building);
        let last_frame = simulation.run();
        let result = SimulationResult::from_building(simulation.building()).unwrap();
        let mut times: Vec<_> = simulation
            .building()
            .get_persons()
            .iter()
            .map(|person| person.evacuated_at().unwrap())
            .collect();
        times.sort_by(f64::total_cmp);

        assert_eq!(result.t95, times[18]);
        assert_eq!(result.t100, times[19]);
        assert_eq!(result.t100.ceil() as u64, last_frame);

        let mut csv = Vec::new();
        result.write_csv(&mut csv).unwrap();
        let csv = String::from_utf8(csv).unwrap();
        assert!(csv.starts_with("metrica,puerta,tipo,valor\n"));
        assert!(csv.contains("\nevacuados,,,20\n"));
        assert!(csv.contains("\nevacuados_por_puerta,0,Principal,20\n"));
    }
}
