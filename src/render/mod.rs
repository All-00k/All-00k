mod air;
mod menu;
mod stats;
pub use menu::{character, hero, section, skyline, sprite, CAST};
pub use stats::{activity, recent};

use crate::{
    data::{Profile, Project},
    engine, Result,
};
use base64::{engine::general_purpose::STANDARD, Engine};
pub const TYPOGRAPHY: &str = include_str!("../typography.css");

const INK: &str = "#e6edf3";
const BODY: &str = "#b6c2cf";
const DIM: &str = "#9aa7b4";
const MINT: &str = "#48d8c4";
const GOLD: &str = "#f1bb5f";
const LILAC: &str = "#b4a5ff";
const SKY: &str = "#80c1fa";
const PANEL: &str = "#0e1c2b";
pub const CIRCUIT: &str = include_str!("../../art/circuit.svg.in");
const SPRITE: &str = include_str!("../../art/pirate.svg.in");

pub const BRANDS: [(&str, &str); 3] = [
    ("linkedin", "LinkedIn"),
    ("hackerrank", "HackerRank"),
    ("demo", "CodeArena"),
];
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
#[derive(Clone)]
pub struct Image {
    pub width: i32,
    pub height: i32,
    pub alt: String,
    pub svg: String,
}

impl Image {
    // Each SVG has an independent animation clock inside <img>. Include
    // the reduced-motion poses and remove even the decorative SMIL loops.
    pub fn still(&self) -> Result<Image> {
        let doc = roxmltree::Document::parse(&self.svg)?;
        let mut frame = self.clone();
        let clocks = doc
            .descendants()
            .filter(|n| {
                matches!(
                    n.tag_name().name(),
                    "animate" | "animateTransform" | "animateMotion"
                )
            })
            .map(|n| n.range())
            .collect::<Vec<_>>();
        for range in clocks.into_iter().rev() {
            frame.svg.replace_range(range, "");
        }
        frame.svg = frame
            .svg
            .replace(
                "@media(prefers-reduced-motion:no-preference)",
                "@media not all",
            )
            .replace("@media(prefers-reduced-motion:reduce)", "@media all");
        Ok(frame)
    }
}

fn svg(w: i32, h: i32, alt: &str, body: String) -> Image {
    let title = esc(alt);
    let typography = TYPOGRAPHY;
    let source = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{title}">
<title>{title}</title>
<style>
{typography}
.still-player,.current{{display:none}}
@media(prefers-reduced-motion:no-preference){{
@keyframes flow{{from{{stroke-dashoffset:0}}to{{stroke-dashoffset:-731}}}}
.pulse use{{animation:flow 9s linear infinite}}
.pulse use:nth-child(2){{animation-delay:-3s}}
.pulse use:nth-child(3){{animation-delay:-6s}}
@keyframes breathe{{to{{transform:translateY(.65px)}}}}
@keyframes ready{{0%,68%,100%{{transform:rotate(-1deg)}}82%{{transform:rotate(-23deg)}}}}
.breathe{{animation:breathe 1.85s ease-in-out infinite alternate}}
.wrist{{transform-origin:1px 2px;animation:ready 6.6s ease-in-out infinite}}
@keyframes float{{to{{transform:translateY(-5px)}}}}
@keyframes twinkle{{from{{opacity:.26}}to{{opacity:.92}}}}
@keyframes charge{{0%{{stroke-dashoffset:20}}28%,100%{{stroke-dashoffset:-104}}}}
.current{{display:inline;stroke:#48e6d3;stroke-width:3.6;stroke-dasharray:16 120;stroke-dashoffset:20;animation:charge 5s linear infinite;filter:drop-shadow(0 0 3px #37cebc)}}
.idle{{animation:float 2.4s ease-in-out infinite alternate}}
.glint{{animation:twinkle 2.8s ease-in-out infinite alternate}}
}}
@media(prefers-reduced-motion:reduce){{.motion{{display:none}}.still-player{{display:inline}}}}
</style>
{body}
</svg>
"##
    );
    Image {
        width: w,
        height: h,
        alt: alt.to_owned(),
        svg: source,
    }
}

fn group(x: i32, y: i32, body: String) -> String {
    format!(r#"<g transform="translate({x} {y})">{body}</g>"#)
}
fn frame(w: i32, h: i32) -> String {
    format!(
        r##"<rect x="1" y="1" width="{}" height="{}" rx="18" fill="{PANEL}" stroke="#2a4054" stroke-width="2"/>"##,
        w - 2,
        h - 2
    )
}

#[derive(Clone, Copy)]
enum Face {
    Title,
    Body,
    Label,
    Metric,
    Signature,
}
use Face::*;

const SMALL: i32 = 12;
const REGULAR: i32 = 16;
const DISPLAY: i32 = 24;

// Choose a smaller step for a long label. Never generate a fourth size.
fn advance(text: &str, face: Face) -> f64 {
    text.chars()
        .map(|c| match face {
            Metric if c.is_ascii_digit() => 0.59,
            Title if c.is_ascii_lowercase() => 0.52,
            _ => match c {
                ' ' | '.' | ',' | 'i' | 'l' | '!' | ':' | '\'' | '’' | '·' => 0.29,
                't' | 'f' | 'r' | 'j' | 'I' | '-' | '(' | ')' => 0.4,
                'w' | 'm' | 'M' | 'W' | '@' => 0.93,
                _ if !c.is_ascii() => 1.0,
                _ if c.is_ascii_uppercase() => 0.75,
                _ => 0.59,
            },
        })
        .sum()
}
fn fit(text: &str, face: Face, cap: i32, width: i32) -> i32 {
    let units = advance(text, face);
    [DISPLAY, REGULAR, SMALL]
        .into_iter()
        .find(|&px| px <= cap && units * f64::from(px) <= f64::from(width))
        .unwrap_or(SMALL)
}

#[allow(clippy::too_many_arguments)]
fn label(
    x: i32,
    y: i32,
    s: &str,
    face: Face,
    cap: i32,
    width: i32,
    color: &str,
    anchor: &str,
) -> String {
    let size = fit(s, face, cap, width);
    let (class, weight) = match face {
        Title => ("heading", 400),
        Body => ("body", 300),
        Label => ("label", 300),
        Metric => ("metric", 300),
        Signature => ("signature", 400),
    };
    let length = if advance(s, face) * f64::from(size) > f64::from(width) {
        format!(r#" textLength="{width}" lengthAdjust="spacingAndGlyphs""#)
    } else {
        String::new()
    };
    format!(
        r#"<text class="{class}" x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}" data-max="{width}" fill="{color}"{length}>{}</text>"#,
        esc(s)
    )
}
fn text(x: i32, y: i32, s: &str, face: Face, cap: i32, width: i32, color: &str) -> String {
    label(x, y, s, face, cap, width, color, "start")
}
// Keep the lettering identical inside GitHub images and the HTML heading.
pub fn wordmark(name: &str) -> Result<String> {
    let name = name.trim();
    let (top, bottom) = name.rsplit_once(' ').unwrap_or((name, ""));
    let mut out = String::from(
        r##"<defs>
<marker id="pin" markerWidth="12" markerHeight="12" refX="6" refY="6" markerUnits="userSpaceOnUse">
<circle cx="6" cy="6" r="4" fill="#111821" stroke="#efb85e" stroke-width="2.1"/>
</marker>
</defs>"##,
    );
    for (row, line) in [top, bottom].iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let y = 6 + row as i32 * 79;
        let caps = line.to_ascii_uppercase();
        if !caps.bytes().all(|c| c.is_ascii_uppercase() || c == b' ') {
            out += &text(3, y + 54, line, Title, DISPLAY, 538, GOLD);
            continue;
        }
        let units = caps
            .bytes()
            .map(|c| if c == b' ' { 28 } else { 56 })
            .sum::<i32>()
            - 16;
        let scale = (530.0 / f64::from(units.max(1))).min(1.04);
        out += &format!(
            r##"<g transform="translate(7 {y}) scale({scale:.5})" fill="none" stroke="#e7ae51" stroke-width="3.1" stroke-linejoin="round" stroke-linecap="round">{}</g>"##,
            engine::circuit(&caps)?
        );
    }
    Ok(out)
}

pub fn avatar() -> String {
    format!(
        "data:image/png;base64,{}",
        STANDARD.encode(include_bytes!("../../assets/arena-player.png"))
    )
}

fn scene(id: &str) -> Result<String> {
    let src = match id {
        "arena" => include_str!("../../art/arena.svg.in"),
        "air" => return air::scene(),
        "voice" => include_str!("../../art/voice.svg.in"),
        "jump" => include_str!("../../art/jump.svg.in"),
        "form" => include_str!("../../art/form.svg.in"),
        "delhi" => include_str!("../../art/delhi.svg.in"),
        _ => return Err(format!("No scene for {id}").into()),
    };
    if src.contains("<!-- player -->") {
        Ok(format!(
            "{SPRITE}{}",
            src.replace("<!-- player -->", &engine::player(id)?)
        ))
    } else if id == "arena" {
        Ok(src.replace("{{avatar}}", &avatar()))
    } else {
        Ok(src.to_string())
    }
}

fn logo(id: &str) -> &'static str {
    match id {
        "menu" => {
            r##"<path d="M-10 0 0-10 10 0M0-10V11" fill="none" stroke="#e7ae51" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"##
        }
        "characters" => {
            r##"<g fill="none" stroke="#e7ae51" stroke-width="2.5"><circle cy="-6" r="6"/><path d="M-11 12v-3a11 7 0 0 1 22 0v3Z"/></g>"##
        }
        "gameplay" => {
            r##"<g stroke="#48d8c4" stroke-width="2.5" fill="none" stroke-linecap="round"><path d="M-10-8Q-6-11 0-8Q8-12 11-6L15 7Q15 13 10 11L5 6H-5L-10 11Q-16 12-15 6Z"/><path d="M-9 0h6M-6-3v6M4 1h.4M8-2h.4"/></g>"##
        }
        "stats" => {
            r##"<path stroke="#80c1fa" stroke-width="5" stroke-linecap="round" d="M-9 10V0M0 10V-11M9 10V-5"/>"##
        }
        "links" => {
            r##"<g stroke="#e7ae51" fill="none" stroke-width="2.4" stroke-linecap="round"><path d="M-3-4 3-10A6 6 0 0 1 11-2L5 4M3 4-3 10A6 6 0 0 1-11 2L-5-4M-5 5 5-5"/></g>"##
        }
        "linkedin" => {
            r##"<rect x="-13" y="-13" width="26" height="26" rx="4" fill="#70baff"/><text x="0" y="8" font-weight="300" text-anchor="middle" font-size="24" fill="#101023">in</text>"##
        }
        "leetcode" => {
            r##"<path d="M5 -13-9 1Q-13 5-8 10L-5 12Q0 16 6 10" fill="none" stroke="#ffb441" stroke-width="4"/><path d="M-2 3H11M-6-2Q0-9 7-3" fill="none" stroke="#f3f7ff" stroke-width="3"/>"##
        }
        "gfg" => {
            r##"<path d="M-3-5A7 7 0 1 0-1 0H-9M3-5A7 7 0 1 1 1 0H9M-4 0H5" fill="none" stroke="#51dc93" stroke-width="3"/>"##
        }
        "hackerrank" => {
            r##"<path d="M0-14 13-7V7L0 14-13 7V-7Z" fill="#48da9d"/><text x="0" y="7" font-size="16" font-weight="300" text-anchor="middle" fill="#101023">H</text>"##
        }
        "codechef" => {
            r##"<path d="M-9 6V1A5 5 0 0 1-6-9Q0-16 6-9A5 5 0 0 1 9 1V6ZM-9 10H9" fill="none" stroke="#efad84" stroke-width="3"/>"##
        }
        _ => {
            r##"<path d="M-7-6-13 0-7 6M7-6 13 0 7 6M3-11-3 11" fill="none" stroke="#5fe8df" stroke-width="3"/>"##
        }
    }
}
pub fn button(id: &str, name: &str) -> Image {
    let w = if matches!(id, "characters" | "gameplay" | "stats" | "links" | "menu") {
        172
    } else {
        152
    };
    // Center the icon and caption together. Gravitica Light is narrower
    // than the conservative advance used to fit fallback text.
    let caption = (advance(name, Label) * f64::from(REGULAR) * 0.78).round() as i32;
    let offset = (w - 64 - caption) / 2;
    let body = format!(
        r##"<rect x="1" y="1" width="{}" height="48" rx="12" fill="{PANEL}" stroke="#303e4d" stroke-width="2"/><g transform="translate({} 25) scale(.85)">{}</g>"##,
        w - 2,
        26 + offset,
        logo(id)
    ) + &text(46 + offset, 31, name, Label, REGULAR, w - 48, INK);
    svg(w, 50, name, body)
}

// Shared 8-point grid. Each pair uses the same column width and inset
// for the character names, project titles, captions and gameplay windows.
const UNIT: i32 = 8;
fn card_column(narrow: bool) -> (i32, i32) {
    if narrow {
        (22 * UNIT, 2 * UNIT)
    } else {
        (52 * UNIT, 3 * UNIT)
    }
}

fn card_frame(w: i32, h: i32, accent: &str) -> String {
    let radius = if w == card_column(true).0 { 8 } else { 16 };
    let sx = w as f32 / 620.0;
    let sy = h as f32 / 500.0;
    format!(
        r##"<defs>
<linearGradient id="surface" x2="1" y2="1"><stop stop-color="#112231"/><stop offset="1" stop-color="#0d1625"/></linearGradient>
<linearGradient id="boardFade"><stop offset=".35" stop-color="black"/><stop offset="1" stop-color="white"/></linearGradient>
<mask id="fadeMask"><rect width="{w}" height="{h}" rx="{radius}" fill="url(#boardFade)"/></mask>
</defs>
<rect x=".5" y=".5" width="{}" height="{}" rx="{radius}" fill="url(#surface)" stroke="#30465a"/>
<g mask="url(#fadeMask)" opacity=".22" color="{accent}"><g transform="translate({w} 0) scale(-{sx} {sy})">{CIRCUIT}</g></g>"##,
        w - 1,
        h - 1
    )
}

// Reflow text for each column instead of shrinking a desktop-sized caption.
fn lines(value: &str, separator: &str, columns: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for part in value
        .split(separator)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(row) = rows.last_mut() {
            if row.chars().count() + separator.chars().count() + part.chars().count() <= columns {
                row.push_str(separator);
                row.push_str(part);
                continue;
            }
        }
        rows.push(part.to_owned());
    }
    rows
}

pub fn project(item: &Project, wide: bool, level: usize) -> Result<Image> {
    let accent = match item.id.as_str() {
        "arena" => MINT,
        "air" => SKY,
        "voice" => LILAC,
        "jump" => GOLD,
        _ => MINT,
    };
    let (w, x) = card_column(!wide);
    let (h, top, ty, level_y) = if wide {
        (320, 152, 40, 40)
    } else {
        (248, 176, 48, 24)
    };
    let mut s = card_frame(w, h, accent);
    s += &text(
        x,
        ty,
        &item.name,
        Title,
        if wide { DISPLAY } else { REGULAR },
        if wide { 280 } else { w - 2 * x },
        INK,
    );
    s += &label(
        if wide { w - x } else { x },
        level_y,
        &format!("LVL {level:02}"),
        Label,
        if wide { REGULAR } else { SMALL },
        80,
        accent,
        if wide { "end" } else { "start" },
    );
    let tw = w - 2 * x;
    let copy = if wide {
        item.copy.clone()
    } else {
        lines(&item.copy.join(" "), " ", 22)
    };
    let tools = lines(&item.tools, " · ", if wide { 42 } else { 22 });
    let scale = tw as f64 / 584.;
    let line_height = if wide { 24 } else { 16 };
    let stack_start = top - line_height * tools.len() as i32;
    let body_y = 72;
    let step = ((stack_start - body_y - UNIT) / copy.len().max(1) as i32).min(line_height);
    let cap = copy
        .iter()
        .map(|s| fit(s, Body, if wide { REGULAR } else { SMALL }, tw))
        .min()
        .unwrap_or(REGULAR);
    for (i, line) in copy.iter().enumerate() {
        s += &text(x, body_y + i as i32 * step, line, Body, cap, tw, BODY);
    }
    for (i, line) in tools.iter().enumerate() {
        s += &text(
            x,
            stack_start + i as i32 * line_height,
            line,
            Label,
            if wide { REGULAR } else { SMALL },
            tw,
            DIM,
        );
    }
    let art = scene(&item.id)?;
    s += &format!(
        r##"<defs><clipPath id="window"><rect width="584" height="224" rx="10"/></clipPath></defs>
<g transform="translate({x} {top}) scale({scale:.5})" clip-path="url(#window)">{art}</g>"##
    );
    let description = if item.id == "air" {
        " A pirate jumps between five locations on a Delhi map. His phone shows a sample AQI forecast for each stop."
    } else {
        ""
    };
    Ok(svg(
        w,
        h,
        &format!(
            "Level {level:02} · {} — {} {}.{description} Open repository.",
            item.name,
            item.copy.join(" "),
            item.tools
        ),
        s,
    ))
}
