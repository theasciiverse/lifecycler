//! The picture as block characters: every cell shows two by two blocks of it in
//! two colors, twice as fine across as upstream's half blocks. Taken from the
//! Asciiverse edition of 130R and changed to draw into a ratatui buffer.

use std::sync::OnceLock;

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

/// Blocks per cell, across and down.
const SPLIT: usize = 2;
/// A cell changes only when the new picture fits it better than what it shows
/// by more than this: the squared color error summed over the four blocks.
/// Differences below it cannot be seen and would only cost bandwidth.
const KEEP_ERROR: i32 = 150;

const GLYPHS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

type Rgb = [i32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    TrueColor,
    Ansi256,
}

impl ColorMode {
    /// 24-bit color where the terminal says it has it, else 256 colors.
    pub fn detect(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let get = |name| lookup(name).unwrap_or_default().to_ascii_lowercase();
        let (colorterm, term, program) = (get("COLORTERM"), get("TERM"), get("TERM_PROGRAM"));
        let full = colorterm.contains("truecolor")
            || colorterm.contains("24bit")
            || term.contains("direct")
            || ["kitty", "ghostty", "alacritty", "foot", "wezterm"]
                .iter()
                .any(|name| term.contains(name) || program.contains(name))
            // every Windows console since 2017 has it, but none says so
            || (cfg!(windows) && colorterm.is_empty() && term.is_empty());
        if full {
            Self::TrueColor
        } else {
            Self::Ansi256
        }
    }

    fn color(self, rgb: Rgb) -> Color {
        match self {
            Self::TrueColor => Color::Rgb(rgb[0] as u8, rgb[1] as u8, rgb[2] as u8),
            Self::Ansi256 => Color::Indexed(nearest(rgb)),
        }
    }
}

/// What one terminal cell shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cell {
    /// Bit `i` set: block `i` (left to right, top to bottom) has color `fg`.
    mask: u8,
    fg: Rgb,
    bg: Rgb,
}

/// Draws pictures into the terminal's cells and remembers what they show.
pub struct CellPainter {
    pub color: ColorMode,
    shown: Vec<Option<Cell>>,
    area: Rect,
    blocks: Vec<Rgb>,
}

impl CellPainter {
    pub fn new(color: ColorMode) -> Self {
        Self {
            color,
            shown: Vec::new(),
            area: Rect::ZERO,
            blocks: Vec::new(),
        }
    }

    /// Takes in one RGBA picture of any size and returns how many cells change.
    pub fn update(&mut self, pixels: &[u8], dims: (u32, u32), area: Rect) -> usize {
        let (cols, rows) = (area.width as usize, area.height as usize);
        if self.area != area {
            self.shown.clear();
            self.shown.resize(cols * rows, None);
            self.area = area;
        }
        if dims.0 == 0 || dims.1 == 0 || pixels.len() < (dims.0 * dims.1 * 4) as usize {
            return 0;
        }
        self.average(pixels, dims, cols * SPLIT, rows * SPLIT);
        if self.color == ColorMode::Ansi256 {
            self.blocks.iter_mut().for_each(strengthen);
        }
        let mut changed = 0;
        for row in 0..rows {
            for col in 0..cols {
                let quad = self.quad(col, row, cols * SPLIT);
                let (mut cell, mut error) = best_cell(&quad);
                if self.color == ColorMode::Ansi256 {
                    cell.fg = palette_rgb(nearest(cell.fg));
                    cell.bg = palette_rgb(nearest(cell.bg));
                    error = cell_error(&cell, &quad);
                }
                let slot = &mut self.shown[row * cols + col];
                if slot.is_none_or(|old| cell_error(&old, &quad) > error + KEEP_ERROR) {
                    *slot = Some(cell);
                    changed += 1;
                }
            }
        }
        changed
    }

    /// True before the first picture.
    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    /// Draws what the cells show.
    pub fn render(&self, buffer: &mut Buffer) {
        let area = self.area.intersection(buffer.area);
        for row in 0..area.height {
            for col in 0..area.width {
                let index = row as usize * self.area.width as usize + col as usize;
                let (Some(cell), Some(target)) = (
                    self.shown[index],
                    buffer.cell_mut((area.x + col, area.y + row)),
                ) else {
                    continue;
                };
                target.set_char(GLYPHS[usize::from(cell.mask)]);
                target.set_bg(self.color.color(cell.bg));
                if cell.mask != 0 {
                    target.set_fg(self.color.color(cell.fg));
                }
            }
        }
    }

    /// Averages the picture into `wide` by `high` blocks.
    fn average(&mut self, pixels: &[u8], dims: (u32, u32), wide: usize, high: usize) {
        let (width, height) = (dims.0 as usize, dims.1 as usize);
        self.blocks.clear();
        self.blocks.reserve(wide * high);
        for y in 0..high {
            let top = y * height / high;
            let bottom = ((y + 1) * height / high).max(top + 1);
            for x in 0..wide {
                let left = x * width / wide;
                let right = ((x + 1) * width / wide).max(left + 1);
                let mut sum = [0i32; 3];
                for line in top..bottom {
                    let start = (line * width + left) * 4;
                    let end = (line * width + right) * 4;
                    for pixel in pixels[start..end].as_chunks::<4>().0 {
                        for (total, value) in sum.iter_mut().zip(pixel) {
                            *total += i32::from(*value);
                        }
                    }
                }
                let count = ((bottom - top) * (right - left)) as i32;
                self.blocks.push(sum.map(|total| total / count));
            }
        }
    }

    fn quad(&self, col: usize, row: usize, wide: usize) -> [Rgb; 4] {
        let top = row * SPLIT * wide + col * SPLIT;
        let bottom = top + wide;
        [
            self.blocks[top],
            self.blocks[top + 1],
            self.blocks[bottom],
            self.blocks[bottom + 1],
        ]
    }
}

/// Stronger colors for the 256-color palette, whose soft and dark colors are
/// all gray: without this most fish could not be told from the water.
fn strengthen(rgb: &mut Rgb) {
    let gray = (30 * rgb[0] + 59 * rgb[1] + 11 * rgb[2]) / 100;
    *rgb = rgb.map(|value| (gray + (value - gray) * 9 / 5).clamp(0, 255));
}

fn distance(a: Rgb, b: Rgb) -> i32 {
    let mut sum = 0;
    for (left, right) in a.into_iter().zip(b) {
        sum += (left - right) * (left - right);
    }
    sum
}

fn cell_error(cell: &Cell, quad: &[Rgb; 4]) -> i32 {
    let mut error = 0;
    for (index, block) in quad.iter().enumerate() {
        let on = (cell.mask >> index) & 1 == 1;
        error += distance(*block, if on { cell.fg } else { cell.bg });
    }
    error
}

/// The mean of the blocks whose mask bit equals `on`.
fn mean(quad: &[Rgb; 4], mask: u8, on: bool) -> Rgb {
    let mut sum = [0i32; 3];
    let mut count = 0;
    for (index, block) in quad.iter().enumerate() {
        if ((mask >> index) & 1 == 1) == on {
            for (total, value) in sum.iter_mut().zip(block) {
                *total += value;
            }
            count += 1;
        }
    }
    if count == 0 {
        return sum;
    }
    // Steps of four are invisible and make runs of equal colors longer.
    sum.map(|total| (total / count) & !3)
}

/// The two colors and the shape that come closest to `quad`, with the error
/// that remains. Half of the shapes suffice: the others swap the colors.
fn best_cell(quad: &[Rgb; 4]) -> (Cell, i32) {
    let mut best: Option<(Cell, i32)> = None;
    for mask in 0..8u8 {
        let cell = Cell {
            mask,
            fg: mean(quad, mask, true),
            bg: mean(quad, mask, false),
        };
        let error = cell_error(&cell, quad);
        if best.is_none_or(|(_, least)| error < least) {
            best = Some((cell, error));
        }
    }
    best.expect("eight shapes were tried")
}

/// Levels of the six steps per channel in the 256-color cube.
const CUBE_LEVELS: [i32; 6] = [0, 95, 135, 175, 215, 255];
/// First cube color and first gray of the 256-color palette; the sixteen
/// colors below them look different in every terminal.
const CUBE_START: usize = 16;
const GRAY_START: usize = 232;

/// RGB value of palette entry `index` (16 to 255).
fn palette_rgb(index: u8) -> Rgb {
    let index = usize::from(index);
    if index >= GRAY_START {
        return [8 + 10 * (index - GRAY_START) as i32; 3];
    }
    let cube = index.saturating_sub(CUBE_START);
    [
        CUBE_LEVELS[cube / 36],
        CUBE_LEVELS[cube / 6 % 6],
        CUBE_LEVELS[cube % 6],
    ]
}

/// Nearest entry of the 256-color palette, from a table built on first use.
fn nearest(rgb: Rgb) -> u8 {
    const STEPS: usize = 64;
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut table = Vec::with_capacity(STEPS * STEPS * STEPS);
        for r in 0..STEPS {
            for g in 0..STEPS {
                for b in 0..STEPS {
                    table.push(nearest_uncached(
                        [r, g, b].map(|step| (step * 4 + 2) as i32),
                    ));
                }
            }
        }
        table
    });
    let [r, g, b] = rgb.map(|value| (value.clamp(0, 255) / 4) as usize);
    table[(r * STEPS + g) * STEPS + b]
}

fn nearest_uncached(rgb: Rgb) -> u8 {
    let mut best = CUBE_START as u8;
    for index in CUBE_START as u8..=u8::MAX {
        if perceived_distance(rgb, palette_rgb(index)) < perceived_distance(rgb, palette_rgb(best))
        {
            best = index;
        }
    }
    best
}

/// Colour distance that counts brightness and hue apart. With the palette's
/// coarse steps the plain distance turns blue skies purple.
fn perceived_distance(a: Rgb, b: Rgb) -> i32 {
    let brightness = |rgb: Rgb| (30 * rgb[0] + 59 * rgb[1] + 11 * rgb[2]) / 100;
    let (left, right) = (brightness(a), brightness(b));
    (left - right) * (left - right)
        + distance(a.map(|value| value - left), b.map(|value| value - right))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(0, 0, 10, 4);

    fn plain(rgb: [u8; 3]) -> (Vec<u8>, (u32, u32)) {
        ([rgb[0], rgb[1], rgb[2], 255].repeat(20 * 16), (20, 16))
    }

    #[test]
    fn a_cell_changes_only_with_its_part_of_the_picture() {
        let mut painter = CellPainter::new(ColorMode::TrueColor);
        let (mut pixels, dims) = plain([40, 80, 120]);
        assert_eq!(painter.update(&pixels, dims, AREA), 40);
        assert_eq!(painter.update(&pixels, dims, AREA), 0);
        for y in 0..2 {
            pixels[y * 80..y * 80 + 3].fill(255);
        }
        assert_eq!(painter.update(&pixels, dims, AREA), 1);
        let mut buffer = Buffer::empty(AREA);
        painter.render(&mut buffer);
        assert_eq!(buffer[(0, 0)].symbol(), "▘");
        assert_eq!(buffer[(1, 0)].bg, Color::Rgb(40, 80, 120));
    }

    #[test]
    fn a_new_size_is_drawn_whole_and_an_empty_picture_is_none() {
        let mut painter = CellPainter::new(ColorMode::TrueColor);
        let (pixels, dims) = plain([10, 20, 30]);
        painter.update(&pixels, dims, AREA);
        assert_eq!(painter.update(&pixels, dims, Rect::new(0, 0, 30, 9)), 270);
        assert_eq!(painter.update(&[], (0, 0), AREA), 0);
        painter.render(&mut Buffer::empty(Rect::new(0, 0, 3, 2)));
    }

    #[test]
    fn a_slow_drift_never_leaves_a_cell_far_from_the_picture() {
        let mut painter = CellPainter::new(ColorMode::TrueColor);
        for level in 0..=200u8 {
            let (pixels, dims) = plain([level; 3]);
            painter.update(&pixels, dims, AREA);
            let shown = painter.shown[0].unwrap().bg[0];
            assert!((shown - i32::from(level)).abs() <= 8, "{shown} for {level}");
        }
    }

    #[test]
    fn with_256_colors_only_the_palette_is_used() {
        let mut painter = CellPainter::new(ColorMode::Ansi256);
        let (pixels, dims) = plain([250, 0, 0]);
        painter.update(&pixels, dims, AREA);
        let mut buffer = Buffer::empty(AREA);
        painter.render(&mut buffer);
        assert_eq!(buffer[(5, 2)].bg, Color::Indexed(196));
        assert_eq!(nearest([128, 128, 128]), 244);
    }

    #[test]
    fn the_terminal_says_how_many_colors_it_has() {
        let mode = |name: &'static str, value: &'static str| {
            ColorMode::detect(move |asked| {
                (asked == name || asked == "TERM").then(|| {
                    if asked == name {
                        value.to_string()
                    } else {
                        "xterm-256color".to_string()
                    }
                })
            })
        };
        assert_eq!(mode("COLORTERM", "truecolor"), ColorMode::TrueColor);
        assert_eq!(mode("TERM", "xterm-kitty"), ColorMode::TrueColor);
        assert_eq!(mode("TERM", "xterm-256color"), ColorMode::Ansi256);
    }
}
