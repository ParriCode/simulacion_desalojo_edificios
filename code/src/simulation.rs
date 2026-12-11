//! # Reloj de captura e historial de la réplica
//!
//! El edificio avanza por sucesos con instantes reales; la simulación lo
//! observa cada segundo entero para que la interfaz pueda reproducirlo.
//! `Simulation::new` captura el estado en $t = 0$. `step` pide al edificio que
//! procese los sucesos hasta el siguiente segundo y guarda un fotograma con la
//! `Location` de cada persona, ordenadas por identificador, junto con la
//! siguiente conexión de su ruta (`next_step`) y la espera acumulada en las
//! colas comunes hasta ese instante, y las personas atendidas por cada puerta.
//! Guarda también la cola común de cada servidor en orden (`queues`), para
//! dibujarla empezando por la cabeza; qué canales están ocupados se deduce de
//! las ubicaciones (`InService`). Así la
//! interfaz puede explicar las decisiones de cada persona en cada fotograma. `run` repite hasta
//! que han salido todas (100 %), aunque $T_95$ ya se haya alcanzado antes.
//!
//! `run_headless` ejecuta una réplica sin fotogramas, para las réplicas que
//! solo aportan resultados. Ambas formas dan exactamente los mismos instantes,
//! porque los fotogramas solo observan el estado y no alteran los sucesos.

use crate::model::entitys::Location;
use crate::model::system::Building;

/// Ubicación de una persona en un fotograma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PersonState {
    pub id: u32,
    pub location: Location,
    /// Índice en su ruta de la siguiente conexión que tomará.
    pub next_step: usize,
    /// Espera en colas comunes acumulada hasta el fotograma, incluida la cola
    /// actual (s).
    pub queue_wait: f64,
}

/// Estado del edificio en un segundo entero.
#[derive(Debug, Clone)]
pub struct SimulationFrame {
    /// Segundos desde la alarma.
    pub time: u64,
    /// Personas ordenadas por identificador.
    pub people: Vec<PersonState>,
    /// Personas que ha atendido cada puerta hasta el fotograma.
    pub door_served: Vec<usize>,
    /// Cola común de cada servidor (mismo índice que `Building::servers`),
    /// empezando por la cabeza.
    pub queues: Vec<Vec<u32>>,
}

impl SimulationFrame {
    fn capture(building: &Building, time: u64) -> Self {
        let people = building
            .people()
            .iter()
            .map(|person| {
                let waiting = match person.location {
                    Location::InQueue { .. } => (time as f64 - person.queued_at).max(0.0),
                    _ => 0.0,
                };
                PersonState {
                    id: person.id,
                    location: person.location,
                    next_step: person.next_step,
                    queue_wait: person.queue_wait + waiting,
                }
            })
            .collect();
        let door_served = building.doors().iter().map(|door| door.stats.served).collect();
        let queues = building
            .servers()
            .iter()
            .map(|server| server.queue().map(|id| id as u32).collect())
            .collect();
        Self { time, people, door_served, queues }
    }
}

/// Réplica con su historial de fotogramas.
pub struct Simulation {
    building: Building,
    frames: Vec<SimulationFrame>,
}

impl Simulation {
    pub fn new(building: Building) -> Self {
        let frames = vec![SimulationFrame::capture(&building, 0)];
        Self { building, frames }
    }

    /// Avanza un segundo; devuelve `false` si ya habían salido todos.
    pub fn step(&mut self) -> bool {
        if self.building.is_finished() {
            return false;
        }
        let time = self.frames.last().map_or(0, |frame| frame.time) + 1;
        self.building.advance_to(time as f64);
        self.frames.push(SimulationFrame::capture(&self.building, time));
        true
    }

    /// Ejecuta hasta el 100 % y devuelve el último segundo capturado.
    pub fn run(&mut self) -> u64 {
        while self.step() {}
        self.frames.last().map_or(0, |frame| frame.time)
    }

    pub fn frames(&self) -> &[SimulationFrame] {
        &self.frames
    }

    pub fn building(&self) -> &Building {
        &self.building
    }
}

/// Ejecuta una réplica completa sin guardar fotogramas.
pub fn run_headless(mut building: Building) -> Building {
    building.run_to_end();
    building
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::config::FloorPlan;

    fn example() -> FloorPlan {
        FloorPlan::from_toml(include_str!("../edificio.toml")).unwrap()
    }

    #[test]
    fn frames_and_headless_give_the_same_exits() {
        let mut simulation = Simulation::new(Building::new(example(), 42));
        let last = simulation.run();
        let headless = run_headless(Building::new(example(), 42));
        let framed: Vec<_> = simulation.building().people().iter().map(|p| p.evacuated_at).collect();
        let direct: Vec<_> = headless.people().iter().map(|p| p.evacuated_at).collect();
        assert_eq!(framed, direct);
        assert_eq!(last, headless.t100().unwrap().ceil() as u64);
        let frames = simulation.frames();
        assert_eq!(frames[0].time, 0);
        assert!(frames[0].people.iter().all(|p| matches!(p.location, Location::Reacting { .. })));
        assert!(frames.last().unwrap().people.iter().all(|p| p.location == Location::Outside));
        assert!(frames.windows(2).all(|pair| pair[1].time == pair[0].time + 1));
        assert!(!simulation.step());
    }

    #[test]
    fn frames_capture_route_progress_waits_and_served_doors() {
        let mut simulation = Simulation::new(Building::new(example(), 7));
        simulation.run();
        let frames = simulation.frames();
        let people = simulation.building().people();
        let doors = simulation.building().doors();
        for pair in frames.windows(2) {
            for (before, after) in pair[0].people.iter().zip(&pair[1].people) {
                assert!(after.next_step >= before.next_step);
                assert!(after.queue_wait >= before.queue_wait - 1e-9);
            }
            assert!(pair[0].door_served.iter().zip(&pair[1].door_served).all(|(a, b)| b >= a));
        }
        let last = frames.last().unwrap();
        for (state, person) in last.people.iter().zip(people) {
            assert_eq!(state.next_step, person.route.len());
            assert!((state.queue_wait - person.queue_wait).abs() < 1e-9);
        }
        let served: Vec<_> = doors.iter().map(|door| door.stats.served).collect();
        assert_eq!(last.door_served, served);
        assert!(frames[0].door_served.iter().all(|&count| count == 0));
        // Las colas del fotograma son las de quienes están en `InQueue`.
        let mut queued = 0;
        for frame in frames {
            for (server, queue) in frame.queues.iter().enumerate() {
                for &id in queue {
                    let location = frame.people[id as usize].location;
                    assert!(matches!(location, Location::InQueue { server: s, .. } if s == server));
                }
                queued += queue.len();
            }
            let in_queue = frame.people.iter().filter(|p| matches!(p.location, Location::InQueue { .. })).count();
            assert_eq!(in_queue, frame.queues.iter().map(Vec::len).sum::<usize>());
        }
        assert!(queued > 0, "El ejemplo forma colas");
        assert!(last.queues.iter().all(Vec::is_empty));
    }

    #[test]
    fn empty_building_has_a_single_frame() {
        let text = include_str!("../edificio.toml")
            .replace("personas_por_planta = 30", "personas_por_planta = 0");
        let plan = FloorPlan::from_toml(&text).unwrap();
        let mut simulation = Simulation::new(Building::new(plan, 1));
        assert_eq!(simulation.run(), 0);
        assert_eq!(simulation.building().t95(), Some(0.0));
    }
}
