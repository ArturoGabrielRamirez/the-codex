//! Recoger, juntar y volcar (B-REC, [D-184]): `G` recoge la unidad suelta más cercana al alcance,
//! el frasco o la bolsa en la mano juntan solos lo que llega a su caja, y mantener el click izquierdo los vuelca
//! (I-56). La grilla es del mundo: este frente pide con `CollectMaterial` y `SpawnMaterial`, y
//! suma o descuenta lo que vuelve en `MaterialCollected` y `MaterialPoured` ([D-185]).
//!
//! [D-184]: ../../../docs/07-audit/decision-log.md
//! [D-185]: ../../../docs/07-audit/decision-log.md

use crate::button::PRESS_RADIUS;
use crate::editor::Facing;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use codex_core::{
    COLLECT_DROPS_PER_SEC, CONTAINER_DROPS, CollectMaterial, Collider, Container, ContainerKind,
    DropInWorld, Dropped, Fill, Hand, Inventory, LooseUnit, Material, MaterialCollected,
    MaterialPoured, Player, PourMaterial, PourOrigin, Simulation, SpawnMaterial,
};

/// Tamaño de la caja del recipiente en la mano, en píxeles de mundo: el mismo que tiene en el
/// mundo. Provisorio.
const HAND_SIZE: Vec2 = Vec2::new(12., 18.);
/// Gotas por segundo que salen al volcar el recipiente con el click (I-56). Provisorio, igual que juntar.
pub(crate) const POUR_DROPS_PER_SEC: f32 = 150.;
/// Tamaño de la caja donde cae lo volcado, pegada bajo la base del recipiente: el ancho del
/// recipiente y dos filas de celdas (4×2), para que el chorro no se ahogue en su propia caja.
const POUR_SIZE: Vec2 = Vec2::new(12., 6.);

/// Si hay un pedido de volcar sin responder. Lo pone `pour_from_hand` al pedir y lo saca
/// `pay_poured` al llegar la respuesta de ese pedido, que corre también con el mundo en pausa:
/// así abrir el Hacker Mode con el click apretado no deja la respuesta sin leer.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct HandPourInFlight(pub bool);
/// La tecla que hace juntar a la bolsa mientras se mantiene: los granulares se juntan solo así.
const GRANULAR_KEY: KeyCode = KeyCode::KeyE;

/// Hacia dónde está el cursor en el mundo, o `None` si está fuera de la ventana. Lo llena
/// `read_aim` cada cuadro; el volcado apunta ahí.
#[derive(Resource, Default, Debug, PartialEq)]
pub(crate) struct PourAim(pub Option<Vec2>);

/// El click izquierdo mantenido vuelca el recipiente de la mano (D-196).
fn pour_held(mouse: &Option<Res<ButtonInput<MouseButton>>>) -> bool {
    mouse.as_ref().is_some_and(|m| m.pressed(MouseButton::Left))
}

/// Velocidad del chorro: la misma magnitud de siempre, apuntada desde la boca del recipiente
/// hacia el cursor. Sin cursor, o con el cursor encima del recipiente, sale hacia adelante.
pub(crate) fn pour_velocity(origin: Vec2, aim: Option<Vec2>, facing: f32) -> Vec2 {
    let toward = aim.map(|a| a - origin).filter(|d| d.length() > 1.);
    let dir = toward
        .map(Vec2::normalize)
        .unwrap_or_else(|| Vec2::new(facing * POUR_SPEED.x, POUR_SPEED.y).normalize());
    dir * POUR_SPEED.length()
}

/// Lee dónde está el cursor en el mundo. Igual que la herramienta de prueba de la simulación.
fn read_aim(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut aim: ResMut<PourAim>,
) {
    // Sin ventana (los tests) no toca lo que haya puesto quien la usa.
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    aim.0 = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(transform, cursor).ok());
}
/// Con qué velocidad sale el chorro, en px/s, mirando a la derecha: hacia adelante y un poco hacia
/// arriba, así dibuja una curva antes de caer.
const POUR_SPEED: Vec2 = Vec2::new(120., 40.);
/// Cuánto se inclina el recipiente hacia el suelo mientras vuelca, en radianes (unos 20°).
pub(crate) const POUR_TILT: f32 = 0.35;
/// A qué distancia del costado del jugador aparece la madera de prueba de `F7`.
const TEST_DROP_GAP: f32 = 20.;

pub(crate) struct HandPlugin;

impl Plugin for HandPlugin {
    fn build(&self, app: &mut App) {
        // `add_message` no duplica nada si el mundo ya los registró.
        app.init_resource::<HandPourInFlight>()
            .init_resource::<PourAim>()
            .add_message::<CollectMaterial>()
            .add_message::<MaterialCollected>()
            .add_message::<MaterialPoured>()
            .add_message::<SpawnMaterial>()
            .add_message::<DropInWorld>()
            .add_systems(
                Update,
                (
                    (
                        pick_up,
                        (read_aim, pour_from_hand, ask_for_drops)
                            .chain()
                            .after(pay_poured),
                        drop_test_wood,
                        drop_test_stone,
                        give_test_jar,
                        give_test_bag,
                    )
                        .run_if(resource_equals(Simulation::Running)),
                    fill_from_world,
                    pay_poured,
                    show_held,
                ),
            )
            .add_systems(Startup, spawn_held_view);
    }
}

/// La entidad más cercana a `origin` a `radius` o menos. A igual distancia gana la de menor índice,
/// así el resultado no depende del orden de la consulta.
pub(crate) fn nearest_within(
    origin: Vec2,
    candidates: &[(Entity, Vec2)],
    radius: f32,
) -> Option<Entity> {
    candidates
        .iter()
        .map(|(entity, position)| (origin.distance(*position), *entity))
        .filter(|(distance, _)| *distance <= radius)
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.index().cmp(&b.1.index())))
        .map(|(_, entity)| entity)
}

/// Centro y tamaño de la caja del recipiente en la mano: al costado hacia donde mira el jugador, a
/// media altura del cuerpo, como se sostiene. `half` es la media caja del jugador.
pub(crate) fn hand_box(player: Vec2, half: Vec2, facing: f32) -> (Vec2, Vec2) {
    let x = player.x + facing * (half.x + HAND_SIZE.x / 2.);
    (Vec2::new(x, player.y), HAND_SIZE)
}

/// Alto de la franja donde la bolsa toma granulares: lo que toca los pies (D-195).
const CONTACT_DEPTH: f32 = 6.;
/// Cuánto se estira la franja a cada lado del cuerpo, para lo que toca al jugador de costado.
const CONTACT_SIDE: f32 = 3.;

/// Franja bajo los pies donde la bolsa toma granulares: no a media altura, sino lo que toca al
/// jugador. La arena parada o pisada entra acá aunque esté más abajo que la mano (D-195).
pub(crate) fn contact_box(player: Vec2, half: Vec2) -> (Vec2, Vec2) {
    let feet = player.y - half.y;
    let size = Vec2::new(2. * half.x + 2. * CONTACT_SIDE, CONTACT_DEPTH);
    (Vec2::new(player.x, feet - CONTACT_DEPTH / 2.), size)
}

/// Centro y tamaño de la caja donde cae lo volcado: pegada bajo la base del recipiente.
pub(crate) fn pour_box(hand_center: Vec2, hand_size: Vec2) -> (Vec2, Vec2) {
    let y = hand_center.y - hand_size.y / 2. - POUR_SIZE.y / 2.;
    (Vec2::new(hand_center.x, y), POUR_SIZE)
}

/// Mantener el click izquierdo vuelca el recipiente de la mano: pide al mundo un chorro de unas 150
/// gotas por segundo, sin pasar lo que tiene, y las descuenta al enviar.
///
/// Hay un solo pedido en vuelo: no vuelve a pedir hasta que `pay_poured` lee la respuesta. Mientras
/// espera, las gotas del chorro se acumulan, así la velocidad no cambia.
#[allow(clippy::too_many_arguments)]
fn pour_from_hand(
    time: Res<Time>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    facing: Res<Facing>,
    aim: Res<PourAim>,
    mut player: Query<(&Transform, &mut Hand, Option<&Collider>), With<Player>>,
    mut in_flight: ResMut<HandPourInFlight>,
    mut owed: Local<f32>,
    mut pour: MessageWriter<SpawnMaterial>,
) {
    let Ok((transform, mut hand, collider)) = player.single_mut() else {
        *owed = 0.;
        return;
    };
    let fill = match hand.as_ref() {
        Hand::Equipped(container) => container.fill,
        _ => None,
    };
    let (Some(fill), true) = (fill, pour_held(&mouse)) else {
        *owed = 0.;
        return;
    };
    *owed = (*owed + POUR_DROPS_PER_SEC * time.delta_secs()).min(POUR_DROPS_PER_SEC);
    if in_flight.0 {
        return;
    }
    let max_drops = (owed.floor() as u16).min(fill.drops);
    if max_drops == 0 {
        return;
    }
    *owed -= f32::from(max_drops);
    // Las gotas salen del recipiente al enviar: el chorro ya es material en vuelo, aunque cambie
    // lo que hay en la mano antes de la respuesta (no se duplica).
    if let Hand::Equipped(container) = hand.as_mut() {
        container.remove(max_drops);
    }
    let half = collider.map_or(Vec2::ZERO, |c| c.half);
    let (hand_center, size) = hand_box(transform.translation.truncate(), half, facing.0);
    let (center, size) = pour_box(hand_center, size);
    pour.write(SpawnMaterial {
        center,
        size,
        material: fill.material,
        max_drops,
        origin: PourOrigin::Hand,
        velocity: pour_velocity(hand_center, aim.0, facing.0),
    });
    in_flight.0 = true;
}

/// `G` recoge la unidad suelta más cercana al alcance y la suma al inventario.
fn pick_up(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&Transform, &mut Inventory), With<Player>>,
    units: Query<(Entity, &Transform, &LooseUnit)>,
) {
    if !keys.just_pressed(KeyCode::KeyG) {
        return;
    }
    let Ok((transform, mut inventory)) = player.single_mut() else {
        return;
    };
    let candidates: Vec<(Entity, Vec2)> = units
        .iter()
        .map(|(entity, t, _)| (entity, t.translation.truncate()))
        .collect();
    let Some(target) = nearest_within(transform.translation.truncate(), &candidates, PRESS_RADIUS)
    else {
        return;
    };
    if let Ok((_, _, unit)) = units.get(target) {
        inventory.add_unit(unit.0);
        commands.entity(target).despawn();
    }
}

/// Con un recipiente equipado y lugar libre, pide al mundo las gotas de este cuadro: a
/// `COLLECT_DROPS_PER_SEC`, guardando la fracción que sobra para el cuadro siguiente.
fn ask_for_drops(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    facing: Res<Facing>,
    player: Query<(&Transform, &Hand, Option<&Collider>), With<Player>>,
    mut owed: Local<f32>,
    mut requests: MessageWriter<CollectMaterial>,
) {
    // Volcado no junta: se anularía con lo que sale (I-56).
    let Ok((transform, Hand::Equipped(container), collider)) = player.single() else {
        *owed = 0.;
        return;
    };
    if pour_held(&mouse) {
        *owed = 0.;
        return;
    }
    // La bolsa junta solo con `E` mantenida; el frasco junta solo.
    if container.kind == ContainerKind::Bag && !keys.pressed(GRANULAR_KEY) {
        *owed = 0.;
        return;
    }
    let room = container.room();
    if room == 0 {
        *owed = 0.;
        return;
    }
    *owed = (*owed + COLLECT_DROPS_PER_SEC * time.delta_secs()).min(COLLECT_DROPS_PER_SEC);
    let max_drops = (owed.floor() as u16).min(room);
    if max_drops == 0 {
        return;
    }
    *owed -= f32::from(max_drops);
    let half = collider.map_or(Vec2::ZERO, |c| c.half);
    let at = transform.translation.truncate();
    // Granulares: la franja de los pies. Líquidos: la caja de la mano, a media altura.
    let (center, size) = match container.kind {
        ContainerKind::Bag => contact_box(at, half),
        ContainerKind::Jar => hand_box(at, half, facing.0),
    };
    requests.write(CollectMaterial {
        center,
        size,
        kind: container.kind,
        material: container.fill.map(|f| f.material),
        max_drops,
    });
}

/// Suma al recipiente de la mano lo que el mundo sacó para él.
fn fill_from_world(
    mut collected: MessageReader<MaterialCollected>,
    mut player: Query<&mut Hand, With<Player>>,
) {
    let Ok(mut hand) = player.single_mut() else {
        collected.clear();
        return;
    };
    for got in collected.read() {
        if let Hand::Equipped(container) = hand.as_mut() {
            container.add(got.material, got.drops);
        }
    }
}

/// Descuenta del recipiente de la mano lo que el mundo derramó para un `div` con material. Volcar ya
/// descontó al enviar: su respuesta solo libera el pedido. Corre aunque el mundo esté en pausa,
/// como el derrame. Si la mano ya no lleva ese material, no toca nada.
fn pay_poured(
    mut poured: MessageReader<MaterialPoured>,
    mut in_flight: ResMut<HandPourInFlight>,
    mut player: Query<&mut Hand, With<Player>>,
) {
    let Ok(mut hand) = player.single_mut() else {
        poured.clear();
        return;
    };
    for got in poured.read() {
        if got.origin == PourOrigin::Hand {
            // El volcado ya descontó al enviar: la respuesta solo libera el pedido.
            in_flight.0 = false;
            continue;
        }
        if let Hand::Equipped(container) = hand.as_mut()
            && container.fill.is_some_and(|f| f.material == got.material)
        {
            container.remove(got.drops);
        }
    }
}

/// El recipiente en la mano, a la vista: un rectángulo de color mientras no haya arte.
#[derive(Component)]
pub(crate) struct HeldView;

pub(crate) fn held_color(kind: ContainerKind) -> Color {
    match kind {
        ContainerKind::Jar => Color::srgb_u8(150, 210, 230),
        ContainerKind::Bag => Color::srgb_u8(200, 170, 110),
    }
}

fn spawn_held_view(mut commands: Commands) {
    commands.spawn((
        HeldView,
        codex_core::NoCode,
        Sprite::from_color(Color::WHITE, HAND_SIZE),
        Transform::from_xyz(0., 0., 2.),
        Visibility::Hidden,
    ));
}

/// Lo que hace falta del jugador para ubicar la mano.
type PlayerHand = (&'static Transform, &'static Hand, Option<&'static Collider>);

/// Pone el rectángulo en la caja de la mano, con el color del recipiente, o lo oculta.
fn show_held(
    facing: Res<Facing>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    simulation: Res<Simulation>,
    player: Query<PlayerHand, (With<Player>, Without<HeldView>)>,
    mut view: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<HeldView>>,
) {
    let Ok((mut transform, mut sprite, mut visibility)) = view.single_mut() else {
        return;
    };
    let held = player
        .single()
        .ok()
        .and_then(|(t, hand, collider)| match hand {
            Hand::Equipped(container) => Some((t, *container, collider)),
            _ => None,
        });
    let Some((player_transform, container, collider)) = held else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let half = collider.map_or(Vec2::ZERO, |c| c.half);
    let (center, _) = hand_box(player_transform.translation.truncate(), half, facing.0);
    transform.translation = center.extend(transform.translation.z);
    // Mientras vuelca, la boca baja hacia adelante; al soltar el click vuelve a quedar derecho.
    let pouring =
        pour_held(&mouse) && container.fill.is_some() && *simulation == Simulation::Running;
    let tilt = if pouring { -facing.0 * POUR_TILT } else { 0. };
    transform.rotation = Quat::from_rotation_z(tilt);
    sprite.color = held_color(container.kind);
    visibility.set_if_neq(Visibility::Inherited);
}

/// Tecla de prueba: `F7` tira una madera delante del jugador, para probar `G` sin esperar a que
/// romper suelte unidades (A-DROP). Mismo criterio que `F5` y `F6` en la vida.
fn drop_test_wood(
    keys: Res<ButtonInput<KeyCode>>,
    facing: Res<Facing>,
    player: Query<(&Transform, Option<&Collider>), With<Player>>,
    drops: MessageWriter<DropInWorld>,
) {
    if keys.just_pressed(KeyCode::F7) {
        drop_in_front(Material::Wood, &facing, &player, drops);
    }
}

/// Tecla de prueba: `F12` tira una piedra delante del jugador, para probar el `div` de piedra sin
/// esperar a que algo la suelte. `F11` ya es pantalla completa.
fn drop_test_stone(
    keys: Res<ButtonInput<KeyCode>>,
    facing: Res<Facing>,
    player: Query<(&Transform, Option<&Collider>), With<Player>>,
    drops: MessageWriter<DropInWorld>,
) {
    if keys.just_pressed(KeyCode::F12) {
        drop_in_front(Material::Stone, &facing, &player, drops);
    }
}

/// Tira una unidad de `material` delante del jugador.
fn drop_in_front(
    material: Material,
    facing: &Facing,
    player: &Query<(&Transform, Option<&Collider>), With<Player>>,
    mut drops: MessageWriter<DropInWorld>,
) {
    let Ok((transform, collider)) = player.single() else {
        return;
    };
    let half = collider.map_or(Vec2::ZERO, |c| c.half);
    let at = transform.translation.truncate() + Vec2::X * facing.0 * (half.x + TEST_DROP_GAP);
    drops.write(DropInWorld {
        item: Dropped::Unit(material),
        at,
    });
}

/// Tecla de prueba: `F9` guarda un frasco vacío en el inventario, para probar equipar y juntar sin
/// esperar al cofre de W0.
fn give_test_jar(keys: Res<ButtonInput<KeyCode>>, player: Query<&mut Inventory, With<Player>>) {
    if keys.just_pressed(KeyCode::F9) {
        store(ContainerKind::Jar, None, player);
    }
}

/// Tecla de prueba: `F10` guarda una bolsa vacía en el inventario, para probar la arena. Con
/// `Shift`, una bolsa llena de ceniza: hasta que la madera al arder la deje, no hay de dónde juntarla.
fn give_test_bag(keys: Res<ButtonInput<KeyCode>>, player: Query<&mut Inventory, With<Player>>) {
    if keys.just_pressed(KeyCode::F10) {
        let ash = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let fill = ash.then_some(Fill {
            material: PourMaterial::Ash,
            drops: CONTAINER_DROPS,
        });
        store(ContainerKind::Bag, fill, player);
    }
}

fn store(kind: ContainerKind, fill: Option<Fill>, mut player: Query<&mut Inventory, With<Player>>) {
    if let Ok(mut inventory) = player.single_mut() {
        inventory.store_container(Container { kind, fill });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{
        CollectMaterial, Collider, Container, ContainerKind, DropInWorld, Dropped, Fill, Hand,
        Inventory, LooseUnit, Material, MaterialCollected, MaterialPoured, Player, PourMaterial,
        PourOrigin, Simulation, SpawnMaterial,
    };
    use std::time::Duration;

    /// Media caja del jugador, como en el juego.
    const HALF: Vec2 = Vec2::new(18., 43.5);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Simulation>()
            .init_resource::<crate::editor::Facing>()
            .add_plugins(HandPlugin);
        app.update();
        app
    }

    fn player(app: &mut App, hand: Hand) -> Entity {
        app.world_mut()
            .spawn((
                Player,
                hand,
                Collider { half: HALF },
                Transform::from_xyz(0., 0., 0.),
            ))
            .id()
    }

    fn unit(app: &mut App, x: f32) -> Entity {
        app.world_mut()
            .spawn((LooseUnit(Material::Wood), Transform::from_xyz(x, 0., 0.)))
            .id()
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

    fn jar() -> Container {
        Container {
            kind: ContainerKind::Jar,
            fill: None,
        }
    }

    fn requests(app: &mut App) -> Vec<CollectMaterial> {
        app.world_mut()
            .resource_mut::<Messages<CollectMaterial>>()
            .drain()
            .collect()
    }

    #[test]
    fn nearest_within_picks_the_closest_inside_the_radius() {
        let mut world = World::new();
        let (a, b) = (world.spawn_empty().id(), world.spawn_empty().id());
        let candidates = [(a, Vec2::new(50., 0.)), (b, Vec2::new(-30., 0.))];
        assert_eq!(nearest_within(Vec2::ZERO, &candidates, 80.), Some(b));
        assert_eq!(nearest_within(Vec2::ZERO, &candidates, 20.), None);
    }

    #[test]
    fn g_picks_up_the_nearest_loose_unit_in_reach() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        let near = unit(&mut app, 40.);
        let far = unit(&mut app, 300.);
        tap(&mut app, KeyCode::KeyG);
        assert!(app.world().get_entity(near).is_err());
        assert!(app.world().get_entity(far).is_ok());
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().units,
            vec![(Material::Wood, 1)]
        );
    }

    #[test]
    fn g_does_nothing_while_the_world_is_paused() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        let near = unit(&mut app, 40.);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        tap(&mut app, KeyCode::KeyG);
        assert!(app.world().get_entity(near).is_ok());
        assert!(app.world().get::<Inventory>(p).unwrap().units.is_empty());
    }

    #[test]
    fn an_equipped_container_asks_for_drops_at_the_hand_at_the_set_rate() {
        let mut app = app();
        player(&mut app, Hand::Equipped(jar()));
        requests(&mut app);
        // Los mensajes viven dos cuadros: se juntan después de cada uno.
        let mut sent = Vec::new();
        for _ in 0..10 {
            app.update();
            sent.extend(requests(&mut app));
        }
        let total: u32 = sent.iter().map(|r| u32::from(r.max_drops)).sum();
        // 10 cuadros de 100 ms a 150 gotas por segundo.
        assert!((140..=150).contains(&total), "{total}");
        let first = sent[0];
        assert_eq!(first.kind, ContainerKind::Jar);
        assert_eq!(first.material, None);
        assert_eq!(first.center, hand_box(Vec2::ZERO, HALF, 1.).0);
        assert!(
            first.center.x > 0.,
            "mira a la derecha: la mano va a la derecha"
        );
    }

    #[test]
    fn nothing_is_asked_with_an_empty_hand_a_full_container_or_the_world_paused() {
        let full = Container {
            kind: ContainerKind::Jar,
            fill: Some(Fill {
                material: PourMaterial::Water,
                drops: codex_core::CONTAINER_DROPS,
            }),
        };
        for (hand, paused) in [
            (Hand::Empty, false),
            (Hand::Equipped(full), false),
            (Hand::Equipped(jar()), true),
        ] {
            let mut app = app();
            player(&mut app, hand);
            if paused {
                *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
            }
            app.update();
            app.update();
            assert!(requests(&mut app).is_empty(), "{hand:?} {paused}");
        }
    }

    #[test]
    fn what_the_world_collected_goes_into_the_equipped_container() {
        let mut app = app();
        let p = player(&mut app, Hand::Equipped(jar()));
        app.world_mut().write_message(MaterialCollected {
            material: PourMaterial::Water,
            drops: 40,
        });
        app.update();
        let Some(Hand::Equipped(held)) = app.world().get::<Hand>(p).copied() else {
            panic!("la mano tiene que seguir con el frasco");
        };
        assert_eq!(
            held.fill,
            Some(Fill {
                material: PourMaterial::Water,
                drops: 40
            })
        );
    }

    #[test]
    fn f7_drops_a_test_wood_unit_in_front_of_the_player() {
        let mut app = app();
        player(&mut app, Hand::Empty);
        tap(&mut app, KeyCode::F7);
        let dropped: Vec<DropInWorld> = app
            .world_mut()
            .resource_mut::<Messages<DropInWorld>>()
            .drain()
            .collect();
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].item, Dropped::Unit(Material::Wood));
        assert!(dropped[0].at.x > 0., "adelante, mirando a la derecha");
    }

    fn water_jar(drops: u16) -> Hand {
        Hand::Equipped(Container {
            kind: ContainerKind::Jar,
            fill: Some(Fill {
                material: PourMaterial::Water,
                drops,
            }),
        })
    }

    /// Hace de mundo: responde cada derrame como si hubiera entrado entero. Corre en `PostUpdate`,
    /// después del pedido y antes de que el test vacíe los mensajes.
    fn answer_pours(
        mut asked: MessageReader<SpawnMaterial>,
        mut poured: MessageWriter<MaterialPoured>,
    ) {
        for ask in asked.read() {
            poured.write(MaterialPoured {
                material: ask.material,
                drops: ask.max_drops,
                origin: ask.origin,
            });
        }
    }

    fn with_world(mut app: App) -> App {
        app.add_systems(PostUpdate, answer_pours);
        app
    }

    fn spawns(app: &mut App) -> Vec<SpawnMaterial> {
        app.world_mut()
            .resource_mut::<Messages<SpawnMaterial>>()
            .drain()
            .collect()
    }

    /// Mantiene el click izquierdo durante `frames` cuadros y devuelve los pedidos de derrame y de
    /// juntar.
    fn hold_v(app: &mut App, frames: usize) -> (Vec<SpawnMaterial>, Vec<CollectMaterial>) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        let (mut poured, mut asked) = (Vec::new(), Vec::new());
        for _ in 0..frames {
            app.update();
            poured.extend(spawns(app));
            asked.extend(requests(app));
        }
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        mouse.clear();
        (poured, asked)
    }

    fn total(poured: &[SpawnMaterial]) -> u32 {
        poured.iter().map(|p| u32::from(p.max_drops)).sum()
    }

    #[test]
    fn a_pour_takes_its_drops_from_the_jar_when_it_is_sent() {
        let mut app = with_world(app());
        let p = player(&mut app, water_jar(768));
        let (poured, _) = hold_v(&mut app, 1);
        let sent = total(&poured);
        assert!(sent > 0, "hay un pedido");
        let Some(Hand::Equipped(jar)) = app.world().get::<Hand>(p).copied() else {
            panic!("el frasco sigue en la mano");
        };
        assert_eq!(
            jar.fill.map_or(0, |f| u32::from(f.drops)),
            768 - sent,
            "las gotas salen del frasco al enviar, no al llegar la respuesta"
        );
    }

    #[test]
    fn a_pour_aims_at_the_cursor_at_the_same_speed() {
        let mut app = with_world(app());
        player(&mut app, water_jar(768));
        // La boca del recipiente queda en (24, 0): el cursor está abajo, a la izquierda.
        app.world_mut().resource_mut::<PourAim>().0 = Some(Vec2::new(-76., -100.));
        let (poured, _) = hold_v(&mut app, 1);
        let shot = poured.first().expect("hay un pedido de derrame");
        let dir = shot.velocity.normalize();
        // Desde la boca (24, 0) hacia el cursor (-76, -100): (-100, -100).
        assert!(
            (dir - Vec2::new(-100., -100.).normalize()).length() < 1e-4,
            "{dir}"
        );
        assert!((shot.velocity.length() - POUR_SPEED.length()).abs() < 1e-3);
    }

    #[test]
    fn with_no_cursor_a_pour_still_goes_forward() {
        let mut app = with_world(app());
        player(&mut app, water_jar(768));
        let (poured, _) = hold_v(&mut app, 1);
        let shot = poured.first().expect("hay un pedido de derrame");
        assert!(shot.velocity.x > 0. && shot.velocity.y > 0.);
    }

    #[test]
    fn the_hand_box_is_at_mid_body() {
        let (center, size) = hand_box(Vec2::ZERO, Vec2::new(10., 33.), 1.);
        assert_eq!(center, Vec2::new(10. + 6., 0.));
        assert_eq!(size, Vec2::new(12., 18.));
        let (left, _) = hand_box(Vec2::new(0., 50.), Vec2::new(10., 33.), -1.);
        assert_eq!(left, Vec2::new(-16., 50.));
    }

    #[test]
    fn holding_v_pours_from_under_the_hand_at_the_set_rate() {
        let mut app = with_world(app());
        player(&mut app, water_jar(768));
        spawns(&mut app);
        let (poured, _) = hold_v(&mut app, 10);
        // 10 cuadros de 100 ms a 150 gotas por segundo.
        assert!((140..=150).contains(&total(&poured)), "{}", total(&poured));
        let (hand, size) = hand_box(Vec2::ZERO, HALF, 1.);
        for pour in &poured {
            assert_eq!(pour.material, PourMaterial::Water);
            assert!(
                pour.center.y < hand.y - size.y / 2.,
                "debajo de la base del frasco"
            );
            assert_eq!(pour.center.x, hand.x);
        }
    }

    #[test]
    fn pouring_never_asks_for_more_than_the_container_has() {
        // Con el mundo respondiendo y sin respuesta: nunca se pide más de lo que hay.
        for answered in [true, false] {
            let mut app = if answered { with_world(app()) } else { app() };
            let p = player(&mut app, water_jar(5));
            let (poured, _) = hold_v(&mut app, 10);
            assert_eq!(total(&poured), 5, "respondido: {answered}");
            if answered {
                assert_eq!(app.world().get::<Hand>(p), Some(&Hand::Equipped(jar())));
            }
        }
    }

    #[test]
    fn pausing_with_a_pour_in_flight_does_not_jam_v() {
        let mut app = with_world(app());
        player(&mut app, water_jar(768));
        hold_v(&mut app, 1);
        // Se abre el Hacker Mode con `V` apretada: la respuesta llega con el mundo en pausa.
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        for _ in 0..5 {
            app.update();
        }
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Running;
        let (poured, _) = hold_v(&mut app, 3);
        assert!(!poured.is_empty(), "V sigue volcando después de la pausa");
    }

    #[test]
    fn a_div_answer_does_not_free_the_hand_pour() {
        let mut app = app();
        player(&mut app, water_jar(768));
        let (first, _) = hold_v(&mut app, 1);
        assert_eq!(first.len(), 1);
        app.world_mut().write_message(MaterialPoured {
            material: PourMaterial::Water,
            drops: 0,
            origin: PourOrigin::Div,
        });
        let (again, _) = hold_v(&mut app, 3);
        assert!(
            again.is_empty(),
            "la respuesta de un div no es la de V: {again:?}"
        );
    }

    #[test]
    fn pouring_waits_for_the_answer_before_asking_again() {
        let mut app = app();
        player(&mut app, water_jar(768));
        let (poured, _) = hold_v(&mut app, 5);
        assert_eq!(
            poured.len(),
            1,
            "sin respuesta no vuelve a pedir: {poured:?}"
        );
    }

    #[test]
    fn releasing_v_stops_the_pour_and_collecting_resumes() {
        let mut app = app();
        player(&mut app, water_jar(300));
        requests(&mut app);
        let (_, asked) = hold_v(&mut app, 5);
        assert!(asked.is_empty(), "volcando no junta: {asked:?}");
        let mut poured = Vec::new();
        let mut asked = Vec::new();
        for _ in 0..5 {
            app.update();
            poured.extend(spawns(&mut app));
            asked.extend(requests(&mut app));
        }
        assert!(poured.is_empty(), "{poured:?}");
        assert!(!asked.is_empty(), "al soltar V vuelve a juntar");
    }

    #[test]
    fn v_does_nothing_paused_with_an_empty_hand_or_an_empty_container() {
        for (hand, paused) in [
            (water_jar(300), true),
            (Hand::Empty, false),
            (Hand::Equipped(jar()), false),
        ] {
            let mut app = app();
            player(&mut app, hand);
            if paused {
                *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
            }
            let (poured, _) = hold_v(&mut app, 5);
            assert!(poured.is_empty(), "{hand:?} {paused}");
        }
    }

    #[test]
    fn a_hand_answer_frees_the_pour_and_does_not_pay_twice() {
        // El volcado ya descontó al enviar: su respuesta no vuelve a restar.
        let mut app = app();
        let p = player(&mut app, water_jar(500));
        app.world_mut().write_message(MaterialPoured {
            material: PourMaterial::Water,
            drops: 100,
            origin: PourOrigin::Hand,
        });
        app.update();
        let Some(Hand::Equipped(jar)) = app.world().get::<Hand>(p).copied() else {
            panic!("el frasco sigue en la mano");
        };
        assert_eq!(jar.fill.map(|f| f.drops), Some(500));
    }

    fn held_view(app: &mut App) -> (Visibility, Vec2) {
        let w = app.world_mut();
        let (visibility, transform) = w
            .query_filtered::<(&Visibility, &Transform), With<HeldView>>()
            .single(w)
            .unwrap();
        (*visibility, transform.translation.truncate())
    }

    #[test]
    fn the_held_container_shows_at_the_hand_and_hides_when_put_away() {
        let mut app = app();
        let p = player(&mut app, Hand::Equipped(jar()));
        app.update();
        assert_eq!(
            held_view(&mut app),
            (Visibility::Inherited, hand_box(Vec2::ZERO, HALF, 1.).0)
        );
        *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Empty;
        app.update();
        assert_eq!(held_view(&mut app).0, Visibility::Hidden);
    }

    #[test]
    fn a_bag_collects_granulars_only_while_z_is_held() {
        let mut app = app();
        player(
            &mut app,
            Hand::Equipped(Container {
                kind: ContainerKind::Bag,
                fill: None,
            }),
        );
        for _ in 0..3 {
            app.update();
        }
        assert!(requests(&mut app).is_empty(), "sin Z no junta");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let asked = requests(&mut app);
        assert!(!asked.is_empty(), "con Z sí junta");
        assert_eq!(asked[0].kind, ContainerKind::Bag);
    }

    #[test]
    fn a_bag_takes_granulars_from_the_feet_while_z_is_held() {
        let mut app = app();
        player(
            &mut app,
            Hand::Equipped(Container {
                kind: ContainerKind::Bag,
                fill: None,
            }),
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let asked = requests(&mut app);
        let feet = -HALF.y;
        let top = asked[0].center.y + asked[0].size.y / 2.;
        assert!(
            (top - feet).abs() < 1e-4,
            "la caja empieza en los pies: {top}"
        );
        assert!(
            asked[0].center.x.abs() < 1e-4,
            "debajo del jugador, no adelante"
        );
        assert!(asked[0].size.x > 2. * HALF.x, "cubre el ancho del cuerpo");
    }

    #[test]
    fn f10_puts_an_empty_test_bag_in_the_inventory() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        tap(&mut app, KeyCode::F10);
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().containers,
            vec![Container {
                kind: ContainerKind::Bag,
                fill: None,
            }]
        );
    }

    #[test]
    fn shift_f10_puts_a_full_test_bag_of_ash_in_the_inventory() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        tap(&mut app, KeyCode::F10);
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().containers,
            vec![Container {
                kind: ContainerKind::Bag,
                fill: Some(Fill {
                    material: PourMaterial::Ash,
                    drops: CONTAINER_DROPS,
                }),
            }]
        );
    }

    #[test]
    fn f12_drops_a_test_stone_unit_in_front_of_the_player() {
        let mut app = app();
        player(&mut app, Hand::Empty);
        tap(&mut app, KeyCode::F12);
        let dropped: Vec<DropInWorld> = app
            .world_mut()
            .resource_mut::<Messages<DropInWorld>>()
            .drain()
            .collect();
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].item, Dropped::Unit(Material::Stone));
        assert!(dropped[0].at.x > 0.);
    }

    fn held_angle(app: &mut App) -> f32 {
        let w = app.world_mut();
        let transform = w
            .query_filtered::<&Transform, With<HeldView>>()
            .single(w)
            .unwrap();
        transform.rotation.to_euler(EulerRot::XYZ).2
    }

    #[test]
    fn the_held_container_tilts_toward_the_floor_while_pouring_and_straightens_after() {
        let mut app = with_world(app());
        player(&mut app, water_jar(768));
        app.update();
        assert_eq!(held_angle(&mut app), 0.);
        hold_v(&mut app, 1);
        // Mirando a la derecha, la boca baja hacia adelante: giro horario.
        assert!(
            (held_angle(&mut app) + POUR_TILT).abs() < 1e-4,
            "{}",
            held_angle(&mut app)
        );
        app.update();
        assert_eq!(held_angle(&mut app), 0.);
        // Mirando a la izquierda, el giro es al revés.
        app.world_mut().resource_mut::<crate::editor::Facing>().0 = -1.;
        hold_v(&mut app, 1);
        assert!((held_angle(&mut app) - POUR_TILT).abs() < 1e-4);
    }

    #[test]
    fn an_empty_container_does_not_tilt() {
        let mut app = app();
        player(&mut app, Hand::Equipped(jar()));
        hold_v(&mut app, 2);
        assert_eq!(held_angle(&mut app), 0.);
    }

    #[test]
    fn f9_puts_an_empty_test_jar_in_the_inventory() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        tap(&mut app, KeyCode::F9);
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().containers,
            vec![jar()]
        );
    }
}
