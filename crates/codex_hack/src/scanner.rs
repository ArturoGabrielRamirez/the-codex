//! Scanner: elige qué objeto inspecciona el Hacker Mode y lo dibuja con contorno.

use crate::{
    HackMode,
    code_view::Coded,
    editor::{Created, Hollow, apply_code, frame_edges},
    theme::SELECTED,
};
use bevy::prelude::*;
use codex_core::{Inspectable, Inspected, Player, Unscanned};

/// Distancia máxima, en píxeles de mundo, a la que el Scanner alcanza un objeto (R-04, D-012).
/// Valor provisional: se afina jugando.
pub const SCAN_RADIUS: f32 = 280.;

/// Grosor del contorno en píxeles de pantalla: 1 px del canvas de 320×180 ampliado ×3.
pub const OUTLINE_PX: f32 = 3.;

/// Sprite hijo, un poco más grande y detrás del objeto marcado: asoma como borde.
#[derive(Component)]
struct Outline;

/// Tamaño local del contorno para un objeto de tamaño `base` bajo una escala `scale`:
/// el hijo hereda la escala del padre, así que el margen se compensa.
fn outline_size(base: Vec2, scale: f32) -> Vec2 {
    base + Vec2::splat(2. * OUTLINE_PX / scale)
}

/// Las claves de los objetos a `radius` o menos de `origin`, del más cercano al más lejano.
/// A igual distancia gana el `id` menor.
fn rank<K: Copy>(origin: Vec2, radius: f32, items: &[(K, Vec2, &str)]) -> Vec<K> {
    let mut near: Vec<_> = items
        .iter()
        .map(|(key, pos, id)| (origin.distance(*pos), *id, *key))
        .filter(|(distance, ..)| *distance <= radius)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    near.into_iter().map(|(.., key)| key).collect()
}

/// Mueve `cursor` `delta` lugares con vuelta al llegar a los extremos.
fn step(len: usize, cursor: usize, delta: i32) -> usize {
    if len == 0 {
        return 0;
    }
    (cursor as i32 + delta).rem_euclid(len as i32) as usize
}

/// Objetos al alcance, del más cercano al más lejano, y cuál de ellos está seleccionado.
#[derive(Resource, Default)]
pub(crate) struct Selection {
    ranked: Vec<Entity>,
    cursor: usize,
}

impl Selection {
    /// Los objetos al alcance, del más cercano al más lejano.
    pub(crate) fn ranked(&self) -> &[Entity] {
        &self.ranked
    }

    /// El lugar del elegido entre los que están al alcance, desde 1, y cuántos son.
    pub(crate) fn position(&self) -> Option<(usize, usize)> {
        (!self.ranked.is_empty()).then(|| (self.cursor + 1, self.ranked.len()))
    }
}

pub(crate) struct ScannerPlugin;

impl Plugin for ScannerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selection>()
            .init_resource::<Assets<Image>>()
            .add_systems(
                Update,
                (
                    scan.run_if(|mode: Res<HackMode>| *mode == HackMode::Closed),
                    cycle.run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
                    select_created
                        .after(apply_code)
                        .run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
                    sync_flash,
                    fade_flash,
                    sync_half_flash,
                    rise_half_flash,
                    sync_outline,
                )
                    .chain(),
            );
    }
}

/// Deja `Inspected` solo en `target`. No reinserta si ya la tiene.
fn mark(commands: &mut Commands, target: Option<Entity>, current: &Query<Entity, With<Inspected>>) {
    for entity in current {
        if Some(entity) != target {
            commands.entity(entity).remove::<Inspected>();
        }
    }
    if let Some(target) = target
        && !current.contains(target)
    {
        commands.entity(target).insert(Inspected);
    }
}

/// Lo que el Scanner puede elegir: los objetos con `Inspectable`, menos los ocultos que todavía
/// no se revelaron con `/scan` (D-153) y los que tienen `Visibility::Hidden` (por ejemplo, una
/// inscripción que espera a la luz).
type Pickable<'a> = (
    Entity,
    &'a Transform,
    &'a Inspectable,
    Has<Unscanned>,
    Option<&'a Visibility>,
);

/// Ordena los objetos al alcance del jugador y marca el más cercano. Sin jugador no toca nada.
fn refresh(
    commands: &mut Commands,
    selection: &mut Selection,
    player: &Query<&Transform, With<Player>>,
    objects: &Query<Pickable>,
    current: &Query<Entity, With<Inspected>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let items: Vec<_> = objects
        .iter()
        .filter(|(.., unscanned, visibility)| {
            !unscanned && !matches!(visibility, Some(Visibility::Hidden))
        })
        .map(|(entity, transform, object, ..)| {
            (entity, transform.translation.truncate(), &*object.id)
        })
        .collect();
    let ranked = rank(player.translation.truncate(), SCAN_RADIUS, &items);
    mark(commands, ranked.first().copied(), current);
    selection.ranked = ranked;
    selection.cursor = 0;
}

/// Con el modo cerrado, marca el objeto más cercano al jugador. Sin jugador no toca nada.
fn scan(
    mut commands: Commands,
    mut selection: ResMut<Selection>,
    player: Query<&Transform, With<Player>>,
    objects: Query<Pickable>,
    current: Query<Entity, With<Inspected>>,
) {
    refresh(&mut commands, &mut selection, &player, &objects, &current);
}

/// Con el modo abierto, `↑` y `↓` pasan al objeto anterior o siguiente de los que había al abrir.
fn cycle(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<Selection>,
    current: Query<Entity, With<Inspected>>,
    alive: Query<(), With<Inspectable>>,
) {
    // `←`/`→` mueven el cursor de la línea (D-142): el objeto se cambia con `↓`/`↑`.
    let delta = i32::from(keys.just_pressed(KeyCode::ArrowDown))
        - i32::from(keys.just_pressed(KeyCode::ArrowUp));
    if delta == 0 {
        return;
    }
    let next = step(selection.ranked.len(), selection.cursor, delta);
    let Some(&target) = selection.ranked.get(next) else {
        return;
    };
    if next == selection.cursor || !alive.contains(target) {
        return;
    }
    selection.cursor = next;
    mark(&mut commands, Some(target), &current);
}

/// Con el modo abierto, un elemento recién creado pasa a ser el seleccionado y queda primero
/// de la lista, así se puede seguir con `↑`/`↓` desde él.
fn select_created(
    mut commands: Commands,
    mut selection: ResMut<Selection>,
    new: Query<Entity, (Added<Created>, With<Inspectable>)>,
    current: Query<Entity, With<Inspected>>,
) {
    let Some(newest) = new.iter().last() else {
        return;
    };
    selection.ranked.retain(|e| *e != newest);
    selection.ranked.insert(0, newest);
    selection.cursor = 0;
    mark(&mut commands, Some(newest), &current);
}

/// Objeto que `/scan` ubicó: el jugador sabe que hay algo ahí, pero sigue oculto y el Scanner
/// no lo elige hasta que lo revele con `E` (D-153). No se apaga: si el jugador se olvida de
/// dónde estaba, vuelve a escanear.
#[derive(Component)]
pub(crate) struct Located;

/// Destello de contorno sobre un objeto, de tantos segundos. Lo pone `/scan` (sobre lo
/// ubicado, que sigue oculto) y la revelación (sobre lo que acaba de aparecer). Lo quita
/// `fade_flash` al apagarse.
#[derive(Component)]
pub(crate) struct Flash(pub f32);

/// Contorno del destello: hijo del objeto, con sus cuatro lados como hijos.
#[derive(Component)]
pub(crate) struct Ghost {
    age: f32,
    seconds: f32,
}

/// Menta, como el contorno del Scanner; se desvanece hasta apagarse.
const GHOST_COLOR: Color = Color::srgba_u8(60, 200, 140, 200);

/// Un solo contorno de destello por objeto marcado con `Flash`.
fn sync_flash(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    flashing: Query<(Entity, &Flash, &Sprite, &Transform)>,
    ghosts: Query<&ChildOf, With<Ghost>>,
) {
    let outlined: Vec<Entity> = ghosts.iter().map(ChildOf::parent).collect();
    for (entity, flash, sprite, transform) in &flashing {
        if outlined.contains(&entity) {
            continue;
        }
        let Some(base) = sprite
            .custom_size
            .or_else(|| images.get(&sprite.image).map(Image::size_f32))
        else {
            continue;
        };
        commands
            .spawn((
                Ghost {
                    age: 0.,
                    seconds: flash.0,
                },
                Transform::from_xyz(0., 0., -0.5),
                // Siempre visible: el objeto ubicado todavía está oculto.
                Visibility::Visible,
                ChildOf(entity),
            ))
            .with_children(|ghost| {
                for (size, offset) in frame_edges(outline_size(base, transform.scale.x)) {
                    ghost.spawn((
                        Sprite::from_color(GHOST_COLOR, size),
                        Transform::from_translation(offset.extend(0.)),
                    ));
                }
            });
    }
}

/// Apaga el destello poco a poco; al terminar quita el contorno y la marca del objeto.
fn fade_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut ghosts: Query<(Entity, &mut Ghost, &ChildOf, &Children)>,
    mut sides: Query<&mut Sprite>,
) {
    for (entity, mut ghost, parent, children) in &mut ghosts {
        ghost.age += time.delta_secs();
        let progress = (ghost.age / ghost.seconds).min(1.);
        if progress >= 1. {
            commands.entity(entity).despawn();
            commands.entity(parent.parent()).remove::<Flash>();
            continue;
        }
        for child in children.iter() {
            if let Ok(mut side) = sides.get_mut(child) {
                side.color = GHOST_COLOR.with_alpha(GHOST_COLOR.alpha() * (1. - progress));
            }
        }
    }
}

/// Medio contorno sobre un objeto: lo pone el pulso al llegar (D-174). El borde de abajo se
/// enciende y los lados suben desde la base hasta la mitad del alto; después se apaga.
#[derive(Component)]
pub(crate) struct HalfFlash;

/// Contorno del medio destello: hijo del objeto, con el borde de abajo y los dos lados como hijos.
#[derive(Component)]
struct HalfGhost {
    age: f32,
    /// Tamaño del contorno entero, en unidades del objeto.
    size: Vec2,
}

/// Uno de los lados que suben en el medio destello.
#[derive(Component)]
struct RisingSide;

/// Lo que tardan los lados en subir hasta la mitad, en segundos.
const HALF_RISE_SECONDS: f32 = 0.35;

/// Lo que dura el medio destello entero, en segundos: como el de `/scan`.
const HALF_FLASH_SECONDS: f32 = 1.5;

/// Grosor de los lados del medio destello, como los de `frame_edges`.
const HALF_EDGE: f32 = 2.;

/// Alto de cada lado que sube cuando el medio destello lleva `age` segundos, para un contorno
/// de alto `height`: crece desde casi nada hasta la mitad, menos el borde de abajo.
fn rising_height(height: f32, age: f32) -> f32 {
    let full = (height / 2. - HALF_EDGE).max(0.);
    full * (age / HALF_RISE_SECONDS).clamp(0., 1.)
}

/// Pone el medio contorno en cada objeto marcado con `HalfFlash` y quita la marca. Si ya tenía
/// uno, lo reemplaza: el pulso nuevo vuelve a encenderlo desde la base.
fn sync_half_flash(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    marked: Query<(Entity, &Sprite, &Transform), With<HalfFlash>>,
    ghosts: Query<(Entity, &ChildOf), With<HalfGhost>>,
) {
    for (entity, sprite, transform) in &marked {
        commands.entity(entity).remove::<HalfFlash>();
        for (ghost, parent) in &ghosts {
            if parent.parent() == entity {
                commands.entity(ghost).despawn();
            }
        }
        let Some(base) = sprite
            .custom_size
            .or_else(|| images.get(&sprite.image).map(Image::size_f32))
        else {
            continue;
        };
        let size = outline_size(base, transform.scale.x);
        let (w, h, t) = (size.x, size.y, HALF_EDGE);
        commands
            .spawn((
                HalfGhost { age: 0., size },
                Transform::from_xyz(0., 0., -0.5),
                // Siempre visible: el objeto puede estar recién revelándose.
                Visibility::Visible,
                ChildOf(entity),
            ))
            .with_children(|ghost| {
                ghost.spawn((
                    Sprite::from_color(GHOST_COLOR, Vec2::new(w, t)),
                    Transform::from_xyz(0., -(h - t) / 2., 0.),
                ));
                for x in [-(w - t) / 2., (w - t) / 2.] {
                    ghost.spawn((
                        RisingSide,
                        Sprite::from_color(GHOST_COLOR, Vec2::new(t, 0.)),
                        Transform::from_xyz(x, -h / 2. + t, 0.),
                    ));
                }
            });
    }
}

/// Sube los lados del medio contorno y después lo apaga; al terminar lo quita.
fn rise_half_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut ghosts: Query<(Entity, &mut HalfGhost, &Children)>,
    mut sides: Query<(&mut Sprite, &mut Transform, Has<RisingSide>)>,
) {
    for (entity, mut ghost, children) in &mut ghosts {
        ghost.age += time.delta_secs();
        if ghost.age >= HALF_FLASH_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        let fade = ((ghost.age - HALF_RISE_SECONDS) / (HALF_FLASH_SECONDS - HALF_RISE_SECONDS))
            .clamp(0., 1.);
        let alpha = GHOST_COLOR.alpha() * (1. - fade);
        let rise = rising_height(ghost.size.y, ghost.age);
        for child in children.iter() {
            let Ok((mut sprite, mut transform, rising)) = sides.get_mut(child) else {
                continue;
            };
            sprite.color = GHOST_COLOR.with_alpha(alpha);
            if rising {
                sprite.custom_size = Some(Vec2::new(HALF_EDGE, rise));
                transform.translation.y = -ghost.size.y / 2. + HALF_EDGE + rise / 2.;
            }
        }
    }
}

/// Cuántos medios contornos tiene `parent`. Para las pruebas de otros módulos.
#[cfg(test)]
pub(crate) fn half_ghosts_of(app: &mut App, parent: Entity) -> usize {
    let world = app.world_mut();
    world
        .query_filtered::<&ChildOf, With<HalfGhost>>()
        .iter(world)
        .filter(|c| c.parent() == parent)
        .count()
}

/// Objetos marcados que llevan el contorno de relleno del Scanner.
type Outlinable = (With<Inspected>, Without<Hollow>, Without<Coded>);

/// Deja un solo contorno en el objeto marcado y quita los de los que ya no lo están. Un
/// elemento `Hollow` no lleva este contorno: dibuja el suyo. Tampoco lo convertido en código,
/// que tiene el borde de su silueta.
/// Sin tamaño de sprite todavía (imagen sin cargar y sin `custom_size`), espera al siguiente fotograma.
fn sync_outline(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    marked: Query<(Entity, &Sprite, &Transform), Outlinable>,
    outlines: Query<(Entity, &ChildOf), With<Outline>>,
) {
    let mut outlined = Vec::new();
    for (outline, parent) in &outlines {
        if marked.contains(parent.parent()) && !outlined.contains(&parent.parent()) {
            outlined.push(parent.parent());
        } else {
            commands.entity(outline).despawn();
        }
    }
    for (entity, sprite, transform) in &marked {
        if outlined.contains(&entity) {
            continue;
        }
        let Some(base) = sprite
            .custom_size
            .or_else(|| images.get(&sprite.image).map(Image::size_f32))
        else {
            continue;
        };
        commands.spawn((
            Outline,
            codex_core::NoCode,
            Sprite::from_color(SELECTED, outline_size(base, transform.scale.x)),
            Transform::from_xyz(0., 0., -0.5),
            ChildOf(entity),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<(u32, Vec2, &'static str)> {
        vec![
            (1, Vec2::new(10., 0.), "A"),
            (2, Vec2::new(50., 0.), "B"),
            (3, Vec2::new(30., 0.), "C"),
        ]
    }

    #[test]
    fn rank_orders_by_distance() {
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items()), vec![1, 3, 2]);
    }

    #[test]
    fn rank_excludes_outside_radius_and_keeps_the_boundary() {
        let items = [
            (1, Vec2::new(SCAN_RADIUS, 0.), "A"),
            (2, Vec2::new(SCAN_RADIUS + 1., 0.), "B"),
        ];
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items), vec![1]);
    }

    #[test]
    fn rank_tie_breaks_by_id() {
        let items = [(1, Vec2::new(20., 0.), "B"), (2, Vec2::new(-20., 0.), "A")];
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items), vec![2, 1]);
    }

    #[test]
    fn step_wraps_both_ways() {
        assert_eq!(step(3, 2, 1), 0);
        assert_eq!(step(3, 0, -1), 2);
    }

    #[test]
    fn step_with_zero_or_one_item_stays() {
        assert_eq!(step(0, 0, 1), 0);
        assert_eq!(step(1, 0, -1), 0);
    }

    #[test]
    fn the_half_outline_sides_rise_from_the_base_to_the_middle() {
        let h = 60.;
        assert_eq!(rising_height(h, 0.), 0.);
        let full = rising_height(h, HALF_RISE_SECONDS);
        // La punta de cada lado, medida desde el centro del contorno, queda en la mitad.
        assert_eq!(-h / 2. + HALF_EDGE + full, 0.);
        assert_eq!(rising_height(h, HALF_FLASH_SECONDS), full);
    }

    #[test]
    fn outline_size_compensates_the_parent_scale() {
        assert_eq!(outline_size(Vec2::splat(32.), 3.), Vec2::splat(34.));
        assert_eq!(outline_size(Vec2::new(36., 54.), 1.), Vec2::new(42., 60.));
    }

    mod flash {
        use super::*;
        use crate::HackPlugin;
        use bevy::time::TimeUpdateStrategy;
        use codex_core::Simulation;
        use std::time::Duration;

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    100,
                )))
                .add_plugins(HackPlugin);
            app
        }

        fn object(app: &mut App, flashing: bool) -> Entity {
            let entity = app
                .world_mut()
                .spawn((
                    Inspectable {
                        id: "H".into(),
                        material: "Circuito",
                        hardness: 1,
                    },
                    Sprite::from_color(Color::WHITE, Vec2::new(20., 20.)),
                    Transform::default(),
                ))
                .id();
            if flashing {
                app.world_mut().entity_mut(entity).insert(Flash(1.5));
            }
            entity
        }

        fn ghosts_of(app: &mut App, parent: Entity) -> usize {
            let world = app.world_mut();
            world
                .query_filtered::<&ChildOf, With<Ghost>>()
                .iter(world)
                .filter(|c| c.parent() == parent)
                .count()
        }

        #[test]
        fn an_object_that_was_not_scanned_has_no_flash() {
            let mut app = app();
            let e = object(&mut app, false);
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(ghosts_of(&mut app, e), 0);
        }

        #[test]
        fn a_revealed_object_gets_exactly_one_flash_with_four_sides() {
            let mut app = app();
            let e = object(&mut app, true);
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(ghosts_of(&mut app, e), 1);
            let world = app.world_mut();
            let ghost = world
                .query_filtered::<Entity, With<Ghost>>()
                .single(world)
                .unwrap();
            assert_eq!(world.get::<Children>(ghost).unwrap().len(), 4);
        }

        #[test]
        fn the_flash_fades_and_leaves_no_trace() {
            let mut app = app();
            let e = object(&mut app, true);
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            // Un lado del destello, no cualquier sprite de la escena.
            let ghost = world
                .query_filtered::<&Children, With<Ghost>>()
                .single(world)
                .unwrap()[0];
            let side = world.get::<Sprite>(ghost).unwrap().color.alpha();
            assert!(side < GHOST_COLOR.alpha(), "{side}");
            for _ in 0..20 {
                app.update();
            }
            assert_eq!(ghosts_of(&mut app, e), 0);
            assert!(app.world().get::<Flash>(e).is_none());
        }
    }

    mod outline {
        use super::*;
        use crate::{HackPlugin, theme::SELECTED};
        use codex_core::{Inspectable, Inspected, Simulation};

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .add_plugins(HackPlugin);
            app
        }

        fn object(app: &mut App, id: &'static str, marked: bool) -> Entity {
            let entity = app
                .world_mut()
                .spawn((
                    Inspectable {
                        id: id.into(),
                        material: "Madera",
                        hardness: 1,
                    },
                    Sprite::from_color(Color::WHITE, Vec2::new(20., 20.)),
                    Transform::default(),
                ))
                .id();
            if marked {
                app.world_mut().entity_mut(entity).insert(Inspected);
            }
            entity
        }

        fn outlines_of(app: &mut App, parent: Entity) -> usize {
            let world = app.world_mut();
            world
                .query_filtered::<&ChildOf, With<Outline>>()
                .iter(world)
                .filter(|c| c.parent() == parent)
                .count()
        }

        fn run(app: &mut App, frames: usize) {
            for _ in 0..frames {
                app.update();
            }
        }

        #[test]
        fn marked_object_gets_exactly_one_outline() {
            let mut app = app();
            let e = object(&mut app, "A", true);
            run(&mut app, 5);
            assert_eq!(outlines_of(&mut app, e), 1);
        }

        #[test]
        fn outline_moves_with_the_mark_without_piling_up() {
            let mut app = app();
            let a = object(&mut app, "A", true);
            let b = object(&mut app, "B", false);
            run(&mut app, 2);
            for _ in 0..3 {
                app.world_mut().entity_mut(a).remove::<Inspected>();
                app.world_mut().entity_mut(b).insert(Inspected);
                run(&mut app, 2);
                assert_eq!((outlines_of(&mut app, a), outlines_of(&mut app, b)), (0, 1));
                app.world_mut().entity_mut(b).remove::<Inspected>();
                app.world_mut().entity_mut(a).insert(Inspected);
                run(&mut app, 2);
                assert_eq!((outlines_of(&mut app, a), outlines_of(&mut app, b)), (1, 0));
            }
        }

        #[test]
        fn a_coded_object_has_no_filled_outline() {
            let mut app = app();
            let e = object(&mut app, "A", true);
            run(&mut app, 2);
            assert_eq!(outlines_of(&mut app, e), 1);
            app.world_mut()
                .entity_mut(e)
                .insert(crate::code_view::Coded);
            // Un solo cuadro: con el modo cerrado `code_view` quita la marca al final de este.
            app.update();
            assert_eq!(outlines_of(&mut app, e), 0);
            app.update();
            assert_eq!(outlines_of(&mut app, e), 1);
        }

        #[test]
        fn outline_has_the_mint_color_and_sits_behind() {
            let mut app = app();
            object(&mut app, "A", true);
            run(&mut app, 2);
            let world = app.world_mut();
            let (sprite, transform) = world
                .query_filtered::<(&Sprite, &Transform), With<Outline>>()
                .single(world)
                .unwrap();
            assert_eq!(sprite.color, SELECTED);
            assert_eq!(
                sprite.custom_size,
                Some(outline_size(Vec2::new(20., 20.), 1.))
            );
            assert!(transform.translation.z < 0.);
        }

        #[test]
        fn a_hollow_element_gets_no_filled_outline() {
            let mut app = app();
            let e = object(&mut app, "A", true);
            app.world_mut().entity_mut(e).insert(Hollow);
            run(&mut app, 3);
            assert_eq!(outlines_of(&mut app, e), 0);
        }

        #[test]
        fn no_outline_while_the_sprite_has_no_size() {
            let mut app = app();
            let e = object(&mut app, "A", true);
            app.world_mut().entity_mut(e).insert(Sprite::default());
            run(&mut app, 3);
            assert_eq!(outlines_of(&mut app, e), 0);
            app.world_mut().get_mut::<Sprite>(e).unwrap().custom_size = Some(Vec2::splat(10.));
            run(&mut app, 2);
            assert_eq!(outlines_of(&mut app, e), 1);
        }
    }

    mod systems {
        use super::*;
        use crate::{HackMode, HackPlugin};
        use codex_core::{Inspectable, Inspected, Player, Simulation};

        use crate::editor::Kind;

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .add_plugins(HackPlugin);
            app
        }

        fn player(app: &mut App, x: f32) -> Entity {
            app.world_mut()
                .spawn((Player, Transform::from_xyz(x, 0., 0.)))
                .id()
        }

        fn object(app: &mut App, id: &'static str, x: f32) -> Entity {
            app.world_mut()
                .spawn((
                    Inspectable {
                        id: id.into(),
                        material: "Madera",
                        hardness: 1,
                    },
                    Transform::from_xyz(x, 0., 0.),
                ))
                .id()
        }

        fn marked(app: &mut App) -> Vec<String> {
            let world = app.world_mut();
            let mut ids: Vec<_> = world
                .query_filtered::<&Inspectable, With<Inspected>>()
                .iter(world)
                .map(|o| o.id.to_string())
                .collect();
            ids.sort();
            ids
        }

        fn tap(app: &mut App, keys: &[KeyCode]) {
            for key in keys {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(*key);
            }
            app.update();
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for key in keys {
                input.release(*key);
            }
            input.clear();
        }

        /// Tres objetos en el radio, jugador en 0, y el panel abierto sobre el más cercano.
        fn open_with_three() -> App {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "A", 10.);
            object(&mut app, "B", 20.);
            object(&mut app, "C", 30.);
            app.update();
            tap(&mut app, &[KeyCode::Tab]);
            assert_eq!(*app.world().resource::<HackMode>(), HackMode::Open);
            app
        }

        #[test]
        fn scan_marks_the_nearest_object() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "NEAR", 50.);
            object(&mut app, "FAR", 100.);
            app.update();
            assert_eq!(marked(&mut app), vec!["NEAR"]);
        }

        #[test]
        fn scan_moves_the_mark_when_the_player_moves() {
            let mut app = app();
            let who = player(&mut app, 0.);
            object(&mut app, "LEFT", -100.);
            object(&mut app, "RIGHT", 100.);
            app.update();
            app.world_mut()
                .get_mut::<Transform>(who)
                .unwrap()
                .translation
                .x = 90.;
            app.update();
            assert_eq!(marked(&mut app), vec!["RIGHT"]);
        }

        #[test]
        fn scan_clears_the_mark_when_nothing_is_in_range() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "FAR", SCAN_RADIUS + 1.);
            app.update();
            assert!(marked(&mut app).is_empty());
        }

        #[test]
        fn scan_without_a_player_leaves_marks_untouched() {
            let mut app = app();
            let e = object(&mut app, "KEPT", 0.);
            app.world_mut().entity_mut(e).insert(Inspected);
            app.update();
            assert_eq!(marked(&mut app), vec!["KEPT"]);
        }

        #[test]
        fn scan_survives_the_marked_object_despawning() {
            let mut app = app();
            player(&mut app, 0.);
            let near = object(&mut app, "NEAR", 10.);
            object(&mut app, "OTHER", 50.);
            app.update();
            app.world_mut().despawn(near);
            app.update();
            assert_eq!(marked(&mut app), vec!["OTHER"]);
        }

        #[test]
        fn scan_does_not_run_while_open() {
            let mut app = open_with_three();
            let who = app
                .world_mut()
                .query_filtered::<Entity, With<Player>>()
                .single(app.world())
                .unwrap();
            app.world_mut()
                .get_mut::<Transform>(who)
                .unwrap()
                .translation
                .x = 1000.;
            app.update();
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        #[test]
        fn arrows_cycle_while_open_and_wrap() {
            let mut app = open_with_three();
            for (key, expected) in [
                (KeyCode::ArrowDown, "B"),
                (KeyCode::ArrowDown, "C"),
                (KeyCode::ArrowDown, "A"),
                (KeyCode::ArrowUp, "C"),
            ] {
                tap(&mut app, &[key]);
                assert_eq!(marked(&mut app), vec![expected]);
            }
        }

        #[test]
        fn arrows_with_one_object_change_nothing() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "ONLY", 10.);
            app.update();
            tap(&mut app, &[KeyCode::Tab]);
            tap(&mut app, &[KeyCode::ArrowDown]);
            tap(&mut app, &[KeyCode::ArrowUp]);
            assert_eq!(marked(&mut app), vec!["ONLY"]);
        }

        #[test]
        fn both_arrows_together_cancel_out() {
            let mut app = open_with_three();
            tap(&mut app, &[KeyCode::ArrowUp, KeyCode::ArrowDown]);
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        #[test]
        fn left_and_right_do_not_change_the_object() {
            let mut app = open_with_three();
            tap(&mut app, &[KeyCode::ArrowLeft]);
            assert_eq!(marked(&mut app), vec!["A"]);
            tap(&mut app, &[KeyCode::ArrowRight]);
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        /// Crea un elemento como lo haría el editor, con el panel ya abierto.
        fn create_while_open(app: &mut App, id: &'static str) -> Entity {
            let entity = app
                .world_mut()
                .spawn((
                    Created {
                        kind: Kind::Div,
                        serial: 0,
                    },
                    Inspectable {
                        id: id.into(),
                        material: "-",
                        hardness: 0,
                    },
                    Transform::from_xyz(40., 0., 0.),
                ))
                .id();
            app.update();
            entity
        }

        #[test]
        fn an_element_created_with_the_panel_open_becomes_the_selected_one() {
            let mut app = open_with_three();
            let new = create_while_open(&mut app, "NEW");
            assert_eq!(marked(&mut app), vec!["NEW"]);
            assert!(app.world().entity(new).contains::<Inspected>());
        }

        #[test]
        fn a_created_element_can_be_left_and_reached_again_with_the_arrows() {
            let mut app = open_with_three();
            create_while_open(&mut app, "NEW");
            tap(&mut app, &[KeyCode::ArrowDown]);
            assert_eq!(marked(&mut app), vec!["A"]);
            tap(&mut app, &[KeyCode::ArrowUp]);
            assert_eq!(marked(&mut app), vec!["NEW"]);
        }

        #[test]
        fn an_element_not_created_in_the_editor_does_not_steal_the_mark() {
            let mut app = open_with_three();
            object(&mut app, "LATE", 40.);
            app.update();
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        #[test]
        fn a_hidden_object_without_unscanned_is_not_picked() {
            let mut app = app();
            player(&mut app, 0.);
            let hidden = object(&mut app, "HIDDEN", 10.);
            app.world_mut()
                .entity_mut(hidden)
                .insert(Visibility::Hidden);
            object(&mut app, "FAR", 100.);
            app.update();
            assert_eq!(marked(&mut app), vec!["FAR"]);
        }

        #[test]
        fn the_same_object_is_picked_once_it_is_visible() {
            let mut app = app();
            player(&mut app, 0.);
            let thing = object(&mut app, "SIGN", 10.);
            app.world_mut().entity_mut(thing).insert(Visibility::Hidden);
            app.update();
            assert!(marked(&mut app).is_empty());
            app.world_mut()
                .entity_mut(thing)
                .insert(Visibility::Inherited);
            app.update();
            assert_eq!(marked(&mut app), vec!["SIGN"]);
        }

        #[test]
        fn cycling_skips_a_hidden_object() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "A", 10.);
            let hidden = object(&mut app, "B", 20.);
            app.world_mut()
                .entity_mut(hidden)
                .insert(Visibility::Hidden);
            object(&mut app, "C", 30.);
            app.update();
            tap(&mut app, &[KeyCode::Tab]);
            tap(&mut app, &[KeyCode::ArrowDown]);
            assert_eq!(marked(&mut app), vec!["C"]);
        }

        #[test]
        fn arrows_do_nothing_while_closed() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "A", 10.);
            object(&mut app, "B", 20.);
            app.update();
            tap(&mut app, &[KeyCode::ArrowDown]);
            assert_eq!(marked(&mut app), vec!["A"]);
        }
    }
}
