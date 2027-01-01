//! Logo renderer.
//!
//! A logo is a map of pixels, two per terminal column and two per row, so each
//! cell shows a 2x2 block of them with one of the quadrant characters. A cell
//! has only two colours (text and background), which is enough for clean edges.

pub use crate::art_data::*;

/// One colour of a logo: a gradient from the top left to the bottom right.
pub struct Ink {
    pub key:  u8,
    pub from: u32,
    pub to:   u32,
    /// Left empty when printing without colour, so that inner shapes stay visible
    pub hole: bool,
}

pub struct Logo {
    pub inks:   &'static [Ink],
    /// Rows of ink keys; a space is transparent
    pub pixels: &'static [&'static str],
}

/// Quadrant characters by bit mask: 1 = top left, 2 = top right,
/// 4 = bottom left, 8 = bottom right.
const QUADRANTS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

const EMPTY: u8 = b' ';

impl Logo {
    /// Width in terminal columns.
    pub fn width(&self) -> usize {
        self.pixels.first().map_or(0, |row| row.len().div_ceil(2))
    }

    /// Height in terminal rows.
    pub fn height(&self) -> usize {
        self.pixels.len().div_ceil(2)
    }

    /// The colour for text next to the logo.
    pub(crate) fn main_color(&self) -> crate::display::C {
        let (r, g, b) = self.main_rgb();
        crate::display::C::Logo(r, g, b)
    }

    pub(crate) fn main_rgb(&self) -> (u8, u8, u8) {
        let rgb = self.inks.first().map_or(0xFFFFFF, |ink| ink.from);
        ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }

    /// Render to one string per terminal row, each `width()` columns wide.
    pub fn render(&self, use_color: bool) -> Vec<String> {
        (0..self.height())
            .map(|row| {
                let cells = (0..self.width()).map(|col| (col, self.cell(col, row)));
                if use_color {
                    self.color_row(row, cells)
                } else {
                    cells.map(|(_, cell)| self.mono_cell(cell)).collect()
                }
            })
            .collect()
    }

    /// The four pixels of a cell, in the bit order of `QUADRANTS`.
    fn cell(&self, col: usize, row: usize) -> [u8; 4] {
        let at = |x: usize, y: usize| {
            self.pixels.get(y).and_then(|r| r.as_bytes().get(x)).copied().unwrap_or(EMPTY)
        };
        let (x, y) = (col * 2, row * 2);
        [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)]
    }

    fn ink(&self, key: u8) -> Option<&Ink> {
        self.inks.iter().find(|ink| ink.key == key)
    }

    fn mono_cell(&self, cell: [u8; 4]) -> char {
        glyph(cell, |px| self.ink(px).is_some_and(|ink| !ink.hole))
    }

    fn color_row(&self, row: usize, cells: impl Iterator<Item = (usize, [u8; 4])>) -> String {
        let mut out = String::new();
        // Only write a colour when it changes
        let mut active: (Option<u32>, Option<u32>) = (None, None);

        for (col, cell) in cells {
            let (main, second) = two_most_used(cell);
            let (ch, style) = if main == EMPTY {
                (' ', (None, None))
            } else {
                let fg = self.shade(main, col, row);
                if cell.contains(&EMPTY) {
                    // A cell on the outline: whatever is drawn gets the main colour
                    (glyph(cell, |px| px != EMPTY), (fg, None))
                } else {
                    let bg = second.and_then(|key| self.shade(key, col, row));
                    (glyph(cell, |px| Some(px) != second), (fg, bg))
                }
            };
            if style != active {
                out.push_str("\x1b[0m");
                if let Some(c) = style.0 { out.push_str(&sgr(38, c)); }
                if let Some(c) = style.1 { out.push_str(&sgr(48, c)); }
                active = style;
            }
            out.push(ch);
        }
        if active != (None, None) {
            out.push_str("\x1b[0m");
        }
        out
    }

    /// Colour of an ink at a cell, along the diagonal gradient.
    fn shade(&self, key: u8, col: usize, row: usize) -> Option<u32> {
        let ink = self.ink(key)?;
        let across = col as f32 / self.width() as f32;
        let down   = row as f32 / self.height() as f32;
        let t      = (across * 0.35 + down * 0.65).clamp(0.0, 1.0);
        let mix = |shift: u32| {
            let a = (ink.from >> shift & 0xFF) as f32;
            let b = (ink.to   >> shift & 0xFF) as f32;
            ((a + (b - a) * t).round() as u32) << shift
        };
        Some(mix(16) | mix(8) | mix(0))
    }
}

fn glyph(cell: [u8; 4], filled: impl Fn(u8) -> bool) -> char {
    let mask = (0..4).filter(|&i| filled(cell[i])).fold(0, |m, i| m | 1 << i);
    QUADRANTS[mask]
}

/// The two inks that cover most of a cell. Transparent pixels do not count;
/// a fully transparent cell gives `EMPTY`.
fn two_most_used(cell: [u8; 4]) -> (u8, Option<u8>) {
    let mut counts: Vec<(u8, usize)> = Vec::with_capacity(4);
    for px in cell.into_iter().filter(|&px| px != EMPTY) {
        match counts.iter_mut().find(|(key, _)| *key == px) {
            Some((_, n)) => *n += 1,
            None         => counts.push((px, 1)),
        }
    }
    counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    (counts.first().map_or(EMPTY, |c| c.0), counts.get(1).map(|c| c.0))
}

fn sgr(layer: u8, rgb: u32) -> String {
    format!("\x1b[{layer};2;{};{};{}m", rgb >> 16 & 0xFF, rgb >> 8 & 0xFF, rgb & 0xFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [&Logo; 24] = [
        &LOGO_DEFAULT, &LOGO_K8S, &LOGO_TERRAFORM, &LOGO_ANSIBLE,
        &LOGO_GITHUB_ACTIONS, &LOGO_DOCKER, &LOGO_GITOPS, &LOGO_GIT,
        &LOGO_LINUX, &LOGO_ARCH, &LOGO_DEBIAN, &LOGO_UBUNTU, &LOGO_FEDORA,
        &LOGO_NIXOS, &LOGO_ALPINE, &LOGO_MANJARO, &LOGO_MACOS,
        &LOGO_RUST, &LOGO_PYTHON, &LOGO_GO, &LOGO_JAVASCRIPT, &LOGO_TYPESCRIPT, &LOGO_C, &LOGO_PC,
    ];

    #[test]
    fn every_logo_has_the_same_size_and_known_inks() {
        for logo in ALL {
            assert_eq!((logo.width(), logo.height()), (36, 18));
            for row in logo.pixels {
                assert_eq!(row.len(), 72);
                assert!(row.bytes().all(|px| px == EMPTY || logo.ink(px).is_some()));
            }
        }
    }

    #[test]
    fn plain_logos_have_no_escape_codes_and_are_not_blank() {
        for logo in ALL {
            let rows = logo.render(false);
            assert!(rows.iter().all(|r| r.chars().count() == 36 && !r.contains('\x1b')));
            assert!(rows.iter().any(|r| r.contains('█')));
        }
    }

    #[test]
    fn colour_rows_end_with_a_reset() {
        for row in LOGO_K8S.render(true).iter().filter(|r| r.contains('\x1b')) {
            assert!(row.trim_end().ends_with("\x1b[0m"));
        }
    }

    #[test]
    fn a_cell_uses_its_two_main_inks() {
        assert_eq!(two_most_used(*b"    "), (EMPTY, None));
        assert_eq!(two_most_used(*b"aab "), (b'a', Some(b'b')));
        assert_eq!(glyph(*b"a  a", |px| px != EMPTY), '▚');
    }
}
