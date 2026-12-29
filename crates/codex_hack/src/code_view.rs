//! Pone sobre cada objeto que el Scanner alcanza su imagen hecha de código, y la quita al cerrar.

use crate::HackMode;
use crate::card::sprite_size;
use crate::code::{Glyphs, code_image, sample};
use crate::editor::{Hollow, shown_id};
use crate::scanner::Selection;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use bevy::transform::TransformSystems;
use codex_core::{HtmlSource, Inspectable, Inspected, Player, Unscanned};
use std::collections::{HashMap, hash_map::Entry};

/// Lo que los objetos se ven normales al abrir, antes de pasar a código.
const REVEAL_SECS: f32 = 0.3;
/// La imagen va apenas por delante de su objeto.
const OVER: f32 = 0.01;
/// Lo que sube el jugador mientras tanto, para que las imágenes no lo tapen.
const PLAYER_LIFT: f32 = 0.1;
/// Alto a partir del cual las letras van más grandes, como en la compuerta.
const TALL: u32 = 200;

/// El objeto ya se ve como código.
#[derive(Component)]
pub(crate) struct Coded;

/// El hijo con la imagen, y de qué salió.
#[derive(Component)]
pub(crate) struct CodeImage(Look);

/// Todo lo que decide cómo es una imagen: si cambia algo, se rehace.
#[derive(Clone, PartialEq)]
struct Look {
    image: AssetId<Image>,
    index: Option<usize>,
    flip: BVec2,
    color: Color,
    size: UVec2,
    anchor: Option<Vec2>,
    text: String,
    selected: bool,
}

#[derive(Resource)]
struct Strips {
    small: Glyphs,
    big: Glyphs,
}

pub(crate) struct CodeViewPlugin;

impl Plugin for CodeViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Strips {
            small: Glyphs::load(UVec2::new(5, 8)),
            big: Glyphs::load(UVec2::new(7, 10)),
        })
        .add_systems(
            PostUpdate,
            (lift_player, show_code).before(TransformSystems::Propagate),
        );
    }
}

/// Con el modo abierto el jugador se dibuja delante de las imágenes; al cerrar vuelve. La altura
/// de antes se guarda aparte, sin sumarle componentes al jugador.
fn lift_player(
    mode: Res<HackMode>,
    mut players: Query<(Entity, &mut Transform), With<Player>>,
    mut before: Local<HashMap<Entity, f32>>,
) {
    for (entity, mut transform) in &mut players {
        match *mode {
            HackMode::Open => {
                if let Entry::Vacant(slot) = before.entry(entity) {
                    slot.insert(transform.translation.z);
                    transform.translation.z += PLAYER_LIFT;
                }
            }
            HackMode::Closed => {
                if let Some(z) = before.remove(&entity) {
                    transform.translation.z = z;
                }
            }
        }
    }
}

type Object<'a> = (
    &'a Sprite,
    &'a Transform,
    &'a Inspectable,
    Option<&'a HtmlSource>,
    Option<&'a Anchor>,
    Has<Inspected>,
    Has<Unscanned>,
    Option<&'a Visibility>,
);

/// Pone, rehace o quita las imágenes para que haya una por cada objeto alcanzado.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_code(
    mut commands: Commands,
    mode: Res<HackMode>,
    time: Res<Time>,
    selection: Res<Selection>,
    objects: Query<Object, (Without<Hollow>, Without<Player>)>,
    old: Query<(Entity, &ChildOf, &CodeImage, &Sprite)>,
    coded: Query<Entity, With<Coded>>,
    strips: Res<Strips>,
    mut images: ResMut<Assets<Image>>,
    layouts: Option<Res<Assets<TextureAtlasLayout>>>,
    mut open_for: Local<f32>,
) {
    let open = *mode == HackMode::Open;
    *open_for = if open {
        *open_for + time.delta_secs()
    } else {
        0.
    };
    let shown = open && *open_for >= REVEAL_SECS;
    let wanted: Vec<(Entity, Look)> = selection
        .ranked()
        .iter()
        .filter(|_| shown)
        .filter_map(|&entity| {
            let (sprite, transform, object, html, anchor, selected, unscanned, visibility) =
                objects.get(entity).ok()?;
            if unscanned || matches!(visibility, Some(Visibility::Hidden)) {
                return None;
            }
            let size = sprite_size(sprite, transform.scale, Some(&images), layouts.as_deref())?
                .round()
                .as_uvec2();
            let look = Look {
                image: sprite.image.id(),
                index: sprite.texture_atlas.as_ref().map(|a| a.index),
                flip: BVec2::new(sprite.flip_x, sprite.flip_y),
                color: sprite.color,
                size,
                anchor: anchor.map(|a| a.as_vec()),
                text: html.map_or_else(|| shown_id(&object.id).to_string(), |h| h.0.to_string()),
                selected,
            };
            (size.x > 0 && size.y > 0).then_some((entity, look))
        })
        .collect();

    let mut kept = Vec::new();
    for (child, parent, image, sprite) in &old {
        let parent = parent.parent();
        if wanted
            .iter()
            .any(|(e, look)| *e == parent && *look == image.0)
        {
            kept.push(parent);
        } else {
            images.remove(&sprite.image);
            commands.entity(child).despawn();
        }
    }
    for entity in &coded {
        if !wanted.iter().any(|(e, _)| *e == entity) {
            commands.entity(entity).remove::<Coded>();
        }
    }
    for (entity, look) in wanted {
        if kept.contains(&entity) {
            continue;
        }
        let Ok((sprite, transform, _, _, anchor, ..)) = objects.get(entity) else {
            continue;
        };
        // Un sprite de color liso usa la imagen blanca por defecto: no hay dibujo que leer.
        let source = if sprite.image == Handle::default() {
            None
        } else {
            match images.get(&sprite.image) {
                Some(source) => Some(source),
                None => continue,
            }
        };
        let region = sprite
            .texture_atlas
            .as_ref()
            .and_then(|atlas| atlas.texture_rect(layouts.as_deref()?))
            .or_else(|| sprite.rect.map(|r| r.as_urect()))
            .or_else(|| source.map(|s| URect::from_corners(UVec2::ZERO, s.size())))
            .unwrap_or_default();
        let art = sample(source, region, look.size, look.flip, look.color);
        let glyphs = if look.size.y > TALL {
            &strips.big
        } else {
            &strips.small
        };
        let pixels = code_image(&art, &look.text, glyphs, look.selected);
        let mut image = Image::new(
            Extent3d {
                width: look.size.x,
                height: look.size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        let mut over = Sprite::from_image(images.add(image));
        over.custom_size = Some(look.size.as_vec2() / transform.scale.truncate().abs());
        let mut child = commands.spawn((
            CodeImage(look),
            over,
            Transform::from_xyz(0., 0., OVER),
            ChildOf(entity),
        ));
        if let Some(anchor) = anchor {
            child.insert(*anchor);
        }
        commands.entity(entity).insert(Coded);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::tests::{object, open, scene};
    use crate::editor::Hollow;
    use crate::testing::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// Una escena donde cada cuadro dura 0,1 s, ya pasados los primeros.
    fn timed() -> App {
        let mut app = scene();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
        app.update();
        app
    }

    fn wait(app: &mut App) {
        for _ in 0..5 {
            app.update();
        }
    }

    fn coded(app: &mut App) -> Vec<Entity> {
        let world = app.world_mut();
        let mut all: Vec<Entity> = world
            .query_filtered::<Entity, With<Coded>>()
            .iter(world)
            .collect();
        all.sort();
        all
    }

    /// La imagen que lleva `parent`.
    fn image_of(app: &mut App, parent: Entity) -> Option<Handle<Image>> {
        let world = app.world_mut();
        let found: Vec<_> = world
            .query_filtered::<(&ChildOf, &Sprite), With<CodeImage>>()
            .iter(world)
            .filter(|(of, _)| of.parent() == parent)
            .map(|(_, sprite)| sprite.image.clone())
            .collect();
        assert!(found.len() <= 1, "duplicada");
        found.into_iter().next()
    }

    fn images(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query_filtered::<(), With<CodeImage>>()
            .iter(world)
            .count()
    }

    fn player_z(app: &mut App) -> f32 {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<Player>>()
            .single(world)
            .unwrap()
            .translation
            .z
    }

    #[test]
    fn nothing_changes_before_the_delay() {
        let mut app = timed();
        object(&mut app, "A", 80.);
        open(&mut app);
        assert_eq!(images(&mut app), 0);
        wait(&mut app);
        assert_eq!(images(&mut app), 1);
    }

    #[test]
    fn reachable_objects_turn_into_code() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        let b = object(&mut app, "B", -130.);
        open(&mut app);
        wait(&mut app);
        assert_eq!(coded(&mut app), {
            let mut both = vec![a, b];
            both.sort();
            both
        });
        let handle = image_of(&mut app, a).unwrap();
        let image = app
            .world()
            .resource::<Assets<Image>>()
            .get(&handle)
            .unwrap();
        assert_eq!(image.size(), UVec2::splat(40));
    }

    #[test]
    fn never_the_player_hidden_unscanned_far_or_hollow() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        object(&mut app, "FAR", 400.);
        let hidden = object(&mut app, "SECRET", -130.);
        app.world_mut()
            .entity_mut(hidden)
            .insert(Visibility::Hidden);
        let unseen = object(&mut app, "UNSEEN", -230.);
        app.world_mut()
            .entity_mut(unseen)
            .insert(codex_core::Unscanned);
        let hollow = object(&mut app, "HOLLOW", 150.);
        app.world_mut().entity_mut(hollow).insert(Hollow);
        open(&mut app);
        wait(&mut app);
        assert_eq!(coded(&mut app), [a]);
        assert_eq!(images(&mut app), 1);
    }

    #[test]
    fn closing_removes_everything_at_once() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        open(&mut app);
        wait(&mut app);
        let handle = image_of(&mut app, a).unwrap();
        tap(&mut app, KeyCode::Escape);
        assert_eq!(images(&mut app), 0);
        assert!(coded(&mut app).is_empty());
        app.update();
        assert!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&handle)
                .is_none()
        );
    }

    #[test]
    fn closing_before_the_delay_leaves_nothing() {
        let mut app = timed();
        object(&mut app, "A", 80.);
        open(&mut app);
        tap(&mut app, KeyCode::Escape);
        wait(&mut app);
        assert_eq!(images(&mut app), 0);
        // Al volver a abrir la demora empieza de nuevo.
        tap(&mut app, KeyCode::Tab);
        assert_eq!(images(&mut app), 0);
        wait(&mut app);
        assert_eq!(images(&mut app), 1);
    }

    #[test]
    fn it_is_not_built_again_without_changes() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        open(&mut app);
        wait(&mut app);
        let first = image_of(&mut app, a).unwrap();
        wait(&mut app);
        assert_eq!(image_of(&mut app, a).unwrap(), first);
    }

    #[test]
    fn it_is_built_again_when_the_frame_html_or_selection_changes() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        object(&mut app, "B", -130.);
        open(&mut app);
        wait(&mut app);
        let mut last = image_of(&mut app, a).unwrap();
        let mut changed = |app: &mut App, what: &str| {
            app.update();
            let now = image_of(app, a).unwrap();
            assert_ne!(now, last, "{what}");
            last = now;
        };
        app.world_mut()
            .entity_mut(a)
            .insert(HtmlSource("<p></p>".into()));
        changed(&mut app, "html");
        app.world_mut().get_mut::<Sprite>(a).unwrap().color = Color::BLACK;
        changed(&mut app, "daño");
        app.world_mut().get_mut::<Sprite>(a).unwrap().flip_x = true;
        changed(&mut app, "espejado");
        tap(&mut app, KeyCode::ArrowDown);
        changed(&mut app, "elegido");
    }

    #[test]
    fn a_created_element_appears_as_code() {
        let mut app = timed();
        object(&mut app, "A", 80.);
        open(&mut app);
        wait(&mut app);
        let new = object(&mut app, "NEW", -130.);
        app.world_mut()
            .entity_mut(new)
            .insert(crate::editor::Created {
                kind: crate::editor::Kind::Button,
                serial: 1,
            });
        app.update();
        app.update();
        assert!(image_of(&mut app, new).is_some());
    }

    #[test]
    fn an_object_that_leaves_takes_its_image() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        object(&mut app, "B", -130.);
        open(&mut app);
        wait(&mut app);
        app.world_mut().despawn(a);
        app.update();
        assert_eq!(images(&mut app), 1);
    }

    #[test]
    fn the_player_is_drawn_over_code_and_returns() {
        let mut app = timed();
        object(&mut app, "A", 80.);
        let before = player_z(&mut app);
        open(&mut app);
        wait(&mut app);
        assert!(player_z(&mut app) > before + OVER);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(player_z(&mut app), before);
    }
}
