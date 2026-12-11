const EPS: f64 = 1e-6;
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl Point {
    pub fn new(x: f64, y: f64) -> Self {}
    pub fn distance(self, other: Point) -> f64 {}
    pub fn middle(self, other: Point) -> Point {}
}
#[layout(level = 2, order = 0)]
pub enum NodeKind {
    Habitacion,
    Pasillo,
    EscaleraPrincipal,
    EscaleraEmergencia,
}
impl NodeKind {
    pub fn label(self) -> &'static str {}
}
#[layout(level = 2, order = 2)]
pub enum ConnectionKind {
    Puerta,
    Paso,
}
#[layout(level = 1, order = 2)]
pub struct RoomSpec {
    pub nombre: String,
    pub tipo: NodeKind,
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub fondo: f64,
}
#[layout(level = 1, order = 3)]
pub struct ConnectionSpec {
    pub desde: String,
    pub hasta: String,
    pub tipo: ConnectionKind,
    pub largo: Option<f64>,
    pub ancho: Option<f64>,
}
#[layout(level = 1, order = 0)]
pub struct BuildingSection {
    pub plantas: usize,
    pub personas_por_planta: Population,
    pub semilla: Option<u64>,
    pub replicas: usize,
}
pub const DEFAULT_REPLICAS: usize = 40;
fn default_replicas() -> usize {}
pub enum Population {
    Uniform(usize),
    PerFloor(Vec<usize>),
}
impl Population {
    pub fn per_floor(&self, floors: usize) -> Result<Vec<usize>, String> {}
}
pub enum Pais {
    Espana,
}
impl Pais {
    pub const ALL: [Pais; 1] = [Pais::Espana];
    pub fn label(self) -> &'static str {}
    pub fn standard(self) -> StairProfile {}
}
pub struct StairProfile {
    pub pais: Pais,
    pub contrahuella: f64,
    pub huella: f64,
    pub ancho: f64,
    pub altura_planta: f64,
}
impl StairProfile {
    pub fn steps(&self) -> usize {}
    pub fn length_per_floor(&self) -> f64 {}
}
pub struct StairSection {
    pub pais: Pais,
    pub altura_planta: Option<f64>,
    pub contrahuella: Option<f64>,
    pub huella: Option<f64>,
    pub ancho: Option<f64>,
}
impl StairSection {
    pub fn profile(&self) -> StairProfile {}
}
#[layout(level = 1, order = 1)]
pub struct Parameters {
    pub retardo_media: f64,
    pub retardo_k: f64,
    pub logistica_a: f64,
    pub logistica_b: f64,
    pub velocidad_libre: f64,
    pub velocidad_densidad: f64,
    pub coeficiente_densidad: f64,
    pub umbral_densidad: f64,
    pub velocidad_minima: f64,
    pub escalera_media: f64,
    pub escalera_desviacion: f64,
    pub escalera_min: f64,
    pub escalera_max: f64,
    pub flujo_puerta: f64,
    pub ancho_principal: f64,
    pub ancho_emergencia: f64,
    pub ancho_resto: f64,
    pub probabilidad_principal: Option<f64>,
    pub tiempo_cruce: Option<f64>,
    pub escalera: StairProfile,
}
#[layout(level = 0, order = 1)]
pub struct BuildingConfig {
    pub edificio: BuildingSection,
    pub escalera: StairSection,
    pub parametros: Parameters,
    pub sala: Vec<RoomSpec>,
    pub conexion: Vec<ConnectionSpec>,
}
impl BuildingConfig {
    pub fn from_toml(text: &str) -> Result<Self, String> {}
}
#[layout(level = 3, order = 0)]
pub struct NodeTemplate {
    pub name: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
}
impl NodeTemplate {
    pub fn area(&self) -> f64 {}
    pub fn center(&self) -> Point {}
}
pub fn shared_wall(a: &NodeTemplate, b: &NodeTemplate) -> Option<(Point, Point)> {}
#[layout(level = 3, order = 2)]
pub struct ConnectionTemplate {
    pub a: usize,
    pub b: usize,
    pub kind: ConnectionKind,
    pub length: f64,
    pub point: Point,
    pub width: Option<f64>,
    pub explicit_width: bool,
}
impl ConnectionTemplate {
    pub fn other(&self, node: usize) -> usize {}
}
#[layout(level = 2, order = 1)]
pub struct FloorPlan {
    pub floors: usize,
    pub people_per_floor: Vec<usize>,
    pub seed: Option<u64>,
    pub replicas: usize,
    pub params: Parameters,
    pub nodes: Vec<NodeTemplate>,
    pub connections: Vec<ConnectionTemplate>,
    pub main_stair: Option<usize>,
    pub emergency_stair: Option<usize>,
}
impl FloorPlan {
    pub fn from_toml(text: &str) -> Result<Self, String> {}
    pub fn from_config(config: BuildingConfig) -> Result<Self, String> {}
    pub fn with_params(&self, params: Parameters) -> Result<Self, String> {}
    pub fn population(&self) -> usize {}
    pub fn stair_length_per_floor(&self) -> f64 {}
    pub fn adjacency(&self) -> Vec<Vec<usize>> {}
    pub fn distances_to(&self, target: Option<usize>) -> Vec<Option<f64>> {}
    pub fn shortest_tree(&self, target: usize) -> ShortestTree {}
    fn best_start(&self, tree: &ShortestTree, node: usize, target: usize) -> Option<(Option<usize>, f64)> {}
    pub fn route(&self, from: usize, target: usize) -> Option<Vec<usize>> {}
    pub fn path_legs(&self, from: usize, route: &[usize]) -> Vec<Leg> {}
}
pub struct ShortestTree {
    pub distances: Vec<Option<f64>>,
    pub next: Vec<Option<usize>>,
}
pub enum Leg {
    Walk(f64),
    Passage(f64),
}
impl Leg {
    pub fn length(self) -> f64 {}
}
pub fn validate_params(p: &Parameters) -> Result<(), String> {}
