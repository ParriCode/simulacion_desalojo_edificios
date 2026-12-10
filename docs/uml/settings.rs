pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub step: f64,
    pub group: usize,
    pub get: fn(&Parameters) -> f64,
    pub set: fn(&mut Parameters, f64),
}
pub const GROUPS: [&str; 5] = [
    "Retardo de reacción (D5)",
    "Elección de salida (D10)",
    "Velocidad en planta (D8)",
    "Escalera (D9)",
    "Puertas (D12 / D1)",
];
macro_rules! field {
    ($name:ident, $label:expr, $unit:expr, $step:expr, $group:expr) => {
        Field {
            name: stringify!($name),
            label: $label,
            unit: $unit,
            step: $step,
            group: $group,
            get: |p| p.$name,
            set: |p, value| p.$name = value,
        }
    };
}
pub const FIELDS: [Field; 17] = [
    field!(retardo_media, "Media del retardo R", "s", 1.0, 0),
    field!(retardo_k, "Forma k de la Gamma", "-", 0.1, 0),
    field!(logistica_a, "Ordenada a de la logística", "-", 0.01, 1),
    field!(logistica_b, "Pendiente b de la logística", "-", 0.01, 1),
    field!(velocidad_libre, "Velocidad si D <= umbral", "m/s", 0.1, 2),
    field!(velocidad_densidad, "Constante de la recta", "m/s", 0.1, 2),
    field!(coeficiente_densidad, "Coeficiente de D", "m²/pers", 0.01, 2),
    field!(umbral_densidad, "Umbral de densidad D", "pers/m²", 0.01, 2),
    field!(velocidad_minima, "Tope inferior de v", "m/s", 0.05, 2),
    field!(escalera_media, "Media de v en escalera", "m/s", 0.01, 3),
    field!(escalera_desviacion, "Desviación típica de v", "m/s", 0.01, 3),
    field!(escalera_min, "Truncamiento inferior", "m/s", 0.01, 3),
    field!(escalera_max, "Truncamiento superior", "m/s", 0.1, 3),
    field!(flujo_puerta, "Flujo específico", "pers/(s*m)", 0.01, 4),
    field!(ancho_principal, "Puerta calle principal", "m", 0.05, 4),
    field!(ancho_emergencia, "Puerta calle emergencia", "m", 0.05, 4),
    field!(ancho_resto, "Puertas sin ancho propio", "m", 0.05, 4),
];
pub fn parse_number(text: &str) -> Option<f64> {}
pub fn format_number(value: f64) -> String {}
pub struct SettingsForm {
    pub texts: Vec<String>,
    pub focus: Option<usize>,
    pub error: Option<String>,
}
impl SettingsForm {
    pub fn new(params: &Parameters) -> Self {}
    pub fn restore_defaults(&mut self) {}
    pub fn type_char(&mut self, character: char) {}
    pub fn backspace(&mut self) {}
    pub fn step(&mut self, index: usize, sign: f64) {}
    pub fn params(&self) -> Result<Parameters, String> {}
}
pub fn rerun(plan: &FloorPlan, seed: u64, params: Parameters) -> Result<(Simulation, SimulationResult), String> {}
pub fn apply(form: &mut SettingsForm, simulation: &mut Simulation, result: &mut SimulationResult) -> bool {}
pub enum Action {
    None,
    Apply,
    Cancel,
}
const ROW: f32 = 44.0;
const GROUP_GAP: f32 = 38.0;
const ERROR: Color = Color::new(1.0, 0.42, 0.36, 1.0);
fn handle_keys(form: &mut SettingsForm) -> Action {}
fn draw_field(form: &mut SettingsForm, index: usize, x: f32, y: f32, width: f32, clicked: &mut bool) {}
pub fn draw(form: &mut SettingsForm, seed: u64) -> Action {}
