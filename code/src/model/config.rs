//! # Lectura y validación de `edificio.toml`
//!
//! El edificio se describe con una planta tipo que se repite en las $N_f$
//! plantas (D1, D2). Cada `[[sala]]` es un rectángulo en metros (`x`, `y`,
//! `ancho`, `fondo`); de él salen el área $A$ del nodo, que da la densidad, y la
//! posición con la que la interfaz lo dibuja. Cada `[[conexion]]` une dos salas:
//! una `puerta` mide 0 m y es un canal de servicio de la sala con
//! $s = 1 / (1,03 dot W)$, y un `paso` es un tramo de longitud $L$ sin capacidad.
//! Las dos salas de tipo escalera son los rellanos de la escalera principal y de
//! la de emergencia; en la planta baja comunican con su puerta a la calle.
//!
//! `[parametros]` es opcional: cualquier valor omitido toma el del documento.
//! `FloorPlan::from_config` comprueba que la descripción es coherente y que toda
//! habitación llega a alguna escalera, y devuelve los índices ya resueltos.

use serde::Deserialize;
use std::collections::HashMap;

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
    /// Longitud del paso en metros. Las puertas miden 0 m y no lo admiten.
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
    /// $N_p$, personas por planta.
    pub personas_por_planta: usize,
    /// $h$, altura desde el suelo de la planta baja hasta el de la más alta (m).
    pub altura: f64,
    /// Semilla de la primera réplica; si se omite se elige al azar.
    #[serde(default)]
    pub semilla: Option<u64>,
    /// Número de réplicas; cada una usa la semilla anterior más uno.
    #[serde(default = "one")]
    pub replicas: usize,
}

fn one() -> usize {
    1
}

/// Parámetros del modelo; los valores por defecto son los del documento.
#[derive(Debug, Clone, Deserialize)]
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
            escalera_media: 0.44,
            escalera_desviacion: 0.19,
            escalera_min: 0.07,
            escalera_max: 1.7,
            flujo_puerta: 1.03,
            ancho_principal: 0.8,
            ancho_emergencia: 0.8,
            ancho_resto: 0.8,
        }
    }
}

/// Contenido completo de `edificio.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingConfig {
    pub edificio: BuildingSection,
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
}

/// Conexión de la planta tipo, ya validada.
#[derive(Debug, Clone)]
pub struct ConnectionTemplate {
    pub a: usize,
    pub b: usize,
    pub kind: ConnectionKind,
    /// Longitud $L$ (0 m en las puertas).
    pub length: f64,
    /// Ancho $W$ de la puerta; `None` en los pasos.
    pub width: Option<f64>,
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
    pub people_per_floor: usize,
    pub height: f64,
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
            parametros: params,
            sala,
            conexion,
        } = config;
        if edificio.plantas == 0 {
            return Err("El edificio necesita al menos una planta".into());
        }
        if edificio.replicas == 0 {
            return Err("Se necesita al menos una réplica".into());
        }
        if !(edificio.altura >= 0.0 && edificio.altura.is_finite())
            || (edificio.plantas > 1 && edificio.altura <= 0.0)
        {
            return Err("La altura debe ser positiva si hay más de una planta".into());
        }
        validate_params(&params)?;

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
        if edificio.personas_por_planta > 0
            && !nodes.iter().any(|node| node.kind == NodeKind::Habitacion)
        {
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
            let (length, width) = match spec.tipo {
                ConnectionKind::Puerta => {
                    if spec.largo.is_some() {
                        return Err(format!(
                            "La puerta «{}»–«{}» mide 0 m: no admite largo",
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
                    match spec.largo {
                        Some(length) if length >= 0.0 && length.is_finite() => (length, None),
                        _ => {
                            return Err(format!(
                                "El paso «{}»–«{}» necesita largo >= 0",
                                spec.desde, spec.hasta
                            ));
                        }
                    }
                }
            };
            connections.push(ConnectionTemplate { a, b, kind: spec.tipo, length, width });
        }

        let plan = Self {
            floors: edificio.plantas,
            people_per_floor: edificio.personas_por_planta,
            height: edificio.altura,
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

    /// Longitud de escalera por planta, $ell = h / (N_f - 1)$ (0 con una planta).
    pub fn stair_length_per_floor(&self) -> f64 {
        if self.floors > 1 {
            self.height / (self.floors - 1) as f64
        } else {
            0.0
        }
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

    /// Dijkstra por longitudes $L$ desde `target`: distancia de cada nodo a él.
    pub fn distances_to(&self, target: Option<usize>) -> Vec<Option<f64>> {
        self.shortest_tree(target).0
    }

    /// Dijkstra desde `target`. Devuelve la distancia de cada nodo y la conexión
    /// por la que sigue su camino más corto. Solo se cambia de conexión si la
    /// distancia mejora estrictamente, así que los empates se resuelven por el
    /// orden de exploración (determinista) y el árbol no tiene ciclos.
    pub fn shortest_tree(&self, target: Option<usize>) -> (Vec<Option<f64>>, Vec<Option<usize>>) {
        let count = self.nodes.len();
        let mut distances = vec![None; count];
        let mut next = vec![None; count];
        let Some(target) = target else {
            return (distances, next);
        };
        let adjacency = self.adjacency();
        let mut done = vec![false; count];
        distances[target] = Some(0.0);
        loop {
            let current = (0..count)
                .filter(|&node| !done[node])
                .filter_map(|node| distances[node].map(|d: f64| (node, d)))
                .min_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));
            let Some((node, distance)) = current else {
                return (distances, next);
            };
            done[node] = true;
            for &connection in &adjacency[node] {
                let link = &self.connections[connection];
                let other = link.other(node);
                let candidate = distance + link.length;
                if !done[other] && distances[other].is_none_or(|old| candidate < old) {
                    distances[other] = Some(candidate);
                    next[other] = Some(connection);
                }
            }
        }
    }

    /// Camino más corto de `from` a `target` como lista de conexiones.
    pub fn route(&self, from: usize, target: usize) -> Option<Vec<usize>> {
        let (distances, next) = self.shortest_tree(Some(target));
        distances[from]?;
        let mut route = Vec::new();
        let mut node = from;
        while node != target {
            let connection = next[node]?;
            route.push(connection);
            node = self.connections[connection].other(node);
        }
        Some(route)
    }
}

fn validate_params(p: &Parameters) -> Result<(), String> {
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
    ];
    for (name, value) in positive {
        if !(value > 0.0 && value.is_finite()) {
            return Err(format!("El parámetro {name} debe ser positivo"));
        }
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

    const HEADER: &str = "[edificio]\nplantas = 2\npersonas_por_planta = 4\naltura = 3.0\n";

    fn room(name: &str, kind: &str) -> String {
        format!(
            "[[sala]]\nnombre = \"{name}\"\ntipo = \"{kind}\"\nx = 0.0\ny = 0.0\nancho = 2.0\nfondo = 2.0\n"
        )
    }

    fn link(from: &str, to: &str, kind: &str, extra: &str) -> String {
        format!("[[conexion]]\ndesde = \"{from}\"\nhasta = \"{to}\"\ntipo = \"{kind}\"\n{extra}\n")
    }

    fn parse(parts: &[String]) -> Result<FloorPlan, String> {
        FloorPlan::from_toml(&format!("{HEADER}{}", parts.concat()))
    }

    #[test]
    fn valid_plan_resolves_indices_and_defaults() {
        let plan = parse(&[
            room("Sala", "habitacion"),
            room("Escalera", "escalera_principal"),
            link("Sala", "Escalera", "puerta", ""),
        ])
        .unwrap();
        assert_eq!(plan.main_stair, Some(1));
        assert_eq!(plan.emergency_stair, None);
        assert_eq!(plan.connections[0].length, 0.0);
        assert_eq!(plan.connections[0].width, Some(0.8));
        assert_eq!(plan.stair_length_per_floor(), 3.0);
        assert_eq!(plan.replicas, 1);
        assert_eq!(plan.params.retardo_media, 101.0);
    }

    #[test]
    fn missing_stair_is_rejected() {
        let error = parse(&[room("Sala", "habitacion")]).unwrap_err();
        assert_eq!(error, "Falta una sala de tipo escalera_principal o escalera_emergencia");
    }

    #[test]
    fn unreachable_room_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion"),
            room("Aislada", "habitacion"),
            room("Escalera", "escalera_principal"),
            link("Sala", "Escalera", "puerta", ""),
        ])
        .unwrap_err();
        assert_eq!(error, "La habitación «Aislada» no llega a ninguna escalera");
    }

    #[test]
    fn door_with_length_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion"),
            room("Escalera", "escalera_principal"),
            link("Sala", "Escalera", "puerta", "largo = 2.0"),
        ])
        .unwrap_err();
        assert_eq!(error, "La puerta «Sala»–«Escalera» mide 0 m: no admite largo");
    }

    #[test]
    fn passage_without_length_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion"),
            room("Escalera", "escalera_principal"),
            link("Sala", "Escalera", "paso", ""),
        ])
        .unwrap_err();
        assert_eq!(error, "El paso «Sala»–«Escalera» necesita largo >= 0");
    }

    #[test]
    fn duplicated_room_is_rejected() {
        let error = parse(&[
            room("Sala", "habitacion"),
            room("Sala", "habitacion"),
            room("Escalera", "escalera_principal"),
        ])
        .unwrap_err();
        assert_eq!(error, "La sala «Sala» está repetida");
    }
}
