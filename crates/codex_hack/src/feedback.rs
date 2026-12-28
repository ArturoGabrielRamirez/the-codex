//! El resultado del código, a la vista: un ícono sobre el objeto afectado ([D-084]).
//!
//! Escucha lo que avisan el editor y los botones; ellos no saben que esto existe.
//!
//! [D-084]: ../../../docs/07-audit/decision-log.md

use crate::{
    button::{FAILURE_COLOR, SUCCESS_COLOR},
    editor::{Created, LastResult},
    panel::ResultIcon,
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use codex_core::{CodeResult, Discovered, Happened, PourOrigin, SpawnMaterial};

/// Celdas por lado de cada dibujo.
const CELLS: usize = 7;

/// Lado del ícono: dos píxeles por celda.
pub(crate) const ICON_SIZE: f32 = 14.;

/// Aire entre el objeto y su ícono.
const ICON_GAP: f32 = 8.;

/// Lo que dura el ícono en el mundo, en segundos.
const ICON_SECS: f32 = 1.;

/// Por encima del velo de oscuridad (z = 2), como el pulso.
const ICON_Z: f32 = 4.;

/// Arte provisorio: tilde, círculo vacío, `!`, candado y cruz. Se distinguen por la forma, sin
/// depender del color.
#[rustfmt::skip]
const DRAWINGS: [[&str; CELLS]; 5] = [
    [
        ".......",
        "......#",
        ".....#.",
        "#...#..",
        ".#.#...",
        "..#....",
        ".......",
    ],
    [
        "..###..",
        ".#...#.",
        "#.....#",
        "#.....#",
        "#.....#",
        ".#...#.",
        "..###..",
    ],
    [
        "...#...",
        "...#...",
        "...#...",
        "...#...",
        ".......",
        "...#...",
        ".......",
    ],
    [
        "..###..",
        ".#...#.",
        ".#...#.",
        "#######",
        "###.###",
        "###.###",
        "#######",
    ],
    [
        "#.....#",
        ".#...#.",
        "..#.#..",
        "...#...",
        "..#.#..",
        ".#...#.",
        "#.....#",
    ],
];

/// El dibujo en blanco sobre transparente; el color lo pone quien lo muestra.
fn draw(rows: &[&str; CELLS]) -> Image {
    let data = rows
        .iter()
        .flat_map(|row| row.bytes())
        .flat_map(|cell| [255, 255, 255, if cell == b'#' { 255 } else { 0 }])
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: CELLS as u32,
            height: CELLS as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Las imágenes de los íconos, en el orden de `DRAWINGS`.
#[derive(Resource)]
pub(crate) struct ResultIcons([Handle<Image>; 5]);

impl ResultIcons {
    pub(crate) fn get(&self, result: CodeResult) -> Handle<Image> {
        let index = match result {
            CodeResult::Applied => 0,
            CodeResult::NoEffect => 1,
            CodeResult::SyntaxError => 2,
            CodeResult::Denied => 3,
            CodeResult::Unsupported => 4,
        };
        self.0[index].clone()
    }
}

pub(crate) fn icon_color(result: CodeResult) -> Color {
    match result {
        CodeResult::Applied => SUCCESS_COLOR,
        _ => FAILURE_COLOR,
    }
}

/// El ícono sobre un objeto. Hay como mucho uno: el nuevo reemplaza al anterior.
#[derive(Component)]
pub(crate) struct WorldIcon {
    pub result: CodeResult,
    age: f32,
}

pub(crate) struct FeedbackPlugin;

impl Plugin for FeedbackPlugin {
    fn build(&self, app: &mut App) {
        // Nada de esto se duplica si ya lo registró otro.
        app.add_message::<Happened>()
            .add_message::<SpawnMaterial>()
            .add_message::<Discovered>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, load_icons)
            .add_systems(
                Update,
                (
                    (fade_world_icons, show_world_icons).chain(),
                    show_panel_icon.run_if(resource_changed::<LastResult>),
                    discover_failures,
                ),
            );
    }
}

fn load_icons(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(ResultIcons(
        DRAWINGS.each_ref().map(|d| images.add(draw(d))),
    ));
}

/// Pone el ícono de lo último que pasó: algo creado, un `div` que se derramó o un botón al que
/// nadie contestó. Si coinciden, gana el botón, que es lo que el jugador acaba de pulsar.
fn show_world_icons(
    mut commands: Commands,
    icons: Res<ResultIcons>,
    created: Query<(&Transform, &Sprite), Added<Created>>,
    mut poured: MessageReader<SpawnMaterial>,
    mut happened: MessageReader<Happened>,
    buttons: Query<(&Transform, &Sprite), With<Created>>,
    old: Query<Entity, With<WorldIcon>>,
) {
    let top = |(transform, sprite): (&Transform, &Sprite)| {
        let half = sprite
            .custom_size
            .map_or(0., |size| size.y * transform.scale.y / 2.);
        transform.translation.truncate() + Vec2::new(0., half)
    };
    let poured = poured
        .read()
        .filter(|pour| pour.origin == PourOrigin::Div)
        .map(|pour| pour.center + Vec2::new(0., pour.size.y / 2.))
        .last();
    let ignored = happened
        .read()
        .filter_map(|what| match what {
            Happened::ButtonWithoutEffect { button, .. } => buttons.get(*button).ok(),
            _ => None,
        })
        .last();
    let (result, at) = if let Some(button) = ignored {
        (CodeResult::NoEffect, top(button))
    } else if let Some(at) = poured.or(created.iter().last().map(top)) {
        (CodeResult::Applied, at)
    } else {
        return;
    };
    for icon in &old {
        commands.entity(icon).despawn();
    }
    commands.spawn((
        WorldIcon { result, age: 0. },
        Sprite {
            image: icons.get(result),
            color: icon_color(result),
            custom_size: Some(Vec2::splat(ICON_SIZE)),
            ..default()
        },
        Transform::from_translation((at + Vec2::new(0., ICON_GAP + ICON_SIZE / 2.)).extend(ICON_Z)),
    ));
}

/// Cada clase de fallo tiene su entrada en el Codex, que se aprende al chocar con ella.
fn discover_failures(
    mut happened: MessageReader<Happened>,
    mut discovered: MessageWriter<Discovered>,
) {
    for what in happened.read() {
        let result = match what {
            Happened::CodeRun(result) => *result,
            Happened::ButtonWithoutEffect { .. } => CodeResult::NoEffect,
            _ => continue,
        };
        let id = match result {
            CodeResult::Applied => continue,
            CodeResult::NoEffect => "result.no-effect",
            CodeResult::SyntaxError => "result.syntax-error",
            CodeResult::Denied => "result.denied",
            CodeResult::Unsupported => "result.unsupported",
        };
        discovered.write(Discovered::new(id));
    }
}

/// El ícono de la fila `resultado:` dura lo mismo que ese texto.
fn show_panel_icon(
    last: Res<LastResult>,
    icons: Res<ResultIcons>,
    mut icon: Single<(&mut ImageNode, &mut Node), With<ResultIcon>>,
) {
    let (image, node) = &mut *icon;
    let Some(result) = last.0 else {
        node.display = Display::None;
        return;
    };
    image.image = icons.get(result);
    image.color = icon_color(result);
    node.display = Display::Flex;
}

/// Firme la primera mitad de su vida; en la segunda se apaga. Corre también con el mundo en
/// pausa: el jugador crea con el Hacker Mode abierto.
fn fade_world_icons(
    mut commands: Commands,
    time: Res<Time>,
    mut icons: Query<(Entity, &mut WorldIcon, &mut Sprite)>,
) {
    for (entity, mut icon, mut sprite) in &mut icons {
        icon.age += time.delta_secs();
        if icon.age >= ICON_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = (2. * (1. - icon.age / ICON_SECS)).min(1.);
        sprite.color = icon_color(icon.result).with_alpha(alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        HackPlugin,
        editor::{BUTTON_COLOR, BUTTON_SIZE, Kind},
    };
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{Inspectable, PourMaterial, Simulation};
    use std::time::Duration;

    const RESULTS: [CodeResult; 5] = [
        CodeResult::Applied,
        CodeResult::NoEffect,
        CodeResult::SyntaxError,
        CodeResult::Denied,
        CodeResult::Unsupported,
    ];

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                1. / 60.,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .add_plugins(HackPlugin);
        app.update();
        app
    }

    fn icons(app: &mut App) -> Vec<(CodeResult, Vec2)> {
        let world = app.world_mut();
        world
            .query::<(&WorldIcon, &Transform)>()
            .iter(world)
            .map(|(icon, at)| (icon.result, at.translation.truncate()))
            .collect()
    }

    fn spawn_button(app: &mut App, at: Vec2) -> Entity {
        app.world_mut()
            .spawn((
                Created {
                    kind: Kind::Button,
                    serial: 0,
                },
                Inspectable {
                    id: "lightbtn".into(),
                    material: "Interfaz",
                    hardness: 0,
                },
                Sprite::from_color(BUTTON_COLOR, BUTTON_SIZE),
                Transform::from_translation(at.extend(0.5)),
            ))
            .id()
    }

    fn no_effect(app: &mut App, button: Entity) {
        app.world_mut()
            .write_message(Happened::ButtonWithoutEffect {
                button,
                id: "lightbtn".into(),
            });
        app.update();
        app.update();
    }

    fn pour(app: &mut App, origin: PourOrigin) {
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::new(10., 20.),
            size: Vec2::splat(48.),
            material: PourMaterial::Water,
            max_drops: 256,
            origin,
            velocity: Vec2::ZERO,
        });
        app.update();
        app.update();
    }

    #[test]
    fn a_created_element_shows_a_check_above_it() {
        let mut app = app();
        spawn_button(&mut app, Vec2::new(40., 0.));
        app.update();
        app.update();
        let [(result, at)] = icons(&mut app)[..] else {
            panic!("un solo ícono")
        };
        assert_eq!(result, CodeResult::Applied);
        assert_eq!(at.x, 40.);
        assert!(at.y - ICON_SIZE / 2. > BUTTON_SIZE.y / 2.);
    }

    #[test]
    fn a_poured_div_shows_a_check_where_it_poured() {
        let mut app = app();
        pour(&mut app, PourOrigin::Div);
        let [(result, at)] = icons(&mut app)[..] else {
            panic!("un solo ícono")
        };
        assert_eq!(result, CodeResult::Applied);
        assert_eq!(at.x, 10.);
        assert!(at.y - ICON_SIZE / 2. > 44.);
    }

    #[test]
    fn pouring_by_hand_shows_nothing() {
        let mut app = app();
        pour(&mut app, PourOrigin::Hand);
        assert_eq!(icons(&mut app), []);
    }

    #[test]
    fn pressing_a_wrong_button_many_times_keeps_one_icon() {
        let mut app = app();
        let button = spawn_button(&mut app, Vec2::ZERO);
        for _ in 0..5 {
            no_effect(&mut app, button);
            let shown = icons(&mut app);
            assert_eq!(shown.len(), 1);
            assert_eq!(shown[0].0, CodeResult::NoEffect);
        }
    }

    #[test]
    fn the_icon_leaves_after_a_second_even_with_the_world_paused() {
        let mut app = app();
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        spawn_button(&mut app, Vec2::ZERO);
        for _ in 0..50 {
            app.update();
        }
        assert_eq!(icons(&mut app).len(), 1);
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(icons(&mut app), []);
    }

    #[test]
    fn each_failure_discovers_its_entry() {
        for (happened, ids) in [
            (
                Happened::CodeRun(CodeResult::SyntaxError),
                vec!["result.syntax-error"],
            ),
            (Happened::CodeRun(CodeResult::Denied), vec!["result.denied"]),
            (
                Happened::CodeRun(CodeResult::Unsupported),
                vec!["result.unsupported"],
            ),
            (Happened::CodeRun(CodeResult::Applied), vec![]),
            (
                Happened::ButtonWithoutEffect {
                    button: Entity::PLACEHOLDER,
                    id: "x".into(),
                },
                vec!["result.no-effect"],
            ),
        ] {
            let mut app = app();
            crate::seen::watch(&mut app);
            app.world_mut().write_message(happened);
            app.update();
            app.update();
            assert_eq!(crate::seen::ids(&app), ids);
        }
    }

    #[test]
    fn a_missing_button_shows_no_icon() {
        let mut app = app();
        let button = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(button);
        no_effect(&mut app, button);
        assert_eq!(icons(&mut app), []);
    }

    #[test]
    fn every_result_has_its_own_seven_by_seven_drawing() {
        for (i, drawing) in DRAWINGS.iter().enumerate() {
            assert!(
                drawing
                    .iter()
                    .all(|row| row.len() == CELLS && row.chars().all(|c| "#.".contains(c)))
            );
            assert!(!DRAWINGS[i + 1..].contains(drawing));
        }
        let app = app();
        let icons = app.world().resource::<ResultIcons>();
        let shown = RESULTS.map(|result| icons.get(result));
        for (i, image) in shown.iter().enumerate() {
            assert!(!shown[i + 1..].contains(image));
        }
    }
}
