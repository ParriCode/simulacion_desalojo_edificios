//! # Menú de ajustes de los parámetros
//!
//! Pantalla con todos los campos de `Parameters`, agrupados por decisión del
//! documento, con su unidad y su valor por defecto. Cada valor se edita como
//! texto (`SettingsForm`): clic para enfocarlo, cifras con coma o punto,
//! RETROCESO para borrar, ENTER para confirmar y TAB para pasar al siguiente;
//! los botones «-» y «+» lo mueven un paso.
//!
//! «Aplicar» (`apply`) lee los textos, los valida con las mismas reglas que el
//! TOML (`FloorPlan::with_params`) y vuelve a simular la réplica mostrada con la
//! misma planta y la misma semilla (`rerun`). Si algo falla, el mensaje queda en
//! la pantalla y la simulación anterior no cambia. Nada se escribe en
//! `edificio.toml` ni en ningún archivo. «Restaurar predeterminados» rellena los
//! valores del documento (hay que aplicarlos) y «Cancelar» descarta los cambios.

use super::{ACCENT, MUTED, OUTLINE, button, fit_text, right_text};
use crate::model::config::{FloorPlan, Parameters};
use crate::model::system::Building;
use crate::result::SimulationResult;
use crate::simulation::Simulation;
use macroquad::prelude::*;

/// Campo editable de `Parameters`.
pub struct Field {
    /// Nombre del parámetro en el TOML.
    pub name: &'static str,
    /// Descripción corta.
    pub label: &'static str,
    pub unit: &'static str,
    /// Paso de los botones «-» y «+».
    pub step: f64,
    /// Índice del grupo en `GROUPS`.
    pub group: usize,
    pub get: fn(&Parameters) -> f64,
    pub set: fn(&mut Parameters, f64),
}

/// Decisiones del documento a las que pertenecen los parámetros.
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

/// Todos los campos de `Parameters`, en el orden del TOML.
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

/// Lee un número con coma o punto decimal.
pub fn parse_number(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite())
}

/// Número con coma decimal, sin ceros sobrantes ni ruido de redondeo.
pub fn format_number(value: f64) -> String {
    let rounded = (value * 1e6).round() / 1e6;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    rounded.to_string().replace('.', ",")
}

/// Textos del menú mientras se editan.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsForm {
    /// Texto de cada campo de `FIELDS`.
    pub texts: Vec<String>,
    /// Campo que recibe el teclado.
    pub focus: Option<usize>,
    /// Último error al aplicar.
    pub error: Option<String>,
}

impl SettingsForm {
    pub fn new(params: &Parameters) -> Self {
        Self {
            texts: FIELDS.iter().map(|field| format_number((field.get)(params))).collect(),
            focus: None,
            error: None,
        }
    }

    /// Rellena los valores del documento (se aplican con «Aplicar»).
    pub fn restore_defaults(&mut self) {
        *self = Self::new(&Parameters::default());
    }

    /// Escribe un carácter en el campo enfocado: cifras, coma, punto o signo.
    pub fn type_char(&mut self, character: char) {
        if let Some(index) = self.focus
            && (character.is_ascii_digit() || matches!(character, ',' | '.' | '-'))
            && self.texts[index].len() < 16
        {
            self.texts[index].push(character);
        }
    }

    pub fn backspace(&mut self) {
        if let Some(index) = self.focus {
            self.texts[index].pop();
        }
    }

    /// Suma `sign` pasos al campo; si su texto no es un número, no cambia.
    pub fn step(&mut self, index: usize, sign: f64) {
        if let Some(value) = parse_number(&self.texts[index]) {
            self.texts[index] = format_number(value + sign * FIELDS[index].step);
        }
    }

    /// Parámetros escritos, validados con las reglas del TOML.
    pub fn params(&self) -> Result<Parameters, String> {
        let mut params = Parameters::default();
        for (field, text) in FIELDS.iter().zip(&self.texts) {
            let value = parse_number(text)
                .ok_or_else(|| format!("{}: «{}» no es un número", field.name, text.trim()))?;
            (field.set)(&mut params, value);
        }
        crate::model::config::validate_params(&params)?;
        Ok(params)
    }
}

/// Vuelve a simular con la misma planta y semilla y los parámetros dados.
pub fn rerun(plan: &FloorPlan, seed: u64, params: Parameters) -> Result<(Simulation, SimulationResult), String> {
    let plan = plan.with_params(params)?;
    let mut simulation = Simulation::new(Building::new(plan, seed));
    simulation.run();
    let result = SimulationResult::from_building(simulation.building())
        .ok_or_else(|| "La réplica no terminó".to_owned())?;
    Ok((simulation, result))
}

/// Aplica el formulario: si es válido, sustituye la réplica y su resultado y
/// devuelve `true`; si no, deja el error en el formulario y no cambia nada.
pub fn apply(form: &mut SettingsForm, simulation: &mut Simulation, result: &mut SimulationResult) -> bool {
    let building = simulation.building();
    match form.params().and_then(|params| rerun(building.plan(), building.seed(), params)) {
        Ok((new_simulation, new_result)) => {
            *simulation = new_simulation;
            *result = new_result;
            form.error = None;
            form.focus = None;
            true
        }
        Err(error) => {
            form.error = Some(error);
            false
        }
    }
}

/// Qué ha pedido el usuario en la pantalla de ajustes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    None,
    Apply,
    Cancel,
}

const ROW: f32 = 44.0;
const GROUP_GAP: f32 = 38.0;
const ERROR: Color = Color::new(1.0, 0.42, 0.36, 1.0);

/// Teclado del menú: texto del campo enfocado, RETROCESO, ENTER, TAB y ESC.
fn handle_keys(form: &mut SettingsForm) -> Action {
    while let Some(character) = get_char_pressed() {
        form.type_char(character);
    }
    if is_key_pressed(KeyCode::Backspace) {
        form.backspace();
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        form.focus = None;
    }
    if is_key_pressed(KeyCode::Tab) {
        form.focus = Some(form.focus.map_or(0, |index| (index + 1) % FIELDS.len()));
    }
    if is_key_pressed(KeyCode::Escape) {
        if form.focus.is_some() {
            form.focus = None;
        } else {
            return Action::Cancel;
        }
    }
    Action::None
}

/// Fila de un campo: nombre, descripción, valor editable, pasos, unidad y defecto.
fn draw_field(form: &mut SettingsForm, index: usize, x: f32, y: f32, width: f32, clicked: &mut bool) {
    let field = &FIELDS[index];
    let default = (field.get)(&Parameters::default());
    let mouse = Vec2::from(mouse_position());
    draw_text(field.name, x, y + 17.0, 18.0, WHITE);
    draw_text(fit_text(field.label, 200.0, 15.0), x, y + 35.0, 15.0, MUTED);

    let edit = Rect::new(x + 214.0, y + 4.0, 118.0, 30.0);
    let focused = form.focus == Some(index);
    let hover = edit.contains(mouse);
    if hover && is_mouse_button_pressed(MouseButton::Left) {
        form.focus = Some(index);
        *clicked = true;
    }
    draw_rectangle(edit.x, edit.y, edit.w, edit.h, if hover { Color::new(0.12, 0.12, 0.12, 1.0) } else { BLACK });
    let border = if focused || hover { ACCENT } else { OUTLINE };
    draw_rectangle_lines(edit.x, edit.y, edit.w, edit.h, 2.0, border);
    let text = &form.texts[index];
    let changed = parse_number(text) != Some(default);
    let caret = if focused && (get_time() * 2.0) as i64 % 2 == 0 { "_" } else { "" };
    draw_text(
        format!("{}{caret}", fit_text(text, edit.w - 22.0, 19.0)),
        edit.x + 8.0,
        edit.y + 21.0,
        19.0,
        if changed { ACCENT } else { WHITE },
    );

    if button("-", Rect::new(x + 338.0, y + 4.0, 30.0, 30.0)) {
        form.step(index, -1.0);
        *clicked = true;
    }
    if button("+", Rect::new(x + 372.0, y + 4.0, 30.0, 30.0)) {
        form.step(index, 1.0);
        *clicked = true;
    }
    draw_text(field.unit, x + 410.0, y + 24.0, 16.0, MUTED);
    right_text(&format!("pred. {}", format_number(default)), x + width, y + 24.0, 16.0, MUTED);
}

/// Dibuja la pantalla de ajustes y devuelve lo pedido.
pub fn draw(form: &mut SettingsForm, seed: u64) -> Action {
    let mut action = handle_keys(form);
    draw_text("AJUSTES DE PARÁMETROS", 48.0, 51.0, 32.0, WHITE);
    draw_text(
        format!(
            "Al aplicar se vuelve a simular la réplica mostrada con la misma planta y la semilla {seed}. \
             No se escribe nada en edificio.toml."
        ),
        48.0,
        80.0,
        18.0,
        MUTED,
    );

    let gap = 48.0;
    let width = (screen_width() - 96.0 - gap) / 2.0;
    // Retardo, elección y planta a la izquierda; escalera y puertas a la derecha.
    let columns = [(48.0, 0..3), (48.0 + width + gap, 3..5)];
    let mut clicked = false;
    for (x, groups) in columns {
        let mut y = 112.0;
        for group in groups {
            draw_text(GROUPS[group], x, y + 22.0, 22.0, ACCENT);
            draw_line(x, y + 30.0, x + width, y + 30.0, 1.0, OUTLINE);
            y += GROUP_GAP;
            for index in (0..FIELDS.len()).filter(|&i| FIELDS[i].group == group) {
                draw_field(form, index, x, y, width, &mut clicked);
                y += ROW;
            }
            y += 14.0;
        }
    }

    let bottom = screen_height() - 62.0;
    if let Some(error) = &form.error {
        draw_text(format!("No se puede aplicar: {error}"), 48.0, bottom - 46.0, 20.0, ERROR);
    }
    draw_text(
        "Clic en un valor para editarlo (coma o punto decimal). RETROCESO: borrar   ENTER: confirmar   TAB: siguiente   ESC: cancelar",
        48.0,
        bottom - 16.0,
        16.0,
        MUTED,
    );
    if button("Aplicar", Rect::new(48.0, bottom, 120.0, 36.0)) {
        action = Action::Apply;
        clicked = true;
    }
    if button("Restaurar predeterminados", Rect::new(176.0, bottom, 252.0, 36.0)) {
        form.restore_defaults();
        clicked = true;
    }
    if button("Cancelar", Rect::new(436.0, bottom, 120.0, 36.0)) {
        action = Action::Cancel;
        clicked = true;
    }
    // Un clic fuera de los valores quita el foco.
    if is_mouse_button_pressed(MouseButton::Left) && !clicked {
        form.focus = None;
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::entitys::ExitKind;

    fn example() -> Simulation {
        let plan = FloorPlan::from_toml(include_str!("../../edificio.toml")).unwrap();
        let mut simulation = Simulation::new(Building::new(plan, 2026));
        simulation.run();
        simulation
    }

    fn index(name: &str) -> usize {
        FIELDS.iter().position(|field| field.name == name).unwrap()
    }

    #[test]
    fn numbers_accept_comma_or_dot() {
        assert_eq!(parse_number("1,25"), Some(1.25));
        assert_eq!(parse_number(" 1.25 "), Some(1.25));
        assert_eq!(parse_number("-0,5"), Some(-0.5));
        assert_eq!(parse_number("101"), Some(101.0));
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("1,2,3"), None);
        assert_eq!(parse_number("abc"), None);
        assert_eq!(format_number(0.266), "0,266");
        assert_eq!(format_number(101.0), "101");
        assert_eq!(format_number(0.1 + 0.2), "0,3");
    }

    #[test]
    fn every_parameter_has_one_field_with_its_default() {
        let defaults = Parameters::default();
        let form = SettingsForm::new(&defaults);
        assert_eq!(form.params().unwrap(), defaults);
        let mut names: Vec<_> = FIELDS.iter().map(|field| field.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 17);
        assert_eq!(form.texts[index("coeficiente_densidad")], "0,266");
        assert!(FIELDS.iter().all(|field| field.group < GROUPS.len() && !field.unit.is_empty()));
    }

    #[test]
    fn typing_backspace_steps_and_restore_defaults() {
        let mut form = SettingsForm::new(&Parameters::default());
        let flow = index("flujo_puerta");
        // Sin foco no se escribe nada.
        form.type_char('7');
        assert_eq!(form.texts[flow], "1,03");
        form.focus = Some(flow);
        for _ in 0..4 {
            form.backspace();
        }
        for character in ['2', 'x', ',', '5', ' '] {
            form.type_char(character);
        }
        assert_eq!(form.texts[flow], "2,5");
        assert_eq!(form.params().unwrap().flujo_puerta, 2.5);
        form.step(flow, 1.0);
        assert_eq!(form.texts[flow], "2,51");
        form.step(index("retardo_media"), -1.0);
        assert_eq!(form.params().unwrap().retardo_media, 100.0);

        form.restore_defaults();
        assert_eq!(form, SettingsForm::new(&Parameters::default()));
    }

    #[test]
    fn invalid_values_keep_the_previous_simulation() {
        let mut simulation = example();
        let before = SimulationResult::from_building(simulation.building()).unwrap();
        let mut result = before.clone();
        let frames = simulation.frames().len();

        let mut form = SettingsForm::new(&simulation.building().plan().params);
        form.texts[index("escalera_max")] = "0,01".to_owned();
        assert!(!apply(&mut form, &mut simulation, &mut result));
        assert_eq!(form.error.as_deref(), Some("escalera_max debe ser mayor que escalera_min"));

        form.texts[index("escalera_max")] = "1,7".to_owned();
        form.texts[index("flujo_puerta")] = "abc".to_owned();
        assert!(!apply(&mut form, &mut simulation, &mut result));
        assert_eq!(form.error.as_deref(), Some("flujo_puerta: «abc» no es un número"));

        assert_eq!(result, before);
        assert_eq!(simulation.frames().len(), frames);
        assert_eq!(simulation.building().plan().params, Parameters::default());
    }

    #[test]
    fn applying_reruns_with_the_new_params_same_plan_and_seed() {
        let mut simulation = example();
        let mut result = SimulationResult::from_building(simulation.building()).unwrap();
        let before = result.clone();
        let explicit: Vec<_> = simulation.building().plan().connections.iter().map(|c| c.explicit_width).collect();

        let mut form = SettingsForm::new(&simulation.building().plan().params);
        form.texts[index("flujo_puerta")] = "2".to_owned();
        form.texts[index("ancho_resto")] = "1,2".to_owned();
        assert!(apply(&mut form, &mut simulation, &mut result));
        assert_eq!(form.error, None);

        let building = simulation.building();
        assert_eq!(building.seed(), 2026);
        assert_eq!(building.plan().params.flujo_puerta, 2.0);
        // Puerta a la calle: s = 1/(2 * 0,8).
        let street = &building.doors()[building.street_door(ExitKind::Main).unwrap()];
        assert!((street.service - 1.0 / (2.0 * 0.8)).abs() < 1e-12);
        // ancho_resto solo cambia las puertas sin ancho propio en el TOML.
        for (connection, &explicit) in building.plan().connections.iter().zip(&explicit) {
            if let Some(width) = connection.width {
                if explicit {
                    assert_ne!(width, 1.2);
                } else {
                    assert_eq!(width, 1.2);
                }
            }
        }
        assert!(explicit.iter().any(|&e| e), "el ejemplo tiene puertas con ancho propio");
        // Nueva réplica completa desde t = 0 y nuevo resultado.
        assert_eq!(simulation.frames()[0].time, 0);
        assert_eq!(result, SimulationResult::from_building(building).unwrap());
        assert_eq!(result.seed, before.seed);
        assert_ne!(result.t100, before.t100);

        // Volver a los predeterminados reproduce la réplica original.
        form.restore_defaults();
        assert!(apply(&mut form, &mut simulation, &mut result));
        assert_eq!(result, before);
    }
}
