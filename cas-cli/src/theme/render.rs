//! The rendered contrast check (docs/design/hub-web/agent-themes.md §5).
//!
//! The solver proves the tokens. A theme's own CSS can put anything behind or
//! on top of the text, so for those themes the text is measured on the page as
//! a browser painted it. The specimen is photographed twice in one layout, once
//! as it is (`ink`) and once with every glyph transparent (`ground`), and the
//! page lists where its lines of text are. A pixel that differs between the
//! two shots is a glyph pixel; the line's contrast is its ink against the
//! ground under those pixels.
//!
//! A line is held to its WCAG floor, or to what the same theme measures
//! without its CSS when that is lower, so the CSS answers only for what it
//! changed.

use std::collections::BTreeMap;
use std::io::Cursor;

use super::color::{Hex, ratio};

/// Channel difference above which a pixel belongs to a glyph, clear of the
/// noise two captures of one layout can differ by.
const GLYPH_DIFFERENCE: u8 = 12;
/// A line with fewer glyph pixels than this shows no text at all.
const FEWEST_GLYPH_PIXELS: usize = 3;
/// Antialiased edges sit between ink and ground, so the measure is the tenth
/// percentile of a line's glyph pixels and passes from nine tenths of its floor.
const PERCENTILE: f64 = 0.1;
const ALLOWANCE: f64 = 0.9;

/// One line of text as measured in a capture.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Line {
    /// The text node's place in the page, which a second capture shares.
    pub node: u32,
    pub label: String,
    /// 4.5, or 3 for large text.
    pub floor: f64,
    pub ratio: f64,
}

/// A line that reads worse than it may.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Unreadable {
    pub label: String,
    pub ratio: f64,
    /// What the line is held to: its floor, or less where the theme without
    /// its CSS already measures less.
    pub floor: f64,
}

/// The `data-theme-probes` value the specimen wrote, from a dumped DOM. Its
/// characters are digits, letters, spaces, `.`, `_`, `-` and `|`, so it holds
/// no entity to decode.
pub(super) fn probes(dom: &str) -> Option<&str> {
    let value = dom.split_once("data-theme-probes=\"")?.1;
    Some(&value[..value.find('"')?])
}

struct Image {
    width: usize,
    height: usize,
    samples: usize,
    line: usize,
    pixels: Vec<u8>,
}

impl Image {
    fn decode(bytes: &[u8]) -> Result<Image, String> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
        let size = reader.output_buffer_size().ok_or("the capture is too large to decode")?;
        let mut pixels = vec![0; size];
        let frame = reader.next_frame(&mut pixels).map_err(|error| error.to_string())?;
        Ok(Image { width: frame.width as usize, height: frame.height as usize, samples: frame.color_type.samples(), line: frame.line_size, pixels })
    }

    fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let at = y * self.line + x * self.samples;
        if self.samples >= 3 { [self.pixels[at], self.pixels[at + 1], self.pixels[at + 2]] } else { [self.pixels[at]; 3] }
    }
}

/// Measures every line `probes` lists, from the two captures of one layout.
pub(super) fn measure(ink: &[u8], ground: &[u8], probes: &str) -> Result<Vec<Line>, String> {
    let (ink, ground) = (Image::decode(ink)?, Image::decode(ground)?);
    let mut fields = probes.split('|');
    let viewport: Vec<usize> = fields.next().unwrap_or_default().split(' ').filter_map(|side| side.parse().ok()).collect();
    for image in [&ink, &ground] {
        if viewport != [image.width, image.height] {
            return Err(format!("a capture is {}x{} but the page laid out at {viewport:?}", image.width, image.height));
        }
    }
    fields
        .map(|probe| -> Result<Line, String> {
            let mut parts = probe.splitn(7, ' ');
            let mut number = || parts.next().and_then(|part| part.parse::<f64>().ok()).ok_or_else(|| format!("unreadable probe `{probe}`"));
            let (left, top, width, height, floor, node) = (number()?, number()?, number()?, number()?, number()?, number()?);
            let label = parts.next().unwrap_or_default().to_owned();
            let (left, top) = (left as usize, top as usize);
            let (right, bottom) = ((left + width as usize).min(ink.width), (top + height as usize).min(ink.height));
            let mut glyphs: Vec<(f64, f64)> = Vec::new();
            for y in top..bottom {
                for x in left..right {
                    let (seen, hidden) = (ink.pixel(x, y), ground.pixel(x, y));
                    if (0..3).any(|channel| seen[channel].abs_diff(hidden[channel]) > GLYPH_DIFFERENCE) {
                        glyphs.push((Hex(seen).luminance(), Hex(hidden).luminance()));
                    }
                }
            }
            Ok(Line { node: node as u32, label, floor, ratio: line_ratio(&glyphs) })
        })
        .collect()
}

/// The contrast of one line from its glyph pixels, each `(ink, ground)`
/// luminance. The ink is the pixel that stands out most from its own ground:
/// the middle of a stroke, not an antialiased edge.
fn line_ratio(glyphs: &[(f64, f64)]) -> f64 {
    if glyphs.len() < FEWEST_GLYPH_PIXELS {
        return 1.0;
    }
    let ink = glyphs.iter().max_by(|a, b| ratio(a.0, a.1).total_cmp(&ratio(b.0, b.1))).expect("checked above").0;
    let mut ratios: Vec<f64> = glyphs.iter().map(|glyph| ratio(ink, glyph.1)).collect();
    ratios.sort_by(f64::total_cmp);
    let rank = PERCENTILE * (ratios.len() - 1) as f64;
    let (below, above) = (ratios[rank.floor() as usize], ratios[rank.ceil() as usize]);
    below + (above - below) * rank.fract()
}

/// The lines of `themed` that read worse than they may, worst first, one per
/// text node. `plain` is the same theme measured without its CSS and image.
pub(super) fn unreadable(themed: &[Line], plain: &[Line]) -> Vec<Unreadable> {
    let mut baseline: BTreeMap<u32, f64> = BTreeMap::new();
    for line in plain {
        baseline.entry(line.node).and_modify(|lowest| *lowest = lowest.min(line.ratio)).or_insert(line.ratio);
    }
    let mut worst: BTreeMap<u32, Unreadable> = BTreeMap::new();
    for line in themed {
        let floor = baseline.get(&line.node).map_or(line.floor, |lowest| lowest.min(line.floor));
        if line.ratio < ALLOWANCE * floor && worst.get(&line.node).is_none_or(|kept| line.ratio < kept.ratio) {
            worst.insert(line.node, Unreadable { label: line.label.clone(), ratio: line.ratio, floor });
        }
    }
    let mut worst: Vec<Unreadable> = worst.into_values().collect();
    worst.sort_by(|a, b| a.ratio.total_cmp(&b.ratio));
    worst
}
