//! # Resultados de las réplicas y archivo CSV
//!
//! `SimulationResult::from_building` resume una réplica terminada (todas las
//! personas fuera): semilla, población, evacuados, $T_95$ (instante en que sale
//! la persona número $ceil(0,95 N)$), $T_100$, medias de evacuación, retardo y
//! espera total en colas. Para cada puerta a la calle da los evacuados, su
//! porcentaje, la espera media y máxima en su cola, la cola máxima y el flujo
//! medio (atendidos / (último fin − primer inicio de servicio)), el instante de
//! la primera y de la última salida y su $T_95$ (persona $ceil(0,95 n)$ de las
//! $n$ que salieron por ella; vacío si nadie). Para cada
//! escalera da cuántas personas bajaron desde plantas superiores y cada cuántos
//! segundos llegó una abajo, de media.
//!
//! Cada sala es un servidor con cola común (D12): para cada sala con puertas da
//! las personas atendidas, la cola máxima y la espera media y máxima en su
//! cola. Para cada puerta interior (canal) da las personas que la cruzaron, el
//! tiempo que estuvo ocupada y su flujo medio. Las salas se nombran
//! «P<planta> <sala>» y las puertas «P<planta> <sala> <-> <sala>».
//!
//! `write_csv` escribe todas las réplicas con las columnas
//! `replica,metrica,elemento,valor` y añade filas `media` con la media de
//! $T_95$ y $T_100$ entre réplicas. Los valores ausentes (por ejemplo, el flujo
//! de una puerta que nadie usó) quedan vacíos. Las filas de las salas son
//! `atendidos_sala`, `cola_maxima_sala`, `espera_media_sala_s` y
//! `espera_maxima_sala_s`; las filas por puerta a la calle añaden
//! `primera_salida_s`, `ultima_salida_s` y `t95_puerta_s`; las de las puertas interiores, `atendidos_puerta`,
//! `tiempo_ocupada_puerta_s` y `flujo_medio_puerta_interior_pers_s`.

use crate::model::entitys::ExitKind;
use crate::model::resources::{DoorKind, ServerKind};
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
    /// Instante en que salió la primera persona que eligió esta puerta (s).
    pub first_exit: Option<f64>,
    /// Instante en que salió la última (s).
    pub last_exit: Option<f64>,
    /// Instante en que salió la persona número $ceil(0,95 n)$ de esta puerta (s).
    pub t95: Option<f64>,
}

/// Resumen de la cola común de una sala con puertas.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomResult {
    /// Nodo global.
    pub node: usize,
    /// «P<planta> <sala>».
    pub name: String,
    /// Puertas (canales) de la sala.
    pub channels: usize,
    /// Personas que empezaron su servicio en la sala.
    pub served: usize,
    pub max_queue: usize,
    pub mean_wait: Option<f64>,
    pub max_wait: f64,
}

/// Resumen de una puerta interior (canal).
#[derive(Debug, Clone, PartialEq)]
pub struct DoorResult {
    /// Índice de la puerta en el edificio.
    pub door: usize,
    /// «P<planta> <sala> <-> <sala>».
    pub name: String,
    pub served: usize,
    /// Tiempo total ocupada (s).
    pub busy_time: f64,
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
    /// Salas con puertas, por nodo global.
    pub rooms: Vec<RoomResult>,
    /// Puertas interiores, por índice de puerta.
    pub doors: Vec<DoorResult>,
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
                let queue = &building.servers()[building.street_server(exit)?].stats;
                let mut times: Vec<f64> = people
                    .iter()
                    .filter(|person| person.exit == exit)
                    .filter_map(|person| person.evacuated_at)
                    .collect();
                times.sort_by(|a, b| a.total_cmp(b));
                let t95 = (!times.is_empty())
                    .then(|| times[((0.95 * times.len() as f64).ceil() as usize).max(1) - 1]);
                Some(ExitResult {
                    exit,
                    door,
                    evacuated: stats.served,
                    percent: 100.0 * stats.served as f64 / divisor,
                    mean_wait: queue.mean_wait(),
                    max_wait: queue.wait_max,
                    max_queue: queue.max_queue,
                    mean_flow: stats.mean_flow(),
                    first_exit: times.first().copied(),
                    last_exit: times.last().copied(),
                    t95,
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
        let plan = building.plan();
        let room_name = |node: usize| {
            let (floor, local) = building.split_node(node);
            format!("P{floor} {}", plan.nodes[local].name)
        };
        let rooms = building
            .servers()
            .iter()
            .filter(|server| !server.channels.is_empty())
            .filter_map(|server| match server.kind {
                ServerKind::Node(node) => Some(RoomResult {
                    node,
                    name: room_name(node),
                    channels: server.channels.len(),
                    served: server.stats.served,
                    max_queue: server.stats.max_queue,
                    mean_wait: server.stats.mean_wait(),
                    max_wait: server.stats.wait_max,
                }),
                ServerKind::Street(_) => None,
            })
            .collect();
        let doors = building
            .doors()
            .iter()
            .enumerate()
            .filter_map(|(door, data)| {
                let DoorKind::Interior { connection } = data.kind else { return None };
                let (floor, local) = building.split_connection(connection);
                let link = &plan.connections[local];
                Some(DoorResult {
                    door,
                    name: format!("P{floor} {} <-> {}", plan.nodes[link.a].name, plan.nodes[link.b].name),
                    served: data.stats.served,
                    busy_time: data.stats.busy_time,
                    mean_flow: data.stats.mean_flow(),
                })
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
            rooms,
            doors,
        })
    }
}

/// Media de una métrica entre réplicas.
pub fn mean_of(results: &[SimulationResult], metric: fn(&SimulationResult) -> f64) -> f64 {
    results.iter().map(metric).sum::<f64>() / results.len().max(1) as f64
}

impl SimulationResult {
    /// Las `count` salas con mayor cola máxima (a igualdad, por orden de nodo).
    pub fn longest_queues(&self, count: usize) -> Vec<&RoomResult> {
        let mut rooms: Vec<&RoomResult> = self.rooms.iter().collect();
        rooms.sort_by(|a, b| b.max_queue.cmp(&a.max_queue).then(a.node.cmp(&b.node)));
        rooms.truncate(count);
        rooms
    }

    /// Las `count` puertas interiores más usadas (a igualdad, por índice).
    pub fn busiest_doors(&self, count: usize) -> Vec<&DoorResult> {
        let mut doors: Vec<&DoorResult> = self.doors.iter().collect();
        doors.sort_by(|a, b| b.served.cmp(&a.served).then(a.door.cmp(&b.door)));
        doors.truncate(count);
        doors
    }
}

/// Nombre apto para una celda del CSV (sin comas).
fn cell(name: &str) -> String {
    name.replace(',', ";")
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
                ("primera_salida_s", optional(exit.first_exit)),
                ("ultima_salida_s", optional(exit.last_exit)),
                ("t95_puerta_s", optional(exit.t95)),
            ];
            for (metric, value) in rows {
                writeln!(writer, "{replica},{metric},{name},{value}")?;
            }
        }
        for room in &result.rooms {
            let name = cell(&room.name);
            let rows = [
                ("atendidos_sala", room.served.to_string()),
                ("cola_maxima_sala", room.max_queue.to_string()),
                ("espera_media_sala_s", optional(room.mean_wait)),
                ("espera_maxima_sala_s", format!("{:.6}", room.max_wait)),
            ];
            for (metric, value) in rows {
                writeln!(writer, "{replica},{metric},{name},{value}")?;
            }
        }
        for door in &result.doors {
            let name = cell(&door.name);
            let rows = [
                ("atendidos_puerta", door.served.to_string()),
                ("tiempo_ocupada_puerta_s", format!("{:.6}", door.busy_time)),
                ("flujo_medio_puerta_interior_pers_s", optional(door.mean_flow)),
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

        // Primera, última y T95 por puerta a la calle, desde las salidas de cada persona.
        let building = run_headless(Building::new(plan.clone(), 5));
        for exit in &first.exits {
            let mut times: Vec<f64> = building
                .people()
                .iter()
                .filter(|p| p.exit == exit.exit)
                .map(|p| p.evacuated_at.unwrap())
                .collect();
            times.sort_by(|a, b| a.total_cmp(b));
            assert_eq!(times.len(), exit.evacuated);
            let n = times.len();
            let k = (0.95 * n as f64).ceil() as usize;
            assert_eq!(exit.first_exit, Some(times[0]));
            assert_eq!(exit.last_exit, Some(times[n - 1]));
            assert_eq!(exit.t95, Some(times[k - 1]));
            assert!(exit.first_exit <= exit.t95 && exit.t95 <= exit.last_exit);
            let name = exit.exit.label();
            assert!(csv.contains(&format!("\n0,primera_salida_s,{name},{:.6}\n", times[0])));
            assert!(csv.contains(&format!("\n0,ultima_salida_s,{name},{:.6}\n", times[n - 1])));
            assert!(csv.contains(&format!("\n0,t95_puerta_s,{name},{:.6}\n", times[k - 1])));
        }
        assert_eq!(first.t100, first.exits.iter().filter_map(|e| e.last_exit).fold(0.0, f64::max));
        assert!(csv.contains("\n0,intervalo_medio_escalera_s,Emergencia,"));

        // Salas: cola común de cada sala con puertas (10 por planta) y puertas
        // interiores (10 por planta), con su nombre y planta.
        assert_eq!(first.rooms.len(), 50);
        assert_eq!(first.doors.len(), 50);
        let served: usize = first.doors.iter().map(|door| door.served).sum();
        let started: usize = first.rooms.iter().map(|room| room.served).sum();
        assert_eq!(served, started);
        let office = first.rooms.iter().find(|room| room.name == "P4 Despacho 1").unwrap();
        assert_eq!(office.channels, 1);
        let corridor = first.rooms.iter().find(|room| room.name == "P0 Pasillo").unwrap();
        assert_eq!(corridor.channels, 9);
        assert!(first.longest_queues(3).windows(2).all(|p| p[0].max_queue >= p[1].max_queue));
        let room = first.longest_queues(1)[0];
        assert!(csv.contains(&format!("\n0,cola_maxima_sala,{},{}\n", room.name, room.max_queue)));
        let door = first.busiest_doors(1)[0];
        assert!(csv.contains(&format!("\n0,atendidos_puerta,{},{}\n", door.name, door.served)));
        assert!(csv.contains("\n0,tiempo_ocupada_puerta_s,P2 Sala de reuniones <-> Pasillo,"));
        assert!(csv.contains("\n0,espera_media_sala_s,P3 Despacho 6,"));
    }
}
