//! Lo que se escribe sobre la escena además de la tarjeta: las etiquetas `escucha` y `evento` de un
//! mecanismo, la línea que lo une con su control y el nombre de los demás objetos al alcance.

use crate::HackMode;
use crate::card::{CardArea, Scene, bar, draw_card};
use crate::editor::{Created, shown_id};
use crate::place::{GAP, dashes, elbow, free_spot, name_spot};
use crate::scanner::Selection;
use crate::theme::*;
use bevy::prelude::*;
use codex_core::{GateState, Inspectable, Inspected, LightPanelState, ListenEvent, Listens};

const TAG_SIZE: f32 = 14.;
const NAME_SIZE: f32 = 10.;
/// Lo que se apartan las etiquetas de su mecanismo, para que se vea la línea.
const TAG_REACH: f32 = 24.;
/// Aire de una etiqueta a cada lado del texto y arriba y abajo.
const TAG_PADDING: Vec2 = Vec2::new(6., 3.);

/// Una etiqueta de un mecanismo.
#[derive(Component)]
pub(crate) struct Tag;

/// Un tramo de línea: punteado de una etiqueta al mecanismo, continuo del mecanismo a su control.
#[derive(Component)]
pub(crate) struct LinkPiece {
    #[cfg_attr(not(test), allow(dead_code))]
    pub solid: bool,
}

/// El nombre de un objeto al alcance que no es el elegido.
#[derive(Component)]
pub(crate) struct NameTag;

/// La línea de un nombre que tuvo que subir.
#[derive(Component)]
struct NameLine;

/// Dónde están las etiquetas, para que los nombres no las tapen.
#[derive(Resource, Default)]
struct TagArea(Vec<Rect>);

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
    /// Dónde está el mecanismo: la compuerta se mueve mientras sube.
    mechanism: Rect,
    tags: Vec<String>,
    /// Los controles que ya usó.
    controls: Vec<Rect>,
}

pub(crate) struct LinksPlugin;

impl Plugin for LinksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TagArea>().add_systems(
            PostUpdate,
            (draw_links, draw_names)
                .chain()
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
    mut tag_area: ResMut<TagArea>,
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
            let place = scene.object(mechanism)?;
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
                    .filter_map(|(entity, _)| scene.object(entity))
                    .collect(),
                _ => Vec::new(),
            };
            Some(Drawing {
                card: card.0,
                mechanism: place,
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
    tag_area.0.clear();
    let Some(next) = next else {
        *shown = None;
        return;
    };
    let mechanism = next.mechanism;

    let mut taken = scene.obstacles();
    taken.extend(next.card);
    taken.push(mechanism.inflate(TAG_REACH - GAP));
    for text in &next.tags {
        let size = (Vec2::new(text.chars().count() as f32 * TAG_SIZE * 0.6, TAG_SIZE * 1.2)
            + 2. * TAG_PADDING
            + Vec2::splat(2.))
        .ceil();
        let spot = free_spot(size, mechanism, &taken);
        taken.push(spot);
        tag_area.0.push(spot);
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
    for &control in &next.controls {
        for piece in elbow(control, mechanism) {
            commands.spawn(line(piece, true));
        }
    }
    *shown = Some(next);
}

/// Los nombres, del objeto más cercano al más lejano: cada uno va donde no tape la tarjeta, las
/// etiquetas, otro nombre, un objeto ni el HUD; si no entra, no se muestra.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_names(
    mut commands: Commands,
    mode: Res<HackMode>,
    selection: Res<Selection>,
    selected: Query<(), With<Inspected>>,
    objects: Query<(&Inspectable, Has<Inspected>)>,
    scene: Scene,
    card: Res<CardArea>,
    tags: Res<TagArea>,
    font: Res<HackFont>,
    mut shown: Local<Vec<(Entity, String, Rect, Rect)>>,
    old: Query<Entity, Or<(With<NameTag>, With<NameLine>)>>,
) {
    let mut next = Vec::new();
    if *mode == HackMode::Open && !selected.is_empty() {
        let mut taken = scene.obstacles();
        taken.extend(card.0);
        taken.extend(&tags.0);
        for &entity in selection.ranked() {
            let Ok((object, false)) = objects.get(entity) else {
                continue;
            };
            let Some(rect) = scene.object(entity) else {
                continue;
            };
            let text = shown_id(&object.id).to_string();
            let size = Vec2::new(
                text.chars().count() as f32 * NAME_SIZE * 0.6,
                NAME_SIZE * 1.2,
            )
            .ceil();
            if let Some(spot) = name_spot(size, rect, &taken) {
                taken.push(spot);
                next.push((entity, text, spot, rect));
            }
        }
    }
    if *shown == next {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for (_, text, spot, object) in &next {
        commands.spawn((
            NameTag,
            label(text, NAME_SIZE, NAME, &font.0),
            TextLayout::new_with_no_wrap(),
            bar(*spot),
            GlobalZIndex(8),
        ));
        // Si tuvo que subir, una línea dice de quién es.
        if object.min.y - spot.max.y > NAME_SIZE {
            for piece in elbow(*spot, *object) {
                commands.spawn((NameLine, bar(piece), BackgroundColor(NAME), GlobalZIndex(7)));
            }
        }
    }
    *shown = next;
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
    use crate::card::tests::{area, object, open, scene};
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

    /// Separadas del mecanismo para que la línea punteada se vea.
    #[test]
    fn the_tags_keep_their_distance_from_the_mechanism() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        open(&mut app);
        select(&mut app, gate);
        let gate = crate::place::screen_rect(Vec2::new(200., -76.), Vec2::splat(40.));
        let world = app.world_mut();
        let px = |v: Val| match v {
            Val::Px(px) => px,
            other => panic!("{other:?}"),
        };
        for n in world.query_filtered::<&Node, With<Tag>>().iter(world) {
            let min = Vec2::new(px(n.left), px(n.top));
            let tag = Rect::from_corners(min, min + Vec2::new(px(n.width), px(n.height)));
            assert!(
                tag.intersect(gate.inflate(TAG_REACH - 1.)).is_empty(),
                "{tag:?}"
            );
        }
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

    /// La compuerta sube medio segundo, también con el modo abierto.
    #[test]
    fn tags_and_link_follow_a_mechanism_that_moves() {
        let mut app = scene();
        let gate = mechanism(&mut app, 200.);
        control(&mut app, "gate-btn", 80.);
        open(&mut app);
        answer(&mut app, gate);
        select(&mut app, gate);
        app.world_mut()
            .get_mut::<Transform>(gate)
            .unwrap()
            .translation
            .y = 60.;
        app.update();
        let moved = crate::place::screen_rect(Vec2::new(200., 60.), Vec2::splat(40.));
        let world = app.world_mut();
        let px = |v: Val| match v {
            Val::Px(px) => px,
            other => panic!("{other:?}"),
        };
        let ends: Vec<f32> = world
            .query::<(&LinkPiece, &Node)>()
            .iter(world)
            .filter(|(piece, _)| piece.solid)
            .map(|(_, n)| px(n.top))
            .collect();
        assert!(
            ends.iter().any(|top| (*top - moved.max.y).abs() <= 1.),
            "{ends:?} {moved:?}"
        );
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

    fn names(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut all: Vec<String> = world
            .query_filtered::<&Text, With<NameTag>>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect();
        all.sort();
        all
    }

    fn name_rects(app: &mut App) -> Vec<Rect> {
        let world = app.world_mut();
        let px = |v: Val| match v {
            Val::Px(px) => px,
            other => panic!("{other:?}"),
        };
        world
            .query_filtered::<&Node, With<NameTag>>()
            .iter(world)
            .map(|n| {
                let min = Vec2::new(px(n.left), px(n.top));
                Rect::from_corners(min, min + Vec2::new(px(n.width), px(n.height)))
            })
            .collect()
    }

    #[test]
    fn every_reachable_object_but_the_selected_has_a_name() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        object(&mut app, "B", -130.);
        object(&mut app, "C", -230.);
        open(&mut app);
        assert_eq!(names(&mut app), ["B", "C"]);
        tap(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(names(&mut app), ["A", "C"]);
    }

    #[test]
    fn an_empty_id_is_named_sin_id() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        object(&mut app, "", -230.);
        open(&mut app);
        assert_eq!(names(&mut app), ["(sin id)"]);
    }

    #[test]
    fn names_do_not_overlap() {
        let mut app = scene();
        // El elegido, a la derecha; los otros cuatro, amontonados a la izquierda, fuera de la
        // tarjeta.
        for (i, x) in [60., -100., -145., -190., -235.].into_iter().enumerate() {
            object(&mut app, &format!("WOOD_BOX_{i}"), x);
        }
        open(&mut app);
        let rects = name_rects(&mut app);
        assert!(rects.len() > 1, "{rects:?}");
        let card = area(&app).unwrap();
        for (i, a) in rects.iter().enumerate() {
            assert!(a.intersect(card).is_empty(), "{a:?} {card:?}");
            assert!(a.min.x >= 0. && a.max.x <= 960.);
            for b in &rects[i + 1..] {
                assert!(a.intersect(*b).is_empty(), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn a_name_without_room_is_not_shown() {
        let mut app = scene();
        object(&mut app, "NEAR", -60.);
        object(&mut app, "UNDER", 150.);
        let wall = object(&mut app, "WALL", 150.);
        app.world_mut().entity_mut(wall).insert((
            Transform::from_xyz(150., 4., 0.),
            Sprite::from_color(Color::WHITE, Vec2::new(200., 110.)),
        ));
        open(&mut app);
        assert!(!names(&mut app).contains(&"UNDER".to_string()));
    }

    #[test]
    fn out_of_reach_and_hidden_objects_have_no_name() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        object(&mut app, "FAR", 400.);
        let hidden = object(&mut app, "SECRET", -130.);
        app.world_mut()
            .entity_mut(hidden)
            .insert(Visibility::Hidden);
        let unscanned = object(&mut app, "UNSEEN", -230.);
        app.world_mut()
            .entity_mut(unscanned)
            .insert(codex_core::Unscanned);
        open(&mut app);
        assert!(names(&mut app).is_empty());
    }

    #[test]
    fn closing_removes_the_names() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        object(&mut app, "B", -130.);
        open(&mut app);
        assert!(!names(&mut app).is_empty());
        tap(&mut app, KeyCode::Escape);
        assert!(names(&mut app).is_empty());
    }
}
