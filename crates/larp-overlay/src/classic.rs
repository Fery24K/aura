//! AURA: the panels' look of before 0.8.0: rows of text in our own bitmap font on a grid, square
//! corners, the accent in a line along the top.

mod font;

use crate::{Canvas, Picture, Point, Rect, Rgb, Size, Theme};

/// The colour of a span of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Tone {
    Heading,
    Text,
    Dim,
    /// A value as it stands.
    Value,
    /// "Takes effect at once".
    Now,
    /// "Takes effect at the next start", and what is out of its range.
    Later,
    Rgb(Rgb),
}

impl Tone {
    fn of(self, t: &Theme) -> Rgb {
        match self {
            Self::Heading => t.fg,
            Self::Text => t.fg.mix(t.muted, 0.12),
            Self::Dim => t.muted,
            Self::Value => t.accent,
            Self::Now => t.ok,
            Self::Later => t.warn,
            Self::Rgb(c) => c,
        }
    }
}

/// What a row is, which sets its height and its background.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Band {
    Plain,
    /// The panel's title row.
    Title,
    /// The row the cursor is on.
    Selected,
    /// A thin row with a line across.
    Rule,
    /// A bar graph across the row, oldest bar first, the newest against the right margin: each
    /// bar's height (a part of the row's) and colour.
    Bars(Vec<(f32, Tone)>),
    /// Two lines high, its first span at twice the size (a character takes two columns), the others on
    /// its baseline.
    Head,
    /// A thin bar across the row, `thick` high: a dim track, the parts laid on it from the left (parts
    /// of the track's length), and a light mark.
    Meter { parts: Vec<(f32, Tone)>, mark: Option<f32>, thick: f32 },
}

/// Text at a column of the grid.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Span {
    pub column: usize,
    pub text: String,
    pub tone: Tone,
}

pub(crate) fn span(column: usize, text: impl Into<String>, tone: Tone) -> Span {
    Span { column, text: text.into(), tone }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub band: Band,
    pub spans: Vec<Span>,
}

pub(crate) fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

/// Rows of spans on a grid `columns` characters wide (what is past the edge is cut).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Panel {
    pub columns: usize,
    pub rows: Vec<Row>,
    /// Around the rows, and between the panel's sides and its text.
    pub margin: f32,
    /// A plain row's height.
    pub line: f32,
}

/// A cell of the grid: the smoothed glyph (10 x 18) and a pixel of space on either side.
pub(crate) const CELL: f32 = 12.0;
const GLYPH: f32 = 18.0;
pub(crate) const TITLE: f32 = 34.0;
pub(crate) const RULE: f32 = 12.0;

impl Panel {
    /// The notices' and F9's: closer set than the menu's.
    pub fn small(columns: usize, rows: Vec<Row>) -> Self {
        Self { columns, rows, margin: 12.0, line: 22.0 }
    }

    fn height(&self, band: &Band) -> f32 {
        match band {
            Band::Title => TITLE,
            Band::Rule => RULE,
            Band::Bars(_) | Band::Head => 2.0 * self.line,
            Band::Meter { thick, .. } => thick + 3.0,
            Band::Plain | Band::Selected => self.line,
        }
    }

    /// Where the first row starts: a title row against the border, any other a margin below it.
    fn top(&self) -> f32 {
        if self.rows.first().is_some_and(|r| r.band == Band::Title) { 1.0 } else { self.margin }
    }

    pub fn size(&self) -> Size {
        let rows: f32 = self.rows.iter().map(|r| self.height(&r.band)).sum();
        Size::new(2.0 * self.margin + self.columns as f32 * CELL, self.top() + self.margin + rows)
    }

    pub fn draw(&self, t: &Theme, scale: f32, opacity: u32) -> Picture {
        let Size { width, height } = self.size();
        let mut c = Canvas::panel(Size::new(width, height), scale, t.bg, opacity);
        let one = 1.0 / c.scale();
        // Edges on whole pixels, a line never under one.
        let rect = |c: &Canvas, x0: f32, y0: f32, x1: f32, y1: f32| {
            let (x, y) = (c.snap(x0).min(c.snap(width) - one), c.snap(y0).min(c.snap(height) - one));
            Rect::new(x, y, (c.snap(x1) - x).max(one), (c.snap(y1) - y).max(one))
        };
        let (left, right) = (self.margin, width - self.margin);
        let mut y = self.top();
        for row in &self.rows {
            let bottom = y + self.height(&row.band);
            match &row.band {
                Band::Title => {
                    let r = rect(&c, 1.0, y, width - 1.0, bottom);
                    c.surface(r, t.panel);
                    let r = rect(&c, 1.0, bottom - 1.0, width - 1.0, bottom);
                    c.fill(r, t.line);
                }
                Band::Selected => {
                    let r = rect(&c, left / 2.0, y, width - left / 2.0, bottom);
                    c.surface(r, t.surface.mix(t.accent, 0.2));
                    let r = rect(&c, left / 2.0, y, left / 2.0 + 3.0, bottom);
                    c.fill(r, t.accent);
                }
                Band::Rule => {
                    let r = rect(&c, left, y + RULE / 2.0, right, y + RULE / 2.0 + 1.0);
                    c.fill(r, t.line);
                }
                Band::Bars(bars) => {
                    // A baseline, and the bars on it in slots of three (two of bar, one of gap).
                    let base = bottom - 1.0;
                    let r = rect(&c, left, base, right, bottom);
                    c.fill(r, t.line);
                    let shown = bars.len().min(((right - left) / 3.0) as usize);
                    let mut x = right - shown as f32 * 3.0;
                    for &(tall, tone) in &bars[bars.len() - shown..] {
                        let r = rect(&c, x, base - (tall * (bottom - y - 2.0)).max(1.0), x + 2.0, base);
                        c.fill(r, tone.of(t));
                        x += 3.0;
                    }
                }
                Band::Meter { parts, mark, thick } => {
                    let r = rect(&c, left, y + 1.0, right, y + 1.0 + thick);
                    c.fill(r, t.surface);
                    let along = |at: f32| left + at.clamp(0.0, 1.0) * (right - left);
                    let mut at = 0.0;
                    for &(part, colour) in parts {
                        let r = rect(&c, along(at), y + 1.0, along(at + part), y + 1.0 + thick);
                        // (Less than half a pixel is none.)
                        if c.snap(along(at + part)) > c.snap(along(at)) {
                            c.fill(r, colour.of(t));
                        }
                        at += part;
                    }
                    if let Some(mark) = mark {
                        let x = along(*mark).min(right - 1.0);
                        let r = rect(&c, x, y, x + 1.0, bottom);
                        c.fill(r, t.fg);
                    }
                }
                Band::Plain | Band::Head => {}
            }
            // In the middle of the row. In a head row the first span is twice the size and the others stand
            // on its baseline (a glyph's is 14 of its 18 rows down).
            let head = row.band == Band::Head;
            let first = y + (bottom - y - GLYPH * if head { 2.0 } else { 1.0 }) / 2.0;
            for (n, span) in row.spans.iter().enumerate() {
                let (big, top) = match (head, n) {
                    (true, 0) => (2, first),
                    (true, _) => (1, first + 14.0),
                    (false, _) => (1, first),
                };
                for (i, ch) in plain(&span.text).chars().enumerate() {
                    let column = span.column + i * big;
                    if column + big > self.columns {
                        break;
                    }
                    let at = Point::new(left + column as f32 * CELL + big as f32, top);
                    glyph(&mut c, ch, at, big as f32, span.tone.of(t));
                }
            }
            y = bottom;
        }
        for r in [
            rect(&c, 0.0, 0.0, width, 1.0), rect(&c, 0.0, height - 1.0, width, height),
            rect(&c, 0.0, 0.0, 1.0, height), rect(&c, width - 1.0, 0.0, width, height),
        ] {
            c.fill(r, t.line_strong);
        }
        let r = rect(&c, 1.0, 1.0, width - 1.0, 3.0);
        c.fill(r, t.accent);
        c.finish()
    }
}

/// `text` with what the font does not have written with what it has.
fn plain(text: &str) -> String {
    text.replace('×', "x").replace('°', " deg").replace('…', "...").replace('’', "'")
}

/// A glyph's pixels are laid over the picture by how much of each of the picture's they cover, so
/// text keeps its shape at a scale that is not whole.
fn glyph(c: &mut Canvas, ch: char, at: Point, big: f32, colour: Rgb) {
    if ch == ' ' {
        return;
    }
    let bits = font::glyph(ch);
    let (wide, tall) = (bits[0].len(), bits.len());
    let k = c.scale() * big;
    let start = |v: f32| (v * c.scale()).round() as i32;
    let (x0, y0) = (start(at.x), start(at.y));
    for py in 0..(tall as f32 * k).ceil() as i32 {
        let (v0, v1) = (py as f32 / k, (py + 1) as f32 / k);
        for px in 0..(wide as f32 * k).ceil() as i32 {
            let (u0, u1) = (px as f32 / k, (px + 1) as f32 / k);
            let mut cover = 0.0;
            for gy in v0 as usize..tall.min(v1.ceil() as usize) {
                let part = v1.min(gy as f32 + 1.0) - v0.max(gy as f32);
                for gx in u0 as usize..wide.min(u1.ceil() as usize) {
                    if bits[gy][gx] {
                        cover += part * (u1.min(gx as f32 + 1.0) - u0.max(gx as f32));
                    }
                }
            }
            c.blend(x0 + px, y0 + py, colour, (cover * k * k).clamp(0.0, 1.0));
        }
    }
}

/// `text` in lines of at most `width` characters, at words, `most` of them.
pub(crate) fn wrap(text: &str, width: usize, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in plain(text).split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    if lines.len() > most {
        lines.truncate(most);
        if let Some(last) = lines.last_mut() {
            *last = cut(&format!("{last}..."), width);
        }
    }
    lines
}

/// `text` in `width` characters, with dots where it goes on.
pub(crate) fn cut(text: &str, width: usize) -> String {
    let text = plain(text);
    if text.chars().count() <= width {
        return text;
    }
    let start: String = text.trim_end_matches('.').chars().take(width.saturating_sub(3)).collect();
    format!("{}...", start.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_is_its_size_at_any_scale_and_text_stays_inside() {
        let long = "word ".repeat(40);
        let rows = vec![
            row(Band::Title, vec![span(0, "Settings", Tone::Heading)]),
            row(Band::Head, vec![span(0, "60", Tone::Heading), span(5, "fps", Tone::Dim)]),
            row(Band::Bars(vec![(1.0, Tone::Value); 500]), vec![]),
            row(Band::Meter { parts: vec![(0.5, Tone::Later), (2.0, Tone::Now)], mark: Some(1.0), thick: 4.0 }, vec![]),
            row(Band::Selected, vec![span(0, long.as_str(), Tone::Value)]),
            row(Band::Rule, vec![]),
        ];
        let panel = Panel::small(10, rows);
        let size = panel.size();
        assert_eq!(size, Size::new(24.0 + 120.0, 1.0 + 34.0 + 44.0 + 44.0 + 7.0 + 22.0 + 12.0 + 12.0));
        for scale in [0.5, 0.75, 1.0, 1.333, 2.0] {
            let p = panel.draw(&Theme::EMBER, scale, 100);
            assert_eq!((p.width, p.height), ((size.width * scale).round() as u32, (size.height * scale).round() as u32));
            assert!(p.alpha.iter().all(|&a| a == 255));
            // The border is whole on every side.
            let at = |x: u32, y: u32| p.pixels[(y * p.width + x) as usize];
            for (x, y) in [(0, p.height / 2), (p.width - 1, p.height / 2), (p.width / 2, p.height - 1)] {
                assert_eq!(at(x, y), Theme::EMBER.line_strong.0, "{scale}");
            }
        }
        // See-through: the ground lets the game show, the text does not.
        let p = panel.draw(&Theme::EMBER, 1.0, 40);
        assert!(p.alpha.contains(&102));
        assert!(p.pixels.iter().zip(&p.alpha).any(|(&c, &a)| a == 255 && c == Theme::EMBER.accent.0));
    }

    #[test]
    fn lines_are_cut_at_words_and_end_in_dots() {
        assert_eq!(wrap("one two three", 7, 9), ["one two", "three"]);
        assert_eq!(wrap("one two three four", 7, 1), ["one..."]);
        assert_eq!(cut("1920×1080", 9), "1920x1080");
        assert_eq!(cut("a long line", 8), "a lon...");
        assert_eq!(cut("two words", 7), "two...");
        assert!(wrap("", 7, 3).is_empty());
    }
}
