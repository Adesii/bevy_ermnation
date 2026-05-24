use bevy::prelude::*;

const fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex color digit"),
    }
}

const fn hex_byte(bytes: &[u8], index: usize) -> u8 {
    (hex_nibble(bytes[index]) << 4) | hex_nibble(bytes[index + 1])
}

const fn hex_channel(byte: u8) -> f32 {
    byte as f32 / 255.0
}

const fn srgba_hex(hex: &str) -> Srgba {
    let bytes = hex.as_bytes();
    let (offset, len) = if !bytes.is_empty() && bytes[0] == b'#' {
        (1, bytes.len() - 1)
    } else {
        (0, bytes.len())
    };

    match len {
        6 => Srgba::new(
            hex_channel(hex_byte(bytes, offset)),
            hex_channel(hex_byte(bytes, offset + 2)),
            hex_channel(hex_byte(bytes, offset + 4)),
            1.0,
        ),
        8 => Srgba::new(
            hex_channel(hex_byte(bytes, offset)),
            hex_channel(hex_byte(bytes, offset + 2)),
            hex_channel(hex_byte(bytes, offset + 4)),
            hex_channel(hex_byte(bytes, offset + 6)),
        ),
        _ => panic!("hex color must be #RRGGBB or #RRGGBBAA"),
    }
}

/// #46425e
pub const LABEL_TEXT: Color = Color::Srgba(srgba_hex("#46425e"));

/// #46425e
pub const HEADER_TEXT: Color = Color::Srgba(srgba_hex("#46425e"));

/// #ffecf0
pub const BUTTON_TEXT: Color = Color::Srgba(srgba_hex("#ffecf0"));

/// #15788c
pub const BUTTON_BACKGROUND: Color = Color::Srgba(srgba_hex("#15788c"));

/// #00b9be
pub const BUTTON_HOVERED_BACKGROUND: Color = Color::Srgba(srgba_hex("#00b9be"));
/// #3d4999
pub const BUTTON_PRESSED_BACKGROUND: Color = Color::Srgba(srgba_hex("#3d4999"));

/// #ffc4cf
pub const BACKGROUND: Color = Color::Srgba(srgba_hex("#ffc4cf"));

/// #ff6973
pub const BACKGROUND_DARK: Color = Color::Srgba(srgba_hex("#ff6973"));

/// #ffeecc
pub const MODAL_BACKGROUND: Color = Color::Srgba(srgba_hex("#ffeecc"));
