//! # Reloj de captura e historial de la réplica
//!
//! El edificio avanza por sucesos con instantes reales; la simulación lo
//! observa cada segundo entero para que la interfaz pueda reproducirlo.
//! `Simulation::new` captura el estado en $t = 0$. `step` pide al edificio que
//! procese los sucesos hasta el siguiente segundo y guarda un fotograma con la
//! `Location` de cada persona, ordenadas por identificador. `run` repite hasta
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
}

/// Estado del edificio en un segundo entero.
#[derive(Debug, Clone)]
pub struct SimulationFrame {
    /// Segundos desde la alarma.
    pub time: u64,
    /// Personas ordenadas por identificador.
    pub people: Vec<PersonState>,
}

impl SimulationFrame {
    fn capture(building: &Building, time: u64) -> Self {
        let people = building
            .people()
            .iter()
            .map(|person| PersonState { id: person.id, location: person.location })
            .collect();
        Self { time, people }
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
    fn empty_building_has_a_single_frame() {
        let text = include_str!("../edificio.toml")
            .replace("personas_por_planta = 30", "personas_por_planta = 0");
        let plan = FloorPlan::from_toml(&text).unwrap();
        let mut simulation = Simulation::new(Building::new(plan, 1));
        assert_eq!(simulation.run(), 0);
        assert_eq!(simulation.building().t95(), Some(0.0));
    }
}
