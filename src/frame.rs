//! Titled boxes next to the logo. All views use them, so that they look the same.

use crate::{art::Logo, display::{dim_line, fit, hdr, visible_len, RenderOpts}};
use owo_colors::OwoColorize;

pub(crate) type Rgb = (u8, u8, u8);

/// A label and its value, if there is one
pub(crate) type Row<'a> = (&'a str, Option<String>);

/// A coloured title and its lines
pub(crate) type Block = (String, Vec<String>);

/// Column inside a frame where the values start
const LABEL_W: usize = 11;

/// Columns that the edges of a frame take
pub(crate) const EDGES: usize = 4;

/// Add blocks of labels and values. What has no value is left out.
pub(crate) fn add_sections(v: &mut Vec<String>, sections: Vec<(&str, Vec<Row>)>, logo: &Logo, opts: &RenderOpts) {
    let blocks = sections.into_iter()
        .map(|(title, rows)| (hdr(title, opts.color, logo.main_color()), lines(rows, logo, opts)))
        .collect();
    add_blocks(v, blocks, logo, opts);
}

pub(crate) fn lines(rows: Vec<Row>, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    rows.into_iter().filter_map(|(label, value)| {
        let label = format!("{:LABEL_W$}", fit(label, LABEL_W - 1));
        Some(format!("{}{}", paint(&label, logo.main_rgb(), opts.color), value?))
    }).collect()
}

/// Add blocks of finished lines, in frames if there is a logo. Empty ones are left out.
pub(crate) fn add_blocks(v: &mut Vec<String>, mut blocks: Vec<Block>, logo: &Logo, opts: &RenderOpts) {
    blocks.retain(|(_, lines)| !lines.is_empty());
    // All frames are as wide as the longest line, if there is room for it
    let longest = blocks.iter()
        .flat_map(|(title, lines)| lines.iter().map(|l| visible_len(l)).chain([visible_len(title) + 2]))
        .max().unwrap_or(0);
    let inner = longest.min(opts.text_width(logo).saturating_sub(EDGES));
    for (title, lines) in &blocks {
        if opts.shows_logo() {
            v.extend(frame(title, lines, inner, opts.color));
        } else {
            v.push(String::new());
            v.push(title.clone());
            v.extend(lines.iter().map(|line| format!("  {line}")));
        }
    }
}

/// Put a list of lines into frames: an empty line ends a block, its first line is the title.
pub(crate) fn frame_lines(all: Vec<String>, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    if !opts.shows_logo() {
        return all;
    }
    let mut head   = Vec::new();
    let mut tail   = Vec::new();
    let mut blocks = Vec::new();
    for block in all.split(|line| line.is_empty()).filter(|b| !b.is_empty()) {
        let [title, lines @ ..] = block else { continue };
        if lines.is_empty() {
            // A line of its own needs no frame
            if blocks.is_empty() { head.push(title.clone()) } else { tail.push(title.clone()) }
            continue;
        }
        let indent = lines.iter().map(|l| indent(l)).min().unwrap_or(0);
        blocks.push((unindent(title, usize::MAX), lines.iter().map(|l| unindent(l, indent)).collect()));
    }
    add_blocks(&mut head, blocks, logo, opts);
    head.extend(tail);
    head
}

/// Number of spaces at the start, which can stand behind a colour code.
fn indent(line: &str) -> usize {
    visible_len(line) - visible_len(&unindent(line, usize::MAX))
}

/// Remove up to `n` spaces from the start and keep colour codes.
fn unindent(line: &str, n: usize) -> String {
    let mut out     = String::with_capacity(line.len());
    let mut rest    = line;
    let mut removed = 0;
    loop {
        if rest.starts_with('\x1b') {
            let end = rest.find('m').map_or(rest.len(), |i| i + 1);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
        } else if removed < n && rest.starts_with(' ') {
            rest = &rest[1..];
            removed += 1;
        } else {
            out.push_str(rest);
            return out;
        }
    }
}

pub(crate) fn paint(text: &str, (r, g, b): Rgb, uc: bool) -> String {
    if uc { text.truecolor(r, g, b).to_string() } else { text.to_string() }
}

/// A box with the title in its upper edge. `inner` is the room for text.
fn frame(title: &str, rows: &[String], inner: usize, uc: bool) -> Vec<String> {
    let edge  = |text: &str| dim_line(text, uc);
    let title = fit(title, inner.saturating_sub(1));
    let rest  = (inner + 2).saturating_sub(visible_len(&title) + 3);
    let mut v = vec![format!("{} {title} {}", edge("╭─"), edge(&format!("{}╮", "─".repeat(rest))))];
    for line in rows {
        let line = fit(line, inner);
        let pad  = inner.saturating_sub(visible_len(&line));
        v.push(format!("{} {line}{:pad$} {}", edge("│"), "", edge("│")));
    }
    v.push(edge(&format!("╰{}╯", "─".repeat(inner + 2))));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::LOGO_GIT;

    #[test]
    fn indents_are_removed_behind_colours() {
        assert_eq!(unindent("\x1b[34m  a b\x1b[39m", 1), "\x1b[34m a b\x1b[39m");
        assert_eq!(unindent("  a", usize::MAX), "a");
        assert_eq!(indent("\x1b[2m    x\x1b[0m"), 4);
    }

    #[test]
    fn blocks_become_frames() {
        let text = ["Title", "", "  One", "    a  1", "    b  2", "", "Two", "  c", "", "  end"];
        let text: Vec<String> = text.iter().map(|s| s.to_string()).collect();
        let opts = RenderOpts { color: false, minimal: false, width: 100 };
        assert_eq!(frame_lines(text.clone(), &LOGO_GIT, &opts), [
            "Title",
            "╭─ One ─╮", "│ a  1  │", "│ b  2  │", "╰───────╯",
            "╭─ Two ─╮", "│ c     │", "╰───────╯",
            "  end",
        ]);
        assert_eq!(frame_lines(text.clone(), &LOGO_GIT, &RenderOpts { minimal: true, ..opts }), text);
    }
}
