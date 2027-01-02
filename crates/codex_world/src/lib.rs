use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    sprite::Anchor,
};
use codex_core::{
    ControlHandled, ControlPressed, DiscoversOnInspect, HtmlReveal, HtmlSource, Inspectable,
    Inspected, LIGHT_BUTTON_ID, LightPanelState, ListenEvent, ListenerScript, Listens, Simulation,
    Unscanned,
};

mod asphyxia;
mod attacks;
mod breakable;
mod burning;
mod combustion;
mod contact;
mod drops;
mod enemies;
mod gate;
mod grab;
mod health;
mod kick;
mod locomotion;
mod movement;
mod objects;
mod perception;
mod pour;
mod profile;
mod push;
mod respawn;
mod sanctuary;
mod sim_view;
mod skeleton;
mod stamina;
mod stream;

pub use asphyxia::{AIR_SECS, Air};
pub use burning::{Burning, Heat, Wet};
pub use codex_core::{Collider, Player, Solid};
pub use combustion::Burnable;
pub use contact::Zone;
pub use enemies::{Mimic, Mood, Naranjoso};
pub use grab::{Carrying, Grabbable, Held};
pub use kick::Kicker;
pub use movement::{
    Footing, Grounded, JUMP_SPEED, Knock, Knockback, MovementPlugin, PLAYER_HALF, PLAYER_START,
    SINK_MAX, Velocity, WALK_SPEED,
};
pub use push::Weight;
pub use sanctuary::{ActiveSanctuary, SANCTUARY_HEAL, SANCTUARY_X, Sanctuary};
pub use sim_view::{RedrawEveryFrame, SimGrid, SimViewPlugin};

/// Alto de la cara superior del piso de la sala, en píxeles del mundo.
///
/// Medido sobre `chamber.png`: la línea clara del borde del piso está en la fila 122 de 180,
/// o sea a 366 px desde arriba de la escena de 540: 270 − 366 = −96.
pub const FLOOR_TOP: f32 = -96.;
/// Alto de la cara superior del pedestal central, donde apoya la caja.
pub const PEDESTAL_TOP: f32 = -60.;
/// Extremos izquierdo y derecho del pedestal central (medido sobre `chamber.png`).
pub const PEDESTAL_SPAN: (f32, f32) = (-108., 114.);

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MovementPlugin,
            health::HealthPlugin,
            respawn::RespawnPlugin,
            burning::BurningPlugin,
            asphyxia::AsphyxiaPlugin,
            enemies::EnemiesPlugin,
            skeleton::SkeletonPlugin,
            sanctuary::SanctuaryPlugin,
            objects::ObjectsPlugin,
            kick::KickPlugin,
            stamina::StaminaPlugin,
            breakable::BreakablePlugin,
            push::PushPlugin,
            grab::GrabPlugin,
        ))
        .add_message::<ControlPressed>()
        .add_message::<ControlHandled>()
        .add_message::<codex_core::Discovered>()
        .add_systems(
            Startup,
            (
                spawn_room,
                spawn_solids,
                spawn_light_panel,
                spawn_sign,
                gate::spawn_gate,
            ),
        )
        .add_systems(
            Update,
            (
                dress_player,
                face_walk_direction,
                animate_walk.run_if(resource_equals(Simulation::Running)),
            )
                .chain()
                // Lee la velocidad que acaba de escribir el movimiento: sin este orden explícito
                // depende de cómo ordene el planificador.
                .after(movement::physics),
        )
        .add_systems(
            Update,
            (
                drift.run_if(resource_equals(Simulation::Running)),
                (press_light_button, reveal_room).chain(),
                (gate::press_gate_button, gate::raise_gate).chain(),
            ),
        );
    }
}

#[derive(Component)]
struct Spark;

/// Carga un PNG como imagen de píxeles: sin suavizado, para que se vea nítido al ampliar.
fn pixel_image(bytes: &[u8]) -> Image {
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .expect("PNG de prueba inválido")
}

/// Marca lo que es de la sala y se rehace al morir ([D-151](../../../docs/07-audit/decision-log.md)).
#[derive(Component)]
pub(crate) struct RoomObject;

/// La caja de madera `WOOD_BOX_001`, sobre el pedestal. Se usa al armar la sala y al reiniciarla.
pub(crate) fn spawn_crate(commands: &mut Commands, images: &mut Assets<Image>) {
    commands.spawn((
        RoomObject,
        Inspectable {
            id: "WOOD_BOX_001".into(),
            material: "Madera",
            hardness: 25,
        },
        // Un `div` con material: es lo que escribiría el jugador para construir una caja igual.
        HtmlSource(r#"<div id="WOOD_BOX_001" data-material="wood"></div>"#.into()),
        Inspected,
        Burnable::wood(),
        codex_core::Material::Wood,
        // La caja grande de la sala de pruebas: 3 patadas cargadas, 4 madera (D-181, D-200).
        breakable::Breakable::big_crate(),
        Sprite::from_image(images.add(pixel_image(include_bytes!("../assets/crate.png")))),
        Transform::from_xyz(0., -12., 0.).with_scale(Vec3::splat(3.0)),
        // 32 px de sprite × 3 de escala = 96 px de lado.
        Solid,
        Collider {
            half: Vec2::splat(48.),
        },
    ));
}

fn spawn_room(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Los PNG viajan con el ejecutable, también fuera de la carpeta de Cargo.
    let mut sprite = |bytes: &[u8]| Sprite::from_image(images.add(pixel_image(bytes)));
    let scale = Vec3::splat(3.0);
    commands.spawn((
        codex_core::NoCode,
        sprite(include_bytes!("../assets/chamber.png")),
        Transform::from_xyz(0., 0., -2.).with_scale(scale),
    ));
    spawn_crate(&mut commands, &mut images);
    for (x, y) in [
        (-310., -62.),
        (-208., 47.),
        (-145., -28.),
        (131., 86.),
        (176., -50.),
        (258., 21.),
    ] {
        commands.spawn((
            Spark,
            codex_core::NoCode,
            Sprite::from_color(Color::srgb_u8(148, 255, 218), Vec2::splat(4.)),
            Transform::from_xyz(x, y, -1.),
        ));
    }
}

/// Cajas invisibles que el jugador no puede atravesar: piso, pedestal y paredes.
///
/// La caja `WOOD_BOX_001` tiene su propio collider, en `spawn_room`.
fn spawn_solids(mut commands: Commands) {
    // El fondo se ve en 960 × 540 centrado en el origen: x de -480 a 480.
    let solids = [
        // Piso: ancho de sobra para que nada se salga por los costados.
        (Vec2::new(0., FLOOR_TOP - 100.), Vec2::new(600., 100.)),
        // Pedestal central.
        (
            Vec2::new(
                (PEDESTAL_SPAN.0 + PEDESTAL_SPAN.1) / 2.,
                (FLOOR_TOP + PEDESTAL_TOP) / 2.,
            ),
            Vec2::new(
                (PEDESTAL_SPAN.1 - PEDESTAL_SPAN.0) / 2.,
                (PEDESTAL_TOP - FLOOR_TOP) / 2.,
            ),
        ),
        // Paredes en los bordes de la ventana.
        (Vec2::new(-530., 0.), Vec2::new(50., 400.)),
        (Vec2::new(530., 0.), Vec2::new(50., 400.)),
    ];
    for (center, half) in solids {
        commands.spawn((
            Solid,
            Collider { half },
            Transform::from_translation(center.extend(0.)),
        ));
    }
}

/// Tamaño de un cuadro del sprite del jugador en píxeles nativos (20 × 32), ampliado ×3 como el resto.
const PLAYER_ART: Vec2 = Vec2::new(20., 32.);
/// Cuadros de la hoja `player.png`: el 0 es el jugador parado y del 1 al 4 es el ciclo de caminar.
const PLAYER_FRAMES: u32 = 5;
/// Cuadros del ciclo de caminar por segundo.
const WALK_FPS: f32 = 10.;

/// Pone el sprite provisional al jugador, con los pies a la altura de su caja de colisión.
///
/// La caja (`PLAYER_HALF`) no cambia: el dibujo es más alto y sobresale por arriba.
fn dress_player(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut player: Query<(Entity, &mut Sprite), Added<Player>>,
) {
    for (entity, mut sprite) in &mut player {
        let size = PLAYER_ART * 3.;
        let layout =
            TextureAtlasLayout::from_grid(PLAYER_ART.as_uvec2(), PLAYER_FRAMES, 1, None, None);
        *sprite = Sprite {
            image: images.add(pixel_image(include_bytes!("../assets/player.png"))),
            texture_atlas: Some(TextureAtlas {
                layout: layouts.add(layout),
                index: 0,
            }),
            custom_size: Some(size),
            ..default()
        };
        // El origen del `Transform` es el centro de la caja: queda a `PLAYER_HALF.y` de los pies.
        commands
            .entity(entity)
            .insert(Anchor(Vec2::new(0., -0.5 + PLAYER_HALF.y / size.y)));
    }
}

/// Anima el ciclo de caminar mientras el jugador avanza por el piso; en el aire o parado, cuadro 0.
fn animate_walk(
    time: Res<Time>,
    mut clock: Local<f32>,
    mut player: Query<(&Velocity, &Grounded, &mut Sprite), With<Player>>,
) {
    for (velocity, grounded, mut sprite) in &mut player {
        let walking = grounded.0 && velocity.0.x != 0.;
        *clock = if walking {
            *clock + time.delta_secs()
        } else {
            0.
        };
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = if walking {
                1 + (*clock * WALK_FPS) as usize % (PLAYER_FRAMES as usize - 1)
            } else {
                0
            };
        }
    }
}

/// El dibujo mira a la derecha: se espeja al caminar hacia la izquierda.
fn face_walk_direction(mut player: Query<(&Velocity, &mut Sprite), With<Player>>) {
    for (velocity, mut sprite) in &mut player {
        if velocity.0.x != 0. {
            sprite.flip_x = velocity.0.x < 0.;
        }
    }
}

/// Velo oscuro sobre la sala: se quita cuando el panel de luz se enciende.
#[derive(Component)]
struct Darkness;

/// Panel de luz de la zona segura. Arte provisional: un rectángulo de color. Nace oculto: el
/// jugador lo ubica con `/scan` y lo revela con `E` (D-153).
fn spawn_light_panel(mut commands: Commands) {
    commands.spawn((
        Inspectable {
            id: "light-panel".into(),
            material: "Circuito",
            hardness: 10,
        },
        // El panel dice qué `id` espera; el `html:` esconde cómo se arma hasta que el jugador lo crea.
        Listens(LIGHT_BUTTON_ID.into()),
        ListenEvent {
            event: "click",
            action: "encender".into(),
        },
        // Lo que el jugador va a poder leer en W3 (D-008); en la slice el panel muestra `???`.
        ListenerScript(
            r#"document.getElementById("light-btn").addEventListener("click", () => panel.turnOn());"#
                .into(),
        ),
        // Muestra `???` hasta que el jugador crea el botón que el panel escucha; entonces se
        // completa y queda así, con la estructura entera de un panel de luz (D-140).
        HtmlSource(r#"<div id="light-panel">???</div>"#.into()),
        HtmlReveal {
            when_button_id: LIGHT_BUTTON_ID,
            then: format!(
                r#"<div id="light-panel"><button id="{LIGHT_BUTTON_ID}"></button></div>"#
            )
            .into(),
        },
        LightPanelState::Off,
        Unscanned,
        Visibility::Hidden,
        Sprite::from_color(PANEL_OFF, Vec2::new(36., 54.)),
        Transform::from_xyz(-340., FLOOR_TOP + 27., 3.),
    ));
    commands.spawn((
        Darkness,
        codex_core::NoCode,
        Sprite::from_color(Color::srgba(0.01, 0.02, 0.05, 0.82), Vec2::new(960., 540.)),
        Transform::from_xyz(0., 0., 2.),
    ));
}

/// Lo que la luz revela al encenderse el panel.
#[derive(Component)]
struct RevealedByLight;

/// Los ids del Codex que enseña la inscripción al inspeccionarla.
const SIGN_DISCOVERIES: &[&str] = &["finding.sign-01", "css.unknown-property"];

/// La inscripción `SIGN_01` (D-126, D-158): aparece con la luz y la propiedad que necesita CSS
/// se lee `???`. No colisiona, no da nada y no bloquea el paso. Arte provisional: un rectángulo.
/// Nace con `Visibility::Hidden` y sin `Unscanned`, así `/scan` no la ubica en la oscuridad.
fn spawn_sign(mut commands: Commands) {
    commands.spawn((
        Inspectable {
            id: "SIGN_01".into(),
            material: "Piedra",
            hardness: 60,
        },
        HtmlSource(r#"<p id="SIGN_01" ???>"#.into()),
        DiscoversOnInspect(SIGN_DISCOVERIES),
        RevealedByLight,
        Visibility::Hidden,
        Sprite::from_color(Color::srgb(0.42, 0.4, 0.36), Vec2::new(30., 48.)),
        Transform::from_xyz(-200., FLOOR_TOP + 24., 1.),
    ));
}

const PANEL_OFF: Color = Color::srgb(0.16, 0.24, 0.3);
const PANEL_ON: Color = Color::srgb(0.72, 0.89, 0.8);

/// Un control con el id esperado enciende el panel. Cualquier otro id no hace nada.
fn press_light_button(
    mut pressed: MessageReader<ControlPressed>,
    mut handled: MessageWriter<ControlHandled>,
    mut discovered: MessageWriter<codex_core::Discovered>,
    mut panels: Query<&mut LightPanelState>,
) {
    for control in pressed.read() {
        if control.id != LIGHT_BUTTON_ID {
            continue;
        }
        handled.write(ControlHandled {
            id: control.id.clone(),
        });
        for mut state in &mut panels {
            if *state == LightPanelState::Off {
                *state = LightPanelState::On;
                discovered.write(codex_core::Discovered::new("finding.first-creation"));
            }
        }
    }
}

/// Al encenderse el panel, la sala oscura se revela. La luz no revela el panel: lo revelan
/// `/scan` + `E` (D-153) o el pulso del botón que lo activa, en `codex_hack` (D-174).
fn reveal_room(
    mut commands: Commands,
    mut panels: Query<(&LightPanelState, &mut Sprite), Changed<LightPanelState>>,
    darkness: Query<Entity, With<Darkness>>,
    mut revealed: Query<&mut Visibility, With<RevealedByLight>>,
) {
    for (state, mut sprite) in &mut panels {
        if *state == LightPanelState::On {
            sprite.color = PANEL_ON;
            for mut visibility in &mut revealed {
                *visibility = Visibility::Inherited;
            }
            for veil in &darkness {
                commands.entity(veil).despawn();
            }
        }
    }
}

fn drift(time: Res<Time>, mut sparks: Query<&mut Transform, With<Spark>>) {
    for mut spark in &mut sparks {
        spark.translation.y += time.delta_secs() * 32.;
        if spark.translation.y > 125. {
            spark.translation.y -= 220.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins(WorldPlugin);
        app.update();
        app
    }

    fn press(app: &mut App, id: &str) {
        app.world_mut()
            .write_message(ControlPressed { id: id.into() });
        app.update();
    }

    fn state(app: &mut App) -> LightPanelState {
        let world = app.world_mut();
        *world.query::<&LightPanelState>().single(world).unwrap()
    }

    fn is_dark(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query::<&Darkness>().iter(world).count() == 1
    }

    fn handled(app: &mut App) -> Vec<ControlHandled> {
        let mut cursor = app
            .world_mut()
            .resource_mut::<Messages<ControlHandled>>()
            .get_cursor();
        let messages = app.world().resource::<Messages<ControlHandled>>();
        cursor.read(messages).cloned().collect()
    }

    #[test]
    fn handled_is_emitted_for_the_light_button_id() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(
            handled(&mut app),
            [ControlHandled {
                id: LIGHT_BUTTON_ID.into()
            }]
        );
    }

    #[test]
    fn handled_is_emitted_even_when_already_on() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(handled(&mut app).len(), 2);
    }

    #[test]
    fn no_handled_for_a_wrong_id() {
        let mut app = app();
        press(&mut app, "lightbtn");
        assert!(handled(&mut app).is_empty());
    }

    fn frame(app: &mut App) -> usize {
        let world = app.world_mut();
        let sprite = world
            .query_filtered::<&Sprite, With<Player>>()
            .single(world)
            .unwrap();
        sprite.texture_atlas.as_ref().unwrap().index
    }

    #[test]
    fn the_player_stands_on_frame_zero() {
        let mut app = app();
        app.update();
        assert_eq!(frame(&mut app), 0);
    }

    #[test]
    fn walking_cycles_through_the_walk_frames_and_stopping_returns_to_zero() {
        let mut app = app();
        for _ in 0..3 {
            app.update();
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        let mut seen = Vec::new();
        for _ in 0..12 {
            app.update();
            seen.push(frame(&mut app));
        }
        assert!(seen.iter().all(|&i| (1..=4).contains(&i)), "{seen:?}");
        assert!(seen.windows(2).any(|w| w[0] != w[1]), "{seen:?}");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyD);
        app.update();
        assert_eq!(frame(&mut app), 0);
    }

    #[test]
    fn panel_starts_off_and_the_room_is_dark() {
        let mut app = app();
        assert_eq!(state(&mut app), LightPanelState::Off);
        assert!(is_dark(&mut app));
    }

    #[test]
    fn the_right_id_turns_the_light_on_and_reveals_the_room() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(state(&mut app), LightPanelState::On);
        assert!(!is_dark(&mut app));
    }

    #[test]
    fn a_wrong_id_does_nothing() {
        let mut app = app();
        press(&mut app, "light-bnt");
        assert_eq!(state(&mut app), LightPanelState::Off);
        assert!(is_dark(&mut app));
    }

    #[test]
    fn a_repeated_press_keeps_it_on_and_a_wrong_id_afterwards_changes_nothing() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, "otro");
        assert_eq!(state(&mut app), LightPanelState::On);
        assert!(!is_dark(&mut app));
    }

    #[test]
    fn the_light_panel_starts_hidden_and_unscanned() {
        let mut app = app();
        let world = app.world_mut();
        let (visibility, _) = world
            .query_filtered::<(&Visibility, &Unscanned), With<LightPanelState>>()
            .single(world)
            .unwrap();
        assert_eq!(*visibility, Visibility::Hidden);
    }

    fn sign_visibility(app: &mut App) -> Visibility {
        let world = app.world_mut();
        *world
            .query::<(&Inspectable, &Visibility)>()
            .iter(world)
            .find(|(i, _)| i.id == "SIGN_01")
            .map(|(_, v)| v)
            .unwrap()
    }

    #[test]
    fn the_sign_starts_hidden_and_without_unscanned_or_collision() {
        let mut app = app();
        assert_eq!(sign_visibility(&mut app), Visibility::Hidden);
        let world = app.world_mut();
        let (has_unscanned, has_collider, has_solid) = world
            .query::<(
                &Inspectable,
                Has<Unscanned>,
                Has<codex_core::Collider>,
                Has<codex_core::Solid>,
            )>()
            .iter(world)
            .find(|(i, ..)| i.id == "SIGN_01")
            .map(|(_, a, b, c)| (a, b, c))
            .unwrap();
        assert!(!has_unscanned && !has_collider && !has_solid);
    }

    #[test]
    fn lighting_the_room_reveals_the_sign() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(sign_visibility(&mut app), Visibility::Inherited);
    }

    #[test]
    fn a_wrong_id_leaves_the_sign_hidden() {
        let mut app = app();
        press(&mut app, "light-bnt");
        assert_eq!(sign_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn the_sign_carries_both_codex_ids() {
        let mut app = app();
        let world = app.world_mut();
        let ids = world
            .query::<(&Inspectable, &DiscoversOnInspect)>()
            .iter(world)
            .find(|(i, _)| i.id == "SIGN_01")
            .map(|(_, d)| d.0)
            .unwrap();
        assert_eq!(ids, ["finding.sign-01", "css.unknown-property"]);
    }

    #[test]
    fn the_sign_is_on_the_right_of_the_light_panel() {
        let mut app = app();
        let world = app.world_mut();
        let x_of = |world: &mut World, id: &str| {
            world
                .query::<(&Inspectable, &Transform)>()
                .iter(world)
                .find(|(i, _)| i.id == id)
                .map(|(_, t)| t.translation.x)
                .unwrap()
        };
        assert!(x_of(world, "SIGN_01") > x_of(world, "light-panel"));
    }

    #[test]
    fn lighting_the_room_does_not_reveal_a_panel_nobody_scanned() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        let world = app.world_mut();
        let visibility = *world
            .query_filtered::<&Visibility, With<LightPanelState>>()
            .single(world)
            .unwrap();
        assert_eq!(visibility, Visibility::Hidden);
        assert_eq!(world.query::<&Unscanned>().iter(world).count(), 1);
    }

    fn discovered_ids(app: &mut App) -> Vec<String> {
        let messages = app.world().resource::<Messages<codex_core::Discovered>>();
        messages
            .iter_current_update_messages()
            .map(|d| d.id.to_string())
            .collect()
    }

    #[test]
    fn lighting_the_panel_discovers_first_creation_once() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(discovered_ids(&mut app), ["finding.first-creation"]);
        press(&mut app, LIGHT_BUTTON_ID);
        assert!(discovered_ids(&mut app).is_empty());
    }

    #[test]
    fn a_wrong_id_discovers_nothing() {
        let mut app = app();
        press(&mut app, "light-bnt");
        assert!(discovered_ids(&mut app).is_empty());
    }

    #[test]
    fn a_wrong_id_leaves_the_panel_hidden() {
        let mut app = app();
        press(&mut app, "light-bnt");
        let world = app.world_mut();
        let visibility = *world
            .query_filtered::<&Visibility, With<LightPanelState>>()
            .single(world)
            .unwrap();
        assert_eq!(visibility, Visibility::Hidden);
    }
}
