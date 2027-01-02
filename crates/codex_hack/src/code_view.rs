//! Pone sobre cada dibujo visible del mundo su imagen hecha de código, y la quita al cerrar.

use crate::HackMode;
use crate::card::sprite_size;
use crate::code::{Glyphs, Ink, code_image, sample};
use crate::editor::{Hollow, shown_id};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use bevy::transform::TransformSystems;
use codex_core::{HtmlSource, Inspectable, Inspected, MaterialView, NoCode, Player, Unscanned};
use std::collections::{HashMap, hash_map::Entry};
use std::hash::{DefaultHasher, Hash, Hasher};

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
    ink: Ink,
    content: u64,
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

/// Lo que lleva lo que no es un objeto inspeccionable, o todavía no se escaneó: no delata nada.
const ANY_TEXT: &str = "<div></div>";
/// Las letras de los materiales.
const MATERIAL_TEXT: &str = "<div data-material></div>";

/// Todo lo que se dibuja en el mundo, menos lo marcado [`NoCode`], el jugador y los huecos.
type Drawn = (Without<Hollow>, Without<Player>, Without<NoCode>);

type Object<'a> = (
    Entity,
    &'a Sprite,
    &'a Transform,
    Option<&'a Inspectable>,
    Option<&'a HtmlSource>,
    Option<&'a Anchor>,
    Has<Inspected>,
    Has<Unscanned>,
    Has<MaterialView>,
    Option<&'a Visibility>,
    Option<&'a ChildOf>,
);

/// Pone, rehace o quita las imágenes para que haya una por cada dibujo visible del mundo.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_code(
    mut commands: Commands,
    mode: Res<HackMode>,
    time: Res<Time>,
    objects: Query<Object, Drawn>,
    hollows: Query<(), With<Hollow>>,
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
    let wanted: Vec<(Entity, Look)> = objects
        .iter()
        .filter(|_| shown)
        .filter_map(|item| {
            let (entity, sprite, transform, object, html, anchor, selected, ..) = item;
            let (.., unscanned, material, visibility, parent) = item;
            // El borde de un elemento sin material es parte del hueco: se ve como está.
            if matches!(visibility, Some(Visibility::Hidden))
                || parent.is_some_and(|p| hollows.contains(p.parent()))
            {
                return None;
            }
            let size = sprite_size(sprite, transform.scale, Some(&images), layouts.as_deref())?
                .round()
                .as_uvec2();
            let text = match (material, object) {
                (true, _) => MATERIAL_TEXT.to_string(),
                (false, Some(object)) if !unscanned => {
                    html.map_or_else(|| shown_id(&object.id).to_string(), |h| h.0.to_string())
                }
                _ => ANY_TEXT.to_string(),
            };
            let look = Look {
                image: sprite.image.id(),
                index: sprite.texture_atlas.as_ref().map(|a| a.index),
                flip: BVec2::new(sprite.flip_x, sprite.flip_y),
                color: sprite.color,
                size,
                anchor: anchor.map(|a| a.as_vec()),
                text,
                ink: if material {
                    Ink::Own
                } else if selected {
                    Ink::Mint
                } else {
                    Ink::Green
                },
                // La grilla cambia de contenido sin cambiar de imagen.
                content: if material {
                    images.get(&sprite.image).map_or(0, content_of)
                } else {
                    0
                },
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
        let Ok((_, sprite, transform, _, _, anchor, ..)) = objects.get(entity) else {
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
        let glyphs = if look.size.y > TALL && look.ink != Ink::Own {
            &strips.big
        } else {
            &strips.small
        };
        let pixels = code_image(&art, &look.text, glyphs, look.ink);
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
            NoCode,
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

/// Un resumen del contenido de una imagen, para saber si cambió.
fn content_of(image: &Image) -> u64 {
    let mut hasher = DefaultHasher::new();
    image.data.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::tests::{object, open, scene};
    use crate::editor::Hollow;
    use crate::testing::*;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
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

    /// Un dibujo del mundo que no es un objeto inspeccionable.
    fn thing(app: &mut App, x: f32) -> Entity {
        app.world_mut()
            .spawn((
                Sprite::from_color(Color::srgb(0.5, 0.4, 0.3), Vec2::splat(40.)),
                Transform::from_xyz(x, 0., 1.),
            ))
            .id()
    }

    #[test]
    fn everything_visible_turns_into_code_even_far_or_not_inspectable() {
        let mut app = timed();
        let a = object(&mut app, "A", 80.);
        let far = object(&mut app, "FAR", 400.);
        let plain = thing(&mut app, -300.);
        open(&mut app);
        wait(&mut app);
        let mut all = vec![a, far, plain];
        all.sort();
        assert_eq!(coded(&mut app), all);
        assert_eq!(images(&mut app), 3);
    }

    #[test]
    fn never_the_player_hidden_hollow_or_marked_no_code() {
        let mut app = timed();
        let hidden = object(&mut app, "SECRET", -130.);
        app.world_mut()
            .entity_mut(hidden)
            .insert(Visibility::Hidden);
        let hollow = object(&mut app, "HOLLOW", 150.);
        app.world_mut().entity_mut(hollow).insert(Hollow);
        let edge = thing(&mut app, 0.);
        app.world_mut().entity_mut(edge).insert(ChildOf(hollow));
        let scenery = thing(&mut app, 200.);
        app.world_mut().entity_mut(scenery).insert(NoCode);
        open(&mut app);
        wait(&mut app);
        assert!(coded(&mut app).is_empty());
        assert_eq!(images(&mut app), 0);
    }

    #[test]
    fn an_unscanned_object_does_not_show_its_html() {
        let mut app = timed();
        let unseen = object(&mut app, "UNSEEN", -230.);
        app.world_mut()
            .entity_mut(unseen)
            .insert((codex_core::Unscanned, HtmlSource("<secret>".into())));
        open(&mut app);
        wait(&mut app);
        let world = app.world_mut();
        let look = world.query::<&CodeImage>().single(world).unwrap();
        assert_eq!(look.0.text, ANY_TEXT);
    }

    /// Una grilla de 4×2 con una sola celda de agua.
    fn water(app: &mut App) -> (Entity, Handle<Image>) {
        let mut data = vec![0; 4 * 2 * 4];
        data[..4].copy_from_slice(&[60, 120, 220, 255]);
        let image = Image::new(
            Extent3d {
                width: 4,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        let entity = app
            .world_mut()
            .spawn((
                MaterialView,
                Sprite {
                    image: handle.clone(),
                    custom_size: Some(Vec2::new(80., 40.)),
                    ..default()
                },
                Transform::from_xyz(0., 0., -0.5),
            ))
            .id();
        (entity, handle)
    }

    #[test]
    fn materials_turn_into_code_in_their_own_colour_and_follow_the_grid() {
        let mut app = timed();
        let (view, grid) = water(&mut app);
        open(&mut app);
        wait(&mut app);
        let first = image_of(&mut app, view).unwrap();
        let images = app.world().resource::<Assets<Image>>();
        let data = images.get(&first).unwrap().data.clone().unwrap();
        // El borde de la celda de agua lleva su color; lo vacío sigue transparente.
        assert_eq!(data[..4], [60, 120, 220, 255]);
        assert_eq!(data[data.len() - 1], 0);
        wait(&mut app);
        assert_eq!(image_of(&mut app, view).unwrap(), first);
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .get_mut(&grid)
            .unwrap()
            .data
            .as_mut()
            .unwrap()[4..8]
            .copy_from_slice(&[200, 180, 90, 255]);
        app.update();
        assert_ne!(image_of(&mut app, view).unwrap(), first);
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
