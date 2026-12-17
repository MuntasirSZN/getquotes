use crate::config::{BoxCorners, Config, Layout};
use anstyle::{Color as AnsiColor, RgbColor as AnsiRgbColor, Style as AnsiStyle};
use cssparser::Parser;
use cssparser::color::PredefinedColorSpace;
use cssparser_color::{Color as CssColor, hwb_to_rgb as css_hwb_to_rgb};
use log::warn;
use std::ops::Range;
use terminal_size::{Width, terminal_size};

const FALLBACK_COLOR: RgbColor = RgbColor {
    r: 0x1E,
    g: 0x90,
    b: 0xFF,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RgbColor {
    r: u8,
    g: u8,
    b: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Fill {
    Solid(RgbColor),
    Gradient(Vec<RgbColor>),
    Rainbow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Decorations {
    bold: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    dimmed: bool,
    reversed: bool,
}

impl Decorations {
    fn apply_override(&mut self, other: Decorations) {
        self.bold |= other.bold;
        self.italic |= other.italic;
        self.underline |= other.underline;
        self.strikethrough |= other.strikethrough;
        self.dimmed |= other.dimmed;
        self.reversed |= other.reversed;
    }

    fn is_plain(&self) -> bool {
        !self.bold
            && !self.italic
            && !self.underline
            && !self.strikethrough
            && !self.dimmed
            && !self.reversed
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TextStyle {
    decorations: Decorations,
    fill: Option<Fill>,
    bg: Option<Fill>,
}

#[derive(Clone, Debug)]
struct StyleOverride {
    range: Range<usize>,
    style: TextStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillSource {
    None,
    Base,
    Override(usize),
}

#[derive(Clone, Copy)]
struct BoxChars {
    top_left: char,
    top_right: char,
    bottom_left: char,
    bottom_right: char,
    horizontal: char,
    vertical: char,
}

pub fn render_output(cfg: &Config, quote: &str, author: &str) -> String {
    match cfg.layout {
        Layout::Default => render_default_layout(cfg, quote, author),
        Layout::Box => render_box_layout(cfg, quote, author),
    }
}

fn render_default_layout(cfg: &Config, quote: &str, author: &str) -> String {
    let quote_plain = format!("\"{quote}\"");
    let quote_style = resolve_quote_style(cfg);
    // `quote` has no surrounding quotes; +1 skips the prepended one.
    let nested_overrides = nested_quote_overrides(quote, &cfg.nested_quote_style, 1);
    let styled_quote = style_text(&quote_plain, &quote_style, &nested_overrides);

    let author_style = resolve_author_style(cfg);
    let padded_dash = format!("{:>99}", "- ");
    let styled_dash = style_text(&padded_dash, &author_style, &[]);
    let styled_author = style_text(author, &author_style, &[]);

    format!("{styled_quote}\n\n {styled_dash}{styled_author}")
}

fn render_box_layout(cfg: &Config, quote: &str, author: &str) -> String {
    let quote_plain = format!("\"{quote}\"");
    let author_plain = author.to_string();

    let max_quote_width = terminal_inner_width();
    let quote_lines = wrap_text_lines(&quote_plain, max_quote_width);
    let width = quote_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0)
        .max(author_plain.chars().count());

    let quote_style = resolve_quote_style(cfg);
    let last_line = quote_lines.len().saturating_sub(1);
    let quote_rows = quote_lines
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            // Wrapped lines still carry the outer quotes added to
            // `quote_plain`; exclude them or they pair up as a fake
            // nested quote spanning the whole line.
            let mut fragment = line.as_str();
            let mut offset = 0;
            if idx == 0
                && let Some(inner) = fragment.strip_prefix('"')
            {
                fragment = inner;
                offset = 1;
            }
            if idx == last_line {
                fragment = fragment.strip_suffix('"').unwrap_or(fragment);
            }
            let nested_overrides =
                nested_quote_overrides(fragment, &cfg.nested_quote_style, offset);
            let quote_row_plain = pad_right(line, width);
            style_text(&quote_row_plain, &quote_style, &nested_overrides)
        })
        .collect::<Vec<_>>();

    let author_style = resolve_author_style(cfg);
    let author_row_plain = pad_left(&author_plain, width);
    let styled_author = style_text(&author_row_plain, &author_style, &[]);

    let chars = box_chars(cfg.box_corners);
    let box_style = resolve_box_style(cfg);
    let top_plain = format!(
        "{}{}{}",
        chars.top_left,
        chars.horizontal.to_string().repeat(width),
        chars.top_right
    );
    let bottom_plain = format!(
        "{}{}{}",
        chars.bottom_left,
        chars.horizontal.to_string().repeat(width),
        chars.bottom_right
    );
    let top = style_text(&top_plain, &box_style, &[]);
    let bottom = style_text(&bottom_plain, &box_style, &[]);
    let vertical = style_text(&chars.vertical.to_string(), &box_style, &[]);

    let mut rows = quote_rows;
    rows.push(styled_author);
    let body = rows
        .iter()
        .map(|row| format!("{vertical}{row}{vertical}"))
        .collect::<Vec<_>>()
        .join("\n");

    format!("{top}\n{body}\n{bottom}")
}

fn terminal_inner_width() -> usize {
    const BOX_BORDER_WIDTH: usize = 2;
    const DEFAULT_INNER_WIDTH: usize = 100;
    const MIN_INNER_WIDTH: usize = 20;

    terminal_size()
        .map(|(Width(width), _)| usize::from(width))
        .map(|width| width.saturating_sub(BOX_BORDER_WIDTH).max(MIN_INNER_WIDTH))
        .unwrap_or(DEFAULT_INNER_WIDTH)
}

fn wrap_text_lines(text: &str, max_width: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }

    if max_width == 0 {
        return vec![text.to_string()];
    }

    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        if current.is_empty() {
            push_wrapped_word(&mut lines, &mut current, word, max_width);
            continue;
        }

        let prospective_len = current.chars().count() + 1 + word.chars().count();
        if prospective_len <= max_width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            push_wrapped_word(&mut lines, &mut current, word, max_width);
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

fn push_wrapped_word(lines: &mut Vec<String>, current: &mut String, word: &str, max_width: usize) {
    if word.chars().count() <= max_width {
        current.push_str(word);
        return;
    }

    if !current.is_empty() {
        lines.push(std::mem::take(current));
    }

    let mut chunk = String::new();
    for ch in word.chars() {
        chunk.push(ch);
        if chunk.chars().count() == max_width {
            lines.push(std::mem::take(&mut chunk));
        }
    }

    if !chunk.is_empty() {
        current.push_str(&chunk);
    }
}

fn resolve_quote_style(cfg: &Config) -> TextStyle {
    let mut style = parse_style_spec(&cfg.quote_style);
    if cfg.rainbow_mode {
        style.fill = Some(Fill::Rainbow);
        return style;
    }

    if style.fill.is_none() {
        style.fill = parse_fill_spec(&cfg.theme_color).or_else(|| {
            warn!(
                "Invalid color setting '{}'. Using fallback color.",
                cfg.theme_color
            );
            Some(Fill::Solid(FALLBACK_COLOR))
        });
    }

    style
}

fn resolve_author_style(cfg: &Config) -> TextStyle {
    let mut style = parse_style_spec(&cfg.author_style);
    if style.fill.is_none() {
        style.fill = Some(Fill::Solid(
            named_color_rgb("green").unwrap_or(FALLBACK_COLOR),
        ));
    }
    style
}

fn resolve_box_style(cfg: &Config) -> TextStyle {
    parse_style_spec(&cfg.box_style)
}

fn nested_quote_overrides(
    quote: &str,
    nested_quote_style: &str,
    offset: usize,
) -> Vec<StyleOverride> {
    if nested_quote_style.trim().is_empty() {
        return Vec::new();
    }

    let style = parse_style_spec(nested_quote_style);
    if style == TextStyle::default() {
        return Vec::new();
    }

    find_nested_quote_ranges(quote)
        .into_iter()
        .map(|range| StyleOverride {
            range: (range.start + offset)..(range.end + offset),
            style: style.clone(),
        })
        .collect()
}

fn style_text(text: &str, base_style: &TextStyle, overrides: &[StyleOverride]) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return String::new();
    }

    let base_source = |present: bool| {
        if present {
            FillSource::Base
        } else {
            FillSource::None
        }
    };
    let mut decorations = vec![base_style.decorations; chars.len()];
    let mut fill_sources = vec![base_source(base_style.fill.is_some()); chars.len()];
    let mut bg_sources = vec![base_source(base_style.bg.is_some()); chars.len()];

    for (override_idx, style_override) in overrides.iter().enumerate() {
        let end = style_override.range.end.min(chars.len());
        for idx in style_override.range.start.min(chars.len())..end {
            decorations[idx].apply_override(style_override.style.decorations);
            if style_override.style.fill.is_some() {
                fill_sources[idx] = FillSource::Override(override_idx);
            }
            if style_override.style.bg.is_some() {
                bg_sources[idx] = FillSource::Override(override_idx);
            }
        }
    }

    let resolve = |base: &Option<Fill>,
                   sources: &[FillSource],
                   pick: &dyn Fn(&TextStyle) -> &Option<Fill>| {
        let mut colors = vec![None; chars.len()];
        let assign = |fill: &Fill, source: FillSource, colors: &mut Vec<Option<RgbColor>>| {
            let indices: Vec<_> = sources
                .iter()
                .enumerate()
                .filter_map(|(idx, src)| (*src == source).then_some(idx))
                .collect();
            assign_fill_colors(fill, &indices, colors);
        };
        if let Some(fill) = base {
            assign(fill, FillSource::Base, &mut colors);
        }
        for (override_idx, style_override) in overrides.iter().enumerate() {
            if let Some(fill) = pick(&style_override.style) {
                assign(fill, FillSource::Override(override_idx), &mut colors);
            }
        }
        colors
    };
    let colors = resolve(&base_style.fill, &fill_sources, &|style| &style.fill);
    let bg_colors = resolve(&base_style.bg, &bg_sources, &|style| &style.bg);

    let mut output = String::new();
    for (idx, ch) in chars.into_iter().enumerate() {
        output.push_str(&style_char(
            ch,
            colors[idx],
            bg_colors[idx],
            decorations[idx],
        ));
    }
    output
}

fn style_char(
    ch: char,
    color: Option<RgbColor>,
    bg_color: Option<RgbColor>,
    decorations: Decorations,
) -> String {
    if color.is_none() && bg_color.is_none() && decorations.is_plain() {
        return ch.to_string();
    }

    let mut style = AnsiStyle::new();
    if let Some(rgb) = color {
        style = style.fg_color(Some(AnsiColor::Rgb(AnsiRgbColor(rgb.r, rgb.g, rgb.b))));
    }
    if let Some(rgb) = bg_color {
        style = style.bg_color(Some(AnsiColor::Rgb(AnsiRgbColor(rgb.r, rgb.g, rgb.b))));
    }
    if decorations.bold {
        style = style.bold();
    }
    if decorations.italic {
        style = style.italic();
    }
    if decorations.underline {
        style = style.underline();
    }
    if decorations.strikethrough {
        style = style.strikethrough();
    }
    if decorations.dimmed {
        style = style.dimmed();
    }
    if decorations.reversed {
        style = style.invert();
    }

    format!("{style}{ch}{style:#}")
}

fn assign_fill_colors(fill: &Fill, indices: &[usize], colors: &mut [Option<RgbColor>]) {
    if indices.is_empty() {
        return;
    }

    match fill {
        Fill::Solid(color) => {
            for &idx in indices {
                colors[idx] = Some(*color);
            }
        }
        Fill::Gradient(stops) => {
            for (step, &idx) in indices.iter().enumerate() {
                colors[idx] = Some(gradient_color(stops, step, indices.len()));
            }
        }
        Fill::Rainbow => {
            for (step, &idx) in indices.iter().enumerate() {
                colors[idx] = Some(rainbow_color(step, indices.len()));
            }
        }
    }
}

fn gradient_color(stops: &[RgbColor], step: usize, total_steps: usize) -> RgbColor {
    if stops.is_empty() {
        return FALLBACK_COLOR;
    }
    if stops.len() == 1 || total_steps <= 1 {
        return stops[0];
    }

    let scaled = step as f32 * (stops.len() - 1) as f32 / (total_steps - 1) as f32;
    let lower_idx = scaled.floor() as usize;
    let upper_idx = lower_idx
        .min(stops.len() - 1)
        .saturating_add(1)
        .min(stops.len() - 1);
    let t = scaled - lower_idx as f32;
    interpolate_color(stops[lower_idx], stops[upper_idx], t)
}

fn rainbow_color(step: usize, total_steps: usize) -> RgbColor {
    let hue = if total_steps <= 1 {
        0.0
    } else {
        step as f32 * 360.0 / total_steps as f32
    };
    hsl_to_rgb(hue, 1.0, 0.5)
}

fn interpolate_color(start: RgbColor, end: RgbColor, t: f32) -> RgbColor {
    let lerp = |from: u8, to: u8| from as f32 + (to as f32 - from as f32) * t;
    RgbColor {
        r: lerp(start.r, end.r).round().clamp(0.0, 255.0) as u8,
        g: lerp(start.g, end.g).round().clamp(0.0, 255.0) as u8,
        b: lerp(start.b, end.b).round().clamp(0.0, 255.0) as u8,
    }
}

fn parse_style_spec(spec: &str) -> TextStyle {
    let mut style = TextStyle::default();
    for token in split_top_level(spec, ',') {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }

        if let Some((prefix, value)) = token.split_once(':') {
            match prefix.trim().to_ascii_lowercase().as_str() {
                "fg" | "color" => {
                    if let Some(fill) = parse_fill_spec(value.trim()) {
                        style.fill = Some(fill);
                    } else {
                        warn!("Ignoring unknown style token '{}'.", token);
                    }
                }
                "bg" | "background" | "on" => {
                    if let Some(fill) = parse_fill_spec(value.trim()) {
                        style.bg = Some(fill);
                    } else {
                        warn!("Ignoring unknown style token '{}'.", token);
                    }
                }
                _ => warn!("Ignoring unknown style token '{}'.", token),
            }
            continue;
        }

        match normalize_token(token).as_str() {
            "bold" => style.decorations.bold = true,
            "italic" => style.decorations.italic = true,
            "underline" => style.decorations.underline = true,
            "strikethrough" | "strike" => style.decorations.strikethrough = true,
            "dimmed" | "dim" => style.decorations.dimmed = true,
            "reversed" | "reverse" => style.decorations.reversed = true,
            _ => {
                if let Some(fill) = parse_fill_spec(token) {
                    style.fill = Some(fill);
                } else {
                    warn!("Ignoring unknown style token '{}'.", token);
                }
            }
        }
    }
    style
}

fn parse_fill_spec(spec: &str) -> Option<Fill> {
    let trimmed = spec.trim();
    if trimmed.eq_ignore_ascii_case("rainbow") {
        return Some(Fill::Rainbow);
    }

    if let Some(stops) = parse_gradient_spec(trimmed) {
        return match stops.len() {
            0 => None,
            1 => Some(Fill::Solid(stops[0])),
            _ => Some(Fill::Gradient(stops)),
        };
    }

    parse_color_spec(trimmed).map(Fill::Solid)
}

fn parse_gradient_spec(spec: &str) -> Option<Vec<RgbColor>> {
    let trimmed = spec.trim();
    let open = trimmed.find('(')?;
    if !is_supported_gradient_function(trimmed[..open].trim()) {
        return None;
    }
    let close = trimmed.rfind(')')?;
    if close < open || !trimmed[close + 1..].trim().is_empty() {
        return None;
    }
    let stops: Vec<RgbColor> = split_top_level(&trimmed[open + 1..close], ',')
        .iter()
        .filter_map(|part| take_color_prefix(part).and_then(|prefix| parse_color_spec(&prefix)))
        .collect();
    if stops.is_empty() { None } else { Some(stops) }
}

/// First color-looking chunk of a gradient stop: `rgb(1, 2, 3) 25%` fits in
/// the parentheses, `blue 10%` in the first word. Non-color parts (`to
/// right`, `circle at center`) yield a word that simply won't parse.
fn take_color_prefix(stop: &str) -> Option<String> {
    let stop = stop.trim();
    if let Some(open) = stop.find('(') {
        let mut depth = 0usize;
        for (idx, ch) in stop[open..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(stop[..open + idx + ch.len_utf8()].to_string());
                    }
                }
                _ => {}
            }
        }
        return None;
    }
    stop.split_whitespace().next().map(str::to_string)
}

fn parse_color_spec(spec: &str) -> Option<RgbColor> {
    let trimmed = spec.trim();
    if let Some(rgb) = bright_named_color(trimmed) {
        return Some(rgb);
    }
    if let Some(rgb) = parse_ansi256(trimmed) {
        return Some(rgb);
    }
    if let Some(rgb) = parse_color_mix(trimmed) {
        return Some(rgb);
    }
    let mut parser = Parser::new(trimmed);
    let color = CssColor::parse(&mut parser).ok()?;
    parser.expect_exhausted().ok()?;
    css_color_to_rgb(color)
}

fn css_color_to_rgb(color: CssColor) -> Option<RgbColor> {
    match color {
        CssColor::CurrentColor => None,
        CssColor::Rgba(rgba) => Some(apply_alpha(
            RgbColor {
                r: rgba.red,
                g: rgba.green,
                b: rgba.blue,
            },
            rgba.alpha,
        )),
        CssColor::Hsl(hsl) => Some(apply_alpha(
            hsl_to_rgb(
                hsl.hue.unwrap_or(0.0),
                hsl.saturation.unwrap_or(0.0),
                hsl.lightness.unwrap_or(0.0),
            ),
            hsl.alpha.unwrap_or(1.0),
        )),
        CssColor::Hwb(hwb) => {
            let (r, g, b) = css_hwb_to_rgb(
                hwb.hue.unwrap_or(0.0) / 360.0,
                hwb.whiteness.unwrap_or(0.0),
                hwb.blackness.unwrap_or(0.0),
            );
            Some(apply_alpha(float_rgb(r, g, b), hwb.alpha.unwrap_or(1.0)))
        }
        CssColor::Lab(lab) => Some(apply_alpha(
            lab_to_rgb(
                lab.lightness.unwrap_or(0.0),
                lab.a.unwrap_or(0.0),
                lab.b.unwrap_or(0.0),
            ),
            lab.alpha.unwrap_or(1.0),
        )),
        CssColor::Lch(lch) => {
            let (chroma, hue) = (
                lch.chroma.unwrap_or(0.0),
                lch.hue.unwrap_or(0.0).to_radians(),
            );
            Some(apply_alpha(
                lab_to_rgb(
                    lch.lightness.unwrap_or(0.0),
                    chroma * hue.cos(),
                    chroma * hue.sin(),
                ),
                lch.alpha.unwrap_or(1.0),
            ))
        }
        CssColor::Oklab(oklab) => Some(apply_alpha(
            oklab_to_rgb(
                oklab.lightness.unwrap_or(0.0),
                oklab.a.unwrap_or(0.0),
                oklab.b.unwrap_or(0.0),
            ),
            oklab.alpha.unwrap_or(1.0),
        )),
        CssColor::Oklch(oklch) => {
            let (chroma, hue) = (
                oklch.chroma.unwrap_or(0.0),
                oklch.hue.unwrap_or(0.0).to_radians(),
            );
            Some(apply_alpha(
                oklab_to_rgb(
                    oklch.lightness.unwrap_or(0.0),
                    chroma * hue.cos(),
                    chroma * hue.sin(),
                ),
                oklch.alpha.unwrap_or(1.0),
            ))
        }
        CssColor::ColorFunction(cf) => {
            let components = [
                cf.c1.unwrap_or(0.0),
                cf.c2.unwrap_or(0.0),
                cf.c3.unwrap_or(0.0),
            ];
            let rgb = match cf.color_space {
                PredefinedColorSpace::Srgb => {
                    float_rgb(components[0], components[1], components[2])
                }
                PredefinedColorSpace::SrgbLinear => {
                    linear_srgb_to_rgb(components[0], components[1], components[2])
                }
                PredefinedColorSpace::XyzD65 => xyz_d65_to_rgb(components),
                PredefinedColorSpace::XyzD50 => xyz_d50_to_rgb(components),
                // shortcut: wide-gamut spaces treated as sRGB; upgrade with
                // real matrices if exact display-p3/a98/rec2020 rendering matters.
                _ => float_rgb(components[0], components[1], components[2]),
            };
            Some(apply_alpha(rgb, cf.alpha.unwrap_or(1.0)))
        }
    }
}

/// Alpha has no terminal meaning here; multiply over black (existing rule).
fn apply_alpha(rgb: RgbColor, alpha: f32) -> RgbColor {
    let scale = |channel: u8| (channel as f32 * alpha).round().clamp(0.0, 255.0) as u8;
    RgbColor {
        r: scale(rgb.r),
        g: scale(rgb.g),
        b: scale(rgb.b),
    }
}

/// Components in 0..1 (gamma-encoded) to bytes.
fn float_rgb(r: f32, g: f32, b: f32) -> RgbColor {
    let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    RgbColor {
        r: byte(r),
        g: byte(g),
        b: byte(b),
    }
}

fn linear_srgb_to_rgb(r: f32, g: f32, b: f32) -> RgbColor {
    let encode = |c: f32| {
        if c <= 0.0031308 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    };
    float_rgb(encode(r), encode(g), encode(b))
}

fn xyz_d65_to_rgb(xyz: [f32; 3]) -> RgbColor {
    let [x, y, z] = xyz;
    linear_srgb_to_rgb(
        3.2406 * x - 1.5372 * y - 0.4986 * z,
        -0.9689 * x + 1.8758 * y + 0.0415 * z,
        0.0557 * x - 0.2040 * y + 1.0570 * z,
    )
}

fn xyz_d50_to_rgb(xyz: [f32; 3]) -> RgbColor {
    let [x, y, z] = xyz;
    // Bradford D50 -> D65.
    xyz_d65_to_rgb([
        0.9555766 * x - 0.0230393 * y + 0.0631636 * z,
        -0.0282895 * x + 1.0099416 * y + 0.0210077 * z,
        0.0122982 * x - 0.0204830 * y + 1.3299098 * z,
    ])
}

fn lab_to_rgb(lightness: f32, a: f32, b: f32) -> RgbColor {
    // CIE Lab (D50) -> XYZ -> sRGB.
    let fy = (lightness + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;
    let invert = |t: f32| {
        if t > 6.0 / 29.0 {
            t.powi(3)
        } else {
            3.0 * (6.0f32 / 29.0).powi(2) * (t - 4.0 / 29.0)
        }
    };
    xyz_d50_to_rgb([0.96422 * invert(fx), invert(fy), 0.82521 * invert(fz)])
}

fn oklab_to_rgb(lightness: f32, a: f32, b: f32) -> RgbColor {
    let l = lightness + 0.396_337_78 * a + 0.215_803_76 * b;
    let m = lightness - 0.105_561_346 * a - 0.063_854_17 * b;
    let s = lightness - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l.powi(3), m.powi(3), s.powi(3));
    linear_srgb_to_rgb(
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.0041960863 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    )
}

fn parse_ansi256(spec: &str) -> Option<RgbColor> {
    let lower = spec.to_ascii_lowercase();
    let inner = lower
        .strip_prefix("ansi256(")
        .or_else(|| lower.strip_prefix("ansi("))?;
    let index: i32 = inner.strip_suffix(')')?.trim().parse().ok()?;
    u8::try_from(index).ok().map(ansi256_to_rgb)
}

fn ansi256_to_rgb(index: u8) -> RgbColor {
    const SYSTEM: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
        (128, 128, 128),
        (255, 85, 85),
        (85, 255, 85),
        (255, 255, 85),
        (85, 85, 255),
        (255, 85, 255),
        (85, 255, 255),
        (255, 255, 255),
    ];
    const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let (r, g, b) = match index {
        0..=15 => SYSTEM[index as usize],
        16..=231 => {
            let n = index - 16;
            (
                CUBE_LEVELS[(n / 36) as usize],
                CUBE_LEVELS[((n / 6) % 6) as usize],
                CUBE_LEVELS[(n % 6) as usize],
            )
        }
        gray => {
            let level = 8 + 10 * (gray - 232);
            (level, level, level)
        }
    };
    RgbColor { r, g, b }
}

fn parse_color_mix(spec: &str) -> Option<RgbColor> {
    let lower_prefix = "color-mix(";
    if spec.len() < lower_prefix.len() + 1
        || !spec[..lower_prefix.len()].eq_ignore_ascii_case(lower_prefix)
        || !spec.ends_with(')')
    {
        return None;
    }
    let parts = split_top_level(&spec[lower_prefix.len()..spec.len() - 1], ',');
    if parts.len() != 3 || !parts[0].to_ascii_lowercase().starts_with("in ") {
        return None;
    }
    // shortcut: the mixing space is ignored; colors mix in sRGB either way.
    let parse_component = |part: &str| -> Option<(Option<f32>, RgbColor)> {
        let part = part.trim();
        let (color_part, percent) = match part.rsplit_once(char::is_whitespace) {
            Some((head, tail)) if tail.ends_with('%') => (
                head.trim(),
                Some(tail.trim_end_matches('%').parse::<f32>().ok()?),
            ),
            _ => (part, None),
        };
        Some((percent, parse_color_spec(color_part)?))
    };
    let (p1, c1) = parse_component(&parts[1])?;
    let (p2, c2) = parse_component(&parts[2])?;
    let (w1, w2) = match (p1, p2) {
        (Some(a), Some(b)) => (a, b),
        (Some(a), None) => (a, 100.0 - a),
        (None, Some(b)) => (100.0 - b, b),
        (None, None) => (50.0, 50.0),
    };
    let sum = w1 + w2;
    if w1 < 0.0 || w2 < 0.0 || sum <= 0.0 {
        return None;
    }
    let alpha_scale = (sum / 100.0).min(1.0);
    let mix = |a: u8, b: u8| {
        (((a as f32 * w1 + b as f32 * w2) / sum) * alpha_scale)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Some(RgbColor {
        r: mix(c1.r, c2.r),
        g: mix(c1.g, c2.g),
        b: mix(c1.b, c2.b),
    })
}

/// Paint `text` with the configured theme color for terminal progress output.
/// Accepts any color format or gradient. Returns `text` unchanged when the
/// theme cannot be parsed.
pub fn paint_theme(text: &str, theme_color: &str) -> String {
    let style = theme_text_style(theme_color);
    style_text(text, &style, &[])
}

fn theme_text_style(theme_color: &str) -> TextStyle {
    TextStyle {
        fill: parse_fill_spec(theme_color),
        ..TextStyle::default()
    }
}

/// Style a number so its hue cycles through the rainbow as it grows
/// (full cycle every 60 counts) — for live progress counters.
pub fn paint_counter(count: usize) -> String {
    render_style(
        &Some(style_from_rgb(rainbow_color(count, 60))),
        &count.to_string(),
    )
}

/// Paint a progress line: the counter cycles a rainbow hue, the surrounding
/// text stays in the theme color.
pub fn paint_progress_line(count: usize, author: &str, theme_color: &str, verb: &str) -> String {
    let theme = theme_text_style(theme_color);
    let counter = Some(style_from_rgb(rainbow_color(count, 60)));
    let mut out = String::new();
    out.push_str(&style_text("Cached ", &theme, &[]));
    out.push_str(&render_style(&counter, &count.to_string()));
    out.push_str(&style_text(&format!(" quotes {verb} '"), &theme, &[]));
    out.push_str(&style_text(author, &theme, &[]));
    out.push_str(&style_text("'", &theme, &[]));
    out
}

fn style_from_rgb(color: RgbColor) -> AnsiStyle {
    AnsiStyle::new().fg_color(Some(AnsiColor::Rgb(AnsiRgbColor(
        color.r, color.g, color.b,
    ))))
}

fn render_style(style: &Option<AnsiStyle>, text: &str) -> String {
    match style {
        Some(style) => format!("{}{}{}", style.render(), text, style.render_reset()),
        None => text.to_string(),
    }
}

fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> RgbColor {
    let hue = hue.rem_euclid(360.0) / 360.0;
    let saturation = saturation.clamp(0.0, 1.0);
    let lightness = lightness.clamp(0.0, 1.0);

    if saturation == 0.0 {
        let value = (lightness * 255.0).round() as u8;
        return RgbColor {
            r: value,
            g: value,
            b: value,
        };
    }

    let q = if lightness < 0.5 {
        lightness * (1.0 + saturation)
    } else {
        lightness + saturation - lightness * saturation
    };
    let p = 2.0 * lightness - q;

    let to_rgb = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }

        let channel = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };

        (channel * 255.0).round() as u8
    };

    RgbColor {
        r: to_rgb(hue + 1.0 / 3.0),
        g: to_rgb(hue),
        b: to_rgb(hue - 1.0 / 3.0),
    }
}

fn named_color_rgb(name: &str) -> Option<RgbColor> {
    bright_named_color(name).or_else(|| parse_color_spec(name))
}

fn bright_named_color(name: &str) -> Option<RgbColor> {
    match normalize_token(name).as_str() {
        "brightblack" => Some(RgbColor {
            r: 128,
            g: 128,
            b: 128,
        }),
        "brightred" => Some(RgbColor {
            r: 255,
            g: 85,
            b: 85,
        }),
        "brightgreen" => Some(RgbColor {
            r: 85,
            g: 255,
            b: 85,
        }),
        "brightyellow" => Some(RgbColor {
            r: 255,
            g: 255,
            b: 85,
        }),
        "brightblue" => Some(RgbColor {
            r: 85,
            g: 85,
            b: 255,
        }),
        "brightmagenta" | "brightpurple" => Some(RgbColor {
            r: 255,
            g: 85,
            b: 255,
        }),
        "brightcyan" => Some(RgbColor {
            r: 85,
            g: 255,
            b: 255,
        }),
        "brightwhite" => Some(RgbColor {
            r: 255,
            g: 255,
            b: 255,
        }),
        _ => None,
    }
}

fn box_chars(corners: BoxCorners) -> BoxChars {
    match corners {
        BoxCorners::Pointy => BoxChars {
            top_left: '+',
            top_right: '+',
            bottom_left: '+',
            bottom_right: '+',
            horizontal: '-',
            vertical: '|',
        },
        BoxCorners::Rounded => BoxChars {
            top_left: '╭',
            top_right: '╮',
            bottom_left: '╰',
            bottom_right: '╯',
            horizontal: '─',
            vertical: '│',
        },
    }
}

fn pad_right(value: &str, width: usize) -> String {
    let padding = width.saturating_sub(value.chars().count());
    format!("{value}{}", " ".repeat(padding))
}

fn pad_left(value: &str, width: usize) -> String {
    let padding = width.saturating_sub(value.chars().count());
    format!("{}{value}", " ".repeat(padding))
}

fn find_nested_quote_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut ascii_start = None;
    let mut curly_start = None;

    for (idx, ch) in text.chars().enumerate() {
        match ch {
            '"' => {
                if let Some(start) = ascii_start.take() {
                    ranges.push(start..(idx + 1));
                } else {
                    ascii_start = Some(idx);
                }
            }
            '“' => curly_start = Some(idx),
            '”' => {
                if let Some(start) = curly_start.take() {
                    ranges.push(start..(idx + 1));
                }
            }
            _ => {}
        }
    }

    ranges
}

fn is_supported_gradient_function(name: &str) -> bool {
    matches!(
        normalize_token(name).as_str(),
        "lineargradient"
            | "radialgradient"
            | "conicgradient"
            | "repeatinglineargradient"
            | "repeatingradialgradient"
            | "repeatingconicgradient"
    )
}

fn split_top_level(value: &str, delimiter: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;

    for ch in value.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            _ if ch == delimiter && depth == 0 => {
                parts.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    if !current.is_empty() {
        parts.push(current.trim().to_string());
    }

    parts
}

fn normalize_token(token: &str) -> String {
    token
        .trim()
        .to_ascii_lowercase()
        .replace(['-', '_', ' '], "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        BoxCorners, Config, Layout, default_api_calls_per_minute, default_author_style,
        default_authors, default_box_corners, default_box_style, default_log_file,
        default_max_tries, default_nested_quote_style, default_prefer_cache, default_quote_style,
        default_theme_color,
    };

    fn sample_config() -> Config {
        Config {
            authors: default_authors(),
            theme_color: default_theme_color(),
            quote_style: default_quote_style(),
            author_style: default_author_style(),
            nested_quote_style: default_nested_quote_style(),
            max_tries: default_max_tries(),
            log_file: default_log_file(),
            rainbow_mode: false,
            layout: Layout::Default,
            box_corners: default_box_corners(),
            box_style: default_box_style(),
            prefer_cache: default_prefer_cache(),
            api_calls_per_minute: default_api_calls_per_minute(),
        }
    }

    fn strip_ansi(value: &str) -> String {
        let mut output = String::new();
        let mut chars = value.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' && chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if next == 'm' {
                        break;
                    }
                }
            } else {
                output.push(ch);
            }
        }

        output
    }

    #[test]
    fn parses_supported_color_formats() {
        assert_eq!(
            parse_color_spec("#FF0000"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("rgb(10, 20, 30)"),
            Some(RgbColor {
                r: 10,
                g: 20,
                b: 30
            })
        );
        assert_eq!(
            parse_color_spec("rgba(255, 0, 0, 0.5)"),
            Some(RgbColor { r: 128, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("hsl(120, 100%, 50%)"),
            Some(RgbColor { r: 0, g: 255, b: 0 })
        );
    }

    fn assert_rgb_near(spec: &str, expected: (u8, u8, u8), tol: u8) {
        let got = parse_color_spec(spec).unwrap_or_else(|| panic!("{spec} did not parse"));
        let near = |a: u8, b: u8| a.abs_diff(b) <= tol;
        assert!(
            near(got.r, expected.0) && near(got.g, expected.1) && near(got.b, expected.2),
            "{spec}: got {got:?}, expected approx {expected:?}±{tol}"
        );
    }

    #[test]
    fn parses_every_color_format() {
        // Hex: 3, 4 (alpha), 6, 8 (alpha) digits; alpha multiplies (over black).
        assert_eq!(
            parse_color_spec("#f00"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("#f008"),
            Some(RgbColor { r: 136, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("#ff000080"),
            Some(RgbColor { r: 128, g: 0, b: 0 })
        );
        // Modern rgb/hsl: space-separated, slash alpha, percentages.
        assert_eq!(
            parse_color_spec("rgb(255 0 0)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("rgb(255 0 0 / 50%)"),
            Some(RgbColor { r: 128, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("rgb(100% 0% 0%)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("rgb(255, 0, 0, 0.5)"),
            Some(RgbColor { r: 128, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("hsl(120deg 100% 50%)"),
            Some(RgbColor { r: 0, g: 255, b: 0 })
        );
        assert_eq!(
            parse_color_spec("hsla(120, 100%, 50%, 1)"),
            Some(RgbColor { r: 0, g: 255, b: 0 })
        );
        assert_eq!(
            parse_color_spec("hwb(120 0% 0%)"),
            Some(RgbColor { r: 0, g: 255, b: 0 })
        );
        // Lab/LCH/OKLab/OKLCH/color() (gamut-clamped approximations).
        assert_rgb_near("lab(39.9027% 47.9546 37.3106)", (168, 51, 36), 2);
        assert_rgb_near("lch(39.9027% 60.76 37.87)", (168, 51, 36), 3);
        assert_eq!(
            parse_color_spec("oklch(0.628 0.258 29.23)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_rgb_near("oklch(0.675 0.205 36.8)", (250, 90, 40), 3);
        assert_rgb_near("oklab(0.5 0.1 -0.1)", (129, 69, 154), 4);
        assert_eq!(
            parse_color_spec("color(srgb 1 0 0)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("color(srgb-linear 1 0 0)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        // Named, incl. bright variants that must not flatten to the base color.
        assert_eq!(
            parse_color_spec("tomato"),
            Some(RgbColor {
                r: 255,
                g: 99,
                b: 71
            })
        );
        assert_eq!(
            parse_color_spec("rebeccapurple"),
            Some(RgbColor {
                r: 102,
                g: 51,
                b: 153
            })
        );
        assert_eq!(
            parse_color_spec("brightred"),
            Some(RgbColor {
                r: 255,
                g: 85,
                b: 85
            })
        );
        assert_eq!(
            parse_color_spec("bright-red"),
            Some(RgbColor {
                r: 255,
                g: 85,
                b: 85
            })
        );
        assert_eq!(
            parse_color_spec("BRIGHTBLUE"),
            Some(RgbColor {
                r: 85,
                g: 85,
                b: 255
            })
        );
        // ANSI 256-color palette.
        assert_eq!(
            parse_color_spec("ansi256(196)"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("ansi256(0)"),
            Some(RgbColor { r: 0, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("ansi256(16)"),
            Some(RgbColor { r: 0, g: 0, b: 0 })
        );
        assert_eq!(
            parse_color_spec("ansi256(231)"),
            Some(RgbColor {
                r: 255,
                g: 255,
                b: 255
            })
        );
        assert_eq!(
            parse_color_spec("ansi256(255)"),
            Some(RgbColor {
                r: 238,
                g: 238,
                b: 238
            })
        );
        assert_eq!(parse_color_spec("ansi256(256)"), None);
        assert_eq!(parse_color_spec("ansi256(-1)"), None);
        // color-mix in sRGB.
        assert_eq!(
            parse_color_spec("color-mix(in srgb, red 50%, blue)"),
            Some(RgbColor {
                r: 128,
                g: 0,
                b: 128
            })
        );
        assert_eq!(
            parse_color_spec("color-mix(in srgb, #ff0000 25%, #0000ff 25%)"),
            Some(RgbColor { r: 64, g: 0, b: 64 })
        );
        assert_eq!(
            parse_color_spec("color-mix(in srgb, red 0%, blue 0%)"),
            None
        );
        // Invalid inputs stay invalid.
        assert_eq!(parse_color_spec("banana"), None);
        assert_eq!(parse_color_spec(""), None);
        assert_eq!(parse_color_spec("rgb(1, 2)"), None);
        assert_eq!(parse_color_spec("#12345"), None);
    }

    #[test]
    fn parses_gradient_style_token() {
        let fill = parse_fill_spec("linear-gradient(#ff0000, rgb(0, 255, 0), hsl(240, 100%, 50%))");
        assert!(matches!(fill, Some(Fill::Gradient(stops)) if stops.len() == 3));
    }

    #[test]
    fn parses_css_inspired_gradient_variants() {
        let radial_fill = parse_fill_spec(
            "radial-gradient(circle at center, #ff0000 0%, rgb(0, 255, 0) 50%, blue 100%)",
        );
        assert!(matches!(radial_fill, Some(Fill::Gradient(stops)) if stops.len() == 3));

        let conic_fill = parse_fill_spec(
            "conic-gradient(from 90deg at center, red 0deg, yellow 120deg, blue 240deg)",
        );
        assert!(matches!(conic_fill, Some(Fill::Gradient(stops)) if stops.len() == 3));

        let repeating_fill = parse_fill_spec(
            "repeating-radial-gradient(circle, hsl(0, 100%, 50%) 0 10%, hsl(240, 100%, 50%) 10% 20%)",
        );
        assert!(matches!(repeating_fill, Some(Fill::Gradient(stops)) if stops.len() == 2));
    }

    #[test]
    fn extracts_color_prefix_from_gradient_stop() {
        let stop = |spec: &str| take_color_prefix(spec).and_then(|p| parse_color_spec(&p));
        assert_eq!(
            stop("rgb(255, 0, 0) 25%"),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(stop("blue 10% 90%"), Some(RgbColor { r: 0, g: 0, b: 255 }));
        assert_eq!(stop("to right"), None);
    }

    #[test]
    fn parses_background_style_tokens() {
        let style = parse_style_spec("bg:rgb(1, 2, 3)");
        assert_eq!(style.bg, Some(Fill::Solid(RgbColor { r: 1, g: 2, b: 3 })));
        assert_eq!(style.fill, None);

        let style = parse_style_spec("on:linear-gradient(#000, #fff),fg:red");
        assert_eq!(
            style.fill,
            Some(Fill::Solid(RgbColor { r: 255, g: 0, b: 0 }))
        );
        assert!(matches!(style.bg, Some(Fill::Gradient(ref stops)) if stops.len() == 2));

        let style = parse_style_spec("BACKGROUND:#112233,color:blue");
        assert_eq!(
            style.bg,
            Some(Fill::Solid(RgbColor {
                r: 17,
                g: 34,
                b: 51
            }))
        );
        assert_eq!(
            style.fill,
            Some(Fill::Solid(RgbColor { r: 0, g: 0, b: 255 }))
        );

        // Malformed bg leaves fg and decorations untouched.
        let style = parse_style_spec("bold,bg:banana,red");
        assert!(style.decorations.bold);
        assert_eq!(style.bg, None);
        assert_eq!(
            style.fill,
            Some(Fill::Solid(RgbColor { r: 255, g: 0, b: 0 }))
        );
    }

    #[test]
    fn renders_background_and_nested_background_override() {
        let mut config = sample_config();
        config.quote_style = "bg:#0000ff".to_string();
        config.nested_quote_style = "bg:#00ff00".to_string();
        let rendered = render_output(&config, r#"He said "hi" today"#, "Author");
        assert!(rendered.contains("48;2;0;0;255"), "{rendered:?}");
        assert!(rendered.contains("48;2;0;255;0"), "{rendered:?}");
    }

    #[test]
    fn renders_gradient_background_alongside_gradient_foreground() {
        let mut config = sample_config();
        config.quote_style =
            "linear-gradient(#ff0000, #0000ff),bg:linear-gradient(#000000, #ffffff)".to_string();
        config.theme_color = "#00ff00".to_string();
        let rendered = render_output(&config, "Hello world", "Author");
        assert!(rendered.contains("48;2;0;0;0"));
        assert!(rendered.contains("48;2;255;255;255"));
    }

    #[test]
    fn paint_theme_renders_gradient_and_any_format() {
        let painted = paint_theme("hello", "linear-gradient(#ff0000, #0000ff)");
        assert!(painted.contains("38;2;255;0;0"), "{painted:?}");
        assert!(painted.contains("38;2;0;0;255"), "{painted:?}");

        let painted = paint_theme("hello", "oklch(0.628 0.258 29.23)");
        assert!(painted.contains("38;2;255;0;0"), "{painted:?}");

        assert_eq!(paint_theme("hello", "banana"), "hello");
    }

    #[test]
    fn default_layout_adds_space_after_dash() {
        let rendered = render_output(&sample_config(), "Hello", "Author");
        assert!(strip_ansi(&rendered).contains("- Author"));
    }

    #[test]
    fn box_layout_supports_rounded_corners() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        config.box_corners = BoxCorners::Rounded;

        let rendered = render_output(&config, "Hi", "Author");
        assert!(rendered.contains('╭'));
        assert!(rendered.contains('╯'));
        assert!(rendered.contains('│'));
    }

    #[test]
    fn box_layout_styles_border_when_box_style_set() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        config.box_style = "#ff0000".to_string();
        let rendered = render_output(&config, "Hi", "Author");
        assert!(rendered.contains("38;2;255;0;0"), "{rendered:?}");

        let mut config = sample_config();
        config.layout = Layout::Box;
        config.box_style = "bg:linear-gradient(#000,#fff)".to_string();
        let rendered = render_output(&config, "Hi", "Author");
        assert!(rendered.contains("48;2;255;255;255"), "{rendered:?}");
    }

    #[test]
    fn box_layout_default_border_is_unstyled() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        let rendered = render_output(&config, "Hi", "Author");
        assert!(rendered.lines().next().unwrap().starts_with('+'));
    }

    #[test]
    fn box_layout_does_not_treat_outer_quotes_as_nested() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        config.nested_quote_style = "#ff0000".to_string();
        let rendered = render_output(&config, "Hello world", "Author");
        assert!(!rendered.contains("38;2;255;0;0"), "{rendered:?}");
        assert!(rendered.contains("38;2;183;255;250"), "{rendered:?}");
    }

    #[test]
    fn box_layout_styles_actual_nested_quotes() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        config.nested_quote_style = "#ff0000".to_string();
        let rendered = render_output(&config, r#"He said "hi" today"#, "Author");
        assert!(rendered.contains("38;2;255;0;0"), "{rendered:?}");
        assert!(rendered.contains("38;2;183;255;250"), "{rendered:?}");
    }

    #[test]
    fn box_layout_styles_nested_quote_on_last_wrapped_line() {
        let mut config = sample_config();
        config.layout = Layout::Box;
        config.nested_quote_style = "#ff0000".to_string();
        let quote = format!(
            "{} He said \"hi\" softly {}",
            "filler words here ".repeat(8),
            "tail words follow ".repeat(3)
        );
        let rendered = render_output(&config, &quote, "Author");
        assert!(rendered.contains("38;2;255;0;0"), "{rendered:?}");
        assert!(rendered.contains("38;2;183;255;250"), "{rendered:?}");
    }

    #[test]
    fn default_layout_does_not_treat_outer_quotes_as_nested() {
        let mut config = sample_config();
        config.nested_quote_style = "#ff0000".to_string();
        let rendered = render_output(&config, "Hello world", "Author");
        assert!(!rendered.contains("38;2;255;0;0"), "{rendered:?}");
    }

    #[test]
    fn box_layout_wraps_long_quotes() {
        const MAX_WIDTH: usize = 20;
        let quote = "a".repeat((MAX_WIDTH * 2) + 10);

        let lines = wrap_text_lines(&quote, MAX_WIDTH);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|line| line.chars().count() <= MAX_WIDTH));
    }

    #[test]
    fn wraps_long_unbroken_words() {
        let lines = wrap_text_lines("abcdefghij", 4);
        assert_eq!(lines, vec!["abcd", "efgh", "ij"]);
    }

    #[test]
    fn wraps_text_on_word_boundaries() {
        let lines = wrap_text_lines("one two three four", 7);
        assert_eq!(lines, vec!["one two", "three", "four"]);
    }

    #[test]
    fn finds_nested_quote_ranges() {
        assert_eq!(find_nested_quote_ranges(r#"He said "hi""#), vec![8..12]);
    }
}
