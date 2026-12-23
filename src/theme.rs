//! Color themes matching the original BusyaTM Timer palettes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ThemeKind {
    Light = 0,
    Dark = 1,
    Blue = 2,
}

impl ThemeKind {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Dark,
            2 => Self::Blue,
            _ => Self::Light,
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim() {
            "dark" => Self::Dark,
            "blue" => Self::Blue,
            _ => Self::Light,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Blue => "blue",
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            Self::Light => ThemePalette {
                bg: hex(0xFFFFFF, 1.0),
                text: hex(0x111827, 1.0),
                muted: hex(0x6B7280, 1.0),
                border: hex(0xE5E7EB, 1.0),
                overlay: [0.0, 0.0, 0.0, 0.50],
                modal_bg: hex(0xFFFFFF, 1.0),
                input_bg: hex(0xF9FAFB, 1.0),
                hover_tint: [0.5, 0.5, 0.5, 0.12],
                accent_active: hex(0x111827, 0.08),
            },
            Self::Dark => ThemePalette {
                bg: hex(0x111827, 1.0),
                text: hex(0xF9FAFB, 1.0),
                muted: hex(0x9CA3AF, 1.0),
                border: hex(0x374151, 1.0),
                overlay: [0.0, 0.0, 0.0, 0.70],
                modal_bg: hex(0x1F2937, 1.0),
                input_bg: hex(0x111827, 1.0),
                hover_tint: [1.0, 1.0, 1.0, 0.10],
                accent_active: hex(0xF9FAFB, 0.12),
            },
            Self::Blue => ThemePalette {
                bg: hex(0x1E3A8A, 1.0),
                text: hex(0xEFF6FF, 1.0),
                muted: hex(0x93C5FD, 1.0),
                border: hex(0x2563EB, 1.0),
                overlay: [0.0, 0.0, 0.0, 0.60],
                modal_bg: hex(0x1E40AF, 1.0),
                input_bg: hex(0x1E3A8A, 1.0),
                hover_tint: [1.0, 1.0, 1.0, 0.14],
                accent_active: hex(0xEFF6FF, 0.16),
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg: [f32; 4],
    pub text: [f32; 4],
    pub muted: [f32; 4],
    pub border: [f32; 4],
    pub overlay: [f32; 4],
    pub modal_bg: [f32; 4],
    pub input_bg: [f32; 4],
    pub hover_tint: [f32; 4],
    pub accent_active: [f32; 4],
}

pub const fn hex(rgb: u32, alpha: f32) -> [f32; 4] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        alpha,
    ]
}

pub fn rgba_u32(c: [f32; 4]) -> u32 {
    let a = (c[3].clamp(0.0, 1.0) * 255.0).round() as u32;
    let r = (c[0].clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (c[1].clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (c[2].clamp(0.0, 1.0) * 255.0).round() as u32;
    (a << 24) | (r << 16) | (g << 8) | b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_roundtrip() {
        for kind in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Blue] {
            assert_eq!(ThemeKind::from_code(kind.code()), kind);
        }
    }
}
