//! La imagen de un objeto hecho de código: su silueta rellena con las letras de su HTML.
//!
//! Puro: del dibujo y el texto salen los píxeles. Quién se convierte lo decide `code_view`.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

/// El primer carácter de las tiras y cuántos tienen: el ASCII imprimible.
const FIRST: u8 = 32;
const COUNT: u32 = 95;
/// Grosor del borde que sigue la silueta.
const BORDER_PX: i32 = 2;
/// Por encima y por debajo de esta claridad el dibujo queda sólido: ojos, boca y herrajes. Solo
/// si el dibujo tiene más de un color.
const LIGHT: f32 = 0.78;
const DARK: f32 = 0.16;
const LIGHT_SOLID: [u8; 3] = [225, 255, 240];
const DARK_SOLID: [u8; 3] = [0, 8, 4];
/// Cuánto del color lleva el relleno entre letras.
const FILL: f32 = 0.22;
/// Verde de lo convertido y menta del elegido.
pub(crate) const PLAIN: [u8; 3] = [95, 220, 145];
pub(crate) const CHOSEN: [u8; 3] = [148, 255, 218];

/// El dibujo de un objeto, en píxeles de pantalla.
pub(crate) struct Art {
    pub size: UVec2,
    pub pixels: Vec<[u8; 4]>,
}

/// Los caracteres ya dibujados: cuánta tinta tiene cada píxel.
pub(crate) struct Glyphs {
    pub cell: UVec2,
    pub masks: Vec<u8>,
}

impl Glyphs {
    /// La tira de 5×8 o la de 7×10.
    pub(crate) fn load(cell: UVec2) -> Glyphs {
        let bytes: &[u8] = if cell.x <= 5 {
            include_bytes!("../assets/glyphs-5x8.png")
        } else {
            include_bytes!("../assets/glyphs-7x10.png")
        };
        let image = Image::from_buffer(
            bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::nearest(),
            RenderAssetUsages::default(),
        )
        .expect("tira de caracteres embebida inválida");
        let masks = (0..COUNT)
            .flat_map(|glyph| {
                (0..cell.y).flat_map(move |y| (0..cell.x).map(move |x| (glyph * cell.x + x, y)))
            })
            .map(|(x, y)| {
                let color = image.get_color_at(x, y).expect("tira de caracteres corta");
                color.to_srgba().to_u8_array()[0]
            })
            .collect();
        Glyphs { cell, masks }
    }

    /// Tinta de `c` en el píxel `(x, y)` de su celda. Lo que no está en la tira queda en blanco.
    pub(crate) fn mask(&self, c: char, x: u32, y: u32) -> u8 {
        let index = u32::from(c).wrapping_sub(u32::from(FIRST));
        if index >= COUNT {
            return 0;
        }
        self.masks[((index * self.cell.y + y) * self.cell.x + x) as usize]
    }
}

/// El dibujo de `region`, llevado a `size` píxeles, espejado y teñido. Sin imagen, un color liso.
pub(crate) fn sample(
    source: Option<&Image>,
    region: URect,
    size: UVec2,
    flip: BVec2,
    tint: Color,
) -> Art {
    let tint = tint.to_srgba();
    let flat = tint.to_u8_array();
    let pixels = (0..size.y)
        .flat_map(|y| (0..size.x).map(move |x| UVec2::new(x, y)))
        .map(|at| {
            let Some(source) = source else {
                return flat;
            };
            let mut inside = at * region.size() / size;
            if flip.x {
                inside.x = region.width() - 1 - inside.x;
            }
            if flip.y {
                inside.y = region.height() - 1 - inside.y;
            }
            let from = region.min + inside;
            let color = source
                .get_color_at(from.x, from.y)
                .map_or(Srgba::NONE, |c| c.to_srgba());
            Srgba::new(
                color.red * tint.red,
                color.green * tint.green,
                color.blue * tint.blue,
                color.alpha * tint.alpha,
            )
            .to_u8_array()
        })
        .collect();
    Art { size, pixels }
}

/// De qué color se escribe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ink {
    /// Verde: lo convertido.
    Green,
    /// Menta: el elegido.
    Mint,
    /// El color de cada píxel: los materiales, que se tienen que seguir distinguiendo.
    Own,
}

/// La imagen RGBA de algo hecho de código, del tamaño de `art`.
pub(crate) fn code_image(art: &Art, text: &str, glyphs: &Glyphs, ink_color: Ink) -> Vec<u8> {
    let selected = ink_color == Ink::Mint;
    // Los granos sueltos son chicos: con 2 px de borde serían manchas lisas.
    let border = if ink_color == Ink::Own { 1 } else { BORDER_PX };
    let letters: Vec<char> = text.chars().filter(|c| (' '..='~').contains(c)).collect();
    let (size, cell) = (art.size.as_ivec2(), glyphs.cell);
    let solid = |at: IVec2| {
        at.cmpge(IVec2::ZERO).all()
            && at.cmplt(size).all()
            && art.pixels[(at.y * size.x + at.x) as usize][3] > 127
    };
    let cols = art.size.x.div_ceil(cell.x);
    // Un color liso no tiene rasgos que conservar, por claro u oscuro que sea.
    let mut colors = art.pixels.iter().filter(|p| p[3] > 127).map(|p| &p[..3]);
    let first = colors.next();
    let detailed = colors.any(|color| Some(color) != first);
    let mut out = vec![0; art.pixels.len() * 4];
    for (i, pixel) in art.pixels.iter().enumerate() {
        let at = IVec2::new(i as i32 % size.x, i as i32 / size.x);
        if !solid(at) {
            continue;
        }
        let color = match ink_color {
            Ink::Green => PLAIN,
            Ink::Mint => CHOSEN,
            Ink::Own => [pixel[0], pixel[1], pixel[2]],
        };
        let edge = (-border..=border)
            .any(|d| !solid(at + IVec2::new(d, 0)) || !solid(at + IVec2::new(0, d)));
        let luma =
            (0.3 * f32::from(pixel[0]) + 0.59 * f32::from(pixel[1]) + 0.11 * f32::from(pixel[2]))
                / 255.;
        let rgb = if edge {
            color
        } else if detailed && ink_color != Ink::Own && luma > LIGHT {
            LIGHT_SOLID
        } else if detailed && ink_color != Ink::Own && luma < DARK {
            DARK_SOLID
        } else {
            let at = at.as_uvec2();
            let spot = at / cell;
            let ink = letters
                .get(((spot.y * cols + spot.x) as usize) % letters.len().max(1))
                .map_or(0, |&c| glyphs.mask(c, at.x % cell.x, at.y % cell.y));
            let level = if selected || ink_color == Ink::Own {
                1.
            } else {
                (0.55 + 0.9 * luma).min(1.)
            };
            let ink = f32::from(ink) / 255.;
            color.map(|c| {
                let fill = f32::from(c) * FILL;
                let letter = f32::from(c) * level;
                (fill + (letter - fill).max(0.) * ink) as u8
            })
        };
        out[i * 4..i * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    const SMALL: UVec2 = UVec2::new(5, 8);

    fn art(size: UVec2, color: [u8; 4]) -> Art {
        Art {
            size,
            pixels: vec![color; (size.x * size.y) as usize],
        }
    }

    fn at(image: &[u8], size: UVec2, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size.x + x) * 4) as usize;
        [image[i], image[i + 1], image[i + 2], image[i + 3]]
    }

    fn glyphs() -> Glyphs {
        Glyphs::load(SMALL)
    }

    const MID: [u8; 4] = [120, 120, 120, 255];
    const PLAIN: [u8; 4] = [95, 220, 145, 255];
    const MINT: [u8; 4] = [148, 255, 218, 255];

    #[test]
    fn each_strip_has_the_95_characters() {
        for cell in [SMALL, UVec2::new(7, 10)] {
            let glyphs = Glyphs::load(cell);
            assert_eq!(glyphs.masks.len(), (95 * cell.x * cell.y) as usize);
            let ink = |c| (0..cell.y).any(|y| (0..cell.x).any(|x| glyphs.mask(c, x, y) > 100));
            assert!(ink('A') && ink('<') && !ink(' '));
        }
    }

    #[test]
    fn outside_the_silhouette_is_transparent() {
        let size = UVec2::new(20, 20);
        let mut art = art(size, MID);
        art.pixels[0][3] = 0;
        let image = code_image(&art, "ab", &glyphs(), Ink::Green);
        assert_eq!(image.len(), 20 * 20 * 4);
        assert_eq!(at(&image, size, 0, 0)[3], 0);
        assert_eq!(at(&image, size, 10, 10)[3], 255);
    }

    #[test]
    fn the_silhouette_has_a_border() {
        let size = UVec2::new(20, 20);
        let image = code_image(&art(size, MID), "ab", &glyphs(), Ink::Green);
        for (x, y) in [(0, 0), (1, 10), (10, 1), (19, 10), (18, 10)] {
            assert_eq!(at(&image, size, x, y), PLAIN, "{x},{y}");
        }
        assert_ne!(at(&image, size, 2, 10), PLAIN);
    }

    #[test]
    fn very_light_and_very_dark_stay_solid() {
        let size = UVec2::new(20, 20);
        for (color, solid) in [
            ([250, 250, 250, 255], [225, 255, 240, 255]),
            ([5, 5, 5, 255], [0, 8, 4, 255]),
        ] {
            // Un rasgo sobre un dibujo de tono medio, como un ojo o una boca.
            let mut art = art(size, MID);
            art.pixels[10 * 20 + 10] = color;
            let image = code_image(&art, "W", &glyphs(), Ink::Green);
            assert_eq!(at(&image, size, 10, 10), solid);
        }
    }

    #[test]
    fn a_flat_pale_or_dark_object_still_shows_letters() {
        let size = UVec2::new(30, 24);
        // El panel de luz encendido es un color liso muy claro.
        for color in [[184, 227, 204, 255], [10, 12, 15, 255]] {
            let inside = |text: &str| code_image(&art(size, color), text, &glyphs(), Ink::Green);
            assert_ne!(inside("<div>"), inside("     "), "{color:?}");
        }
    }

    #[test]
    fn the_rest_shows_letters_of_the_text() {
        let size = UVec2::new(30, 24);
        let inside = |text: &str| {
            let image = code_image(&art(size, MID), text, &glyphs(), Ink::Green);
            let mut all = Vec::new();
            for y in 2..22 {
                for x in 2..28 {
                    all.push(at(&image, size, x, y)[1]);
                }
            }
            all
        };
        let letters = inside("<div>");
        assert_ne!(letters, inside("     "));
        assert_ne!(letters, inside("#####"));
        // El relleno sin letra no es negro: la boca de Naranjoso tiene que contrastar.
        assert!(inside("     ").iter().all(|g| *g > 30));
    }

    #[test]
    fn the_selected_one_is_mint() {
        let size = UVec2::new(20, 20);
        let image = code_image(&art(size, MID), "ab", &glyphs(), Ink::Mint);
        assert_eq!(at(&image, size, 0, 0), MINT);
        let plain = code_image(&art(size, MID), "ab", &glyphs(), Ink::Green);
        let light = |i: &[u8]| i.chunks(4).map(|p| u32::from(p[1])).sum::<u32>();
        assert!(light(&image) > light(&plain));
    }

    #[test]
    fn an_empty_text_does_not_panic() {
        let size = UVec2::new(20, 20);
        code_image(&art(size, MID), "", &glyphs(), Ink::Green);
        code_image(&art(size, MID), "ñ", &glyphs(), Ink::Green);
        code_image(&art(UVec2::ZERO, MID), "a", &glyphs(), Ink::Green);
    }

    #[test]
    fn a_flat_color_needs_no_image() {
        let art = sample(
            None,
            URect::default(),
            UVec2::new(3, 2),
            BVec2::FALSE,
            Color::srgb_u8(100, 50, 20),
        );
        assert_eq!(art.pixels, vec![[100, 50, 20, 255]; 6]);
    }

    #[test]
    fn sample_takes_the_atlas_region_and_mirrors_it() {
        // 4×1: rojo, verde, azul, blanco.
        let data = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 255, 255],
        ]
        .concat();
        let image = Image::new(
            Extent3d {
                width: 4,
                height: 1,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let region = URect::new(1, 0, 3, 1);
        let take = |flip| sample(Some(&image), region, UVec2::new(4, 2), flip, Color::WHITE).pixels;
        let (g, b) = ([0, 255, 0, 255], [0, 0, 255, 255]);
        assert_eq!(take(BVec2::FALSE), [g, g, b, b, g, g, b, b]);
        assert_eq!(take(BVec2::new(true, false)), [b, b, g, g, b, b, g, g]);
    }
}
