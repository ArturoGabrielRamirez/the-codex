//! La tarjeta: el HTML y los datos del objeto elegido, junto a él y sin tapar a nadie.

use crate::HackMode;
use crate::console::token_color;
use crate::editor::shown_id;
use crate::place::{AREA, HUD, elbow, free_spot, screen_rect};
use crate::scanner::Selection;
use crate::theme::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use codex_core::{HtmlSource, Inspectable, Inspected, ListenerScript, Player, Stamina, Unscanned};
use codex_html::TokenKind;

/// Caracteres por renglón de HTML.
const COLS: usize = 34;
/// Hasta este largo el HTML va en letra grande.
const BIG_COLS: usize = 28;
/// Ancho de un carácter y alto de un renglón de JetBrains Mono, por punto de letra.
const ADVANCE: f32 = 0.6;
const LEADING: f32 = 1.2;
const DATA_SIZE: f32 = 14.;
const PADDING: f32 = 10.;
const BORDER_PX: f32 = 2.;
/// Alto de la raya entre el HTML y los datos, con su aire.
const RULE: f32 = 13.;
/// En la slice el código de un listener no se muestra (D-171).
const UNREADABLE_SCRIPT: &str = "script ???";

/// La tarjeta.
#[derive(Component)]
pub(crate) struct CardRoot;

#[derive(Component)]
pub(crate) struct CardHtml;

#[derive(Component)]
pub(crate) struct CardData;

/// `1 de 5`: el lugar del objeto en el orden de `↑ ↓`.
#[derive(Component)]
pub(crate) struct CardPosition;

/// Un tramo de la línea de la tarjeta al objeto.
#[derive(Component)]
pub(crate) struct CardLine;

/// Dónde está la tarjeta, para que lo demás no la tape. `None` si no se ve.
#[derive(Resource, Default)]
pub(crate) struct CardArea(pub Option<Rect>);

/// Tamaño de un sprite en pantalla.
pub(crate) fn sprite_size(
    sprite: &Sprite,
    scale: Vec3,
    images: Option<&Assets<Image>>,
    layouts: Option<&Assets<TextureAtlasLayout>>,
) -> Option<Vec2> {
    let size = sprite.custom_size.or_else(|| {
        let atlas = sprite.texture_atlas.as_ref();
        match atlas {
            Some(atlas) => atlas.texture_rect(layouts?).map(|r| r.size().as_vec2()),
            None => images?.get(&sprite.image).map(Image::size_f32),
        }
    })?;
    Some(size * scale.truncate().abs())
}

type SceneObject<'a> = (
    Entity,
    &'a Transform,
    Option<&'a Sprite>,
    Has<Unscanned>,
    Option<&'a Visibility>,
);

/// Dónde están, en la interfaz, el jugador y los objetos que se ven.
#[derive(SystemParam)]
pub(crate) struct Scene<'w, 's> {
    player: Query<
        'w,
        's,
        (
            &'static Transform,
            &'static Sprite,
            Option<&'static Stamina>,
        ),
        With<Player>,
    >,
    objects: Query<'w, 's, SceneObject<'static>, With<Inspectable>>,
    images: Option<Res<'w, Assets<Image>>>,
    layouts: Option<Res<'w, Assets<TextureAtlasLayout>>>,
}

impl Scene<'_, '_> {
    fn rect(&self, transform: &Transform, sprite: Option<&Sprite>) -> Rect {
        let size = sprite
            .and_then(|sprite| {
                sprite_size(
                    sprite,
                    transform.scale,
                    self.images.as_deref(),
                    self.layouts.as_deref(),
                )
            })
            .unwrap_or(Vec2::splat(20.));
        screen_rect(transform.translation.truncate(), size)
    }

    /// El lugar de un objeto, si se ve: lo oculto y lo no escaneado no cuentan.
    pub(crate) fn object(&self, entity: Entity) -> Option<Rect> {
        let (_, transform, sprite, unscanned, visibility) = self.objects.get(entity).ok()?;
        let seen = !unscanned && !matches!(visibility, Some(Visibility::Hidden));
        seen.then(|| self.rect(transform, sprite))
    }

    /// Lo que ningún cartel puede tapar.
    pub(crate) fn obstacles(&self) -> Vec<Rect> {
        let mut taken = vec![HUD];
        for (transform, sprite, stamina) in &self.player {
            let player = self.rect(transform, Some(sprite));
            taken.push(player);
            // La barra de aguante, a la izquierda del jugador mientras no está llena.
            if stamina.is_some_and(|s| !s.is_full()) {
                let right = player.min.x - 6.;
                let middle = player.center().y;
                taken.push(Rect::new(right - 4., middle - 18., right, middle + 18.));
            }
        }
        taken.extend(
            self.objects
                .iter()
                .filter_map(|(entity, ..)| self.object(entity)),
        );
        taken
    }
}

/// Lo que dice la tarjeta.
#[derive(PartialEq)]
pub(crate) struct Content {
    entity: Entity,
    html: Vec<Vec<(String, TokenKind)>>,
    data: String,
    position: String,
}

impl Content {
    fn html_size(&self) -> f32 {
        if widest(&self.html) <= BIG_COLS {
            18.
        } else {
            16.
        }
    }

    fn size(&self) -> Vec2 {
        let size = self.html_size();
        let last = self.data.lines().last().map_or(0, |l| l.chars().count());
        let data = self
            .data
            .lines()
            .map(|l| l.chars().count())
            .chain([last + 3 + self.position.chars().count()])
            .max()
            .unwrap_or(0);
        let width =
            (widest(&self.html) as f32 * size * ADVANCE).max(data as f32 * DATA_SIZE * ADVANCE);
        let height = self.html.len() as f32 * size * LEADING
            + RULE
            + self.data.lines().count() as f32 * DATA_SIZE * LEADING;
        (Vec2::new(width, height) + Vec2::splat(2. * (PADDING + BORDER_PX))).ceil()
    }
}

fn widest(rows: &[Vec<(String, TokenKind)>]) -> usize {
    rows.iter()
        .map(|row| row.iter().map(|(t, _)| t.chars().count()).sum())
        .max()
        .unwrap_or(0)
}

fn content(
    entity: Entity,
    object: &Inspectable,
    html: Option<&HtmlSource>,
    script: bool,
    position: Option<(usize, usize)>,
) -> Content {
    let html = match html {
        Some(source) => codex_html::layout(&source.0, COLS),
        None => vec![vec![(
            format!("id \"{}\"", shown_id(&object.id)),
            TokenKind::Text,
        )]],
    };
    let mut data = format!("material {}\ndureza {}", object.material, object.hardness);
    if script {
        data.push_str("   ");
        data.push_str(UNREADABLE_SCRIPT);
    }
    Content {
        entity,
        html,
        data,
        position: position.map_or(String::new(), |(at, of)| format!("{at} de {of}")),
    }
}

pub(crate) struct CardPlugin;

impl Plugin for CardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardArea>()
            .add_systems(Startup, spawn_card)
            // Después de elegir y de crear, y antes de que se acomode la interfaz.
            .add_systems(PostUpdate, draw_card.before(bevy::ui::UiSystems::Layout));
    }
}

fn spawn_card(mut commands: Commands, font: Res<HackFont>) {
    let font = &font.0;
    commands
        .spawn((
            CardRoot,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(PADDING)),
                border: UiRect::all(Val::Px(BORDER_PX)),
                ..default()
            },
            BackgroundColor(BACKDROP),
            BorderColor::all(SELECTED),
            GlobalZIndex(8),
        ))
        .with_children(|card| {
            card.spawn((
                CardHtml,
                label("", 18., VALUE, font),
                TextLayout::new_with_no_wrap(),
            ));
            card.spawn((
                Node {
                    height: Val::Px(1.),
                    margin: UiRect::vertical(Val::Px((RULE - 1.) / 2.)),
                    ..default()
                },
                BackgroundColor(DATA_BORDER),
            ));
            card.spawn((
                CardData,
                label("", DATA_SIZE, VALUE, font),
                TextLayout::new_with_no_wrap(),
            ));
            card.spawn((
                CardPosition,
                label("", DATA_SIZE, SECONDARY, font),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(PADDING),
                    bottom: Val::Px(PADDING),
                    ..default()
                },
            ));
        });
}

pub(crate) type Selected<'a> = (
    Entity,
    &'a Inspectable,
    Option<&'a HtmlSource>,
    Has<ListenerScript>,
);

/// Escribe la tarjeta y la ubica. Solo cuando cambia lo que dice.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn draw_card(
    mut commands: Commands,
    mode: Res<HackMode>,
    selection: Res<Selection>,
    selected: Query<Selected, With<Inspected>>,
    scene: Scene,
    font: Res<HackFont>,
    mut area: ResMut<CardArea>,
    mut shown: Local<Option<Content>>,
    // Adónde llega la línea dibujada.
    mut joined: Local<Option<Rect>>,
    mut card: Single<&mut Node, With<CardRoot>>,
    html_text: Single<Entity, With<CardHtml>>,
    mut data: Single<&mut Text, (With<CardData>, Without<CardPosition>)>,
    mut position: Single<&mut Text, (With<CardPosition>, Without<CardData>)>,
    lines: Query<Entity, With<CardLine>>,
) {
    let next = (*mode == HackMode::Open)
        .then(|| selected.single().ok())
        .flatten()
        .map(|(entity, object, html, script)| {
            content(entity, object, html, script, selection.position())
        });
    let anchor = next.as_ref().and_then(|next| scene.object(next.entity));
    if *shown == next {
        // Mismo contenido: la tarjeta se queda y solo la línea sigue al objeto que se mueve.
        if *joined != anchor {
            for line in &lines {
                commands.entity(line).despawn();
            }
            if let (Some(spot), Some(anchor)) = (area.0, anchor) {
                join(&mut commands, spot, anchor);
            }
            *joined = anchor;
        }
        return;
    }
    for line in &lines {
        commands.entity(line).despawn();
    }
    let Some(next) = next else {
        card.display = Display::None;
        area.0 = None;
        *shown = None;
        return;
    };

    commands.entity(*html_text).despawn_children();
    let size = next.html_size();
    commands.entity(*html_text).with_children(|text| {
        for (row, spans) in next.html.iter().enumerate() {
            for (i, (span, kind)) in spans.iter().enumerate() {
                let start = if row > 0 && i == 0 { "\n" } else { "" };
                text.spawn((
                    TextSpan::new(format!("{start}{span}")),
                    TextFont::from(font.0.clone()).with_font_size(size),
                    TextColor(token_color(*kind)),
                ));
            }
        }
    });
    data.0.clone_from(&next.data);
    position.0.clone_from(&next.position);

    let card_size = next.size();
    let middle = Rect::from_center_size(AREA.center(), Vec2::ZERO);
    let spot = free_spot(card_size, anchor.unwrap_or(middle), &scene.obstacles());
    card.display = Display::Flex;
    card.left = Val::Px(spot.min.x);
    card.top = Val::Px(spot.min.y);
    card.width = Val::Px(card_size.x);
    card.height = Val::Px(card_size.y);
    area.0 = Some(spot);
    if let Some(anchor) = anchor {
        join(&mut commands, spot, anchor);
    }
    *joined = anchor;
    *shown = Some(next);
}

/// La línea de la tarjeta a su objeto.
fn join(commands: &mut Commands, card: Rect, object: Rect) {
    for piece in elbow(card, object) {
        commands.spawn((
            CardLine,
            bar(piece),
            BackgroundColor(SELECTED),
            GlobalZIndex(7),
        ));
    }
}

/// Un rectángulo lleno de la interfaz, para las líneas.
pub(crate) fn bar(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect.min.x),
        top: Val::Px(rect.min.y),
        width: Val::Px(rect.width()),
        height: Val::Px(rect.height()),
        ..default()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::testing::*;
    use codex_core::ListenerScript;

    /// Un objeto de 40×40 apoyado en el suelo, en `x`.
    pub(crate) fn object(app: &mut App, id: &str, x: f32) -> Entity {
        app.world_mut()
            .spawn((
                Inspectable {
                    id: id.to_string().into(),
                    material: "Piedra",
                    hardness: 60,
                },
                Transform::from_xyz(x, -76., 0.),
                Sprite::from_color(Color::WHITE, Vec2::splat(40.)),
            ))
            .id()
    }

    /// El jugador en el origen del suelo y el modo abierto sobre lo que haya en `objects`.
    pub(crate) fn open(app: &mut App) {
        app.update();
        tap(app, KeyCode::Tab);
        app.update();
    }

    pub(crate) fn scene() -> App {
        let mut app = app();
        app.world_mut().spawn((
            codex_core::Player,
            Transform::from_xyz(0., -63., 0.),
            Sprite::from_color(Color::WHITE, Vec2::new(36., 66.)),
        ));
        app
    }

    pub(crate) fn area(app: &App) -> Option<Rect> {
        app.world().resource::<CardArea>().0
    }

    /// El texto de la entidad con `M`, con sus tramos.
    fn read<M: Component>(app: &mut App) -> String {
        let world = app.world_mut();
        let (entity, mut out) = world
            .query_filtered::<(Entity, &Text), With<M>>()
            .single(world)
            .map(|(e, t)| (e, t.0.clone()))
            .unwrap();
        if let Some(children) = world.get::<Children>(entity) {
            for child in children.iter() {
                if let Some(span) = world.get::<TextSpan>(child) {
                    out.push_str(&span.0);
                }
            }
        }
        out
    }

    fn marked(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap()
    }

    fn shown(app: &mut App) -> bool {
        display::<CardRoot>(app) == Display::Flex
    }

    fn covers(a: Rect, b: Rect) -> bool {
        !a.intersect(b).is_empty()
    }

    #[test]
    fn closing_or_losing_the_object_hides_the_card() {
        let mut app = app();
        assert!(!shown(&mut app));
        tap(&mut app, KeyCode::Tab);
        assert!(shown(&mut app));
        tap(&mut app, KeyCode::Escape);
        assert!(!shown(&mut app));
        assert_eq!(area(&app), None);
        tap(&mut app, KeyCode::Tab);
        let e = marked(&mut app);
        app.world_mut().entity_mut(e).remove::<Inspected>();
        app.update();
        assert!(!shown(&mut app));
        assert_eq!(area(&app), None);
        let world = app.world_mut();
        assert_eq!(world.query::<&CardLine>().iter(world).count(), 0);
        // Sin objeto igual se puede escribir.
        type_text(&mut app, "ls");
        assert_eq!(line(&app), "ls");
    }

    #[test]
    fn the_card_shows_the_object_and_its_data() {
        let mut app = app();
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(HtmlSource(r#"<div id="TEST_001">???</div>"#.into()));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(
            read::<CardHtml>(&mut app),
            "<div id=\"TEST_001\">\n  ???\n</div>"
        );
        assert_eq!(read::<CardData>(&mut app), "material Madera\ndureza 25");
        // Sigue los cambios, también los hechos con el modo cerrado.
        app.world_mut().get_mut::<Inspectable>(e).unwrap().hardness = 40;
        app.update();
        assert_eq!(read::<CardData>(&mut app), "material Madera\ndureza 40");
        tap(&mut app, KeyCode::Escape);
        app.world_mut().get_mut::<Inspectable>(e).unwrap().hardness = 60;
        tap(&mut app, KeyCode::Tab);
        assert_eq!(read::<CardData>(&mut app), "material Madera\ndureza 60");
    }

    #[test]
    fn without_html_it_shows_the_id() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(read::<CardHtml>(&mut app), "id \"TEST_001\"");
    }

    #[test]
    fn an_element_without_id_says_so() {
        let mut app = app();
        let e = marked(&mut app);
        app.world_mut().get_mut::<Inspectable>(e).unwrap().id = "".into();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(read::<CardHtml>(&mut app), "id \"(sin id)\"");
    }

    #[test]
    fn a_script_shows_question_marks_never_the_code() {
        let mut app = app();
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(ListenerScript(r#"document.getElementById("x")"#.into()));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(
            read::<CardData>(&mut app),
            "material Madera\ndureza 25   script ???"
        );
        let world = app.world_mut();
        let mut spans = world.query::<&TextSpan>();
        let mut texts = world.query::<&Text>();
        let leaked = spans
            .iter(world)
            .map(|s| s.0.clone())
            .chain(texts.iter(world).map(|t| t.0.clone()))
            .any(|t| t.contains("getElementById"));
        assert!(!leaked, "el script no se muestra en la slice (D-171)");
    }

    #[test]
    fn the_position_follows_the_arrows() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        object(&mut app, "B", -220.);
        open(&mut app);
        assert_eq!(read::<CardPosition>(&mut app), "1 de 2");
        let first = area(&app).unwrap();
        tap(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(read::<CardPosition>(&mut app), "2 de 2");
        assert_ne!(area(&app).unwrap(), first);
    }

    #[test]
    fn the_card_leaves_the_player_and_objects_free() {
        let mut app = scene();
        for (i, x) in [60., 120., 180., -80., -140.].into_iter().enumerate() {
            object(&mut app, &format!("O{i}"), x);
        }
        open(&mut app);
        let card = area(&app).unwrap();
        let player = crate::place::screen_rect(Vec2::new(0., -63.), Vec2::new(36., 66.));
        assert!(!covers(card, player), "{card:?}");
        for x in [60., 120., 180., -80., -140.] {
            let other = crate::place::screen_rect(Vec2::new(x, -76.), Vec2::splat(40.));
            assert!(!covers(card, other), "{card:?} {other:?}");
        }
        let world = app.world_mut();
        assert!(world.query::<&CardLine>().iter(world).count() > 0);
    }

    #[test]
    fn a_hidden_object_does_not_move_the_card() {
        let place = |hidden: bool| {
            let mut app = scene();
            object(&mut app, "A", 80.);
            open(&mut app);
            let free = area(&app).unwrap();
            let mut app = scene();
            object(&mut app, "A", 80.);
            if hidden {
                // Justo donde iría la tarjeta.
                let center = Vec2::new(free.center().x - 480., 270. - free.center().y);
                app.world_mut().spawn((
                    Inspectable {
                        id: "SECRET".into(),
                        material: "Piedra",
                        hardness: 1,
                    },
                    Transform::from_translation(center.extend(0.)),
                    Sprite::from_color(Color::WHITE, free.size()),
                    Visibility::Hidden,
                ));
            }
            open(&mut app);
            area(&app).unwrap()
        };
        assert_eq!(place(true), place(false));
    }

    #[test]
    fn an_eighty_char_element_stays_above_the_console() {
        let mut app = scene();
        let e = object(&mut app, "A", 80.);
        let source = format!(r#"<button id="{}">Abrir</button>"#, "x".repeat(55));
        assert!(source.len() >= 80);
        app.world_mut()
            .entity_mut(e)
            .insert(HtmlSource(source.into()));
        open(&mut app);
        let card = area(&app).unwrap();
        assert!(card.max.y <= crate::place::AREA.max.y, "{card:?}");
        assert!(card.min.x >= 0. && card.max.x <= 960., "{card:?}");
        let html = read::<CardHtml>(&mut app);
        assert!(html.lines().all(|l| l.chars().count() <= 34), "{html}");
    }

    #[test]
    fn it_is_not_placed_again_without_changes() {
        let mut app = scene();
        object(&mut app, "A", 80.);
        let other = object(&mut app, "B", -220.);
        open(&mut app);
        let first = area(&app).unwrap();
        let center = first.center();
        app.world_mut()
            .get_mut::<Transform>(other)
            .unwrap()
            .translation = Vec3::new(center.x - 480., 270. - center.y, 0.);
        app.update();
        assert_eq!(area(&app).unwrap(), first);
    }

    #[test]
    fn the_line_follows_an_object_that_moves_and_the_card_stays() {
        let mut app = scene();
        let e = object(&mut app, "A", 80.);
        open(&mut app);
        let card = area(&app).unwrap();
        let lines = |app: &mut App| {
            let world = app.world_mut();
            let mut all: Vec<String> = world
                .query_filtered::<&Node, With<CardLine>>()
                .iter(world)
                .map(|n| format!("{:?}{:?}{:?}{:?}", n.left, n.top, n.width, n.height))
                .collect();
            all.sort();
            all
        };
        let before = lines(&mut app);
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .x = 140.;
        app.update();
        assert_ne!(lines(&mut app), before);
        assert_eq!(area(&app).unwrap(), card);
    }

    #[test]
    fn all_text_uses_the_hack_font() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        let font = app.world().resource::<HackFont>().0.clone();
        assert_ne!(font, Handle::<Font>::default());
        let world = app.world_mut();
        let fonts: Vec<_> = world
            .query::<&TextFont>()
            .iter(world)
            .map(|f| (f.font.clone(), f.font_size))
            .collect();
        assert!(!fonts.is_empty());
        assert!(fonts.iter().all(|(f, size)| *f == font && *size >= 14.));
    }
}
