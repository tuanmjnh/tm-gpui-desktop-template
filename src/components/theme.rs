use gpui::{hsla, px, Hsla, Pixels};

use crate::services::settings::ThemeMode;

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Hsla,
    pub bg_alt: Hsla,
    pub panel: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub on_accent: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub scrim: Hsla,
    pub input_bg: Hsla,
    pub radius: f32,
}

/// GPUI stores HSV/HSL components in 0..=1; pass degrees and percentages here.
const fn hsl(h: f32, s: f32, l: f32) -> Hsla {
    hsla(h / 360., s / 100., l / 100., 1.)
}

const fn hsla_pct(h: f32, s: f32, l: f32, a: f32) -> Hsla {
    hsla(h / 360., s / 100., l / 100., a)
}

impl Theme {
    pub fn for_mode(mode: ThemeMode, system_dark: bool) -> Self {
        let dark = match mode {
            ThemeMode::System => system_dark,
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        };
        if dark {
            // Linear-style dark: near-black neutral canvas with glass tiles.
            Self {
                dark,
                bg: hsl(240., 10., 5.),
                bg_alt: hsl(246., 20., 9.),
                panel: hsl(240., 9., 8.),
                surface: hsl(240., 8., 11.),
                surface_hover: hsl(240., 8., 17.),
                border: hsla_pct(240., 10., 80., 0.12),
                border_strong: hsla_pct(240., 10., 80., 0.24),
                text: hsl(230., 14., 95.),
                muted: hsl(230., 8., 65.),
                accent: hsl(235., 56., 62.),
                accent_hover: hsl(235., 56., 68.),
                on_accent: hsl(0., 0., 100.),
                success: hsl(152., 55., 55.),
                warning: hsl(38., 92., 62.),
                danger: hsl(0., 74., 65.),
                scrim: hsla_pct(240., 10., 2., 0.62),
                input_bg: hsl(240., 10., 7.),
                radius: 0.,
            }
        } else {
            // Light: soft cool-gray canvas with frosted white tiles.
            Self {
                dark,
                bg: hsl(240., 20., 96.5),
                bg_alt: hsl(244., 30., 93.),
                panel: hsl(0., 0., 100.),
                surface: hsl(0., 0., 100.),
                surface_hover: hsl(240., 16., 95.),
                border: hsla_pct(240., 10., 40., 0.16),
                border_strong: hsla_pct(240., 10., 40., 0.30),
                text: hsl(240., 14., 10.),
                muted: hsl(240., 6., 44.),
                accent: hsl(235., 54., 54.),
                accent_hover: hsl(235., 54., 48.),
                on_accent: hsl(0., 0., 100.),
                success: hsl(152., 60., 32.),
                warning: hsl(32., 92., 38.),
                danger: hsl(0., 72., 48.),
                scrim: hsla_pct(240., 20., 10., 0.28),
                input_bg: hsl(0., 0., 100.),
                radius: 0.,
            }
        }
    }

    pub fn with_accent(mut self, preset: &str) -> Self {
        let (h, s, l_dark, l_light) = match preset {
            "blue" => (214., 85., 63., 54.),
            "green" => (152., 50., 52., 40.),
            "rose" => (340., 72., 64., 54.),
            "amber" => (36., 92., 60., 44.),
            _ => (235., 56., 62., 54.),
        };
        let l = if self.dark { l_dark } else { l_light };
        let hover = if self.dark { l + 6. } else { l - 6. };
        self.accent = hsl(h, s, l);
        self.accent_hover = hsl(h, s, hover);
        self
    }

    /// Corner radius for controls and panels. `0` (the default) is square.
    /// Non-zero values scale the base radius; `base >= 900` requests a pill.
    pub fn r(&self, base: f32) -> Pixels {
        if self.radius <= 0. {
            return px(0.);
        }
        if base >= 900. {
            return px(999.);
        }
        px((base * (self.radius / 8.)).round().max(1.))
    }

    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius.clamp(0., 24.);
        self
    }

    /// Opacity of glass panels and surfaces. 1.0 is solid.
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        let alpha = opacity.clamp(0.4, 1.);
        self.panel = self.panel.opacity(alpha);
        self.surface = self.surface.opacity(alpha);
        self.surface_hover = self.surface_hover.opacity(alpha);
        self.input_bg = self.input_bg.opacity(alpha);
        self
    }

    pub fn success_bg(self) -> Hsla {
        self.success.opacity(0.16)
    }

    pub fn warning_bg(self) -> Hsla {
        self.warning.opacity(0.16)
    }

    pub fn danger_bg(self) -> Hsla {
        self.danger.opacity(0.16)
    }

    pub fn accent_bg(self) -> Hsla {
        self.accent.opacity(0.18)
    }

    pub fn accent_soft(self) -> Hsla {
        self.accent.opacity(0.08)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_mode_follows_platform_appearance() {
        assert!(Theme::for_mode(ThemeMode::System, true).dark);
        assert!(!Theme::for_mode(ThemeMode::System, false).dark);
        assert!(Theme::for_mode(ThemeMode::Dark, false).dark);
        assert!(!Theme::for_mode(ThemeMode::Light, true).dark);
    }

    #[test]
    fn explicit_modes_ignore_platform_appearance() {
        let dark = Theme::for_mode(ThemeMode::Dark, false);
        let light = Theme::for_mode(ThemeMode::Light, true);
        assert!(dark.text.l > light.text.l);
        assert!(dark.bg.l < light.bg.l);
    }

    #[test]
    fn default_radius_is_square_and_scales_when_set() {
        let theme = Theme::for_mode(ThemeMode::Dark, true);
        assert_eq!(theme.r(8.), px(0.));
        assert_eq!(theme.r(999.), px(0.));
        let rounded = theme.with_radius(16.);
        assert_eq!(rounded.r(8.), px(16.));
        assert_eq!(rounded.r(999.), px(999.));
    }

    #[test]
    fn opacity_scales_surface_alpha() {
        let solid = Theme::for_mode(ThemeMode::Dark, true);
        let glass = solid.with_opacity(0.8);
        assert_eq!(solid.surface.a, 1.0);
        assert!((glass.surface.a - 0.8).abs() < 0.001);
        assert_eq!(glass.bg.a, 1.0);
    }
}
