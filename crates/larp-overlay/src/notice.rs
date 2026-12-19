//! What shows at the top of the picture: a warning, the limiter bar and the shaders' progress. AURA: the
//! look of before 0.8.0 ([`crate::classic`]).

use crate::canvas::Picture;
use crate::classic::{Band, CELL, Panel, Tone, cut, row, span, wrap};
use crate::geometry::Size;
use crate::theme::Theme;
use crate::{KeyHint, Limiter, count};

#[derive(Debug, Clone, PartialEq)]
pub enum Notice {
    /// Something hurts the frame rate, and what helps.
    Warning { headline: String, detail: String, keys: Vec<KeyHint> },
    /// What limits the frame rate, on one line.
    Limiter(Limiter),
    /// Work before or during play, with a bar while its length is known.
    Progress { headline: String, detail: Option<String>, done: Option<(u64, u64)>, warning: Option<String> },
}

impl Notice {
    /// The size with room for a panel at most `most` wide.
    pub fn size(&self, most: f32) -> Size {
        self.panel(most).size()
    }

    pub fn draw(&self, theme: &Theme, scale: f32, most: f32, opacity: u32) -> Picture {
        self.panel(most).draw(theme, scale, opacity)
    }

    fn panel(&self, most: f32) -> Panel {
        let room = (((most - 24.0) / CELL) as usize).max(8);
        let text = |line: String, tone| row(Band::Plain, vec![span(0, line, tone)]);
        match self {
            Self::Warning { headline, detail, keys } => {
                let keys = keys.iter().map(|k| format!("{} {}", k.keys.join("+"), k.action)).collect::<Vec<_>>().join("   ");
                let columns = headline.chars().count().max(keys.chars().count()).max(56).min(room);
                let mut rows = vec![text(cut(headline, columns), Tone::Later)];
                rows.extend(wrap(detail, columns, 3).into_iter().map(|l| text(l, Tone::Text)));
                if !keys.is_empty() {
                    rows.push(text(cut(&keys, columns), Tone::Dim));
                }
                Panel::small(columns, rows)
            }
            Self::Limiter(limit) => {
                let mut line = limit.headline.clone();
                for part in [&limit.figure, &limit.tip].into_iter().flatten().filter(|s| !s.is_empty()) {
                    line.push_str("  ");
                    line.push_str(part);
                }
                let line = cut(&line, room);
                Panel::small(line.chars().count(), vec![text(line, if limit.urgent { Tone::Later } else { Tone::Text })])
            }
            Self::Progress { headline, detail, done, warning } => {
                let columns = 44.min(room);
                let done = done.filter(|&(_, total)| total > 0).map(|(ready, total)| (ready.min(total), total));
                let figure = done.map_or_else(String::new, |(ready, total)| format!("{} / {}", count(ready), count(total)));
                // The counts first: a long headline is cut, they are not.
                let left = columns.saturating_sub(figure.len() + 1);
                let mut rows = Vec::new();
                if headline.chars().count() > left && !figure.is_empty() {
                    rows.push(text(cut(headline, columns), Tone::Text));
                    rows.push(text(cut(&figure, columns), Tone::Value));
                } else {
                    rows.push(row(Band::Plain, vec![
                        span(0, cut(headline, columns), Tone::Text),
                        span(columns.saturating_sub(figure.len()), figure, Tone::Value),
                    ]));
                }
                if let Some((ready, total)) = done {
                    rows.push(row(Band::Meter { parts: vec![(ready as f32 / total as f32, Tone::Value)], mark: None, thick: 4.0 }, Vec::new()));
                }
                for (line, tone) in [(detail, Tone::Dim), (warning, Tone::Later)] {
                    rows.extend(wrap(line.as_deref().unwrap_or_default(), columns, 2).into_iter().map(|l| text(l, tone)));
                }
                Panel::small(columns, rows)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_fit_their_room_and_say_the_counts() {
        let warning = Notice::Warning {
            headline: "VRAM nearly full".into(),
            detail: "FPS drops, stutters and blurry textures are likely. Lower the texture quality.".into(),
            keys: vec![KeyHint { keys: vec!["F11".into()], action: "Dismiss".into() }],
        };
        let limiter = Notice::Limiter(Limiter {
            headline: "GPU is the limit".into(), figure: Some("97% busy".into()), tip: Some("Lower the upscaling mode ".repeat(9)), urgent: false,
        });
        let progress = |done| Notice::Progress {
            headline: "Loading shaders from the cache".into(), detail: Some("The game's menu opens when this is done.".into()),
            done, warning: Some("Low on free RAM".into()),
        };
        for n in [warning, limiter, progress(None), progress(Some((51_204, 101_679))), progress(Some((u64::MAX, 1)))] {
            for most in [200.0, 400.0, 1280.0] {
                let size = n.size(most);
                assert!(size.width <= most, "{n:?}");
                let p = n.draw(&Theme::EMBER, 0.75, most, 100);
                assert_eq!(p.width, (size.width * 0.75).round() as u32);
            }
        }
        let rows = progress(Some((51_204, 101_679))).panel(1280.0).rows;
        assert_eq!((rows[0].spans[0].text.as_str(), rows[1].spans[0].text.as_str()), ("Loading shaders from the cache", "51,204 / 101,679"));
        let Band::Meter { parts, .. } = &rows[2].band else { panic!() };
        assert!((parts[0].0 - 0.5036).abs() < 1e-3);
    }
}
