use super::*;
use crate::data::Data;

pub const CAST: [(&str, &str, &str, &str); 3] = [
    ("leetcode", "LeetCode", "Knight", GOLD),
    ("codechef", "CodeChef", "Mage", LILAC),
    ("gfg", "GeeksforGeeks", "Ranger", MINT),
];

pub fn sprite(id: &str) -> &'static str {
    match id {
        "leetcode" => include_str!("../../art/knight.svg.in"),
        "codechef" => include_str!("../../art/mage.svg.in"),
        "gfg" => include_str!("../../art/ranger.svg.in"),
        _ => unreachable!("unknown player"),
    }
}

// The hero is a control panel in both layouts. The skyline stays behind
// the character and the left side stays dark enough for the copper traces.
fn stage() -> Result<String> {
    let mut art = format!(
        r##"<defs>
<linearGradient id="dusk" x2="0" y2="1"><stop stop-color="{PANEL}"/><stop offset="1" stop-color="{PANEL}" stop-opacity="0"/></linearGradient>
<linearGradient id="shade"><stop stop-color="{PANEL}"/><stop offset=".375" stop-color="{PANEL}" stop-opacity=".98"/><stop offset=".54" stop-color="{PANEL}" stop-opacity="0"/></linearGradient>
<pattern id="mesh" patternUnits="userSpaceOnUse" width="22" height="22"><circle cx="1.5" cy="1.5" r="1.1" fill="#9dadbf" opacity=".105"/></pattern>
</defs>
<rect width="1200" height="480" fill="{PANEL}"/>
<g transform="translate(0 100)">{}</g>
<rect y="99" width="1200" height="175" fill="url(#dusk)"/>
<rect width="1200" height="480" fill="url(#shade)"/>
<rect width="1200" height="480" fill="url(#mesh)"/>
<g transform="translate(662 159) scale(.83)"><g class="idle">{}</g></g>"##,
        scene("delhi")?,
        engine::crystal()?
    );
    for i in 1..68 {
        let x = 567 + (i * 613 + i * i * 33) % 620;
        let y = (i * 97 + i * i * 31) % 207;
        art += &format!(r#"<circle cx="{x}" cy="{y}" r="1.2" fill="{INK}" opacity=".58"/>"#);
    }
    Ok(art)
}

pub fn skyline() -> Result<Image> {
    Ok(svg(
        1200,
        480,
        "A pirate on the rooftops of Delhi at dusk.",
        stage()?,
    ))
}

pub fn hero(p: &Profile, narrow: bool) -> Result<Image> {
    let (w, h, left, dx, dy) = if narrow {
        (640, 880, 40, -535, 400)
    } else {
        (1200, 480, 51, 0, 0)
    };
    let mut s = format!(
        r##"<defs>
<clipPath id="portrait"><circle cx="23" cy="23" r="22"/></clipPath>
<clipPath id="banner"><rect x="1" y="1" width="{}" height="{}" rx="18"/></clipPath>
</defs><g clip-path="url(#banner)">
<rect width="{w}" height="{h}" fill="{PANEL}"/>
<g transform="translate({dx} {dy})">{}</g>"##,
        w - 2,
        h - 2,
        stage()?
    );
    let mut hud = format!(
        r##"<image href="{}" width="46" height="46" clip-path="url(#portrait)"/>"##,
        avatar()
    );
    hud += &text(58, 31, &format!("@{}", p.github), Label, 24, 155, GOLD);
    for i in 0..3 {
        hud += &group(223+i*29,12,r##"<path transform="scale(.8)" fill="#ef806c" d="M4 0H12V4H16V0H24V4H28V14H24V18H20V22H16V26H12V22H8V18H4V14H0V4H4Z"/>"##.into());
    }
    s += &group(left, 39, hud);
    s += &group(left, 114, wordmark(&p.name)?);
    s += &text(left, 316, &p.tagline, Signature, DISPLAY, 525, INK);
    let lx = w - 224;
    s += &group(
        lx,
        49,
        format!(
            r##"<path fill="none" stroke="{MINT}" stroke-width="2.3" d="M9 23S0 14 0 9a9 9 0 1 1 18 0Q18 14 9 23Z"/><circle cx="9" cy="9" r="3" fill="{MINT}"/>"##
        ),
    );
    s += &text(lx + 30, 68, &p.location, Label, DISPLAY, 175, BODY);
    let play = format!(
        r##"<rect width="246" height="64" rx="13" fill="{GOLD}"/>
<path d="M29 20L48 32L29 44Z" fill="{PANEL}"/>"##
    ) + &text(68, 41, "Start game", Label, DISPLAY, 155, PANEL);
    s += &group(left, 361, play);
    s += &format!(
        r##"</g><rect x="1" y="1" width="{}" height="{}" rx="18" stroke="#293541" stroke-width="2" fill="none"/>"##,
        w - 2,
        h - 2
    );
    Ok(svg(
        w,
        h,
        &format!(
            "{} (@{}) · {}. {} Start game — choose a character.",
            p.name, p.github, p.location, p.tagline
        ),
        s,
    ))
}

fn podium(id: &str, accent: &str) -> String {
    let art = sprite(id);
    format!(
        r##"<defs><radialGradient id="aura">
<stop stop-color="{accent}" stop-opacity=".24"/><stop offset="1" stop-color="{accent}" stop-opacity="0"/></radialGradient></defs>
<circle r="159" fill="url(#aura)"/>
<g fill="none" stroke="{accent}" opacity=".3">
<circle r="109" stroke-width="2" stroke-dasharray="3 10"/>
<path d="M-86-47A98 98 0 0 1 76-62M89 41A98 98 0 0 1 20 96" stroke-width="3"/>
</g>
<g fill="{accent}"><circle cx="-86" cy="-47" r="4"/><circle cx="89" cy="41" r="4"/></g>
<ellipse cy="91" rx="88" ry="16" fill="#0d141c" stroke="{accent}" stroke-width="2" stroke-opacity=".62"/>
<ellipse cy="91" rx="61" ry="10" fill="{accent}" opacity=".15"/>
<g class="idle"><g transform="translate(-100 -102) scale(5.6)" shape-rendering="crispEdges">{art}</g></g>"##
    )
}

pub fn character(data: &Data, index: usize, narrow: bool) -> Result<Image> {
    let (id, name, class, accent) = CAST[index];
    let (w, x) = card_column(narrow);
    let (h, cx, cy, scale) = if narrow {
        (200, 128, 88, 0.30)
    } else {
        (176, 320, 88, 0.54)
    };
    let mut s = card_frame(w, h, accent);
    s += &format!(
        r#"<g transform="translate({cx} {cy}) scale({scale})">{}</g>"#,
        podium(id, accent)
    );
    let (title_y, icon, inset) = if narrow {
        (24, 0.48, 8)
    } else {
        (40, 0.72, 12)
    };
    s += &group(
        x + inset,
        title_y - if narrow { 5 } else { 8 },
        format!(r#"<g transform="scale({icon})">{}</g>"#, logo(id)),
    );
    s += &text(
        x + if narrow { 24 } else { 32 },
        title_y,
        name,
        Title,
        if narrow { REGULAR } else { DISPLAY },
        if narrow { 116 } else { 216 },
        INK,
    );
    let metric = match id {
        "leetcode" => data.leetcode.as_ref().map(|v| {
            (
                v.all.to_string(),
                "solved",
                format!("{} easy · {} med · {} hard", v.easy, v.medium, v.hard),
            )
        }),
        "codechef" => data.codechef.as_ref().map(|v| {
            (
                v.solved.to_string(),
                "solved",
                v.rating
                    .filter(|&r| r > 0)
                    .map_or_else(|| "Unrated".to_owned(), |r| format!("Rating {r}")),
            )
        }),
        _ => data
            .gfg
            .as_ref()
            .map(|v| (v.solved.to_string(), "solved", format!("Score {}", v.score))),
    };
    let (value, unit, detail) =
        metric.unwrap_or_else(|| ("View profile".into(), "", String::new()));
    let width = if narrow { 72 } else { 224 };
    let role_y = if narrow { 120 } else { 72 };
    s += &text(
        x,
        role_y,
        &class.to_ascii_uppercase(),
        Label,
        if narrow { SMALL } else { REGULAR },
        width,
        accent,
    );
    if narrow {
        s += &text(x, 72, &value, Metric, DISPLAY, width, INK);
        s += &text(x, 96, unit, Body, SMALL, width, BODY);
    } else {
        let cap = if unit.is_empty() { width } else { 112 };
        s += &text(x, 112, &value, Metric, DISPLAY, cap, INK);
        if !unit.is_empty() {
            let advance = f64::from(fit(&value, Metric, DISPLAY, cap)) * advance(&value, Metric);
            let offset = (advance / UNIT as f64).ceil() as i32 * UNIT + UNIT;
            s += &text(x + offset, 112, unit, Body, REGULAR, width - offset, BODY);
        }
    }
    if narrow {
        s += r##"<path d="M16 136H160" stroke="#2d4459"/>"##;
    }
    if let (Some(lc), "leetcode") = (&data.leetcode, id) {
        for (i, (name, count, color)) in [
            ("Easy", lc.easy, MINT),
            ("Med", lc.medium, GOLD),
            ("Hard", lc.hard, "#ff978c"),
        ]
        .into_iter()
        .enumerate()
        {
            if narrow {
                let center = 40 + i as i32 * 48;
                s += &label(center, 160, name, Label, SMALL, 40, color, "middle");
                s += &label(
                    center,
                    184,
                    &count.to_string(),
                    Metric,
                    REGULAR,
                    40,
                    INK,
                    "middle",
                );
            } else {
                let dx = x + i as i32 * 80;
                s += &text(
                    dx,
                    152,
                    &format!("{name} {count}"),
                    Label,
                    REGULAR,
                    72,
                    color,
                );
            }
        }
    } else if narrow {
        s += &label(w / 2, 176, &detail, Label, SMALL, w - 2 * x, BODY, "middle");
    } else {
        s += &text(x, 152, &detail, Label, REGULAR, width, BODY);
    }
    Ok(svg(
        w,
        h,
        &format!("{name} — {class}. {value} {unit}. {detail}"),
        s,
    ))
}

pub fn section(title: &str, narrow: bool) -> Result<Image> {
    let w = if narrow { 400 } else { 864 };
    let inset = if narrow { 8 } else { 32 };
    let mut s = format!(r##"<rect width="{w}" height="56" rx="12" fill="#0d131e"/>"##);
    s += &text(inset, 36, title, Title, DISPLAY, 368, INK);
    Ok(svg(w, 56, title, s))
}
