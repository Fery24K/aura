//! The F10 settings: what they show, how they are drawn, and what lies under the pointer. What a
//! setting means and does is the owner's. AURA: the look of before 0.8.0 ([`crate::classic`]).

use crate::canvas::Picture;
use crate::classic::{Band, CELL, Panel, RULE, TITLE, Tone, cut, row, span, wrap};
use crate::geometry::{Point, Size};
use crate::theme::Theme;

const COLUMNS: usize = 76;
/// Options shown at once; the list scrolls past them.
pub const VISIBLE: usize = 14;
const LABEL_AT: usize = 2;
const VALUE_AT: usize = 34;
const WHEN_AT: usize = 60;
const TABS_AT: usize = 42;
const MARGIN: f32 = 20.0;
const LINE: f32 = 26.0;
/// The list's top: the border, the title, the page's line and a rule.
const LIST: f32 = 1.0 + TITLE + LINE + RULE;

/// The panel's size; it is always the same.
pub const SIZE: Size = Size::new(
    2.0 * MARGIN + COLUMNS as f32 * CELL,
    LIST + VISIBLE as f32 * LINE + RULE + 5.0 * LINE + RULE + LINE + MARGIN,
);

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SettingsView {
    pub tabs: Vec<String>,
    pub tab: usize,
    /// What the page has in it.
    pub note: String,
    pub rows: Vec<Setting>,
    /// The index in `rows` of the selected setting.
    pub selected: usize,
    /// The first row shown.
    pub top: usize,
    /// The selected setting: what it does, and when a change of it takes effect.
    pub about: String,
    pub effect: Tag,
    /// What just happened, or how the setting stands.
    pub status: Status,
    pub hints: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    pub label: String,
    pub value: String,
    pub control: Control,
    /// "now", "next start".
    pub when: Tag,
}

/// A short note; a warning is in the warning's colour.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tag {
    pub text: String,
    pub warn: bool,
}

impl Tag {
    pub fn new(text: impl Into<String>, warn: bool) -> Self {
        Self { text: text.into(), warn }
    }

    fn tone(&self) -> Tone {
        if self.warn { Tone::Later } else { Tone::Now }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// A value with others before and after it.
    Step,
    /// A key binding or a button.
    Press,
    /// Waiting for the key to bind.
    Listening,
    /// Shown, not changeable here.
    Fixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Status {
    pub text: String,
    /// Something went wrong.
    pub problem: bool,
}

/// What the pointer is on. Rows are indices in [`SettingsView::rows`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Tab(usize),
    /// A setting's row, beside its value.
    Row(usize),
    /// The left half of its value, and the right half.
    Previous(usize),
    Next(usize),
    /// A key binding or a button.
    Press(usize),
}

impl SettingsView {
    /// Each tab's column and its text.
    fn tabs(&self) -> impl Iterator<Item = (usize, String)> + '_ {
        let mut column = TABS_AT;
        self.tabs.iter().enumerate().map(move |(i, name)| {
            let text = if i == self.tab { format!("[{name}]") } else { format!(" {name} ") };
            let at = column;
            column += text.chars().count() + 1;
            (at, text)
        })
    }

    pub fn draw(&self, theme: &Theme, scale: f32, opacity: u32) -> Picture {
        let blank = || row(Band::Plain, Vec::new());
        let rule = || row(Band::Rule, Vec::new());
        let mut title = vec![span(1, "Settings", Tone::Heading)];
        title.extend(self.tabs().enumerate()
            .map(|(i, (at, text))| span(at, text, if i == self.tab { Tone::Value } else { Tone::Dim })));
        let count = format!("{}/{}", (self.selected + 1).min(self.rows.len()), self.rows.len());
        let mut rows = vec![
            row(Band::Title, title),
            row(Band::Plain, vec![
                span(1, cut(&self.note, WHEN_AT + 4), Tone::Dim),
                span(WHEN_AT + 6, count, Tone::Dim),
            ]),
            rule(),
        ];
        for i in self.top..self.top + VISIBLE {
            let Some(s) = self.rows.get(i) else {
                rows.push(blank());
                continue;
            };
            let selected = i == self.selected;
            let (value, tone) = match s.control {
                Control::Step if selected => (format!("< {} >", s.value), Tone::Value),
                Control::Listening => (s.value.clone(), Tone::Later),
                Control::Fixed => (s.value.clone(), Tone::Dim),
                _ => (s.value.clone(), Tone::Value),
            };
            let spans = vec![
                span(LABEL_AT, cut(&s.label, VALUE_AT - LABEL_AT - 1), if selected { Tone::Heading } else { Tone::Text }),
                span(VALUE_AT, cut(&value, WHEN_AT - VALUE_AT - 1), tone),
                span(WHEN_AT, cut(&s.when.text, COLUMNS - WHEN_AT), s.when.tone()),
            ];
            rows.push(row(if selected { Band::Selected } else { Band::Plain }, spans));
        }
        rows.push(rule());
        let mut lines = |text: &str, tone: Tone| {
            let mut lines = wrap(text, COLUMNS - 2, 2);
            lines.resize(2, String::new());
            rows.extend(lines.into_iter().map(|l| row(Band::Plain, vec![span(1, l, tone)])));
        };
        lines(&self.about, Tone::Text);
        lines(&self.effect.text, self.effect.tone());
        let tone = if self.status.problem { Tone::Later } else { Tone::Dim };
        rows.push(row(Band::Plain, vec![span(1, cut(&self.status.text, COLUMNS - 2), tone)]));
        rows.push(rule());
        rows.push(row(Band::Plain, vec![span(1, cut(&self.hints, COLUMNS - 2), Tone::Dim)]));
        Panel { columns: COLUMNS, rows, margin: MARGIN, line: LINE }.draw(theme, scale, opacity)
    }

    /// What is at `at`, in design units from the panel's top left corner.
    pub fn target(&self, at: Point) -> Option<Target> {
        let column = (at.x - MARGIN) / CELL;
        if !(0.0..COLUMNS as f32).contains(&column) || !(0.0..SIZE.height).contains(&at.y) {
            return None;
        }
        if at.y < 1.0 + TITLE {
            return self.tabs().position(|(x, text)| (x as f32..(x + text.chars().count()) as f32).contains(&column)).map(Target::Tab);
        }
        let line = ((at.y - LIST) / LINE).floor();
        if !(0.0..VISIBLE as f32).contains(&line) {
            return None;
        }
        let i = self.top + line as usize;
        let s = self.rows.get(i)?;
        // As wide as the value stands there, with its arrows.
        let width = cut(&s.value, WHEN_AT - VALUE_AT - 5).chars().count() + 4;
        let within = column - VALUE_AT as f32;
        Some(if !(0.0..width as f32).contains(&within) {
            Target::Row(i)
        } else {
            match s.control {
                Control::Step if within < width as f32 / 2.0 => Target::Previous(i),
                Control::Step => Target::Next(i),
                Control::Press => Target::Press(i),
                Control::Listening | Control::Fixed => Target::Row(i),
            }
        })
    }

    /// The first row shown at most.
    pub fn top_most(&self) -> usize {
        self.rows.len().saturating_sub(VISIBLE)
    }

    /// The first row shown, nearest to the present one, with which `row` shows.
    pub fn top_for(&self, row: usize) -> usize {
        self.top.min(row).max((row + 1).saturating_sub(VISIBLE)).min(self.top_most())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> SettingsView {
        let one = |n: usize| Setting {
            label: format!("Option {n}"),
            value: "default (60)".into(),
            control: [Control::Step, Control::Press, Control::Fixed][n % 3],
            when: Tag::new("now", false),
        };
        SettingsView {
            tabs: ["Picture", "Untested", "Controls"].map(String::from).into(),
            rows: (0..30).map(one).collect(),
            about: "What it does. ".repeat(30),
            effect: Tag::new("Takes effect at once.", false),
            ..Default::default()
        }
    }

    /// Middle of the cell at `column` of line `line` of the list.
    fn cell(column: usize, line: usize) -> Point {
        Point::new(MARGIN + (column as f32 + 0.5) * CELL, LIST + (line as f32 + 0.5) * LINE)
    }

    #[test]
    fn the_pointer_finds_what_is_drawn_there() {
        let mut v = page();
        v.top = 3;
        for (column, line, target) in [
            (LABEL_AT, 0, Target::Row(3)), (VALUE_AT, 0, Target::Previous(3)), (VALUE_AT + 15, 0, Target::Next(3)),
            (VALUE_AT + 17, 0, Target::Row(3)), (VALUE_AT, 1, Target::Press(4)), (VALUE_AT, 2, Target::Row(5)),
            (WHEN_AT, 13, Target::Row(16)),
        ] {
            assert_eq!(v.target(cell(column, line)), Some(target));
        }
        assert_eq!(v.target(cell(LABEL_AT, VISIBLE)), None);
        let tab = |column| v.target(Point::new(cell(column, 0).x, 10.0));
        assert_eq!([TABS_AT, TABS_AT + 10, TABS_AT + 21].map(tab), [0, 1, 2].map(|i| Some(Target::Tab(i))));
        assert_eq!((tab(1), v.target(Point::new(-1.0, 100.0)), v.target(Point::new(100.0, f32::NAN))), (None, None, None));
        v.rows.truncate(4);
        assert_eq!(v.target(cell(LABEL_AT, 1)), None);
    }

    #[test]
    fn every_row_can_be_brought_into_view_and_the_panel_keeps_its_size() {
        let mut v = page();
        assert_eq!(v.top_most(), 16);
        for i in (0..30).chain((0..30).rev()) {
            v.top = v.top_for(i);
            v.selected = i;
            assert!((v.top..v.top + VISIBLE).contains(&i) && v.top <= 16);
        }
        for v in [page(), SettingsView::default()] {
            let p = v.draw(&Theme::EMBER, 1.0, 100);
            assert_eq!((p.width as f32, p.height as f32), (SIZE.width, SIZE.height));
        }
        assert_eq!(cut(&"x".repeat(99), COLUMNS).len(), COLUMNS);
    }

    #[test]
    fn a_warning_is_in_its_colour_and_only_then() {
        let t = Theme::EMBER;
        for warn in [false, true] {
            let mut v = page();
            v.rows[2].when = Tag::new("next start", warn);
            assert_eq!(v.draw(&t, 1.0, 100).pixels.contains(&t.warn.0), warn);
        }
    }
}
