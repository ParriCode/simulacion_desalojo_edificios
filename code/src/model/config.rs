//! # Lectura y validación de `edificio.toml`
//!
//! El edificio se describe con una planta tipo que se repite en las $N_f$
//! plantas (D1, D2). Cada `[[sala]]` es un rectángulo en metros (`x`, `y`,
//! `ancho`, `fondo`); de él salen el área $A$ del nodo, que da la densidad, su
//! centro y la posición con la que la interfaz lo dibuja. Cada `[[conexion]]`
//! une dos salas que comparten pared: su punto es el centro del tramo de pared
//! común (`shared_wall`), el mismo donde la interfaz dibuja la puerta. Una
//! `puerta` es un canal de servicio de la sala con $s = 1 / (1,03 dot W)$; un
//! `paso` es una abertura sin capacidad que se cruza al momento, más un `largo`
//! extra opcional (0 m por defecto). Las dos salas de tipo escalera son los
//! rellanos de la escalera principal y de la de emergencia; en la planta baja
//! comunican con su puerta a la calle.
//!
//! ## Distancias (D7)
//!
//! Dentro de un nodo se anda en línea recta (los rectángulos son convexos): del
//! centro de la habitación inicial al punto de su primera conexión, del punto de
//! entrada al de salida al atravesar un nodo y del punto de entrada al rellano
//! hasta su centro, donde empieza la escalera. `shortest_tree` aplica Dijkstra
//! sobre los puntos de conexión (cada uno visto desde sus dos lados) con esas
//! rectas como aristas; cruzar una puerta suma 0 m y un paso su `largo`. De ahí
//! salen $d_P$, $d_E$ (`distances_to`) y la ruta fija (`route`); `path_legs`
//! da los tramos de una ruta, cuya suma es esa distancia.
//!
//! ## Escalera (D1, D9)
//!
//! `[escalera]` es opcional: `pais` (España por defecto) da el perfil estándar
//! de peldaños ($c$ contrahuella máxima, $H$ huella, $w$ ancho y $h_p$ altura
//! entre plantas) y `altura_planta`, `contrahuella`, `huella` y `ancho` lo
//! sustituyen. Con $n = ceil(h_p / c)$ peldaños por planta, el recorrido por
//! planta es $ell = n sqrt((h_p / n)^2 + H^2) + pi w$ (`StairProfile`). Para
//! añadir un país basta una variante de `Pais` y su rama en `Pais::standard`.
//!
//! `[parametros]` es opcional: cualquier valor omitido toma el del documento.
//! `FloorPlan::from_config` comprueba que la descripción es coherente, que cada
//! conexión une salas con pared común y que toda habitación llega a alguna
//! escalera, y devuelve los índices ya resueltos.
//!
//! `FloorPlan::with_params` da la misma planta con otros parámetros (el menú de
//! ajustes de la interfaz): los valida con `validate_params`, las mismas reglas
//! que al leer el TOML, y aplica el nuevo `ancho_resto` solo a las puertas que
//! no tenían `ancho` propio en el TOML.

use serde::Deserialize;
use std::collections::HashMap;
use std::f64::consts::PI;

/// Tolerancia para decidir que dos bordes coinciden (m).
const EPS: f64 = 1e-6;

/// Punto del plano de la planta tipo, en metros.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Distancia euclídea (m).
    pub fn distance(self, other: Point) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    /// Punto medio.
    pub fn middle(self, other: Point) -> Point {
        Point::new((self.x + other.x) / 2.0, (self.y + other.y) / 2.0)
    }
}

/// Tipo de nodo de la planta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Habitacion,
    Pasillo,
    EscaleraPrincipal,
    EscaleraEmergencia,
}

impl NodeKind {
    pub fn label(self) -> &'static str {
        match self {
            NodeKind::Habitacion => "Habitación",
            NodeKind::Pasillo => "Pasillo",
            NodeKind::EscaleraPrincipal => "Escalera principal",
            NodeKind::EscaleraEmergencia => "Escalera de emergencia",
        }
    }
}

/// Tipo de conexión entre dos nodos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionKind {
    Puerta,
    Paso,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomSpec {
    pub nombre: String,
    pub tipo: NodeKind,
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub fondo: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionSpec {
    pub desde: String,
    pub hasta: String,
    pub tipo: ConnectionKind,
    /// Longitud extra del paso en metros (opcional, 0 por defecto). Las puertas no lo admiten.
    #[serde(default)]
    pub largo: Option<f64>,
    /// Ancho de la puerta en metros. Si se omite se usa `ancho_resto`.
    #[serde(default)]
    pub ancho: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingSection {
    /// $N_f$, número de plantas (la planta 0 es la baja).
    pub plantas: usize,
    /// $N_p$: un entero (las mismas personas en cada planta) o una lista con
    /// las de cada planta, de la baja a la más alta.
    pub personas_por_planta: Population,
    /// Semilla de la primera réplica; si se omite se elige al azar.
    #[serde(default)]
    pub semilla: Option<u64>,
    /// Número de réplicas; cada una usa la semilla anterior más uno.
    #[serde(default = "default_replicas")]
    pub replicas: usize,
}

/// Réplicas por configuración (documento, condiciones de simulación).
pub const DEFAULT_REPLICAS: usize = 40;

fn default_replicas() -> usize {
    DEFAULT_REPLICAS
}

/// Población: igual en todas las plantas o una cifra por planta.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Population {
    Uniform(usize),
    PerFloor(Vec<usize>),
}

impl Population {
    /// Personas de cada una de las `floors` plantas.
    pub fn per_floor(&self, floors: usize) -> Result<Vec<usize>, String> {
        match self {
            Population::Uniform(count) => Ok(vec![*count; floors]),
            Population::PerFloor(list) if list.len() == floors => Ok(list.clone()),
            Population::PerFloor(list) => Err(format!(
                "personas_por_planta tiene {} valores pero el edificio tiene {floors} plantas",
                list.len()
            )),
        }
    }
}

/// País cuyo perfil estándar de escalera se usa por defecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Pais {
    #[default]
    #[serde(rename = "España")]
    Espana,
}

impl Pais {
    /// Todos los países disponibles.
    pub const ALL: [Pais; 1] = [Pais::Espana];

    pub fn label(self) -> &'static str {
        match self {
            Pais::Espana => "España",
        }
    }

    /// Perfil estándar del país: para añadir uno, una rama más.
    pub fn standard(self) -> StairProfile {
        match self {
            Pais::Espana => StairProfile {
                pais: self,
                contrahuella: 0.175,
                huella: 0.28,
                ancho: 1.0,
                altura_planta: 3.5,
            },
        }
    }
}

/// Perfil de la escalera: país de origen y medidas efectivas (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StairProfile {
    pub pais: Pais,
    /// $c$, contrahuella máxima.
    pub contrahuella: f64,
    /// $H$, huella.
    pub huella: f64,
    /// $w$, ancho.
    pub ancho: f64,
    /// $h_p$, altura entre plantas.
    pub altura_planta: f64,
}

impl Default for StairProfile {
    fn default() -> Self {
        Pais::default().standard()
    }
}

impl StairProfile {
    /// $n = ceil(h_p / c)$ peldaños por planta (con tolerancia al redondeo).
    pub fn steps(&self) -> usize {
        ((self.altura_planta / self.contrahuella) - 1e-9).ceil().max(1.0) as usize
    }

    /// $ell = n sqrt((h_p / n)^2 + H^2) + pi w$: recorrido de escalera por planta (m).
    pub fn length_per_floor(&self) -> f64 {
        let n = self.steps() as f64;
        n * (self.altura_planta / n).hypot(self.huella) + PI * self.ancho
    }
}

/// Sección `[escalera]`: país y medidas que sustituyen a las de su perfil.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StairSection {
    pub pais: Pais,
    pub altura_planta: Option<f64>,
    pub contrahuella: Option<f64>,
    pub huella: Option<f64>,
    pub ancho: Option<f64>,
}

impl StairSection {
    pub fn profile(&self) -> StairProfile {
        let standard = self.pais.standard();
        StairProfile {
            pais: self.pais,
            contrahuella: self.contrahuella.unwrap_or(standard.contrahuella),
            huella: self.huella.unwrap_or(standard.huella),
            ancho: self.ancho.unwrap_or(standard.ancho),
            altura_planta: self.altura_planta.unwrap_or(standard.altura_planta),
        }
    }
}

/// Parámetros del modelo; los valores por defecto son los del documento.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Parameters {
    /// Media del retardo de reacción (s), D5.
    pub retardo_media: f64,
    /// Forma $k$ de la Gamma del retardo, D5.
    pub retardo_k: f64,
    /// Ordenada $a$ de la logística de elección de salida, D10.
    pub logistica_a: f64,
    /// Pendiente $b$ de la logística de elección de salida, D10.
    pub logistica_b: f64,
    /// Velocidad libre en planta (m/s) para $D <= $ umbral, D8.
    pub velocidad_libre: f64,
    /// Constante de la recta de velocidad con densidad (m/s), D8.
    pub velocidad_densidad: f64,
    /// Coeficiente de la densidad en la recta de velocidad, D8.
    pub coeficiente_densidad: f64,
    /// Umbral de densidad (pers/m²), D8.
    pub umbral_densidad: f64,
    /// Velocidad mínima en planta (m/s): evita que la recta llegue a 0.
    pub velocidad_minima: f64,
    /// Media, desviación y truncamiento de la velocidad en escalera (m/s), D9.
    pub escalera_media: f64,
    pub escalera_desviacion: f64,
    pub escalera_min: f64,
    pub escalera_max: f64,
    /// Flujo específico de puerta (personas/s por metro), D12.
    pub flujo_puerta: f64,
    /// Anchos de puerta (m): salida principal, emergencia y el resto, D1.
    pub ancho_principal: f64,
    pub ancho_emergencia: f64,
    pub ancho_resto: f64,
    /// $p_"princ"$ constante en [0, 1]; si se omite, la logística (D10).
    pub probabilidad_principal: Option<f64>,
    /// Tiempo fijo de cruce de toda puerta (s); si se omite, $1 / (flujo dot W)$.
    pub tiempo_cruce: Option<f64>,
    /// Perfil de la escalera (viene de `[escalera]`, no de `[parametros]`).
    #[serde(skip)]
    pub escalera: StairProfile,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            retardo_media: 101.0,
            retardo_k: 2.3,
            logistica_a: 1.18,
            logistica_b: 2.45,
            velocidad_libre: 1.2,
            velocidad_densidad: 1.4,
            coeficiente_densidad: 0.266,
            umbral_densidad: 0.54,
            velocidad_minima: 0.1,
            escalera_media: 0.51,
            escalera_desviacion: 0.18,
            escalera_min: 0.07,
            escalera_max: 1.7,
            flujo_puerta: 1.03,
            ancho_principal: 0.8,
            ancho_emergencia: 0.8,
            ancho_resto: 0.8,
            probabilidad_principal: None,
            tiempo_cruce: None,
            escalera: StairProfile::default(),
        }
    }
}

/// Contenido completo de `edificio.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingConfig {
    pub edificio: BuildingSection,
    #[serde(default)]
    pub escalera: StairSection,
    #[serde(default)]
    pub parametros: Parameters,
    pub sala: Vec<RoomSpec>,
    #[serde(default)]
    pub conexion: Vec<ConnectionSpec>,
}

impl BuildingConfig {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|error| format!("edificio.toml no es válido: {error}"))
    }
}

/// Nodo de la planta tipo, ya validado.
#[derive(Debug, Clone)]
pub struct NodeTemplate {
    pub name: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
}

impl NodeTemplate {
    /// Área $A$ del nodo en m².
    pub fn area(&self) -> f64 {
        self.width * self.depth
    }

    /// Centro del rectángulo: origen de quien empieza en la habitación y
    /// destino (inicio de la escalera) en un rellano.
    pub fn center(&self) -> Point {
        Point::new(self.x + self.width / 2.0, self.y + self.depth / 2.0)
    }
}

/// Tramo de pared común de dos salas, si se tocan en un tramo de largo > 0.
/// Es la única geometría de las conexiones: el modelo toma su centro como
/// punto de la conexión y la interfaz dibuja la puerta sobre él.
pub fn shared_wall(a: &NodeTemplate, b: &NodeTemplate) -> Option<(Point, Point)> {
    let (a0, a1) = ((a.x, a.y), (a.x + a.width, a.y + a.depth));
    let (b0, b1) = ((b.x, b.y), (b.x + b.width, b.y + b.depth));
    // Pared vertical común (x igual) con solape en y.
    let x = if (a1.0 - b0.0).abs() < EPS {
        Some(a1.0)
    } else if (b1.0 - a0.0).abs() < EPS {
        Some(a0.0)
    } else {
        None
    };
    let (y0, y1) = (a0.1.max(b0.1), a1.1.min(b1.1));
    if let Some(x) = x.filter(|_| y1 - y0 > EPS) {
        return Some((Point::new(x, y0), Point::new(x, y1)));
    }
    // Pared horizontal común (y igual) con solape en x.
    let y = if (a1.1 - b0.1).abs() < EPS {
        Some(a1.1)
    } else if (b1.1 - a0.1).abs() < EPS {
        Some(a0.1)
    } else {
        None
    };
    let (x0, x1) = (a0.0.max(b0.0), a1.0.min(b1.0));
    y.filter(|_| x1 - x0 > EPS).map(|y| (Point::new(x0, y), Point::new(x1, y)))
}

/// Conexión de la planta tipo, ya validada.
#[derive(Debug, Clone)]
pub struct ConnectionTemplate {
    pub a: usize,
    pub b: usize,
    pub kind: ConnectionKind,
    /// Longitud extra al cruzarla: `largo` del paso (0 m por defecto y en las puertas).
    pub length: f64,
    /// Punto de la conexión: centro del tramo de pared común de sus dos salas.
    pub point: Point,
    /// Ancho $W$ de la puerta; `None` en los pasos.
    pub width: Option<f64>,
    /// Indica si el ancho de la puerta venía en el TOML (`ancho`); si no, es `ancho_resto`.
    pub explicit_width: bool,
}

impl ConnectionTemplate {
    /// Extremo opuesto a `node`.
    pub fn other(&self, node: usize) -> usize {
        if self.a == node { self.b } else { self.a }
    }
}

/// Edificio validado: planta tipo, plantas, población y parámetros.
#[derive(Debug, Clone)]
pub struct FloorPlan {
    pub floors: usize,
    /// Personas de cada planta, de la baja a la más alta.
    pub people_per_floor: Vec<usize>,
    pub seed: Option<u64>,
    pub replicas: usize,
    pub params: Parameters,
    pub nodes: Vec<NodeTemplate>,
    pub connections: Vec<ConnectionTemplate>,
    /// Rellano de la escalera principal y de la de emergencia, si existen.
    pub main_stair: Option<usize>,
    pub emergency_stair: Option<usize>,
}

impl FloorPlan {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        Self::from_config(BuildingConfig::from_toml(text)?)
    }

    pub fn from_config(config: BuildingConfig) -> Result<Self, String> {
        let BuildingConfig {
            edificio,
            escalera,
            parametros: mut params,
            sala,
            conexion,
        } = config;
        if edificio.plantas == 0 {
            return Err("El edificio necesita al menos una planta".into());
        }
        if edificio.replicas == 0 {
            return Err("Se necesita al menos una réplica".into());
        }
        params.escalera = escalera.profile();
        validate_params(&params)?;
        let people = edificio.personas_por_planta.per_floor(edificio.plantas)?;

        let mut index = HashMap::new();
        let mut nodes = Vec::with_capacity(sala.len());
        let (mut main_stair, mut emergency_stair) = (None, None);
        for room in sala {
            if !(room.ancho > 0.0 && room.fondo > 0.0) {
                return Err(format!("La sala «{}» necesita ancho y fondo positivos", room.nombre));
            }
            if index.insert(room.nombre.clone(), nodes.len()).is_some() {
                return Err(format!("La sala «{}» está repetida", room.nombre));
            }
            let slot = match room.tipo {
                NodeKind::EscaleraPrincipal => Some(&mut main_stair),
                NodeKind::EscaleraEmergencia => Some(&mut emergency_stair),
                _ => None,
            };
            if let Some(slot) = slot {
                if slot.is_some() {
                    return Err(format!("Solo puede haber una sala de tipo {}", room.tipo.label()));
                }
                *slot = Some(nodes.len());
            }
            nodes.push(NodeTemplate {
                name: room.nombre,
                kind: room.tipo,
                x: room.x,
                y: room.y,
                width: room.ancho,
                depth: room.fondo,
            });
        }
        if main_stair.is_none() && emergency_stair.is_none() {
            return Err("Falta una sala de tipo escalera_principal o escalera_emergencia".into());
        }
        if !nodes.iter().any(|node| node.kind == NodeKind::Habitacion) {
            return Err("Hay personas pero ninguna sala de tipo habitacion".into());
        }

        let lookup = |name: &str| {
            index
                .get(name)
                .copied()
                .ok_or_else(|| format!("La conexión usa la sala «{name}», que no existe"))
        };
        let mut connections = Vec::with_capacity(conexion.len());
        for spec in conexion {
            let (a, b) = (lookup(&spec.desde)?, lookup(&spec.hasta)?);
            if a == b {
                return Err(format!("La conexión de «{}» consigo misma no es válida", spec.desde));
            }
            let Some((start, end)) = shared_wall(&nodes[a], &nodes[b]) else {
                return Err(format!(
                    "La conexión «{}»–«{}» une salas que no comparten pared: \
                     sus rectángulos deben tocarse en un tramo de pared de largo > 0",
                    spec.desde, spec.hasta
                ));
            };
            let (length, width) = match spec.tipo {
                ConnectionKind::Puerta => {
                    if spec.largo.is_some() {
                        return Err(format!(
                            "La puerta «{}»–«{}» no admite largo: solo los pasos lo tienen",
                            spec.desde, spec.hasta
                        ));
                    }
                    let width = spec.ancho.unwrap_or(params.ancho_resto);
                    if width.is_nan() || width <= 0.0 {
                        return Err(format!("La puerta «{}»–«{}» necesita ancho positivo", spec.desde, spec.hasta));
                    }
                    (0.0, Some(width))
                }
                ConnectionKind::Paso => {
                    if spec.ancho.is_some() {
                        return Err(format!(
                            "El paso «{}»–«{}» no tiene ancho: solo las puertas lo tienen",
                            spec.desde, spec.hasta
                        ));
                    }
                    match spec.largo.unwrap_or(0.0) {
                        length if length >= 0.0 && length.is_finite() => (length, None),
                        _ => {
                            return Err(format!(
                                "El paso «{}»–«{}» necesita largo >= 0",
                                spec.desde, spec.hasta
                            ));
                        }
                    }
                }
            };
            connections.push(ConnectionTemplate {
                a,
                b,
                kind: spec.tipo,
                length,
                point: start.middle(end),
                width,
                explicit_width: spec.ancho.is_some(),
            });
        }

        let plan = Self {
            floors: edificio.plantas,
            people_per_floor: people,
            seed: edificio.semilla,
            replicas: edificio.replicas,
            params,
            nodes,
            connections,
            main_stair,
            emergency_stair,
        };
        let main = plan.distances_to(plan.main_stair);
        let emergency = plan.distances_to(plan.emergency_stair);
        for (node, template) in plan.nodes.iter().enumerate() {
            if template.kind == NodeKind::Habitacion
                && main[node].is_none()
                && emergency[node].is_none()
            {
                return Err(format!("La habitación «{}» no llega a ninguna escalera", template.name));
            }
        }
        Ok(plan)
    }

    /// La misma planta con otros parámetros, validados como en el TOML. Las
    /// puertas sin `ancho` propio toman el nuevo `ancho_resto`.
    pub fn with_params(&self, params: Parameters) -> Result<Self, String> {
        validate_params(&params)?;
        let mut plan = self.clone();
        for connection in &mut plan.connections {
            if connection.kind == ConnectionKind::Puerta && !connection.explicit_width {
                connection.width = Some(params.ancho_resto);
            }
        }
        plan.params = params;
        Ok(plan)
    }

    /// Población total $N$.
    pub fn population(&self) -> usize {
        self.people_per_floor.iter().sum()
    }

    /// Recorrido de escalera por planta, $ell$ (m), del perfil efectivo.
    pub fn stair_length_per_floor(&self) -> f64 {
        self.params.escalera.length_per_floor()
    }

    /// Conexiones que tocan cada nodo, en orden de declaración.
    pub fn adjacency(&self) -> Vec<Vec<usize>> {
        let mut adjacency = vec![Vec::new(); self.nodes.len()];
        for (id, connection) in self.connections.iter().enumerate() {
            adjacency[connection.a].push(id);
            adjacency[connection.b].push(id);
        }
        adjacency
    }

    /// Distancia de cada nodo, desde su centro, al centro del rellano `target` (D7).
    pub fn distances_to(&self, target: Option<usize>) -> Vec<Option<f64>> {
        let Some(target) = target else {
            return vec![None; self.nodes.len()];
        };
        let tree = self.shortest_tree(target);
        (0..self.nodes.len()).map(|node| self.best_start(&tree, node, target).map(|(_, d)| d)).collect()
    }

    /// Dijkstra desde el centro del rellano `target` sobre los puntos de
    /// conexión. El estado `2 * conexión + lado` es estar en el punto de esa
    /// conexión dentro de su sala `a` (lado 0) o `b` (lado 1). Aristas: la recta
    /// entre dos puntos de conexión de una misma sala y el cruce de la conexión
    /// (0 m en una puerta, `largo` en un paso). Devuelve la distancia de cada
    /// estado al destino y el estado siguiente (`None` si desde ahí se va recto
    /// al centro del rellano). Solo se cambia de camino si la distancia mejora
    /// estrictamente, así que los empates se resuelven por el orden de
    /// exploración (determinista) y el árbol no tiene ciclos.
    pub fn shortest_tree(&self, target: usize) -> ShortestTree {
        let count = 2 * self.connections.len();
        let adjacency = self.adjacency();
        let side_node = |state: usize| {
            let link = &self.connections[state / 2];
            if state.is_multiple_of(2) { link.a } else { link.b }
        };
        let mut distances: Vec<Option<f64>> = vec![None; count];
        let next = vec![None; count];
        let mut tree = ShortestTree { distances: Vec::new(), next };
        let end = self.nodes[target].center();
        for &connection in &adjacency[target] {
            let link = &self.connections[connection];
            let state = 2 * connection + usize::from(link.b == target);
            distances[state] = Some(link.point.distance(end));
        }
        let mut done = vec![false; count];
        loop {
            let current = (0..count)
                .filter(|&state| !done[state])
                .filter_map(|state| distances[state].map(|d: f64| (state, d)))
                .min_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));
            let Some((state, distance)) = current else {
                tree.distances = distances;
                return tree;
            };
            done[state] = true;
            let (connection, node) = (state / 2, side_node(state));
            let point = self.connections[connection].point;
            // Cruce de la conexión: el mismo punto visto desde la otra sala.
            let mut neighbours = vec![(state ^ 1, self.connections[connection].length)];
            // Recta dentro de la sala hasta otra de sus conexiones.
            for &other in adjacency[node].iter().filter(|&&other| other != connection) {
                let link = &self.connections[other];
                let other_state = 2 * other + usize::from(link.b == node);
                neighbours.push((other_state, point.distance(link.point)));
            }
            for (other, cost) in neighbours {
                let candidate = distance + cost;
                if !done[other] && distances[other].is_none_or(|old| candidate < old) {
                    distances[other] = Some(candidate);
                    tree.next[other] = Some(state);
                }
            }
        }
    }

    /// Mejor primera conexión desde el centro de `node` y distancia total.
    /// El rellano destino está a 0 m de sí mismo (sin conexión).
    fn best_start(&self, tree: &ShortestTree, node: usize, target: usize) -> Option<(Option<usize>, f64)> {
        if node == target {
            return Some((None, 0.0));
        }
        let center = self.nodes[node].center();
        self.adjacency()[node]
            .iter()
            .filter_map(|&connection| {
                let link = &self.connections[connection];
                let state = 2 * connection + usize::from(link.b == node);
                tree.distances[state].map(|d| (state, center.distance(link.point) + d))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)))
            .map(|(state, distance)| (Some(state), distance))
    }

    /// Camino más corto del centro de `from` al centro de `target` como
    /// lista de las conexiones que cruza.
    pub fn route(&self, from: usize, target: usize) -> Option<Vec<usize>> {
        let tree = self.shortest_tree(target);
        let (mut state, _) = self.best_start(&tree, from, target)?;
        let mut route = Vec::new();
        while let Some(current) = state {
            let next = tree.next[current];
            // Pasar al otro lado del mismo punto es cruzar la conexión.
            if next == Some(current ^ 1) {
                route.push(current / 2);
            }
            state = next;
        }
        Some(route)
    }

    /// Tramos del camino que sale del centro de `from` y cruza las conexiones
    /// locales `route`: la recta dentro de cada nodo (centro -> conexión,
    /// conexión -> conexión y conexión -> centro del rellano final) y el `largo`
    /// de cada paso que lo tenga. Su suma es la distancia del camino.
    pub fn path_legs(&self, from: usize, route: &[usize]) -> Vec<Leg> {
        let mut legs = Vec::new();
        let (mut node, mut point) = (from, self.nodes[from].center());
        for &connection in route {
            let link = &self.connections[connection];
            legs.push(Leg::Walk(point.distance(link.point)));
            if link.length > 0.0 {
                legs.push(Leg::Passage(link.length));
            }
            node = link.other(node);
            point = link.point;
        }
        legs.push(Leg::Walk(point.distance(self.nodes[node].center())));
        legs
    }
}

/// Árbol de caminos más cortos de `FloorPlan::shortest_tree`, por estado
/// (`2 * conexión + lado`).
#[derive(Debug, Clone)]
pub struct ShortestTree {
    pub distances: Vec<Option<f64>>,
    pub next: Vec<Option<usize>>,
}

/// Tramo de un camino (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Leg {
    /// Recta dentro de un nodo.
    Walk(f64),
    /// Largo extra de un paso.
    Passage(f64),
}

impl Leg {
    pub fn length(self) -> f64 {
        match self {
            Leg::Walk(length) | Leg::Passage(length) => length,
        }
    }
}

/// Reglas de los parámetros, comunes al TOML y al menú de ajustes.
pub fn validate_params(p: &Parameters) -> Result<(), String> {
    let positive = [
        ("retardo_media", p.retardo_media),
        ("retardo_k", p.retardo_k),
        ("velocidad_libre", p.velocidad_libre),
        ("velocidad_densidad", p.velocidad_densidad),
        ("velocidad_minima", p.velocidad_minima),
        ("escalera_media", p.escalera_media),
        ("escalera_desviacion", p.escalera_desviacion),
        ("escalera_min", p.escalera_min),
        ("flujo_puerta", p.flujo_puerta),
        ("ancho_principal", p.ancho_principal),
        ("ancho_emergencia", p.ancho_emergencia),
        ("ancho_resto", p.ancho_resto),
        ("altura_planta", p.escalera.altura_planta),
        ("contrahuella", p.escalera.contrahuella),
        ("huella", p.escalera.huella),
        ("ancho", p.escalera.ancho),
    ];
    for (name, value) in positive {
        if !(value > 0.0 && value.is_finite()) {
            return Err(format!("El parámetro {name} debe ser positivo"));
        }
    }
    if let Some(crossing) = p.tiempo_cruce
        && !(crossing > 0.0 && crossing.is_finite())
    {
        return Err("El parámetro tiempo_cruce debe ser positivo".into());
    }
    if let Some(probability) = p.probabilidad_principal
        && !(0.0..=1.0).contains(&probability)
    {
        return Err("probabilidad_principal debe estar entre 0 y 1".into());
    }
    if p.escalera_max.is_nan() || p.escalera_max <= p.escalera_min {
        return Err("escalera_max debe ser mayor que escalera_min".into());
    }
    if !(p.coeficiente_densidad >= 0.0 && p.umbral_densidad >= 0.0) {
        return Err("coeficiente_densidad y umbral_densidad no pueden ser negativos".into());
    }
    if !(p.logistica_a.is_finite() && p.logistica_b.is_finite()) {
        return Err("Los coeficientes de la logística deben ser finitos".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "[edificio]\nplantas = 2\npersonas_por_planta = 4\nreplicas = 1\n";

    /// Sala de 2 x 2 m con esquina en (x, y).
    fn room_at(name: &str, kind: &str, x: f64, y: f64) -> String {
        format!(
            "[[sala]]\nnombre = \"{name}\"\ntipo = \"{kind}\"\nx = {x:?}\ny = {y:?}\nancho = 2.0\nfondo = 2.0\n"
        )
    }

    /// Sala de 2 x 2 m en la fila y = 0, en la columna x.
    fn room(name: &str, kind: &str, x: f64) -> String {
        room_at(name, kind, x, 0.0)
    }

    fn rect(name: &str, kind: &str, x: f64, y: f64, width: f64, depth: f64) -> String {
        format!(
            "[[sala]]\nnombre = \"{name}\"\ntipo = \"{kind}\"\nx = {x:?}\ny = {y:?}\nancho = {width:?}\nfondo = {depth:?}\n"
        )
    }

    fn link(from: &str, to: &str, kind: &str, extra: &str) -> String {
        format!("[[conexion]]\ndesde = \"{from}\"\nhasta = \"{to}\"\ntipo = \"{kind}\"\n{extra}\n")
    }

    fn parse(parts: &[String]) -> Result<FloorPlan, String> {
        FloorPlan::from_toml(&format!("{HEADER}{}", parts.concat()))
    }

    fn total(legs: &[Leg]) -> f64 {
        legs.iter().map(|leg| leg.length()).sum()
    }

    #[test]
    fn valid_plan_resolves_indices_and_defaults() {
        let plan = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "puerta", ""),
        ])
        .unwrap();
        assert_eq!(plan.main_stair, Some(1));
        assert_eq!(plan.emergency_stair, None);
        assert_eq!(plan.connections[0].length, 0.0);
        assert_eq!(plan.connections[0].width, Some(0.8));
        assert!((plan.stair_length_per_floor() - 9.75).abs() < 0.01);
        assert_eq!(plan.params.escalera, Pais::Espana.standard());
        assert_eq!(plan.people_per_floor, vec![4, 4]);
        assert_eq!(plan.replicas, 1);
        assert_eq!(plan.params.retardo_media, 101.0);
    }

    #[test]
    fn connection_point_is_the_center_of_the_shared_wall_overlap() {
        // Sala 0..4 x 0..4 y pasillo 4..10 x 1..7: solapan en y de 1 a 4 sobre x = 4.
        let plan = parse(&[
            rect("Sala", "habitacion", 0.0, 0.0, 4.0, 4.0),
            rect("Pasillo", "pasillo", 4.0, 1.0, 6.0, 6.0),
            rect("Escalera", "escalera_principal", 5.0, 7.0, 2.0, 2.0),
            link("Sala", "Pasillo", "puerta", ""),
            link("Pasillo", "Escalera", "paso", ""),
        ])
        .unwrap();
        assert_eq!(plan.connections[0].point, Point::new(4.0, 2.5));
        // Pared horizontal y = 7, solape en x de 5 a 7.
        assert_eq!(plan.connections[1].point, Point::new(6.0, 7.0));
        // El paso sin largo cuesta 0 m al cruzarlo.
        assert_eq!(plan.connections[1].length, 0.0);
        assert_eq!(
            shared_wall(&plan.nodes[0], &plan.nodes[1]),
            Some((Point::new(4.0, 1.0), Point::new(4.0, 4.0)))
        );
        // Solo se tocan en una esquina: no hay pared común.
        assert_eq!(shared_wall(&plan.nodes[0], &plan.nodes[2]), None);
    }

    #[test]
    fn connection_between_rooms_without_shared_wall_is_rejected() {
        let separate = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 5.0),
            link("Sala", "Escalera", "puerta", ""),
        ]);
        let message = "La conexión «Sala»–«Escalera» une salas que no comparten pared: \
                       sus rectángulos deben tocarse en un tramo de pared de largo > 0";
        assert_eq!(separate.unwrap_err(), message);
        // Tocarse en una esquina no basta, y un paso tampoco se libra.
        let corner = parse(&[
            room_at("Sala", "habitacion", 0.0, 0.0),
            room_at("Escalera", "escalera_principal", 2.0, 2.0),
            link("Sala", "Escalera", "paso", ""),
        ]);
        assert_eq!(corner.unwrap_err(), message);
    }

    #[test]
    fn in_node_distances_are_straight_lines_between_center_and_points() {
        // Sala 0..6 x 0..4 (centro (3, 2)); pasillo 6..16 x 0..2; rellano 16..20 x 0..4.
        let plan = parse(&[
            rect("Sala", "habitacion", 0.0, 0.0, 6.0, 4.0),
            rect("Pasillo", "pasillo", 6.0, 0.0, 10.0, 2.0),
            rect("Escalera", "escalera_principal", 16.0, 0.0, 4.0, 4.0),
            link("Sala", "Pasillo", "puerta", ""),
            link("Pasillo", "Escalera", "paso", "largo = 1.5"),
        ])
        .unwrap();
        // Puertas en (6, 1) y (16, 1); centro del rellano (18, 2).
        let legs = plan.path_legs(0, &[0, 1]);
        let center_to_door = Point::new(3.0, 2.0).distance(Point::new(6.0, 1.0));
        assert_eq!(
            legs,
            vec![
                Leg::Walk(center_to_door),
                Leg::Walk(10.0),
                Leg::Passage(1.5),
                Leg::Walk(5f64.sqrt()),
            ]
        );
        assert!((center_to_door - 10f64.sqrt()).abs() < 1e-12);
        let expected = 10f64.sqrt() + 10.0 + 1.5 + 5f64.sqrt();
        let distances = plan.distances_to(plan.main_stair);
        assert!((distances[0].unwrap() - expected).abs() < 1e-12);
        assert!((total(&legs) - expected).abs() < 1e-12);
        assert_eq!(plan.route(0, 2), Some(vec![0, 1]));
        assert_eq!(distances[2], Some(0.0));
    }

    #[test]
    fn a_room_with_two_doors_is_no_longer_a_free_shortcut() {
        // Despacho -> pasillo A -> (paso de 1 m) -> pasillo B -> escalera. La sala
        // de reuniones toca A y B con una puerta a cada uno: con puertas de 0 m
        // costaba 0 m y era mejor que el paso; ahora cuesta cruzarla.
        let plan = parse(&[
            rect("Despacho", "habitacion", 0.0, -4.0, 4.0, 4.0),
            rect("A", "pasillo", 0.0, 0.0, 10.0, 4.0),
            rect("B", "pasillo", 10.0, 0.0, 10.0, 4.0),
            rect("Reuniones", "habitacion", 0.0, 4.0, 20.0, 6.0),
            rect("Escalera", "escalera_principal", 20.0, 0.0, 4.0, 4.0),
            link("Despacho", "A", "puerta", ""),
            link("A", "B", "paso", "largo = 1.0"),
            link("Reuniones", "A", "puerta", ""),
            link("Reuniones", "B", "puerta", ""),
            link("B", "Escalera", "puerta", ""),
        ])
        .unwrap();
        let points: Vec<Point> = plan.connections.iter().map(|c| c.point).collect();
        assert_eq!(
            points,
            vec![
                Point::new(2.0, 0.0),
                Point::new(10.0, 2.0),
                Point::new(5.0, 4.0),
                Point::new(15.0, 4.0),
                Point::new(20.0, 2.0),
            ]
        );
        let corridor = plan.path_legs(0, &[0, 1, 4]);
        let through_room = plan.path_legs(0, &[0, 2, 3, 4]);
        let corridor_length = 2.0 + 68f64.sqrt() + 1.0 + 10.0 + 2.0;
        // Por la sala: 2 + 5 + 10 (cruzar la sala de puerta a puerta) + sqrt(29) + 2.
        let room_length = 2.0 + 5.0 + 10.0 + 29f64.sqrt() + 2.0;
        assert!((total(&corridor) - corridor_length).abs() < 1e-12);
        assert!((total(&through_room) - room_length).abs() < 1e-12);
        assert!(through_room.contains(&Leg::Walk(10.0)));
        assert!(corridor_length < room_length);
        // Dijkstra elige el pasillo y d_P es su longitud real.
        assert_eq!(plan.route(0, 4), Some(vec![0, 1, 4]));
        let d = plan.distances_to(plan.main_stair)[0].unwrap();
        assert!((d - corridor_length).abs() < 1e-12, "d_P = {d}");
    }

    #[test]
    fn new_params_change_only_doors_without_explicit_width() {
        let plan = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Pasillo", "pasillo", 2.0),
            room("Escalera", "escalera_principal", 4.0),
            link("Sala", "Pasillo", "puerta", "ancho = 1.5"),
            link("Pasillo", "Escalera", "puerta", ""),
        ])
        .unwrap();
        assert!(plan.connections[0].explicit_width);
        assert!(!plan.connections[1].explicit_width);
        let params = Parameters { ancho_resto: 1.2, flujo_puerta: 2.0, ..Parameters::default() };
        let changed = plan.with_params(params.clone()).unwrap();
        assert_eq!(changed.connections[0].width, Some(1.5));
        assert_eq!(changed.connections[1].width, Some(1.2));
        assert_eq!(changed.params, params);
        // La planta original no cambia.
        assert_eq!(plan.connections[1].width, Some(0.8));

        let wrong = Parameters { escalera_max: 0.05, ..Parameters::default() };
        assert_eq!(
            plan.with_params(wrong).unwrap_err(),
            "escalera_max debe ser mayor que escalera_min"
        );
    }

    fn base(header: &str) -> Result<FloorPlan, String> {
        let rooms = [
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "puerta", ""),
        ]
        .concat();
        FloorPlan::from_toml(&format!("{header}{rooms}"))
    }

    #[test]
    fn spain_profile_gives_9_75_m_and_overrides_change_it() {
        let plan = base("[edificio]\nplantas = 2\npersonas_por_planta = 4\n").unwrap();
        let profile = plan.params.escalera;
        assert_eq!(
            (profile.pais, profile.contrahuella, profile.huella, profile.ancho, profile.altura_planta),
            (Pais::Espana, 0.175, 0.28, 1.0, 3.5)
        );
        assert_eq!(profile.steps(), 20);
        assert!((plan.stair_length_per_floor() - 9.75).abs() < 0.01);

        let header = "[edificio]\nplantas = 2\npersonas_por_planta = 4\n\
                      [escalera]\npais = \"España\"\naltura_planta = 3.73\nancho = 1.2\n";
        let plan = base(header).unwrap();
        // n = ceil(3,73 / 0,175) = 22.
        assert_eq!(plan.params.escalera.steps(), 22);
        let expected = 22.0 * (3.73f64 / 22.0).hypot(0.28) + PI * 1.2;
        assert!((plan.stair_length_per_floor() - expected).abs() < 1e-12);
        assert!(plan.stair_length_per_floor() > 9.8);
    }

    #[test]
    fn invalid_stair_profile_values_are_rejected() {
        for (key, name) in [
            ("altura_planta", "altura_planta"),
            ("contrahuella", "contrahuella"),
            ("huella", "huella"),
            ("ancho", "ancho"),
        ] {
            for bad in ["0.0", "-1.0"] {
                let header = format!(
                    "[edificio]\nplantas = 2\npersonas_por_planta = 4\n[escalera]\n{key} = {bad}\n"
                );
                assert_eq!(
                    base(&header).unwrap_err(),
                    format!("El parámetro {name} debe ser positivo"),
                    "{key} = {bad}"
                );
            }
        }
        let unknown = base("[edificio]\nplantas = 2\npersonas_por_planta = 4\n[escalera]\npais = \"Francia\"\n");
        assert!(unknown.unwrap_err().starts_with("edificio.toml no es válido"));
    }

    #[test]
    fn replicas_default_to_40_when_omitted() {
        let plan = base("[edificio]\nplantas = 1\npersonas_por_planta = 4\n").unwrap();
        assert_eq!(plan.replicas, 40);
        let plan = base("[edificio]\nplantas = 1\npersonas_por_planta = 4\nreplicas = 3\n").unwrap();
        assert_eq!(plan.replicas, 3);
    }

    #[test]
    fn population_is_an_integer_or_one_value_per_floor() {
        let plan = base("[edificio]\nplantas = 4\npersonas_por_planta = [78, 151, 87, 13]\n").unwrap();
        assert_eq!(plan.people_per_floor, vec![78, 151, 87, 13]);
        assert_eq!(plan.population(), 329);
        let plan = base("[edificio]\nplantas = 3\npersonas_por_planta = 5\n").unwrap();
        assert_eq!((plan.people_per_floor.clone(), plan.population()), (vec![5, 5, 5], 15));
        // Una planta vacía vale (y también un edificio vacío, como antes).
        let plan = base("[edificio]\nplantas = 2\npersonas_por_planta = [0, 3]\n").unwrap();
        assert_eq!(plan.population(), 3);

        let wrong = base("[edificio]\nplantas = 3\npersonas_por_planta = [1, 2]\n");
        assert_eq!(
            wrong.unwrap_err(),
            "personas_por_planta tiene 2 valores pero el edificio tiene 3 plantas"
        );
        let empty = base("[edificio]\nplantas = 2\npersonas_por_planta = [0, 0]\n").unwrap();
        assert_eq!(empty.population(), 0);
    }

    #[test]
    fn optional_probability_and_crossing_time_are_validated() {
        let header = |extra: &str| format!("[edificio]\nplantas = 1\npersonas_por_planta = 4\n[parametros]\n{extra}\n");
        let plan = base(&header("probabilidad_principal = 1.0\ntiempo_cruce = 0.93")).unwrap();
        assert_eq!(plan.params.probabilidad_principal, Some(1.0));
        assert_eq!(plan.params.tiempo_cruce, Some(0.93));
        let plan = base(&header("")).unwrap();
        assert_eq!((plan.params.probabilidad_principal, plan.params.tiempo_cruce), (None, None));
        assert_eq!(
            base(&header("probabilidad_principal = 1.5")).unwrap_err(),
            "probabilidad_principal debe estar entre 0 y 1"
        );
        assert_eq!(
            base(&header("tiempo_cruce = 0.0")).unwrap_err(),
            "El parámetro tiempo_cruce debe ser positivo"
        );
    }

    #[test]
    fn missing_stair_is_rejected() {
        let error = parse(&[room("Sala", "habitacion", 0.0)]).unwrap_err();
        assert_eq!(error, "Falta una sala de tipo escalera_principal o escalera_emergencia");
    }

    #[test]
    fn unreachable_room_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Aislada", "habitacion", 10.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "puerta", ""),
        ])
        .unwrap_err();
        assert_eq!(error, "La habitación «Aislada» no llega a ninguna escalera");
    }

    #[test]
    fn door_with_length_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "puerta", "largo = 2.0"),
        ])
        .unwrap_err();
        assert_eq!(error, "La puerta «Sala»–«Escalera» no admite largo: solo los pasos lo tienen");
    }

    #[test]
    fn passage_length_is_optional_but_not_negative() {
        let plan = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "paso", ""),
        ])
        .unwrap();
        assert_eq!(plan.connections[0].length, 0.0);
        assert_eq!(plan.connections[0].width, None);
        let error = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Escalera", "escalera_principal", 2.0),
            link("Sala", "Escalera", "paso", "largo = -1.0"),
        ])
        .unwrap_err();
        assert_eq!(error, "El paso «Sala»–«Escalera» necesita largo >= 0");
    }

    #[test]
    fn duplicated_room_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion", 0.0),
            room("Sala", "habitacion", 2.0),
            room("Escalera", "escalera_principal", 4.0),
        ])
        .unwrap_err();
        assert_eq!(error, "La sala «Sala» está repetida");
    }
}
