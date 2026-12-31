use super::*;
use crate::data::Data;

pub const CAST: [(&str, &str, &str, &str); 3] = [
    ("leetcode", "LeetCode", "Knight", GOLD),
    ("hackerrank", "HackerRank", "Mage", LILAC),
    ("gfg", "GeeksforGeeks", "Ranger", MINT),
];

pub fn sprite(id: &str) -> &'static str {
    match id {
        "leetcode" => include_str!("../../art/knight.svg.in"),
        "hackerrank" => include_str!("../../art/mage.svg.in"),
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
<g transform="translate(0 56)" opacity=".65">{}</g>"##,
        scene("delhi")?,
        sparkles()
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
    hud += &text(58, 31, &format!("@{}", p.github), Mono, 24, 155, GOLD);
    for i in 0..3 {
        hud += &group(223+i*29,12,r##"<path transform="scale(.8)" fill="#ef806c" d="M4 0H12V4H16V0H24V4H28V14H24V18H20V22H16V26H12V22H8V18H4V14H0V4H4Z"/>"##.into());
    }
    s += &group(left, 39, hud);
    s += &group(left, 114, wordmark(&p.name)?);
    s += &text(left, 316, &p.tagline, Body, 32, 525, INK);
    let lx = w - 224;
    s += &group(
        lx,
        49,
        format!(
            r##"<path fill="none" stroke="{MINT}" stroke-width="2.3" d="M9 23S0 14 0 9a9 9 0 1 1 18 0Q18 14 9 23Z"/><circle cx="9" cy="9" r="3" fill="{MINT}"/>"##
        ),
    );
    s += &text(lx + 30, 68, &p.location, Mono, 22, 175, BODY);
    let play = format!(
        r##"<rect width="246" height="64" rx="13" fill="{GOLD}"/>
<path d="M29 20L48 32L29 44Z" fill="{PANEL}"/>"##
    ) + &text(68, 41, "Start game", Title, 28, 155, PANEL);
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
    let (w, h, x, cx, cy, scale) = if narrow {
        (600, 266, 30, 463, 137, 1.04)
    } else {
        (384, 308, 24, 275, 149, 0.77)
    };
    let mut s = frame(w, h);
    s += &format!(
        r##"<path d="M1 23V48" stroke="{accent}" stroke-width="3" stroke-linecap="round"/>
<g transform="translate({cx} {cy}) scale({scale})">{}</g>"##,
        podium(id, accent)
    );
    let title_y = if narrow { 52 } else { 45 };
    s += &group(x + 12, title_y - 9, logo(id).into());
    s += &text(
        x + 39,
        title_y,
        name,
        Title,
        if narrow { 36 } else { 26 },
        if narrow { 280 } else { 222 },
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
        "hackerrank" => data.hackerrank.as_ref().map(|v| {
            (
                v.solved.to_string(),
                "challenges",
                format!("{} points", v.points),
            )
        }),
        _ => data
            .gfg
            .as_ref()
            .map(|v| (v.solved.to_string(), "solved", format!("Score {}", v.score))),
    };
    let (value, unit, detail) =
        metric.unwrap_or_else(|| ("View profile".into(), "", String::new()));
    let width = if narrow { 297 } else { 150 };
    let value_y = if narrow { 160 } else { 136 };
    s += &text(
        x,
        value_y,
        &value,
        Title,
        if narrow { 64 } else { 63 },
        if narrow && !unit.is_empty() {
            175
        } else {
            width
        },
        INK,
    );
    if narrow {
        let offset = fit(&value, Title, 64, 175) * value.len() as f64 * 0.58;
        s += &text(
            x + offset as i32 + 15,
            value_y,
            unit,
            Body,
            28,
            width - offset as i32,
            BODY,
        );
    } else {
        s += &text(x, value_y + 32, unit, Body, 24, width, BODY);
    }
    let role_y = if narrow { 93 } else { 219 };
    s += &text(
        x,
        role_y,
        &class.to_ascii_uppercase(),
        Mono,
        if narrow { 26 } else { 20 },
        width,
        accent,
    );
    let bottom_y = h - if narrow { 36 } else { 25 };
    if !narrow {
        s += r##"<path d="M24 248H360" stroke="#2b3745" stroke-width="1.5"/>"##;
    }
    if let (Some(lc), "leetcode") = (&data.leetcode, id) {
        let step = if narrow { 111 } else { 114 };
        for (i, (label_, n, color)) in [
            ("Easy", lc.easy, MINT),
            ("Med", lc.medium, GOLD),
            ("Hard", lc.hard, "#f1867b"),
        ]
        .into_iter()
        .enumerate()
        {
            let dx = x + i as i32 * step;
            if narrow {
                s += &text(dx, bottom_y - 26, label_, Mono, 23, 95, color);
                s += &text(dx, bottom_y + 5, &n.to_string(), Title, 32, 95, INK);
            } else {
                s += &format!(
                    r#"<circle cx="{}" cy="{}" r="4" fill="{color}"/>"#,
                    dx + 4,
                    bottom_y - 6
                );
                s += &text(
                    dx + 16,
                    bottom_y,
                    &format!("{label_} {n}"),
                    Mono,
                    18,
                    96,
                    BODY,
                );
            }
        }
    } else {
        s += &text(
            x,
            bottom_y,
            &detail,
            Mono,
            if narrow { 29 } else { 21 },
            w - 2 * x,
            BODY,
        );
    }
    Ok(svg(
        w,
        h,
        &format!("{name} — {class}. {value} {unit}. {detail}"),
        s,
    ))
}

pub fn section(title: &str, narrow: bool) -> Result<Image> {
    let w = if narrow { 640 } else { 1200 };
    let size = if narrow { 32 } else { 30 };
    let mut s = format!(r##"<rect width="{w}" height="76" rx="12" fill="#0d1117"/>"##);
    s += &text(13, 49, title, Title, size, 365, INK);
    let start = (title.len() as i32 * size * 51 / 100) + 58;
    s += &format!(
        r##"<path d="M{start} 39H{}" stroke="#293541" stroke-width="2"/><circle cx="{start}" cy="39" r="4" fill="{GOLD}"/>"##,
        w - 11
    );
    Ok(svg(w, 76, title, s))
}
