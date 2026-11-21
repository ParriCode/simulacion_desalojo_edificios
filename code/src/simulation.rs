use super::Building;
use super::model::entitys::Person;
use std::collections::VecDeque;
pub struct Simulation {
    events_queue: VecDeque<u32>, //> Cola de eventos
}

impl Simulation {
    ///
    /// 1. Obtener grafo inicial de coste dinámico
    /// 2. Correr la simulación mientras se ejecutan los eventos
    fn new(building: &Building) {
        let personas = building.get_persons();

        //  personas.into_iter(|&p| {});
    }
    fn run(&self) {}
}
