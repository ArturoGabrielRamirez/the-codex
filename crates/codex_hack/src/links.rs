//! Las etiquetas `escucha` y `evento` de un mecanismo, y la línea que lo une con su control.

use crate::HackMode;
use crate::card::{CardArea, Scene, bar, draw_card};
use crate::editor::Created;
use crate::place::{dashes, elbow, free_spot};
use crate::theme::*;
use bevy::prelude::*;
use codex_core::{GateState, Inspectable, Inspected, LightPanelState, ListenEvent, Listens};

const TAG_SIZE: f32 = 14.;
/// Aire de una etiqueta a cada lado del texto y arriba y abajo.
const TAG_PADDING: Vec2 = Vec2::new(6., 3.);

/// Una etiqueta de un mecanismo.
#[derive(Component)]
pub(crate) struct Tag;

/// Un tramo de línea: punteado de una etiqueta al mecanismo, continuo del mecanismo a su control.
#[derive(Component)]
pub(crate) struct LinkPiece {
    pub solid: bool,
}

/// Si el mecanismo ya reaccionó a su control.
fn responded(gate: Option<&GateState>, light: Option<&LightPanelState>) -> bool {
    gate == Some(&GateState::Open) || light == Some(&LightPanelState::On)
}

type Mechanism<'a> = (
    Entity,
    Option<&'a Listens>,
    Option<&'a ListenEvent>,
    Option<&'a GateState>,
    Option<&'a LightPanelState>,
);

/// Lo que hay que dibujar.
#[derive(PartialEq)]
struct Drawing {
    card: Option<Rect>,
    mechanism: Entity,
    tags: Vec<String>,
    /// Los controles que ya usó.
    controls: Vec<Entity>,
}

pub(crate) struct LinksPlugin;

impl Plugin for LinksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            draw_links
                .after(draw_card)
                .before(bevy::ui::UiSystems::Layout),
        );
    }
}

/// Las etiquetas y líneas del mecanismo elegido, o del que usó el control elegido. Antes de que
/// el mecanismo responda, su control no muestra nada: diría que ese `id` es el correcto.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_links(
    mut commands: Commands,
    mode: Res<HackMode>,
    selected: Query<(Entity, &Inspectable, Has<Created>), With<Inspected>>,
    mechanisms: Query<Mechanism, Or<(With<Listens>, With<ListenEvent>)>>,
    created: Query<(Entity, &Inspectable), With<Created>>,
    scene: Scene,
    card: Res<CardArea>,
    font: Res<HackFont>,
    mut shown: Local<Option<Drawing>>,
    old: Query<Entity, Or<(With<Tag>, With<LinkPiece>)>>,
) {
    let next = (*mode == HackMode::Open)
        .then(|| selected.single().ok())
        .flatten()
        .and_then(|(entity, object, is_control)| {
            let mechanism = if mechanisms.contains(entity) {
                mechanisms.get(entity).ok()?
            } else if is_control {
                mechanisms.iter().find(|(_, listens, _, gate, light)| {
                    listens.is_some_and(|l| l.0 == object.id) && responded(*gate, *light)
                })?
            } else {
                return None;
            };
            let (mechanism, listens, event, gate, light) = mechanism;
            scene.object(mechanism)?;
            let mut tags = Vec::new();
            if let Some(listens) = listens {
                tags.push(format!("escucha id=\"{}\"", listens.0));
            }
            if let Some(event) = event {
                tags.push(format!("{} → {}", event.event, event.action));
            }
            let controls = match listens {
                Some(listens) if responded(gate, light) => created
                    .iter()
                    .filter(|(_, object)| object.id == listens.0)
                    .map(|(entity, _)| entity)
                    .collect(),
                _ => Vec::new(),
            };
            Some(Drawing {
                card: card.0,
                mechanism,
                tags,
                controls,
            })
        });
    if *shown == next {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let Some(next) = next else {
        *shown = None;
        return;
    };
    let Some(mechanism) = scene.object(next.mechanism) else {
        return;
    };

    let mut taken = scene.obstacles();
    taken.extend(next.card);
    for text in &next.tags {
        let size = (Vec2::new(text.chars().count() as f32 * TAG_SIZE * 0.6, TAG_SIZE * 1.2)
            + 2. * TAG_PADDING
            + Vec2::splat(2.))
        .ceil();
        let spot = free_spot(size, mechanism, &taken);
        taken.push(spot);
        let mut node = bar(spot);
        node.padding = UiRect::axes(Val::Px(TAG_PADDING.x), Val::Px(TAG_PADDING.y));
        node.border = UiRect::all(Val::Px(1.));
        commands.spawn((
            Tag,
            label(text, TAG_SIZE, MISSING, &font.0),
            TextLayout::new_with_no_wrap(),
            node,
            BackgroundColor(BACKDROP),
            BorderColor::all(MISSING),
            GlobalZIndex(8),
        ));
        for piece in elbow(spot, mechanism).into_iter().flat_map(dashes) {
            commands.spawn(line(piece, false));
        }
    }
    for control in next.controls.iter().filter_map(|e| scene.object(*e)) {
        for piece in elbow(control, mechanism) {
            commands.spawn(line(piece, true));
        }
    }
    *shown = Some(next);
}

fn line(piece: Rect, solid: bool) -> impl Bundle {
    (
        LinkPiece { solid },
        bar(piece),
        BackgroundColor(if solid { SELECTED } else { MISSING }),
        GlobalZIndex(7),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::tests::{object, open, scene};
    use crate::editor::{Created, Kind};
    use crate::testing::*;

    fn mechanism(app: &mut App, x: f32) -> Entity {
        let gate = object(app, "GATE_01", x);
        app.world_mut().entity_mut(gate).insert((
            Listens("gate-btn".into()),
            ListenEvent {
                event: "click",
                action: "abrir".into(),
            },
            GateState::Closed,
        ));
        gate
    }

    fn control(app: &mut App, id: &str, x: f32) -> Entity {
        let button = object(app, id, x);
        app.world_mut().entity_mut(button).insert(Created {
            kind: Kind::Button,
            serial: 1,
        });
        button
    }

    /// Marca `target` y deja que se dibuje.
    fn select(app: &mut App, target: Entity) {
        let world = app.world_mut();
        let marked: Vec<Entity> = world
            .query_filtered::<Entity, With<Inspected>>()
            .iter(world)
            .collect();
        for e in marked {
            world.entity_mut(e).remove::<Inspected>();
        }
        world.entity_mut(target).insert(Inspected);
        app.update();
    }

    fn tags(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut all: Vec<String> = world
            .query_filtered::<&Text, With<Tag>>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect();
        all.sort();
        all
    }

    /// Cuántos tramos punteados y cuántos continuos hay.
    fn pieces(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let all: Vec<bool> = world
            .query::<&LinkPiece>()
            .iter(world)
            .map(|p| p.solid)
            .collect();
        let solid = all.iter().filter(|s| **s).count();
        (all.len() - solid, solid)
    }

    const GATE_TAGS: [&str; 2] = ["click → abrir", "escucha id=\"gate-btn\""];

    fn answer(app: &mut App, gate: Entity) {
        *app.world_mut().get_mut::<GateState>(gate).unwrap() = GateState::Open;
        app.update();
    }

    #[test]
    fn a_mechanism_shows_what_it_listens_for() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        open(&mut app);
        select(&mut app, gate);
        assert_eq!(tags(&mut app), GATE_TAGS);
        let (dashed, solid) = pieces(&mut app);
        assert!(dashed > 0);
        assert_eq!(solid, 0);
    }

    #[test]
    fn without_a_listener_there_are_no_tags() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        open(&mut app);
        assert!(tags(&mut app).is_empty());
        assert_eq!(pieces(&mut app), (0, 0));
    }

    #[test]
    fn right_and_wrong_ids_look_the_same_before_pressing() {
        let look = |id: &str, on_control: bool| {
            let mut app = scene();
            let gate = mechanism(&mut app, 200.);
            let button = control(&mut app, id, 80.);
            open(&mut app);
            select(&mut app, if on_control { button } else { gate });
            (tags(&mut app), pieces(&mut app))
        };
        for on_control in [false, true] {
            assert_eq!(look("gate-btn", on_control), look("gatebtn", on_control));
        }
        assert_eq!(look("gate-btn", true), (Vec::new(), (0, 0)));
    }

    #[test]
    fn the_link_turns_solid_after_the_mechanism_answers() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        control(&mut app, "gate-btn", 80.);
        control(&mut app, "gatebtn", -150.);
        open(&mut app);
        select(&mut app, gate);
        assert_eq!(pieces(&mut app).1, 0);
        answer(&mut app, gate);
        let (dashed, solid) = pieces(&mut app);
        assert!(dashed > 0 && (1..=2).contains(&solid), "{dashed} {solid}");
    }

    #[test]
    fn the_control_shows_the_link_after_the_answer() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        let button = control(&mut app, "gate-btn", 80.);
        let wrong = control(&mut app, "gatebtn", -150.);
        open(&mut app);
        answer(&mut app, gate);
        select(&mut app, button);
        assert_eq!(tags(&mut app), GATE_TAGS);
        assert!(pieces(&mut app).1 > 0);
        select(&mut app, wrong);
        assert!(tags(&mut app).is_empty());
        assert_eq!(pieces(&mut app), (0, 0));
    }

    #[test]
    fn a_light_panel_answers_by_turning_on() {
        assert!(!responded(None, Some(&LightPanelState::Off)));
        assert!(responded(None, Some(&LightPanelState::On)));
        assert!(!responded(Some(&GateState::Closed), None));
        assert!(!responded(None, None));
    }

    #[test]
    fn a_hidden_mechanism_has_no_tags() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        let button = control(&mut app, "gate-btn", 80.);
        app.world_mut().entity_mut(gate).insert(Visibility::Hidden);
        *app.world_mut().get_mut::<GateState>(gate).unwrap() = GateState::Open;
        open(&mut app);
        select(&mut app, button);
        assert!(tags(&mut app).is_empty());
        assert_eq!(pieces(&mut app), (0, 0));
    }

    #[test]
    fn moving_the_selection_removes_old_pieces() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        let other = object(&mut app, "A", 80.);
        open(&mut app);
        select(&mut app, gate);
        assert!(!tags(&mut app).is_empty());
        select(&mut app, other);
        assert!(tags(&mut app).is_empty());
        assert_eq!(pieces(&mut app), (0, 0));
        select(&mut app, gate);
        assert_eq!(tags(&mut app), GATE_TAGS);
    }

    #[test]
    fn closing_removes_everything() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        open(&mut app);
        select(&mut app, gate);
        tap(&mut app, KeyCode::Escape);
        assert!(tags(&mut app).is_empty());
        assert_eq!(pieces(&mut app), (0, 0));
    }
}
