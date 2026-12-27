//! El retrato de NAVI en el globo: una figura de píxeles a la que le faltan pedazos y que se
//! completa a medida que recupera las letras de su nombre ([D-069]). Arte provisional, armado con
//! nodos de interfaz.

use bevy::prelude::*;

/// Lado de cada píxel en pantalla.
const PIXEL: f32 = 5.;

/// La cara entera. El número es la letra con la que aparece cada píxel (0: desde el principio) y
/// `.` es un hueco del dibujo (contorno, ojos y boca).
const FACE: [&str; 8] = [
    "..0011..", ".000011.", "00000000", "00.00.00", "00000000", "200..004", ".220003.", "..2000..",
];

/// Un píxel del retrato, con las letras que hacen falta para verlo.
#[derive(Component)]
pub(crate) struct FacePixel(u8);

/// Letras recuperadas, contadas sobre el nombre que muestra el globo (`N _ _ _` → 1).
pub(crate) fn letters(name: &str) -> u8 {
    name.chars().filter(|c| c.is_alphabetic()).count() as u8
}

pub(crate) fn spawn_portrait(bubble: &mut ChildSpawnerCommands, color: Color) {
    bubble
        .spawn(Node {
            width: Val::Px(PIXEL * 8.),
            height: Val::Px(PIXEL * 8.),
            flex_shrink: 0.,
            ..default()
        })
        .with_children(|face| {
            for (y, row) in FACE.iter().enumerate() {
                for (x, mark) in row.chars().enumerate() {
                    let Some(stage) = mark.to_digit(10) else {
                        continue;
                    };
                    face.spawn((
                        FacePixel(stage as u8),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x as f32 * PIXEL),
                            top: Val::Px(y as f32 * PIXEL),
                            width: Val::Px(PIXEL),
                            height: Val::Px(PIXEL),
                            ..default()
                        },
                        BackgroundColor(color),
                        Visibility::Hidden,
                    ));
                }
            }
        });
}

/// Muestra los píxeles que corresponden a las letras recuperadas; los demás siguen faltando.
/// `Inherited` para que se oculten junto con el globo.
pub(crate) fn show_pixels(letters: u8, pixels: &mut Query<(&FacePixel, &mut Visibility)>) {
    for (pixel, mut visibility) in pixels {
        let wanted = if pixel.0 <= letters {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Script;
    use crate::tests::app;

    fn pixels(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let mut query = world.query_filtered::<&Visibility, With<FacePixel>>();
        let all = query.iter(world).count();
        let lit = query
            .iter(world)
            .filter(|v| **v != Visibility::Hidden)
            .count();
        (lit, all)
    }

    #[test]
    fn letters_count_what_the_name_shows() {
        assert_eq!(letters("_ _ _ _"), 0);
        assert_eq!(letters("N _ _ _"), 1);
        assert_eq!(letters("N A V I"), 4);
    }

    #[test]
    fn the_portrait_starts_incomplete_and_gains_pieces_with_the_n() {
        let mut app = app();
        let (before, all) = pixels(&mut app);
        assert!(before > all / 2 && before < all, "{before} de {all}");
        let mut script = app.world_mut().resource_mut::<Script>();
        script.react(crate::Trigger::Rested);
        while script.next_line().is_some() {}
        app.update();
        let (after, _) = pixels(&mut app);
        assert!(after > before && after < all, "{before} → {after} de {all}");
    }
}
