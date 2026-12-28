//! El menú del Codex: `C` lo abre con el Hacker Mode cerrado y pausa el mundo.

use bevy::prelude::*;
use codex_core::{Hand, Inventory, Player, Simulation};
use codex_hack::{HackFont, HackMode};

use crate::catalog::{Catalog, Entry, Lang};
use crate::inventory::{InventorySelection, inventory_items, item_detail, item_label};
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

/// Qué pestaña muestra el Codex ([D-184]): sus entradas o el inventario.
///
/// [D-184]: ../../../docs/07-audit/decision-log.md
#[derive(Resource, Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum BookTab {
    #[default]
    Entries,
    Inventory,
}

/// Las teclas que mueven el estado del Codex en este frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct BookKeys {
    pub c: bool,
    pub i: bool,
    pub esc: bool,
    pub left: bool,
    pub right: bool,
}

/// Con el Hacker Mode cerrado, `C` abre en Entradas e `I` en Inventario. Abierto, la tecla de la
/// pestaña actual cierra y la de la otra cambia; `←`/`→` cambian de pestaña; `Esc` cierra, y
/// abrir el Hacker Mode también.
pub fn next_book_state(
    mode: BookMode,
    tab: BookTab,
    hack: HackMode,
    keys: BookKeys,
) -> (BookMode, BookTab) {
    use BookTab::*;
    match mode {
        BookMode::Closed if hack == HackMode::Closed && keys.c => (BookMode::Open, Entries),
        BookMode::Closed if hack == HackMode::Closed && keys.i => (BookMode::Open, Inventory),
        BookMode::Closed => (mode, tab),
        BookMode::Open if hack == HackMode::Open || keys.esc => (BookMode::Closed, tab),
        BookMode::Open if keys.c => match tab {
            Entries => (BookMode::Closed, tab),
            Inventory => (mode, Entries),
        },
        BookMode::Open if keys.i => match tab {
            Inventory => (BookMode::Closed, tab),
            Entries => (mode, Inventory),
        },
        BookMode::Open if keys.left || keys.right => match tab {
            Entries => (mode, Inventory),
            Inventory => (mode, Entries),
        },
        BookMode::Open => (mode, tab),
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
    mut tab: ResMut<BookTab>,
) {
    let (next_mode, next_tab) = next_book_state(
        *mode,
        *tab,
        *hack,
        BookKeys {
            c: keys.just_pressed(KeyCode::KeyC),
            i: keys.just_pressed(KeyCode::KeyI),
            esc: keys.just_pressed(KeyCode::Escape),
            left: keys.just_pressed(KeyCode::ArrowLeft),
            right: keys.just_pressed(KeyCode::ArrowRight),
        },
    );
    if next_mode != *mode {
        *mode = next_mode;
    }
    if next_tab != *tab {
        *tab = next_tab;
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<BookMode>,
    tab: Res<BookTab>,
    catalog: Res<Catalog>,
    codex: Res<Codex>,
    player: Query<(&Inventory, &Hand), With<Player>>,
    mut selection: ResMut<Selection>,
    mut item: ResMut<InventorySelection>,
) {
    if *mode != BookMode::Open {
        return;
    }
    let delta =
        keys.just_pressed(KeyCode::ArrowDown) as i32 - keys.just_pressed(KeyCode::ArrowUp) as i32;
    if delta == 0 {
        return;
    }
    match *tab {
        BookTab::Entries => {
            let len = entry_ids(&visible_rows(&catalog, &codex)).len();
            selection.0 = step_selection(len, selection.0, delta);
        }
        BookTab::Inventory => {
            let len = player.single().map_or(0, |(inventory, hand)| {
                inventory_items(inventory, hand).len()
            });
            item.0 = step_selection(len, item.0, delta);
        }
    }
}

const PANEL_HEIGHT: f32 = 480.;
const PANEL_PADDING: f32 = 14.;
const LIST_WIDTH: f32 = 280.;
const LIST_GAP: f32 = 3.;
const LIST_FONT: f32 = 14.;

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
                    height: Val::Px(PANEL_HEIGHT),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(18.),
                    padding: UiRect::all(Val::Px(PANEL_PADDING)),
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
                        width: Val::Px(LIST_WIDTH),
                        // Sin esto el detalle le quita ancho y los títulos se cortan.
                        flex_shrink: 0.,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(LIST_GAP),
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

/// La fila de arriba de la lista: las dos pestañas, con la actual entre corchetes.
fn tab_bar(tab: BookTab) -> &'static str {
    match tab {
        BookTab::Entries => "[ENTRADAS]  INVENTARIO",
        BookTab::Inventory => " ENTRADAS  [INVENTARIO]",
    }
}

/// Reconstruye lista y detalle de la pestaña actual. En *Entradas*, la que se muestra queda leída.
#[allow(clippy::too_many_arguments)]
pub(crate) fn refresh_menu(
    mut commands: Commands,
    mode: Res<BookMode>,
    tab: Res<BookTab>,
    selection: Res<Selection>,
    item: Res<InventorySelection>,
    catalog: Res<Catalog>,
    mut codex: ResMut<Codex>,
    font: Res<HackFont>,
    player: Query<(&Inventory, &Hand), With<Player>>,
    column: Single<Entity, With<ListColumn>>,
    mut detail: Single<&mut Text, With<DetailText>>,
) {
    if *mode != BookMode::Open {
        return;
    }
    let (rows, text) = match *tab {
        BookTab::Entries => entry_rows(&selection, &catalog, &mut codex),
        BookTab::Inventory => match player.single() {
            Ok((inventory, hand)) => inventory_rows(inventory, hand, item.0),
            Err(_) => (Vec::new(), String::new()),
        },
    };
    commands.entity(*column).despawn_related::<Children>();
    commands.entity(*column).with_children(|list| {
        let bar = (tab_bar(*tab).to_string(), SELECTED);
        for (text, color) in std::iter::once(bar).chain(rows) {
            list.spawn((
                Text::new(text),
                TextFont::from(font.0.clone()).with_font_size(LIST_FONT),
                TextColor(color),
            ));
        }
    });
    if detail.0 != text {
        detail.0 = text;
    }
}

/// Filas y detalle de la pestaña *Entradas*. Marca leída la entrada elegida.
fn entry_rows(
    selection: &Selection,
    catalog: &Catalog,
    codex: &mut Codex,
) -> (Vec<(String, Color)>, String) {
    let ids: Vec<String> = entry_ids(&visible_rows(catalog, codex))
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
    let rows = visible_rows(catalog, codex)
        .iter()
        .map(|row| match row {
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
        })
        .collect();
    let text = chosen
        .and_then(|id| catalog.get(&id).map(detail_text))
        .unwrap_or_default();
    (rows, text)
}

/// Filas y detalle de la pestaña *Inventario*. Sin ítems, dice que está vacío.
fn inventory_rows(
    inventory: &Inventory,
    hand: &Hand,
    selected: usize,
) -> (Vec<(String, Color)>, String) {
    let items = inventory_items(inventory, hand);
    if items.is_empty() {
        return (vec![("  (vacío)".to_string(), LABEL)], String::new());
    }
    let chosen = selected.min(items.len() - 1);
    let rows = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let (cursor, color) = if i == chosen {
                ("> ", SELECTED)
            } else {
                ("  ", VALUE)
            };
            (format!("{cursor}{}", item_label(item)), color)
        })
        .collect();
    (rows, item_detail(&items[chosen]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{content, inventory, registry};
    use codex_core::{
        Container, ContainerKind, DropInWorld, Dropped, Hand, Inventory, Material, Player,
    };

    // --- puras ---

    #[test]
    fn next_state_table() {
        use BookMode::*;
        use BookTab::*;
        use HackMode as H;
        let k = |c, i, esc, left, right| BookKeys {
            c,
            i,
            esc,
            left,
            right,
        };
        let none = k(false, false, false, false, false);
        let c = k(true, false, false, false, false);
        let i = k(false, true, false, false, false);
        let esc = k(false, false, true, false, false);
        let left = k(false, false, false, true, false);
        let right = k(false, false, false, false, true);
        // Cerrado: C abre en Entradas, I en Inventario; con el Hacker Mode abierto, nada.
        assert_eq!(
            next_book_state(Closed, Inventory, H::Closed, c),
            (Open, Entries)
        );
        assert_eq!(
            next_book_state(Closed, Entries, H::Closed, i),
            (Open, Inventory)
        );
        assert_eq!(
            next_book_state(Closed, Entries, H::Open, c),
            (Closed, Entries)
        );
        assert_eq!(
            next_book_state(Closed, Entries, H::Open, i),
            (Closed, Entries)
        );
        assert_eq!(
            next_book_state(Closed, Entries, H::Closed, esc),
            (Closed, Entries)
        );
        // Abierto: la tecla de la pestaña actual cierra; la de la otra, cambia.
        assert_eq!(
            next_book_state(Open, Entries, H::Closed, c),
            (Closed, Entries)
        );
        assert_eq!(
            next_book_state(Open, Entries, H::Closed, i),
            (Open, Inventory)
        );
        assert_eq!(
            next_book_state(Open, Inventory, H::Closed, i),
            (Closed, Inventory)
        );
        assert_eq!(
            next_book_state(Open, Inventory, H::Closed, c),
            (Open, Entries)
        );
        // ←/→ cambian de pestaña; Esc y abrir el Hacker Mode cierran.
        assert_eq!(
            next_book_state(Open, Entries, H::Closed, right),
            (Open, Inventory)
        );
        assert_eq!(
            next_book_state(Open, Inventory, H::Closed, left),
            (Open, Entries)
        );
        assert_eq!(
            next_book_state(Open, Inventory, H::Closed, esc),
            (Closed, Inventory)
        );
        assert_eq!(
            next_book_state(Open, Entries, H::Open, none),
            (Closed, Entries)
        );
        assert_eq!(
            next_book_state(Open, Entries, H::Closed, none),
            (Open, Entries)
        );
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
            .init_resource::<BookTab>()
            .init_resource::<Selection>()
            .insert_resource(HackFont(Handle::default()))
            .insert_resource(Codex::new(&cat))
            .insert_resource(cat)
            .add_message::<codex_core::Discovered>()
            .add_message::<registry::Unlocked>()
            .add_message::<DropInWorld>()
            .init_resource::<InventorySelection>()
            .add_systems(Startup, spawn_menu)
            .add_systems(
                Update,
                (
                    update_book_mode,
                    sync_book_pause,
                    navigate,
                    inventory::inventory_actions,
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
    fn i_opens_the_inventory_tab_and_pauses_the_world() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyI);
        assert_eq!(mode(&app), BookMode::Open);
        assert_eq!(*app.world().resource::<BookTab>(), BookTab::Inventory);
        assert!(sim(&app));
        tap(&mut app, KeyCode::KeyI);
        assert_eq!(mode(&app), BookMode::Closed);
        assert!(!sim(&app));
    }

    #[test]
    fn the_list_keeps_its_width_next_to_a_long_detail() {
        let mut app = app();
        let w = app.world_mut();
        let node = w
            .query_filtered::<&Node, With<ListColumn>>()
            .single(w)
            .unwrap();
        assert_eq!(node.flex_shrink, 0.);
        assert_eq!(node.width, Val::Px(LIST_WIDTH));
    }

    /// Con todo desbloqueado, cada título ocupa un renglón y la lista entra en el panel.
    #[test]
    fn every_entry_fits_in_the_list() {
        let cat = content::catalog();
        let mut codex = Codex::default();
        for id in content::ALL_IDS {
            codex.unlock(&cat, id);
        }
        let rows = visible_rows(&cat, &codex);
        // La fuente es de ancho fijo: cada letra ocupa 0,6 del tamaño.
        let columns = (LIST_WIDTH / (LIST_FONT * 0.6)) as usize;
        for row in &rows {
            if let Row::Entry { id, .. } = row {
                let title = &cat.get(id).unwrap().title;
                let width = "> ".len() + title.chars().count() + " *".len();
                assert!(width <= columns, "{title}: {width} de {columns}");
            }
        }
        // Las pestañas van arriba. El relleno y el borde se restan de los dos lados.
        let count = rows.len() as f32 + 1.;
        let height = count * (LIST_FONT * 1.2).ceil() + (count - 1.) * LIST_GAP;
        let room = PANEL_HEIGHT - 2. * (PANEL_PADDING + 1.);
        assert!(height <= room, "{height} de {room}");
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

    // --- pestaña Inventario ---

    fn jar() -> Container {
        Container {
            kind: ContainerKind::Jar,
            fill: None,
        }
    }

    /// Un jugador en (10, 20) con 2 maderas y un frasco guardado.
    fn with_player(app: &mut App) -> Entity {
        let mut inventory = Inventory::default();
        inventory.add_unit(Material::Wood);
        inventory.add_unit(Material::Wood);
        inventory.store_container(jar());
        app.world_mut()
            .spawn((Player, inventory, Transform::from_xyz(10., 20., 0.)))
            .id()
    }

    fn list_texts(app: &mut App) -> Vec<String> {
        let w = app.world_mut();
        let column = w
            .query_filtered::<&Children, With<ListColumn>>()
            .single(w)
            .unwrap()
            .to_vec();
        column
            .iter()
            .map(|e| w.get::<Text>(*e).unwrap().0.clone())
            .collect()
    }

    #[test]
    fn the_inventory_tab_lists_the_items_with_the_first_one_chosen() {
        let mut app = app();
        with_player(&mut app);
        tap(&mut app, KeyCode::KeyI);
        let texts = list_texts(&mut app);
        assert!(texts.contains(&"> Madera ×2".to_string()), "{texts:?}");
        assert!(texts.contains(&"  Frasco: vacío".to_string()), "{texts:?}");
    }

    #[test]
    fn enter_equips_the_chosen_container() {
        let mut app = app();
        let player = with_player(&mut app);
        tap(&mut app, KeyCode::KeyI);
        tap(&mut app, KeyCode::ArrowDown);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(
            app.world().get::<Hand>(player),
            Some(&Hand::Equipped(jar()))
        );
        assert!(
            app.world()
                .get::<Inventory>(player)
                .unwrap()
                .containers
                .is_empty()
        );
    }

    #[test]
    fn g_throws_one_unit_at_the_player() {
        let mut app = app();
        let player = with_player(&mut app);
        tap(&mut app, KeyCode::KeyI);
        tap(&mut app, KeyCode::KeyG);
        let dropped: Vec<DropInWorld> = app
            .world_mut()
            .resource_mut::<Messages<DropInWorld>>()
            .drain()
            .collect();
        assert_eq!(
            dropped,
            vec![DropInWorld {
                item: Dropped::Unit(Material::Wood),
                at: Vec2::new(10., 20.),
            }]
        );
        assert_eq!(
            app.world().get::<Inventory>(player).unwrap().units,
            vec![(Material::Wood, 1)]
        );
    }

    #[test]
    fn enter_and_g_do_nothing_in_the_entries_tab() {
        let mut app = app();
        let player = with_player(&mut app);
        tap(&mut app, KeyCode::KeyC);
        tap(&mut app, KeyCode::Enter);
        tap(&mut app, KeyCode::KeyG);
        assert_eq!(app.world().get::<Hand>(player), Some(&Hand::Empty));
        assert_eq!(
            app.world().get::<Inventory>(player).unwrap().units,
            vec![(Material::Wood, 2)]
        );
    }
}
