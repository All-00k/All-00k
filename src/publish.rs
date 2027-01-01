use crate::{
    data::{Data, Profile},
    render::{self, esc, Image, BRANDS},
    Result,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::Path,
};

#[derive(Default)]
pub struct Page {
    pub images: BTreeMap<String, Image>,
    pub readme: String,
    pub preview: String,
    pub site: String,
}

fn validate(image: &Image) -> Result<()> {
    let doc = roxmltree::Document::parse(&image.svg)?;
    if image.alt.is_empty() || doc.root_element().tag_name().name() != "svg" {
        return Err("Missing image title or root".into());
    }
    let mut ids = HashSet::new();
    let mut refs = vec![];
    for node in doc.descendants().filter(|n| n.is_element()) {
        if matches!(node.tag_name().name(), "script" | "foreignObject") {
            return Err("Scripted images are not supported".into());
        }
        if let Some(id) = node.attribute("id") {
            if !ids.insert(id) {
                return Err(format!("Duplicate id {id}").into());
            }
        }
        for attr in node.attributes() {
            let val = attr.value();
            if attr.name() == "href" {
                if let Some(id) = val.strip_prefix('#') {
                    refs.push(id);
                } else if !val.starts_with("data:image/png;base64,") {
                    return Err("External SVG dependency".into());
                }
            } else if val.contains("NaN") || val.contains("undefined") || val.contains("Infinity") {
                return Err("Invalid coordinate".into());
            }
            if let Some(id) = val.strip_prefix("url(#").and_then(|s| s.strip_suffix(')')) {
                refs.push(id);
            }
        }
        if let Some(keys) = node.attribute("keyTimes") {
            let ts: Vec<f64> = keys
                .split(';')
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?;
            if ts.first() != Some(&0.)
                || ts.len() != node.attribute("values").unwrap_or("").split(';').count()
                || ts.windows(2).any(|p| p[0] > p[1])
                || ts.iter().any(|v| !(0.0..=1.0).contains(v))
            {
                return Err("Broken animation clock".into());
            }
        }
    }
    for id in refs {
        if !ids.contains(id) {
            return Err(format!("Missing SVG component {id}").into());
        }
    }
    Ok(())
}
impl Page {
    fn insert(&mut self, key: &str, image: Image) -> Result<()> {
        validate(&image).map_err(|e| format!("{key}: {e}"))?;
        if self.images.insert(key.to_owned(), image).is_some() {
            return Err(format!("Duplicate image {key}").into());
        }
        Ok(())
    }
    fn responsive(&mut self, key: &str, draw: impl Fn(bool) -> Result<Image>) -> Result<()> {
        self.insert(key, draw(false)?)?;
        self.insert(&format!("{key}-narrow"), draw(true)?)
    }
    fn animated(&mut self, key: &str, draw: impl Fn(bool) -> Result<Image>) -> Result<()> {
        self.responsive(key, draw)?;
        for id in [key.to_string(), format!("{key}-narrow")] {
            self.insert(&format!("{id}-still"), self.images[&id].still()?)?;
        }
        Ok(())
    }

    // GitHub keeps picture sources and anchors. Use a compact illustration
    // for small screens, with a matching still frame for reduced motion.
    fn picture(&self, key: &str, props: &str) -> String {
        let alt = esc(&self.images[key].alt);
        let img = format!(r#"<img src="assets/{key}.svg" alt="{alt}" {props}>"#);
        if !self.images.contains_key(&format!("{key}-narrow")) {
            return img;
        }
        let mut picture = String::from("<picture>");
        if self.images.contains_key(&format!("{key}-still")) {
            picture += &format!(
                r#"<source media="(prefers-reduced-motion: reduce) and (max-width: 700px)" srcset="assets/{key}-narrow-still.svg"><source media="(prefers-reduced-motion: reduce)" srcset="assets/{key}-still.svg">"#
            );
        }
        picture
            + &format!(
                r#"<source media="(max-width: 700px)" srcset="assets/{key}-narrow.svg">{img}</picture>"#
            )
    }

    // In the interactive version a checkbox switches between these pairs.
    fn web_picture(&self, key: &str, eager: bool) -> String {
        let mut pictures = String::new();
        let loading = if eager { "eager" } else { "lazy" };
        for (class, suffix) in [("live", ""), ("fixed", "-still")] {
            pictures += &format!(r#"<picture class="{class}">"#);
            let narrow = format!("{key}-narrow{suffix}");
            if let Some(img) = self.images.get(&narrow) {
                pictures += &format!(
                    r#"<source media="(max-width: 700px)" srcset="assets/{narrow}.svg" width="{}" height="{}">"#,
                    img.width, img.height
                );
            }
            let file = format!("{key}{suffix}");
            let img = &self.images[&file];
            let alt = if key == "skyline" {
                String::new()
            } else {
                esc(&img.alt)
            };
            pictures += &format!(
                r#"<img src="assets/{file}.svg" alt="{alt}" width="{}" height="{}" loading="{loading}"></picture>"#,
                img.width, img.height
            );
        }
        pictures
    }
    pub fn save(&self, root: &Path, data: &Data, offline: bool) -> Result<()> {
        let assets = root.join("assets");
        fs::create_dir_all(&assets)?;
        fs::create_dir_all(root.join("preview"))?;
        for (key, image) in &self.images {
            fs::write(assets.join(format!("{key}.svg")), &image.svg)?;
        }
        // Projects can leave the public list between refreshes.
        // Only remove known generated variants that are no longer referenced.
        for id in ["arena", "air", "voice", "jump", "form"] {
            for ending in ["", "-narrow", "-still", "-narrow-still"] {
                let key = format!("{id}{ending}");
                let file = assets.join(format!("{key}.svg"));
                if !self.images.contains_key(&key) && file.is_file() {
                    fs::remove_file(file)?;
                }
            }
        }
        if !offline {
            fs::write(
                assets.join("activity.json"),
                serde_json::to_string(data)? + "\n",
            )?;
        }
        fs::write(root.join("README.md"), &self.readme)?;
        fs::write(root.join("index.html"), &self.site)?;
        fs::write(root.join("preview/index.html"), &self.preview)?;
        Ok(())
    }
}

fn link(href: &str, body: String) -> String {
    format!(r#"<a href="{}">{body}</a>"#, esc(href))
}
fn row(links: &[String]) -> String {
    format!("<p align=\"center\">\n{}\n</p>", links.join("\n"))
}

// README markup cannot rely on CSS grid. At GitHub's default text size
// the inter-card space is 24px and an empty line gives the same row gap.
fn card_grid(links: &[String]) -> String {
    let rows = links
        .chunks(2)
        .map(|pair| pair.join("&emsp;&ensp;"))
        .collect::<Vec<_>>();
    format!("<p align=\"center\">\n{}\n</p>", rows.join("<br><br>\n"))
}

pub fn generate(p: &Profile, data: &Data) -> Result<Page> {
    data.check(&p.github)?;
    let mut page = Page::default();
    let public: Vec<_> = p
        .projects
        .iter()
        .filter(|item| data.repositories.names.contains(&item.repo))
        .collect();
    page.animated("delhi", |n| render::hero(p, n))?;
    page.responsive("characters", |n| render::section("Character select", n))?;
    page.responsive("activity", |n| render::section("GitHub activity", n))?;
    page.animated("contributions", |n| render::activity(data, n))?;
    page.animated("recent", |n| render::recent(data, n))?;
    let full = "width=\"100%\"";
    let intro = link("#characters", page.picture("delhi", full));
    let sky = render::skyline()?;
    page.insert("skyline-still", sky.still()?)?;
    page.insert("skyline", sky)?;
    let skyline = page.web_picture("skyline", true);
    let mut buttons = vec![];
    for (id, title) in BRANDS {
        if id == "demo" && !public.iter().any(|it| it.id == "arena") {
            continue;
        }
        let Some(url) = p.links.get(id) else {
            continue;
        };
        let key = format!("link-{id}");
        page.insert(&key, render::button(id, title))?;
        buttons.push(link(url, page.picture(&key, "height=\"44\"")));
    }
    let gh = format!("https://github.com/{}", p.github);
    let mut menu = String::new();
    let mut shortcuts = Vec::new();
    for (id, title) in [
        ("characters", "Characters"),
        ("gameplay", "Gameplay"),
        ("stats", "Stats"),
        ("links", "Links"),
    ] {
        if id == "gameplay" && public.is_empty() {
            continue;
        }
        let key = format!("nav-{id}");
        page.insert(&key, render::button(id, title))?;
        let anchor = format!("#{id}");
        menu += &link(&anchor, title.into());
        shortcuts.push(link(&anchor, page.picture(&key, "height=\"40\"")));
    }

    // GitHub accepts named anchors and links. The companion page can also
    // remember a selection with native radio buttons and CSS.
    let mut blocks = vec![
        format!("<a name=\"menu\"></a>{intro}"),
        row(&shortcuts),
        format!(
            "<a name=\"characters\"></a>{}",
            page.picture("characters", full)
        ),
    ];
    let mut cards = vec![];
    let mut choices = String::new();
    let mut players = String::new();
    let mut profiles = String::new();
    let mut selected = String::new();
    let half = r#"width="45%""#;
    for (index, (id, name, class, _)) in render::CAST.iter().copied().enumerate() {
        let key = format!("player-{id}");
        page.animated(&key, |n| render::character(data, index, n))?;
        let checked = if index == 0 { " checked" } else { "" };
        let card = page.picture(&key, half);
        selected += &format!(r#"<span class="{id}">{class} selected</span>"#);
        if let Some(url) = p.links.get(id) {
            cards.push(link(url, card));
            profiles += &format!(r#"<a class="{id}" href="{}">{name}</a>"#, esc(url));
        } else {
            cards.push(card);
        }
        let card = page.web_picture(&key, true);
        choices += &format!(
            r#"<label><input type="radio" name="player" id="{id}" aria-label="Choose {class} for {name}"{checked}>{card}</label>"#
        );
        players += &format!(
            r#"<svg class="{id}" viewBox="0 0 36 36" shape-rendering="crispEdges">{}</svg>"#,
            render::sprite(id)
        );
    }
    blocks.push(card_grid(&cards));
    let next = if public.is_empty() {
        "#stats"
    } else {
        "#gameplay"
    };
    let mut site = format!(
        r##"<section id="characters"><h2><span>Character select</span></h2>
<fieldset aria-label="Choose your character">{choices}
<div class="selection"><div class="chosen" aria-live="polite">{selected}</div>
<div class="actions">{profiles}<a href="{next}" class="go">Continue</a></div></div>
</fieldset></section>"##
    );
    if !public.is_empty() {
        page.responsive("projects", |n| render::section("Gameplay", n))?;
        let title = page.picture("projects", full);
        blocks.push(format!("<a name=\"gameplay\"></a>{title}"));
        site += r#"<section id="gameplay"><h2><span>Gameplay</span></h2>"#;
        let mut levels = Vec::new();
        for (i, item) in public.iter().enumerate() {
            page.animated(&item.id, |n| render::project(item, !n, i + 1))?;
            let url = format!("{gh}/{}", item.repo);
            levels.push(link(&url, page.picture(&item.id, half)));
            let card = link(&url, page.web_picture(&item.id, false));
            site += &format!("<article>{card}</article>");
        }
        blocks.push(card_grid(&levels));
        site += "</section>";
    }
    let stats = page.picture("activity", full);
    blocks.push(format!("<a name=\"stats\"></a>{stats}"));
    site += r#"<section id="stats"><h2><span>GitHub activity</span></h2>"#;
    for name in ["contributions", "recent"] {
        let panel = link(
            &format!("{gh}?tab=repositories&type=source"),
            page.picture(name, full),
        );
        blocks.push(panel);
        site += &link(
            &format!("{gh}?tab=repositories&type=source"),
            page.web_picture(name, false),
        );
    }
    site += "</section>";
    blocks.push(format!(
        "<a name=\"links\"></a>\n{}\n\n<p align=\"center\"><a href=\"#menu\">Back to start</a></p>",
        row(&buttons)
    ));
    page.readme=format!("<!-- Generated by cargo run --locked. Edit profile.json, art/, engine/ or src/. -->\n\n{}\n",blocks.join("\n\n"));
    page.site = include_str!("preview.html")
        .replace("{{name}}", &esc(&p.name))
        .replace("{{circuit}}", render::CIRCUIT)
        .replace("{{avatar}}", &render::avatar())
        .replace("{{github}}", &esc(&p.github))
        .replace("{{wordmark}}", &render::wordmark(&p.name)?)
        .replace("{{location}}", &esc(&p.location))
        .replace("{{tagline}}", &esc(&p.tagline))
        .replace("{{skyline}}", &skyline)
        .replace("{{menu}}", &menu)
        .replace("{{players}}", &players)
        .replace("{{links}}", &buttons.join(""))
        .replace("{{content}}", &site);
    let mut embedded = page.site.clone();
    for (key, image) in &page.images {
        let src = format!("assets/{key}.svg");
        let in_site = page.site.contains(&src);
        if !in_site && !page.readme.contains(&src) {
            return Err(format!("Unused image {key}").into());
        }
        if !in_site {
            continue;
        }
        embedded = embedded.replace(
            &src,
            &format!("data:image/svg+xml;base64,{}", STANDARD.encode(&image.svg)),
        );
    }
    // Keep the local preview self-contained, including font notices.
    for (font, bytes) in [
        ("inter", include_bytes!("../fonts/inter.woff2").as_slice()),
        (
            "jetbrains-mono",
            include_bytes!("../fonts/jetbrains-mono.woff2").as_slice(),
        ),
    ] {
        embedded = embedded.replace(
            &format!("fonts/{font}.woff2"),
            &format!("data:font/woff2;base64,{}", STANDARD.encode(bytes)),
        );
    }
    let notices = format!(
        "/*\n{}\n{}\n*/\n",
        include_str!("../fonts/inter-LICENSE.txt"),
        include_str!("../fonts/jetbrains-mono-LICENSE.txt")
    );
    page.preview = embedded.replacen("</style>", &(notices + "</style>"), 1);
    Ok(page)
}
