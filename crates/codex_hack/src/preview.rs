//! Vista previa: qué haría `Ctrl+Enter` con la línea, antes de apretarlo. Solo lee.
//!
//! Sale de [`decide`] y [`parse_command`], las mismas que usa al aplicar, así que las reglas están
//! en un solo lugar. Nunca dice si el `id` es el que espera un mecanismo (D-206).

use bevy::prelude::*;
use codex_core::{Hand, Inventory, Player, PourMaterial};

use crate::{
    HackMode,
    editor::{Energy, Kind, NewElement, Stock, apply_code, decide},
    input::InputLine,
    scan_command::{Command, is_command, parse_command, run_command},
};

/// Qué se haría y cuánta Energy cuesta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Planned {
    pub text: String,
    pub cost: u32,
}

/// La vista previa de la línea actual; `None` si no se puede aplicar o el modo está cerrado.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct Preview(pub Option<Planned>);

/// La vista previa de `line` con `energy` y `stock`. `Some` solo si aplicarla saldría bien.
pub(crate) fn plan(line: &str, energy: u32, stock: &Stock) -> Option<Planned> {
    if is_command(line) {
        return match parse_command(line) {
            Ok(Command::Scan) => Some(Planned {
                text: "Escanea alrededor · sin costo".to_string(),
                cost: 0,
            }),
            Err(_) => None,
        };
    }
    let decision = decide(line, energy, stock);
    let element = decision.element?;
    Some(Planned {
        text: describe(&element, decision.cost),
        cost: decision.cost,
    })
}

/// La frase de la vista previa: qué aparece y qué se gasta.
fn describe(element: &NewElement, cost: u32) -> String {
    let paid = if cost > 0 {
        format!("-{cost} Energy")
    } else {
        "sin costo".to_string()
    };
    if let Some(material) = element.material {
        let (name, from) = match material {
            PourMaterial::Water => ("agua", "del frasco"),
            PourMaterial::Sand => ("arena", "de la bolsa"),
            PourMaterial::Ash => ("ceniza", "de la bolsa"),
        };
        return format!("Derrama {name} delante tuyo · {paid} y {name} {from}");
    }
    if let Some(body) = element.body {
        let name = body.props().name.to_lowercase();
        return format!("Crea un div de {name} delante tuyo · {paid} y 1 {name}");
    }
    let what = match element.kind {
        Kind::Button => "botón",
        Kind::Div => "div",
    };
    format!("Crea un {what} delante tuyo · {paid}")
}

/// El jugador, con lo que tiene para fabricar.
type Maker<'w, 's> = Query<'w, 's, (&'static Hand, &'static Inventory), With<Player>>;

/// Recalcula la vista previa. Con el modo cerrado o sin jugador no hay ninguna.
pub(crate) fn refresh_preview(
    mode: Res<HackMode>,
    line: Res<InputLine>,
    energy: Res<Energy>,
    player: Maker,
    mut preview: ResMut<Preview>,
) {
    let next = match player.single() {
        Ok((hand, inventory)) if *mode == HackMode::Open => {
            plan(&line.0, energy.0, &Stock::of(hand, inventory))
        }
        _ => None,
    };
    preview.set_if_neq(Preview(next));
}

pub(crate) struct PreviewPlugin;

impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preview>()
            .add_systems(Update, refresh_preview.after(apply_code).after(run_command));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{LastResult, decide};
    use crate::testing::*;
    use codex_core::{Container, ContainerKind, Discovered, Fill, Happened, Material};

    /// Todo lo necesario para fabricar: las unidades y el recipiente con `material`.
    fn stock(material: PourMaterial) -> Stock {
        Stock {
            units: vec![(Material::Wood, 2), (Material::Stone, 2)],
            hand: Some(Fill {
                material,
                drops: 256,
            }),
        }
    }

    const TABLE: [(&str, PourMaterial, &str, u32); 8] = [
        (
            r#"<button id="a">x</button>"#,
            PourMaterial::Water,
            "Crea un botón delante tuyo · -1 Energy",
            1,
        ),
        (
            "<div></div>",
            PourMaterial::Water,
            "Crea un div delante tuyo · sin costo",
            0,
        ),
        (
            r#"<div data-material="wood"></div>"#,
            PourMaterial::Water,
            "Crea un div de madera delante tuyo · -3 Energy y 1 madera",
            3,
        ),
        (
            r#"<div data-material="stone"></div>"#,
            PourMaterial::Water,
            "Crea un div de piedra delante tuyo · -3 Energy y 1 piedra",
            3,
        ),
        (
            r#"<div data-material="water"></div>"#,
            PourMaterial::Water,
            "Derrama agua delante tuyo · -3 Energy y agua del frasco",
            3,
        ),
        (
            r#"<div data-material="sand"></div>"#,
            PourMaterial::Sand,
            "Derrama arena delante tuyo · -3 Energy y arena de la bolsa",
            3,
        ),
        (
            r#"<div data-material="ash"></div>"#,
            PourMaterial::Ash,
            "Derrama ceniza delante tuyo · -3 Energy y ceniza de la bolsa",
            3,
        ),
        (
            "/scan",
            PourMaterial::Water,
            "Escanea alrededor · sin costo",
            0,
        ),
    ];

    #[test]
    fn each_line_says_what_it_makes_and_costs() {
        for (line, material, text, cost) in TABLE {
            let planned = plan(line, 10, &stock(material));
            assert_eq!(
                planned,
                Some(Planned {
                    text: text.to_string(),
                    cost
                }),
                "{line}"
            );
        }
    }

    #[test]
    fn the_cost_is_the_one_decide_charges() {
        for (line, material, ..) in TABLE.into_iter().filter(|r| !r.0.starts_with('/')) {
            let cost = plan(line, 10, &stock(material)).unwrap().cost;
            assert_eq!(cost, decide(line, 10, &stock(material)).cost, "{line}");
        }
    }

    #[test]
    fn the_id_never_changes_the_preview() {
        let of = |id: &str| {
            plan(
                &format!(r#"<button id="{id}"></button>"#),
                10,
                &Stock::default(),
            )
        };
        assert_eq!(of("gatebtn"), of("gate-btn"));
        assert_eq!(of("gatebtn"), of("light-btn"));
    }

    #[test]
    fn what_cannot_be_applied_has_no_preview() {
        let empty = Stock::default();
        for line in ["", "   ", "<button", "<p></p>", "/nada"] {
            assert_eq!(plan(line, 10, &empty), None, "{line:?}");
        }
        assert_eq!(plan("<button></button>", 0, &empty), None);
        assert_eq!(
            plan(r#"<div data-material="wood"></div>"#, 10, &empty),
            None
        );
    }

    fn preview(app: &App) -> Option<Planned> {
        app.world().resource::<Preview>().0.clone()
    }

    #[test]
    fn losing_energy_removes_the_preview() {
        let mut app = app();
        spawn_player(&mut app);
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "<button></button>");
        assert!(preview(&app).is_some());
        app.world_mut().resource_mut::<Energy>().0 = 0;
        app.update();
        assert_eq!(preview(&app), None);
    }

    #[derive(Resource, Default)]
    struct Told(usize);

    fn count(
        mut happened: MessageReader<Happened>,
        mut found: MessageReader<Discovered>,
        mut told: ResMut<Told>,
    ) {
        told.0 += happened.read().count() + found.read().count();
    }

    #[test]
    fn typing_changes_nothing_else() {
        let mut app = app();
        app.init_resource::<Told>().add_systems(Last, count);
        spawn_player(&mut app);
        let jar = Container {
            kind: ContainerKind::Jar,
            fill: Some(Fill {
                material: PourMaterial::Water,
                drops: 256,
            }),
        };
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(player).insert((
            Hand::Equipped(jar),
            Inventory {
                units: vec![(Material::Wood, 2)],
                ..default()
            },
        ));
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, r#"<div data-material="water"></div>"#);
        app.update();
        assert!(preview(&app).is_some());
        assert_eq!(*app.world().resource::<Energy>(), Energy::default());
        assert_eq!(app.world().resource::<LastResult>().0, None);
        assert_eq!(app.world().get::<Hand>(player), Some(&Hand::Equipped(jar)));
        assert_eq!(
            app.world().get::<Inventory>(player).unwrap().units,
            [(Material::Wood, 2)]
        );
        assert_eq!(app.world().resource::<Told>().0, 0);
    }

    #[test]
    fn applying_or_closing_clears_it() {
        let mut app = app();
        spawn_player(&mut app);
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "<div></div>");
        assert!(preview(&app).is_some());
        ctrl_enter(&mut app);
        assert_eq!(preview(&app), None);
        type_text(&mut app, "<div></div>");
        assert!(preview(&app).is_some());
        tap(&mut app, KeyCode::Escape);
        assert_eq!(preview(&app), None);
    }
}
