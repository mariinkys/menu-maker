//! Dietary labels a dish can carry (vegetarian / vegan), shown as a small
//! icon next to its name and explained in the menu legend.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::Language;
use super::style::Rgb;

/// A dish is at most one of these: vegan already implies vegetarian, so
/// only the most specific label is stored and printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Diet {
    Vegetarian,
    Vegan,
}

/// One step of a vector path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCmd {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    /// Cubic Bézier: two control points, then the end point.
    CubicTo(f32, f32, f32, f32, f32, f32),
    Close,
}

impl PathCmd {
    /// The same command with every point passed through `f`.
    pub fn map(self, f: impl Fn(f32, f32) -> (f32, f32)) -> PathCmd {
        match self {
            PathCmd::MoveTo(x, y) => {
                let (x, y) = f(x, y);
                PathCmd::MoveTo(x, y)
            }
            PathCmd::LineTo(x, y) => {
                let (x, y) = f(x, y);
                PathCmd::LineTo(x, y)
            }
            PathCmd::CubicTo(x1, y1, x2, y2, x, y) => {
                let (x1, y1) = f(x1, y1);
                let (x2, y2) = f(x2, y2);
                let (x, y) = f(x, y);
                PathCmd::CubicTo(x1, y1, x2, y2, x, y)
            }
            PathCmd::Close => PathCmd::Close,
        }
    }
}

/// SVG path data (`d` attribute) for a list of commands.
pub fn svg_path(cmds: &[PathCmd]) -> String {
    let mut d = String::new();
    for cmd in cmds {
        // Writing to a String cannot fail.
        let _ = match *cmd {
            PathCmd::MoveTo(x, y) => write!(d, "M {x} {y} "),
            PathCmd::LineTo(x, y) => write!(d, "L {x} {y} "),
            PathCmd::CubicTo(x1, y1, x2, y2, x, y) => {
                write!(d, "C {x1} {y1} {x2} {y2} {x} {y} ")
            }
            PathCmd::Close => write!(d, "Z "),
        };
    }
    d.trim_end().to_string()
}

/// How a shape of an icon is painted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IconPaint {
    Fill,
    /// Round-capped stroke of this width, in icon units.
    Stroke(f32),
}

/// One shape of a diet icon. Coordinates are in a 24 × 24 box whose
/// background is a disc in the diet colour; shapes are drawn on top of it
/// in white, or in the disc colour when `cut` is set (to carve details
/// such as a leaf vein out of a white shape).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconShape {
    pub path: &'static [PathCmd],
    pub paint: IconPaint,
    pub cut: bool,
}

/// Side of the square box diet icons are drawn in.
pub const ICON_BOX: f32 = 24.0;

use PathCmd::{Close, CubicTo as C, LineTo as L, MoveTo as M};

/// Vegetarian: a single leaf on a short stem.
const LEAF: &[IconShape] = &[
    IconShape {
        path: &[M(5.5, 18.5), L(8.0, 16.0)],
        paint: IconPaint::Stroke(1.6),
        cut: false,
    },
    IconShape {
        path: &[
            M(7.0, 17.0),
            C(6.2, 10.8, 10.4, 6.4, 18.5, 5.5),
            C(17.8, 13.6, 13.2, 17.8, 7.0, 17.0),
            Close,
        ],
        paint: IconPaint::Fill,
        cut: false,
    },
    IconShape {
        path: &[M(8.2, 15.8), L(14.5, 9.5)],
        paint: IconPaint::Stroke(1.1),
        cut: true,
    },
];

/// Vegan: a sprout, a stem with two leaves.
const SPROUT: &[IconShape] = &[
    IconShape {
        path: &[M(12.0, 19.0), L(12.0, 10.5)],
        paint: IconPaint::Stroke(1.6),
        cut: false,
    },
    IconShape {
        path: &[
            M(11.6, 13.2),
            C(10.6, 9.2, 8.0, 7.2, 4.8, 7.5),
            C(4.8, 11.0, 7.6, 13.6, 11.6, 13.2),
            Close,
        ],
        paint: IconPaint::Fill,
        cut: false,
    },
    IconShape {
        path: &[
            M(12.4, 11.0),
            C(12.8, 7.0, 15.4, 4.8, 19.2, 4.8),
            C(19.2, 8.6, 16.6, 11.4, 12.4, 11.0),
            Close,
        ],
        paint: IconPaint::Fill,
        cut: false,
    },
];

impl Diet {
    /// Every label, in the order used by the editor and the legend.
    pub const ALL: [Diet; 2] = [Diet::Vegetarian, Diet::Vegan];

    pub fn from_index(index: usize) -> Option<Diet> {
        Self::ALL.get(index).copied()
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|d| *d == self).unwrap_or(0)
    }

    /// Shapes of the icon, drawn in order over the coloured disc. The same
    /// geometry is used for the printed menu and for the editor.
    pub fn icon(self) -> &'static [IconShape] {
        match self {
            Diet::Vegetarian => LEAF,
            Diet::Vegan => SPROUT,
        }
    }

    /// Icon colour. Fixed greens, independent of the menu accent, so the
    /// icons read as dietary labels and not as allergen badges.
    pub fn color(self) -> Rgb {
        match self {
            Diet::Vegetarian => Rgb(0x4C, 0x8C, 0x2B),
            Diet::Vegan => Rgb(0x1F, 0x6B, 0x3A),
        }
    }

    /// Name printed in the menu legend.
    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Diet::Vegetarian, Language::Es) => "Vegetariano",
            (Diet::Vegan, Language::Es) => "Vegano",
            (Diet::Vegetarian, Language::En) => "Vegetarian",
            (Diet::Vegan, Language::En) => "Vegan",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_and_labels() {
        for (i, d) in Diet::ALL.iter().enumerate() {
            assert_eq!(Diet::from_index(i), Some(*d));
            assert_eq!(d.index(), i);
            assert!(!d.label(Language::Es).is_empty() && !d.label(Language::En).is_empty());
        }
        assert_eq!(Diet::from_index(2), None);
        assert_eq!(Diet::Vegan.label(Language::Es), "Vegano");
    }

    #[test]
    fn icons_stay_inside_their_box() {
        for diet in Diet::ALL {
            assert!(!diet.icon().is_empty());
            for shape in diet.icon() {
                assert!(matches!(shape.path.first(), Some(PathCmd::MoveTo(..))));
                for cmd in shape.path {
                    cmd.map(|x, y| {
                        assert!((0.0..=ICON_BOX).contains(&x) && (0.0..=ICON_BOX).contains(&y));
                        (x, y)
                    });
                }
            }
        }
    }

    #[test]
    fn svg_path_data() {
        let d = svg_path(&[
            PathCmd::MoveTo(1.0, 2.0),
            PathCmd::LineTo(3.5, 4.0),
            PathCmd::Close,
        ]);
        assert_eq!(d, "M 1 2 L 3.5 4 Z");
    }
}
