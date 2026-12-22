/// Curated popular developer theme families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeFamily {
    #[default]
    GitHub,
    Gruvbox,
}

impl ThemeFamily {
    pub const ALL: [Self; 2] = [Self::GitHub, Self::Gruvbox];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::Gruvbox => "GruvBox",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::GitHub => Self::Gruvbox,
            Self::Gruvbox => Self::GitHub,
        }
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::GitHub => Self::Gruvbox,
            Self::Gruvbox => Self::GitHub,
        }
    }
}

/// Appearance variant for a theme family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeVariant {
    #[default]
    Dark,
    Light,
}

impl ThemeVariant {
    /// All theme variants in display order.
    pub const ALL: [Self; 2] = [Self::Dark, Self::Light];

    /// Human-readable variant label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    /// Toggles between `Dark` and `Light`.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Concrete theme selection combining a curated family and Dark/Light variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ThemeId {
    pub family: ThemeFamily,
    pub variant: ThemeVariant,
}

impl ThemeId {
    /// All 6 curated palettes (`GitHub`, `Nord`, `Gruvbox` × `Dark`/`Light`).
    pub const ALL: [Self; 4] = [
        Self::new(ThemeFamily::GitHub, ThemeVariant::Dark),
        Self::new(ThemeFamily::GitHub, ThemeVariant::Light),
        Self::new(ThemeFamily::Gruvbox, ThemeVariant::Dark),
        Self::new(ThemeFamily::Gruvbox, ThemeVariant::Light),
    ];

    /// Constructs a `ThemeId` from a family and variant.
    #[must_use]
    pub const fn new(family: ThemeFamily, variant: ThemeVariant) -> Self {
        Self { family, variant }
    }

    /// Human-readable full theme name (e.g., `"GitHub Dark"`).
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match (self.family, self.variant) {
            (ThemeFamily::GitHub, ThemeVariant::Dark) => "GitHub Dark",
            (ThemeFamily::GitHub, ThemeVariant::Light) => "GitHub Light",
            (ThemeFamily::Gruvbox, ThemeVariant::Dark) => "GruvBox Dark",
            (ThemeFamily::Gruvbox, ThemeVariant::Light) => "GruvBox Light",
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn default_theme_is_github_dark() {
        let default = ThemeId::default();
        assert_eq!(default.family, ThemeFamily::GitHub);
        assert_eq!(default.variant, ThemeVariant::Dark);
        assert_eq!(default.display_name(), "GitHub Dark");
    }

    #[test]
    fn family_next_and_prev_wrap_cleanly() {
        assert_eq!(ThemeFamily::GitHub.next(), ThemeFamily::Gruvbox);
        assert_eq!(ThemeFamily::Gruvbox.next(), ThemeFamily::GitHub);

        assert_eq!(ThemeFamily::GitHub.prev(), ThemeFamily::Gruvbox);
        assert_eq!(ThemeFamily::Gruvbox.prev(), ThemeFamily::GitHub);
    }

    #[test]
    fn variant_toggle_switches_dark_and_light() {
        assert_eq!(ThemeVariant::Dark.toggle(), ThemeVariant::Light);
        assert_eq!(ThemeVariant::Light.toggle(), ThemeVariant::Dark);
    }

    #[test]
    fn all_roster_contains_four_unique_palettes() {
        assert_eq!(ThemeId::ALL.len(), 4);
        let unique: HashSet<ThemeId> = ThemeId::ALL.into_iter().collect();
        assert_eq!(unique.len(), 4);
        for id in ThemeId::ALL {
            assert_ne!(id.display_name(), "");
        }
    }
}
