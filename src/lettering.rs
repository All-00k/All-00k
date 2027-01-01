//! Render complete strings from the two private source fonts. The scheduled
//! build reuses the finished lettering without needing either font file.
use crate::{data::Profile, publish::Page, render::esc, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};
use ttf_parser::{Face, OutlineBuilder};

const LIGHT: &str = "Gravitica Light";
const DISPLAY: &str = "Restful Silent";

#[derive(Serialize, Deserialize)]
struct Line {
    em: u16,
    width: i32,
    path: String,
}

struct Pen {
    x: i32,
    d: String,
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        write!(
            self.d,
            "M{} {}",
            self.x + x.round() as i32,
            y.round() as i32
        )
        .unwrap();
    }
    fn line_to(&mut self, x: f32, y: f32) {
        write!(
            self.d,
            "L{} {}",
            self.x + x.round() as i32,
            y.round() as i32
        )
        .unwrap();
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        write!(
            self.d,
            "Q{} {} {} {}",
            self.x + a.round() as i32,
            b.round() as i32,
            self.x + x.round() as i32,
            y.round() as i32
        )
        .unwrap();
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        write!(
            self.d,
            "C{} {} {} {} {} {}",
            self.x + a.round() as i32,
            b.round() as i32,
            self.x + c.round() as i32,
            d.round() as i32,
            self.x + x.round() as i32,
            y.round() as i32
        )
        .unwrap();
    }
    fn close(&mut self) {
        self.d.push('Z');
    }
}

fn draw(face: &Face, text: &str) -> Option<Line> {
    let mut pen = Pen {
        x: 0,
        d: String::new(),
    };
    for ch in text.chars() {
        let id = face.glyph_index(ch)?;
        face.outline_glyph(id, &mut pen);
        pen.x += i32::from(face.glyph_hor_advance(id)?);
    }
    if pen.d.is_empty() {
        return None;
    }
    Some(Line {
        em: face.units_per_em(),
        width: pen.x,
        path: pen.d,
    })
}

#[derive(Default, Serialize, Deserialize)]
struct Artwork {
    light: BTreeMap<String, Line>,
    display: BTreeMap<String, Line>,
}

impl Artwork {
    fn line(&mut self, fonts: Option<&[Face; 2]>, text: &str, display: bool) -> Option<&Line> {
        let cache = if display {
            &mut self.display
        } else {
            &mut self.light
        };
        if let Some(faces) = fonts {
            if !cache.contains_key(text) {
                let Some(run) = draw(&faces[display as usize], text) else {
                    eprintln!("Missing glyph in {text:?}");
                    return None;
                };
                cache.insert(text.into(), run);
            }
        }
        cache.get(text)
    }

    // Scores and ISO dates change between builds. Assemble these from
    // the counter artwork so even an unseen total uses the same numerals.
    fn counter(&self, text: &str) -> Option<Vec<&Line>> {
        let start = text.find(|c: char| c.is_ascii_digit())?;
        let (prefix, number) = text.split_at(start);
        if !number.bytes().all(|c| c.is_ascii_digit() || c == b'-') {
            return None;
        }
        let mut parts = Vec::new();
        if !prefix.is_empty() {
            parts.push(self.light.get(prefix)?);
        }
        for i in 0..number.len() {
            parts.push(self.light.get(&number[i..i + 1])?);
        }
        Some(parts)
    }

    fn illustrate(&mut self, svg: &mut String, fonts: Option<&[Face; 2]>) -> Result<()> {
        let doc = roxmltree::Document::parse(svg)?;
        let mut replacements = Vec::new();
        for node in doc.descendants().filter(|n| n.has_tag_name("text")) {
            let Some(text) = node.text().filter(|s| !s.trim().is_empty()) else {
                continue;
            };
            let attr = |key| node.ancestors().find_map(|n| n.attribute(key));
            let display = matches!(node.attribute("class"), Some("heading" | "signature"));
            // Keep new values readable when a scheduled refresh introduces
            // a label that has never been rendered on the author's machine.
            let runs = if let Some(line) = self.line(fonts, text, display) {
                vec![line]
            } else if let Some(parts) = self.counter(text).filter(|_| !display) {
                parts
            } else {
                continue;
            };
            let units: i32 = runs.iter().map(|r| r.width).sum();
            let size = attr("font-size").ok_or("Missing size")?.parse::<f64>()?;
            let scale = size / f64::from(runs[0].em);
            let width = f64::from(units) * scale;
            let max = node
                .attribute("textLength")
                .or(node.attribute("data-max"))
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(width);
            let w = width.min(max);
            let sx = w / f64::from(units);
            let x = node.attribute("x").unwrap_or("0").parse::<f64>()?
                - match attr("text-anchor") {
                    Some("middle") => w / 2.,
                    Some("end") => w,
                    _ => 0.,
                };
            let y = node.attribute("y").unwrap_or("0");
            let ink = attr("fill").unwrap_or("currentColor");
            let stroke = if let Some(color) = node.attribute("stroke") {
                let sw = node
                    .attribute("stroke-width")
                    .unwrap_or("1")
                    .parse::<f64>()?
                    / scale;
                format!(
                    r#" stroke="{color}" stroke-width="{sw:.2}" stroke-linejoin="round" paint-order="stroke""#
                )
            } else {
                String::new()
            };
            let family = if display { DISPLAY } else { LIGHT };
            let props = format!(
                r#"aria-label="{}" data-family="{family}" data-size="{size}" fill="{ink}"{stroke} transform="translate({x:.2} {y}) scale({sx:.7} -{scale:.7})""#,
                esc(text)
            );
            let path = if runs.len() == 1 {
                format!(r#"<path {props} d="{}"/>"#, runs[0].path)
            } else {
                let mut counter = format!("<g {props}>");
                let mut offset = 0;
                for run in runs {
                    write!(
                        counter,
                        r#"<path transform="translate({offset})" d="{}"/>"#,
                        run.path
                    )
                    .unwrap();
                    offset += run.width;
                }
                counter + "</g>"
            };
            replacements.push((node.range(), path));
        }
        for (range, path) in replacements.into_iter().rev() {
            svg.replace_range(range, &path);
        }
        Ok(())
    }

    // Keep interactive controls as native HTML with selectable, accessible
    // labels. A single em-sized SVG follows the inherited type scale.
    fn controls(&mut self, site: &mut String, p: &Profile, fonts: Option<&[Face; 2]>) {
        let account = format!("@{}", p.github);
        let controls = [
            ("Skip to character select", "</a>", false),
            (&account, "</a>", false),
            ("Pause", "</span>", false),
            ("Resume", "</span>", false),
            ("Characters", "</a>", false),
            ("Gameplay", "</a>", false),
            ("Stats", "</a>", false),
            ("Links", "</a>", false),
            (&p.location, "\n", false),
            (&p.tagline, "</p>", true),
            ("Start game", "</a>", false),
            ("Continue", "</a>", false),
            ("Back to start", "</a>", false),
            ("Character select", "</span></h2>", true),
            ("Gameplay", "</span></h2>", true),
            ("GitHub activity", "</span></h2>", true),
            ("LeetCode", "</a>", false),
            ("CodeChef", "</a>", false),
            ("GeeksforGeeks", "</a>", false),
            ("Knight selected", "</span>", false),
            ("Mage selected", "</span>", false),
            ("Ranger selected", "</span>", false),
        ];
        for (text, suffix, display) in controls {
            let escaped = esc(text);
            let needle = format!(">{escaped}{suffix}");
            if !site.contains(&needle) {
                continue;
            }
            let Some(line) = self.line(fonts, text, display) else {
                continue;
            };
            let em = i32::from(line.em);
            let width = f64::from(line.width) / f64::from(em);
            let family = if display { DISPLAY } else { LIGHT };
            let markup = format!(
                r#"<span class="typeset"><span>{escaped}</span><svg aria-hidden="true" data-family="{family}" width="{width:.4}em" height="1em" viewBox="0 0 {} {em}"><path transform="translate(0 {}) scale(1 -1)" fill="currentColor" d="{}"/></svg></span>"#,
                line.width,
                em * 82 / 100,
                line.path
            );
            *site = site.replace(&needle, &format!(">{markup}{suffix}"));
        }
    }
}

pub fn apply(page: &mut Page, profile: &Profile, root: Option<&Path>) -> Result<()> {
    let mut art = if root.is_some() {
        Artwork::default()
    } else {
        serde_json::from_str(include_str!("../art/lettering.json"))?
    };
    let files = if let Some(root) = root {
        let dir = root.join("target/profile-fonts");
        Some([
            fs::read(dir.join("Gravitica-Light.otf"))?,
            fs::read(dir.join("Restful Silent.ttf"))?,
        ])
    } else {
        None
    };
    let fonts = match &files {
        Some([a, b]) => Some([Face::parse(a, 0)?, Face::parse(b, 0)?]),
        None => None,
    };
    if let Some(faces) = &fonts {
        // A project can move into Recent pushes after the next refresh.
        for project in &profile.projects {
            art.line(Some(faces), &project.repo, false);
        }
        for label in [
            "0",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "-",
            "Easy ",
            "Med ",
            "Hard ",
            "Score ",
            "Rating ",
            "Unrated",
            "View profile",
        ] {
            art.line(Some(faces), label, false)
                .ok_or("Missing counter artwork")?;
        }
    }
    for image in page.images.values_mut() {
        art.illustrate(&mut image.svg, fonts.as_ref())?;
    }
    art.controls(&mut page.site, profile, fonts.as_ref());
    if let Some(root) = root {
        fs::write(
            root.join("art/lettering.json"),
            serde_json::to_string_pretty(&art)? + "\n",
        )?;
    }
    Ok(())
}
