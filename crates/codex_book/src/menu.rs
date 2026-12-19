//! El menú del Codex: `C` lo abre con el Hacker Mode cerrado y pausa el mundo.

use bevy::prelude::*;
use codex_core::Simulation;
use codex_hack::{HackFont, HackMode};

use crate::catalog::{Catalog, Entry, Lang};
use crate::registry::Codex;

const BACKDROP: Color = Color::srgba_u8(3, 10, 8, 250);
const BORDER: Color = Color::srgb_u8(60, 200, 140);
const VALUE: Color = Color::srgb_u8(170, 255, 210);
const LABEL: Color = Color::srgb_u8(70, 140, 110);
const SELECTED: Color = Color::srgb_u8(235, 255, 245);
const UNREAD: Color = Color::srgb_u8(255, 200, 90);

#[derive(Resource, Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum BookMode {
    #[default]
    Closed,
    Open,
}

/// Índice de la entrada elegida, contando solo las filas `Row::Entry`.
#[derive(Resource, Default, Debug)]
pub struct Selection(pub usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Heading(Lang),
    Entry { id: String, unread: bool },
    Locked,
}

/// `C` abre (con el Hacker Mode cerrado), `C` o `Esc` cierran, y abrir el Hacker Mode lo cierra.
pub fn next_book_mode(mode: BookMode, hack: HackMode, c: bool, esc: bool) -> BookMode {
    match mode {
        BookMode::Closed if c && hack == HackMode::Closed => BookMode::Open,
        BookMode::Open if hack == HackMode::Open || c || esc => BookMode::Closed,
        other => other,
    }
}

/// Las filas visibles: por idioma un título y sus entradas desbloqueadas en orden de catálogo;
/// las bloqueadas no aparecen, salvo las `teaser`, que se ven como `???`.
pub fn visible_rows(catalog: &Catalog, codex: &Codex) -> Vec<Row> {
    let mut rows = Vec::new();
    for lang in [Lang::Skills, Lang::Html, Lang::Css, Lang::Js, Lang::World] {
        let mut group = Vec::new();
        for e in catalog.entries.iter().filter(|e| e.lang == lang) {
            if codex.is_unlocked(&e.id) {
                group.push(Row::Entry {
                    id: e.id.clone(),
                    unread: codex.is_unread(&e.id),
                });
            } else if e.teaser {
                group.push(Row::Locked);
            }
        }
        if !group.is_empty() {
            rows.push(Row::Heading(lang));
            rows.extend(group);
        }
    }
    rows
}

/// Mueve la selección con vuelta; con la lista vacía queda en 0.
pub fn step_selection(len: usize, current: usize, delta: i32) -> usize {
    if len == 0 {
        return 0;
    }
    (current as i32 + delta).rem_euclid(len as i32) as usize
}

pub fn detail_text(entry: &Entry) -> String {
    let mut text = entry.title.clone();
    for (name, body) in &entry.sections {
        let mark = if name == "En el juego" { "> " } else { "" };
        text.push_str(&format!("\n\n{mark}{name}\n{body}"));
    }
    text
}

fn entry_ids(rows: &[Row]) -> Vec<&str> {
    rows.iter()
        .filter_map(|r| match r {
            Row::Entry { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect()
}

fn lang_name(lang: Lang) -> &'static str {
    match lang {
        Lang::Skills => "HABILIDADES",
        Lang::Html => "HTML",
        Lang::Css => "CSS",
        Lang::Js => "JS",
        Lang::World => "MUNDO",
    }
}

#[derive(Component)]
pub(crate) struct MenuRoot;
#[derive(Component)]
pub(crate) struct ListColumn;
#[derive(Component)]
pub(crate) struct DetailText;

pub(crate) fn update_book_mode(
    keys: Res<ButtonInput<KeyCode>>,
    hack: Res<HackMode>,
    mut mode: ResMut<BookMode>,
) {
    let next = next_book_mode(
        *mode,
        *hack,
        keys.just_pressed(KeyCode::KeyC),
        keys.just_pressed(KeyCode::Escape),
    );
    if next != *mode {
        *mode = next;
    }
}

/// Abrir pausa el mundo. Cerrar con sus teclas lo reanuda; si se cerró porque el Hacker Mode
/// se abrió, el mundo ya está pausado por él y no se toca.
pub(crate) fn sync_book_pause(
    mode: Res<BookMode>,
    hack: Res<HackMode>,
    mut simulation: ResMut<Simulation>,
    mut previous: Local<BookMode>,
) {
    if *mode == *previous {
        return;
    }
    *previous = *mode;
    match *mode {
        BookMode::Open => *simulation = Simulation::Paused,
        BookMode::Closed if *hack == HackMode::Closed => *simulation = Simulation::Running,
        BookMode::Closed => {}
    }
}

pub(crate) fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<BookMode>,
    catalog: Res<Catalog>,
    codex: Res<Codex>,
    mut selection: ResMut<Selection>,
) {
    if *mode != BookMode::Open {
        return;
    }
    let delta =
        keys.just_pressed(KeyCode::ArrowDown) as i32 - keys.just_pressed(KeyCode::ArrowUp) as i32;
    if delta == 0 {
        return;
    }
    let len = entry_ids(&visible_rows(&catalog, &codex)).len();
    selection.0 = step_selection(len, selection.0, delta);
}

pub(crate) fn spawn_menu(mut commands: Commands, font: Res<HackFont>) {
    commands
        .spawn((
            MenuRoot,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(820.),
                    height: Val::Px(480.),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(18.),
                    padding: UiRect::all(Val::Px(14.)),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(BACKDROP),
                BorderColor::all(BORDER),
            ))
            .with_children(|panel| {
                panel.spawn((
                    ListColumn,
                    Node {
                        width: Val::Px(260.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.),
                        ..default()
                    },
                ));
                panel.spawn((
                    DetailText,
                    Text::new(""),
                    TextFont::from(font.0.clone()).with_font_size(15.),
                    TextColor(VALUE),
                    Node {
                        flex_grow: 1.,
                        ..default()
                    },
                ));
            });
        });
}

pub(crate) fn show_menu(mode: Res<BookMode>, mut root: Single<&mut Node, With<MenuRoot>>) {
    let display = if *mode == BookMode::Open {
        Display::Flex
    } else {
        Display::None
    };
    if root.display != display {
        root.display = display;
    }
}

/// Reconstruye lista y detalle. La entrada que se muestra queda leída.
#[allow(clippy::too_many_arguments)]
pub(crate) fn refresh_menu(
    mut commands: Commands,
    mode: Res<BookMode>,
    selection: Res<Selection>,
    catalog: Res<Catalog>,
    mut codex: ResMut<Codex>,
    font: Res<HackFont>,
    column: Single<Entity, With<ListColumn>>,
    mut detail: Single<&mut Text, With<DetailText>>,
) {
    if *mode != BookMode::Open {
        return;
    }
    let ids: Vec<String> = entry_ids(&visible_rows(&catalog, &codex))
        .iter()
        .map(|s| s.to_string())
        .collect();
    let chosen = ids
        .get(selection.0.min(ids.len().saturating_sub(1)))
        .cloned();
    if let Some(id) = &chosen
        && codex.is_unread(id)
    {
        codex.mark_read(id);
    }
    let rows = visible_rows(&catalog, &codex);
    commands.entity(*column).despawn_related::<Children>();
    commands.entity(*column).with_children(|list| {
        for row in &rows {
            let (text, color) = match row {
                Row::Heading(lang) => (lang_name(*lang).to_string(), LABEL),
                Row::Locked => ("  ???".to_string(), LABEL),
                Row::Entry { id, unread } => {
                    let title = catalog.get(id).map_or(id.as_str(), |e| e.title.as_str());
                    let is_chosen = chosen.as_deref() == Some(id.as_str());
                    let cursor = if is_chosen { "> " } else { "  " };
                    let dot = if *unread { " *" } else { "" };
                    let color = if *unread {
                        UNREAD
                    } else if is_chosen {
                        SELECTED
                    } else {
                        VALUE
                    };
                    (format!("{cursor}{title}{dot}"), color)
                }
            };
            list.spawn((
                Text::new(text),
                TextFont::from(font.0.clone()).with_font_size(14.),
                TextColor(color),
            ));
        }
    });
    let text = chosen
        .and_then(|id| catalog.get(&id).map(detail_text))
        .unwrap_or_default();
    if detail.0 != text {
        detail.0 = text;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{content, registry};

    // --- puras ---

    #[test]
    fn next_mode_table() {
        use BookMode::*;
        use HackMode as H;
        assert_eq!(next_book_mode(Closed, H::Closed, true, false), Open);
        assert_eq!(next_book_mode(Closed, H::Open, true, false), Closed);
        assert_eq!(next_book_mode(Closed, H::Closed, false, true), Closed);
        assert_eq!(next_book_mode(Open, H::Closed, true, false), Closed);
        assert_eq!(next_book_mode(Open, H::Closed, false, true), Closed);
        assert_eq!(next_book_mode(Open, H::Closed, false, false), Open);
        assert_eq!(next_book_mode(Open, H::Open, false, false), Closed);
    }

    #[test]
    fn visible_rows_starts_with_the_skills_the_first_element_and_the_teaser() {
        let cat = content::catalog();
        let codex = Codex::new(&cat);
        assert_eq!(
            visible_rows(&cat, &codex),
            vec![
                Row::Heading(Lang::Skills),
                Row::Entry {
                    id: "skill.hacker-mode".into(),
                    unread: false
                },
                Row::Entry {
                    id: "skill.scanner".into(),
                    unread: false
                },
                Row::Entry {
                    id: "skill.write-code".into(),
                    unread: false
                },
                Row::Heading(Lang::Html),
                Row::Entry {
                    id: "html.element".into(),
                    unread: false
                },
                Row::Heading(Lang::Css),
                Row::Locked,
            ]
        );
    }

    #[test]
    fn a_locked_non_teaser_entry_never_appears() {
        let cat = content::catalog();
        let rows = visible_rows(&cat, &Codex::new(&cat));
        assert!(
            !rows
                .iter()
                .any(|r| matches!(r, Row::Entry { id, .. } if id == "html.button"))
        );
    }

    #[test]
    fn unlocked_entries_keep_catalog_order_under_their_language() {
        let cat = content::catalog();
        let mut codex = Codex::new(&cat);
        codex.unlock(&cat, "html.id");
        codex.unlock(&cat, "html.attribute");
        let ids = entry_ids(&visible_rows(&cat, &codex))
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        assert_eq!(ids[3..], ["html.element", "html.attribute", "html.id"]);
    }

    #[test]
    fn unread_is_marked_and_cleared_by_reading() {
        let cat = content::catalog();
        let mut codex = Codex::new(&cat);
        codex.unlock(&cat, "html.id");
        assert!(visible_rows(&cat, &codex).contains(&Row::Entry {
            id: "html.id".into(),
            unread: true
        }));
        codex.mark_read("html.id");
        assert!(visible_rows(&cat, &codex).contains(&Row::Entry {
            id: "html.id".into(),
            unread: false
        }));
    }

    #[test]
    fn step_selection_wraps_both_ways_and_handles_empty() {
        assert_eq!(step_selection(3, 2, 1), 0);
        assert_eq!(step_selection(3, 0, -1), 2);
        assert_eq!(step_selection(3, 1, 1), 2);
        assert_eq!(step_selection(0, 0, 1), 0);
    }

    #[test]
    fn detail_text_includes_every_section() {
        let cat = content::catalog();
        let e = cat.get("html.element").unwrap();
        let text = detail_text(e);
        assert!(text.starts_with(&e.title));
        for (name, body) in &e.sections {
            assert!(text.contains(name.as_str()) && text.contains(body.as_str()));
        }
        assert!(text.contains("> En el juego"));
    }

    // --- con App ---

    fn app() -> App {
        let mut app = App::new();
        let cat = content::catalog();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .init_resource::<HackMode>()
            .init_resource::<BookMode>()
            .init_resource::<Selection>()
            .insert_resource(HackFont(Handle::default()))
            .insert_resource(Codex::new(&cat))
            .insert_resource(cat)
            .add_message::<codex_core::Discovered>()
            .add_message::<registry::Unlocked>()
            .add_systems(Startup, spawn_menu)
            .add_systems(
                Update,
                (
                    update_book_mode,
                    sync_book_pause,
                    navigate,
                    show_menu,
                    refresh_menu,
                )
                    .chain(),
            );
        app.update();
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    fn mode(app: &App) -> BookMode {
        *app.world().resource::<BookMode>()
    }

    fn sim(app: &App) -> bool {
        *app.world().resource::<Simulation>() == Simulation::Paused
    }

    #[test]
    fn c_opens_and_pauses_the_world() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyC);
        assert_eq!(mode(&app), BookMode::Open);
        assert!(sim(&app));
    }

    #[test]
    fn c_or_esc_closes_and_resumes() {
        for key in [KeyCode::KeyC, KeyCode::Escape] {
            let mut app = app();
            tap(&mut app, KeyCode::KeyC);
            tap(&mut app, key);
            assert_eq!(mode(&app), BookMode::Closed);
            assert!(!sim(&app));
        }
    }

    #[test]
    fn typing_c_in_the_hack_line_does_not_open_the_codex() {
        let mut app = app();
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        tap(&mut app, KeyCode::KeyC);
        assert_eq!(mode(&app), BookMode::Closed);
    }

    #[test]
    fn opening_the_hack_mode_closes_the_codex_and_leaves_the_world_paused() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyC);
        // Lo que hace el Hacker Mode al abrirse: modo abierto y mundo en pausa.
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        assert_eq!(mode(&app), BookMode::Closed);
        assert!(sim(&app));
    }

    #[test]
    fn an_external_pause_is_not_overwritten_without_a_change() {
        let mut app = app();
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        app.update();
        app.update();
        assert!(sim(&app));
    }

    #[test]
    fn the_menu_is_hidden_until_c_and_shown_after() {
        let mut app = app();
        let display = |app: &mut App| {
            let w = app.world_mut();
            w.query_filtered::<&Node, With<MenuRoot>>()
                .single(w)
                .unwrap()
                .display
        };
        assert_eq!(display(&mut app), Display::None);
        tap(&mut app, KeyCode::KeyC);
        assert_eq!(display(&mut app), Display::Flex);
    }

    #[test]
    fn arrows_move_the_selection_only_while_open() {
        let mut app = app();
        {
            let cat = content::catalog();
            let mut codex = app.world_mut().resource_mut::<Codex>();
            codex.unlock(&cat, "html.id");
        }
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(app.world().resource::<Selection>().0, 0);
        tap(&mut app, KeyCode::KeyC);
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(app.world().resource::<Selection>().0, 1);
        tap(&mut app, KeyCode::ArrowUp);
        tap(&mut app, KeyCode::ArrowUp);
        // Cuatro entradas iniciales más `html.id`: desde la primera, subir da la vuelta.
        assert_eq!(app.world().resource::<Selection>().0, 4);
    }

    #[test]
    fn showing_an_entry_marks_it_read_and_fills_the_detail() {
        let mut app = app();
        {
            let cat = content::catalog();
            app.world_mut()
                .resource_mut::<Codex>()
                .unlock(&cat, "html.id");
        }
        tap(&mut app, KeyCode::KeyC);
        // La elegida es la primera (ya leída); la nueva sigue sin leer hasta elegirla.
        assert!(app.world().resource::<Codex>().is_unread("html.id"));
        tap(&mut app, KeyCode::ArrowUp);
        app.update();
        assert!(!app.world().resource::<Codex>().is_unread("html.id"));
        let w = app.world_mut();
        let text = w
            .query_filtered::<&Text, With<DetailText>>()
            .single(w)
            .unwrap();
        assert!(text.0.starts_with("Atributo id"));
    }
}
