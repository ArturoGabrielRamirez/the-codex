//! Lo que comparte toda la interfaz del Hacker Mode: la fuente, los colores y el texto suelto.

use bevy::prelude::*;

/// JetBrains Mono Regular (SIL OFL 1.1, licencia en `assets/fonts/OFL.txt`).
const FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

/// Valores y texto principal: verde fósforo.
pub(crate) const VALUE: Color = Color::srgb_u8(150, 255, 210);
/// Etiquetas y ayudas, más apagadas que los valores.
pub(crate) const LABEL: Color = Color::srgb_u8(70, 140, 110);
pub(crate) const BORDER: Color = Color::srgb_u8(60, 200, 140);
/// Texto oscuro sobre la barra de título.
pub(crate) const ON_BAR: Color = Color::srgb_u8(3, 10, 8);
pub(crate) const BACKDROP: Color = Color::srgba_u8(3, 10, 8, 248);
/// Sección de datos del elemento: fondo verde apagado y borde del mismo verde.
pub(crate) const DATA_BG: Color = Color::srgb_u8(8, 26, 20);
pub(crate) const DATA_BORDER: Color = Color::srgb_u8(40, 110, 80);
/// La caja donde se escribe: azul, para distinguir lo que se escribe de lo que se lee.
pub(crate) const CODE_BG: Color = Color::srgb_u8(6, 14, 26);
pub(crate) const CODE_BORDER: Color = Color::srgb_u8(70, 140, 230);
pub(crate) const CODE_TAG: Color = Color::srgb_u8(120, 175, 255);
/// Texto que escribe el jugador: el más claro de todo el panel.
pub(crate) const INPUT: Color = Color::srgb_u8(235, 255, 245);
/// Mensaje de error del parser.
pub(crate) const ERROR: Color = Color::srgb_u8(255, 140, 130);
/// Atributos del HTML.
pub(crate) const ATTR: Color = Color::srgb_u8(170, 255, 215);
/// Lo que falta o lo que cuesta: `???`, la vista previa.
pub(crate) const MISSING: Color = Color::srgb_u8(255, 80, 190);
/// Texto secundario: teclas y `…`.
pub(crate) const SECONDARY: Color = Color::srgb_u8(120, 195, 160);
/// Energy y valores entre comillas: ámbar.
pub(crate) const ENERGY: Color = Color::srgb_u8(255, 200, 90);

/// Fuente de toda la interfaz del Hacker Mode.
#[derive(Resource)]
pub struct HackFont(pub Handle<Font>);

pub(crate) struct ThemePlugin;

impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Assets<Font>>()
            .add_systems(PreStartup, load_font);
    }
}

fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = Font::try_from_bytes(FONT_BYTES.to_vec()).expect("fuente embebida inválida");
    commands.insert_resource(HackFont(fonts.add(font)));
}

pub(crate) fn label(text: &str, size: f32, color: Color, font: &Handle<Font>) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from(font.clone()).with_font_size(size),
        TextColor(color),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_file_is_a_valid_font() {
        assert!(Font::try_from_bytes(FONT_BYTES.to_vec()).is_ok());
    }
}
