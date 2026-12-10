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
    fn start_leg(&mut self, id: usize, node: usize, from: Point) {}
    fn leg_end(&mut self, id: usize) {}
    fn enqueue(&mut self, id: usize, door: usize, node: Option<usize>) {}
    fn start_service(&mut self, door_id: usize) {}
    fn door_service_end(&mut self, door_id: usize) {}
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
    fn interior_door_is_a_server_with_its_own_width() {}
    fn walking_speed_depends_on_node_density() {}
    fn a_lone_walker_takes_the_sum_of_legs_over_free_speed_plus_door_times() {}
    fn walkers_carry_their_points_inside_the_room() {}
    fn crowded_room_slows_its_leg_down() {}
    fn stair_time_is_floors_times_length_over_truncated_speed() {}
    fn people_route_around_a_meeting_room_that_used_to_be_a_free_shortcut() {}
    fn every_person_has_exit_route_and_p_main_at_time_zero() {}
    fn deciding_at_time_zero_keeps_the_draw_order_reproducible() {}
    fn t95_marks_the_ceil_95_percent_exit_and_run_reaches_100_percent() {}
}
