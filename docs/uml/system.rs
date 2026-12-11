pub fn reaction_distribution(params: &Parameters) -> Gamma<f64> {}
pub fn main_exit_probability(params: &Parameters, d_main: f64, d_emergency: f64) -> f64 {}
pub fn walking_speed(params: &Parameters, density: f64) -> f64 {}
pub fn sample_stair_speed(params: &Parameters, rng: &mut StdRng) -> f64 {}
pub fn stair_time(floors_down: usize, length_per_floor: f64, speed: f64) -> f64 {}
pub fn t95_rank(population: usize) -> usize {}
#[layout(level = 0, order = 1)]
pub struct Building {
    plan: FloorPlan,
    seed: u64,
    people: Vec<Person>,
    doors: Vec<Door>,
    connection_door: Vec<Option<usize>>,
    street_doors: [Option<usize>; 2],
    servers: Vec<Server>,
    street_servers: [Option<usize>; 2],
    stairs: [StairStats; 2],
    occupancy: Vec<usize>,
    events: EventQueue,
    time: f64,
    evacuated: usize,
    t95: Option<f64>,
    t100: Option<f64>,
}
impl Building {
    pub fn new(plan: FloorPlan, seed: u64) -> Self {}
    pub fn plan(&self) -> &FloorPlan {}
    pub fn seed(&self) -> u64 {}
    pub fn people(&self) -> &[Person] {}
    pub fn doors(&self) -> &[Door] {}
    pub fn street_door(&self, exit: ExitKind) -> Option<usize> {}
    pub fn servers(&self) -> &[Server] {}
    pub fn street_server(&self, exit: ExitKind) -> Option<usize> {}
    pub fn stairs(&self) -> &[StairStats] {}
    pub fn evacuated(&self) -> usize {}
    pub fn t95(&self) -> Option<f64> {}
    pub fn t100(&self) -> Option<f64> {}
    pub fn is_finished(&self) -> bool {}
    pub fn split_node(&self, node: usize) -> (usize, usize) {}
    pub fn split_connection(&self, connection: usize) -> (usize, usize) {}
    pub fn advance_to(&mut self, time: f64) {}
    pub fn run_to_end(&mut self) {}
    fn handle(&mut self, event: Event) {}
    fn stair_of(&self, exit: ExitKind) -> usize {}
    fn node_speed(&self, node: usize) -> f64 {}
    fn ready(&mut self, id: usize, node: usize, from: Point) {}
    fn leg_end(&mut self, id: usize) {}
    fn join_queue(&mut self, id: usize, server: usize, node: Option<usize>, at: Point) {}
    fn route_door(&self, id: usize, server: usize) -> usize {}
    fn dispatch(&mut self, server: usize) {}
    fn start_service(&mut self, id: usize, server: usize, door: usize) {}
    fn service_end(&mut self, door_id: usize) {}
}
fn exit_slot(exit: ExitKind) -> usize {}
pub(crate) mod tests {
    pub(crate) fn plan(extra_params: &str, people: usize, floors: usize, rooms: &str) -> FloorPlan {}
    pub(crate) const ROOM_TO_STAIR: &str = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "paso"
"#;
    const ROOM_CORRIDOR_STAIR: &str = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Pasillo"
tipo = "pasillo"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 20.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Pasillo"
tipo = "puerta"
ancho = 0.6
[[conexion]]
desde = "Pasillo"
hasta = "Escalera"
tipo = "paso"
largo = 2.0
"#;
    fn sorted_exits(building: &Building) -> Vec<f64> {}
    fn reaction_gamma_has_mean_101_and_shape_2_3() {}
    fn logistic_reproduces_sagun_points_and_edge_cases() {}
    fn street_door_serves_one_person_every_s_seconds() {}
    const TWO_EXITS: &str = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Emergencia"
tipo = "escalera_emergencia"
x = -10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "puerta"
[[conexion]]
desde = "Sala"
hasta = "Emergencia"
tipo = "puerta"
"#;
    const ROOM_DOOR_STAIR: &str = r#"
[[sala]]
nombre = "Sala"
tipo = "habitacion"
x = 0.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[sala]]
nombre = "Escalera"
tipo = "escalera_principal"
x = 10.0
y = 0.0
ancho = 10.0
fondo = 10.0
[[conexion]]
desde = "Sala"
hasta = "Escalera"
tipo = "puerta"
"#;
    fn by_reaction(building: &Building) -> Vec<usize> {}
    fn first_service(building: &Building, id: usize) -> f64 {}
    fn common_queue_serves_the_first_whose_route_door_is_free_and_keeps_the_order() {}
    fn walking_to_the_door_is_apart_and_the_channel_is_only_busy_while_crossing() {}
    fn a_room_never_has_more_people_in_service_than_doors() {}
    fn leaving_through_a_passage_needs_no_channel_nor_queue() {}
    fn same_seed_gives_the_same_replica_and_stats() {}
    fn example_runs_to_100_percent_with_empty_queues_and_free_doors() {}
    fn walking_speed_depends_on_node_density() {}
    fn a_lone_walker_takes_the_sum_of_legs_over_free_speed_plus_door_times() {}
    fn walkers_carry_their_points_inside_the_room() {}
    fn crowded_room_slows_its_leg_down() {}
    fn stair_time_is_floors_times_length_over_truncated_speed() {}
    fn people_route_around_a_meeting_room_that_used_to_be_a_free_shortcut() {}
    fn every_person_has_exit_route_and_p_main_at_time_zero() {}
    fn deciding_at_time_zero_keeps_the_draw_order_reproducible() {}
    fn fixed_main_probability_sends_everyone_to_the_main_exit() {}
    fn fixed_crossing_time_replaces_the_door_service_time() {}
    fn per_floor_population_creates_that_many_people_on_each_floor() {}
    fn t95_marks_the_ceil_95_percent_exit_and_run_reaches_100_percent() {}
}
