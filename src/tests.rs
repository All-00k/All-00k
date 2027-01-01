use super::{
    data::{self, Data, Profile},
    engine, publish, render,
};
use std::path::Path;

fn fixture() -> (Profile, Data) {
    let p = data::profile().unwrap();
    let data = data::load(Path::new(env!("CARGO_MANIFEST_DIR")), &p, true).unwrap();
    (p, data)
}

#[test]
fn project_card_clocks_and_sprite_loops() {
    let (p, _) = fixture();
    // Animation counts and principal clocks for the five scenes.
    for (id, count, period) in [
        ("arena", 70, "10.8s"),
        ("air", 25, "12.5s"),
        ("voice", 11, "10.8s"),
        ("jump", 42, "11.66s"),
        ("form", 39, "12s"),
    ] {
        let project = p.projects.iter().find(|p| p.id == id).unwrap();
        for wide in [true, false] {
            let img = render::project(project, wide, 1).unwrap();
            let doc = roxmltree::Document::parse(&img.svg).unwrap();
            let tracks: Vec<_> = doc
                .descendants()
                .filter(|n| matches!(n.tag_name().name(), "animate" | "animateTransform"))
                .collect();
            assert_eq!(tracks.len(), count, "{id}");
            assert!(tracks.iter().any(|n| n.attribute("dur") == Some(period)));
            let pirate = doc
                .descendants()
                .find(|n| n.attribute("data-actor") == Some("pirate"));
            if matches!(id, "air" | "form" | "jump") {
                let motion = pirate
                    .unwrap()
                    .descendants()
                    .find(|n| n.attribute("type") == Some("translate"))
                    .unwrap();
                let values = motion
                    .attribute("values")
                    .unwrap()
                    .split(';')
                    .collect::<Vec<_>>();
                assert_eq!(values.first(), values.last());
                assert_eq!(motion.attribute("dur"), Some(period));
                assert!(img.svg.contains("#pose-stand"));
            }
        }
    }
}

#[test]
fn air_forecasts_switch_when_the_pirate_lands() {
    let (p, _) = fixture();
    let project = p.projects.iter().find(|p| p.id == "air").unwrap();
    for wide in [true, false] {
        let image = render::project(project, wide, 2).unwrap();
        let doc = roxmltree::Document::parse(&image.svg).unwrap();
        let motion = doc
            .descendants()
            .find(|n| n.attribute("type") == Some("translate"))
            .unwrap();
        let positions: Vec<_> = motion
            .attribute("keyTimes")
            .unwrap()
            .split(';')
            .map(|s| s.parse::<f64>().unwrap())
            .zip(motion.attribute("values").unwrap().split(';'))
            .collect();
        let cards: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_attribute("data-forecast"))
            .collect();
        assert_eq!(cards.len(), 5);
        let mut switches = Vec::new();
        for card in cards {
            let name = card.attribute("data-forecast").unwrap();
            let marker = doc
                .descendants()
                .find(|n| n.attribute("data-stop") == Some(name))
                .unwrap();
            let pulse = marker
                .descendants()
                .find(|n| n.has_tag_name("animate"))
                .unwrap();
            let show = card.children().find(|n| n.has_tag_name("animate")).unwrap();
            for attr in ["values", "keyTimes", "dur"] {
                assert_eq!(pulse.attribute(attr), show.attribute(attr));
            }
            assert_eq!(show.attribute("dur"), motion.attribute("dur"));
            let times = show.attribute("keyTimes").unwrap().split(';');
            let values = show.attribute("values").unwrap().split(';');
            for (time, value) in times.zip(values) {
                let time: f64 = time.parse().unwrap();
                if value != "1" || time == 1. {
                    continue;
                }
                let index = positions.iter().position(|(at, _)| *at == time).unwrap();
                let position = positions[index].1;
                assert_eq!(
                    marker.attribute("transform").unwrap(),
                    format!("translate({position})")
                );
                if index > 0 {
                    assert_ne!(positions[index - 1].1, position);
                    assert_eq!(positions[index + 1].1, position);
                    switches.push(time);
                }
            }
        }
        switches.sort_by(f64::total_cmp);
        assert_eq!(switches, [0.16, 0.36, 0.56, 0.76, 0.96]);
        assert!(image.svg.contains(">Stubble Alert</text>"));
        assert_eq!(image.svg.matches("href=\"#air-trend\"").count(), 2);
    }
}
#[test]
fn jaff_jump_has_original_height_and_landings() {
    let path = engine::player("form").unwrap();
    let doc = roxmltree::Document::parse(&path).unwrap();
    let values = doc
        .descendants()
        .find(|n| n.attribute("type") == Some("translate"))
        .unwrap()
        .attribute("values")
        .unwrap();
    assert_eq!(values.split(';').filter(|v| *v == "59 114").count(), 2);
    assert!(values.starts_with("59 175;") && values.ends_with(";59 175"));
    assert!(engine::player("unknown").is_err());
}

#[test]
fn preview_is_standalone_and_readme_links_only_public_projects() {
    let (p, data) = fixture();
    let page = publish::generate(&p, &data).unwrap();
    assert!(!page.readme.contains("Tools I use"));
    for proj in &p.projects {
        let visible = data.repositories.names.contains(&proj.repo);
        assert_eq!(
            page.readme
                .contains(&format!("https://github.com/{}/{}\"", p.github, proj.repo)),
            visible
        );
        assert_eq!(page.images.contains_key(&proj.id), visible);
    }
    for (key, url) in &p.links {
        if key != "demo" || page.images.contains_key("arena") {
            assert!(page.readme.contains(&render::esc(url)));
        }
    }
    for key in ["delhi", "characters", "contributions", "recent"] {
        assert!(page
            .readme
            .contains(&format!("srcset=\"assets/{key}-narrow.svg\"")));
        assert!(page.readme.contains(&format!("src=\"assets/{key}.svg\"")));
    }
    assert!(!page.preview.contains("src=\"assets/"));
    assert!(!page.preview.contains("srcset=\"assets/"));
    assert!(!page.preview.contains("<script"));
    assert_eq!(
        page.preview.matches("data:image/svg+xml;base64,").count(),
        page.site.matches("assets/").count()
    );
    assert!(!page.preview.contains("data:font/"));
    assert!(!page.preview.contains("url(\"fonts/"));
    assert!(page.site.contains(r#"data-family="Gravitica Light""#));
    assert!(page.site.contains(r#"data-family="Restful Silent""#));
    assert!(!page.site.contains(r#"<span class="typeset"><span><span"#));
    assert!(!page.site.contains("{{"));
    assert!(page.site.contains(&render::wordmark(&p.name).unwrap()));
    assert!(page.images["delhi"]
        .svg
        .contains(&render::wordmark(&p.name).unwrap()));
    for (key, image) in &page.images {
        let path = format!("assets/{key}.svg");
        let web = !key.starts_with("nav-")
            && !matches!(
                key.trim_end_matches("-still").trim_end_matches("-narrow"),
                "delhi" | "characters" | "activity" | "projects"
            );
        assert_eq!(page.site.contains(&path), web, "Site asset {key}");
        assert_eq!(
            page.readme.contains(&path),
            !key.starts_with("skyline"),
            "GitHub asset {key}"
        );
        if web {
            assert!(page.site.contains(&render::esc(&image.alt)) || key.starts_with("skyline"));
        }
    }
}

#[test]
fn profile_uses_three_sizes_and_light_or_regular_text() {
    let (p, data) = fixture();
    let page = publish::generate(&p, &data).unwrap();
    let mut sizes = std::collections::BTreeSet::new();
    for (key, image) in &page.images {
        let doc = roxmltree::Document::parse(&image.svg).unwrap();
        for node in doc.descendants() {
            for attr in ["font-size", "data-size"] {
                if let Some(size) = node.attribute(attr) {
                    sizes.insert(size.parse::<u32>().unwrap());
                }
            }
            if let Some(weight) = node.attribute("font-weight") {
                assert!(matches!(weight, "300" | "400"), "{key} uses {weight}");
            }
            if let Some(face) = node.attribute("data-family") {
                assert!(
                    matches!(face, "Gravitica Light" | "Restful Silent"),
                    "{key} uses {face}"
                );
            }
        }
    }
    assert_eq!(sizes, [12, 16, 24].into());
    for token in [
        "--small:12px",
        "--regular:16px",
        "--display:24px",
        "font-synthesis:none",
    ] {
        assert!(page.site.contains(token));
    }
}

#[test]
fn scheduled_rating_and_solved_updates_keep_the_light_numerals() {
    let (p, mut data) = fixture();
    data.codechef = Some(data::CodeChef {
        solved: 872,
        rating: Some(1643),
    });
    let page = publish::generate(&p, &data).unwrap();
    for key in [
        "player-codechef",
        "player-codechef-narrow",
        "player-codechef-still",
    ] {
        let svg = &page.images[key].svg;
        for label in ["872", "Rating 1643"] {
            assert!(svg.contains(&format!(
                r#"aria-label="{label}" data-family="Gravitica Light""#
            )));
        }
    }
}

#[test]
fn circuit_type_is_scalable_and_has_a_readable_fallback() {
    let type_svg = render::wordmark("Alok Singh Yadav").unwrap();
    assert_eq!(type_svg.matches("marker-start=").count(), 14);
    assert_eq!(type_svg.matches("class=\"current\"").count(), 14);
    assert!(engine::circuit("ABCDEFGHIJKLMNOPQRSTUVWXYZ").is_ok());
    assert!(render::wordmark("D’Angelo & Zoë")
        .unwrap()
        .contains("&amp;"));
}

#[test]
fn pause_and_reduced_motion_use_matching_frames() {
    let (p, data) = fixture();
    let page = publish::generate(&p, &data).unwrap();
    assert!(page.site.contains(r#"id="freeze""#));
    assert!(page.site.contains("body:has(#freeze:checked) .fixed"));
    assert!(page
        .readme
        .contains("(prefers-reduced-motion: reduce) and (max-width: 700px)"));
    for (key, image) in &page.images {
        if let Some(base) = key.strip_suffix("-still") {
            let original = &page.images[base];
            assert_eq!(image.alt, original.alt);
            assert_eq!(
                (image.width, image.height),
                (original.width, original.height)
            );
            assert!(!image.svg.contains("<animate"), "{key}");
            assert!(!image.svg.contains("prefers-reduced-motion"), "{key}");
            assert!(image.svg.contains("@media all{.motion{display:none}"));
        } else if image.svg.contains("<animate") || key.starts_with("player-") {
            assert!(page.images.contains_key(&format!("{key}-still")), "{key}");
        }
    }
}

#[test]
fn unavailable_sources_and_empty_calendar() {
    let (p, mut data) = fixture();
    data.repositories = Default::default();
    data.leetcode = None;
    data.gfg = None;
    data.codechef = None;
    for (_, v) in &mut data.calendar {
        *v = 0;
    }
    let page = publish::generate(&p, &data).unwrap();
    assert!(!page.readme.contains("#gameplay"));
    assert!(!page.site.contains("#gameplay\""));
    assert!(!page.readme.contains(&p.links["demo"]));
    assert!(page
        .readme
        .contains("0 commits on my public repositories over 0 active days"));
    for (id, _, _, _) in render::CAST {
        assert!(page.images[&format!("player-{id}")]
            .svg
            .contains("View profile"));
    }
    data.calendar.swap(0, 1);
    assert!(data.check(&p.github).is_err());
    assert!(engine::city(&[], 0).is_err());
}
#[test]
fn public_levels_get_wide_and_compact_versions() {
    let (p, mut data) = fixture();
    let proj = &p.projects[1];
    data.repositories.names = vec![proj.repo.clone()];
    data.repositories.total = 1;
    data.repositories.latest.clear();
    let page = publish::generate(&p, &data).unwrap();
    assert!(page.images[&proj.id]
        .svg
        .contains("viewBox=\"0 0 416 320\""));
    assert!(page.images[&format!("{}-narrow", proj.id)]
        .svg
        .contains("viewBox=\"0 0 176 248\""));
    assert!(!page.images.contains_key("link-demo"));
}
#[test]
fn type_fits_longer_text_and_escapes_markup() {
    let (mut p, _) = fixture();
    let proj = &mut p.projects[0];
    let size = |img: render::Image| {
        let doc = roxmltree::Document::parse(&img.svg).unwrap();
        doc.descendants()
            .find(|n| n.attribute("class") == Some("heading"))
            .unwrap()
            .attribute("font-size")
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    let short = size(render::project(proj, false, 1).unwrap());
    proj.name = "Longer project title with <symbols> & quotes".into();
    let img = render::project(proj, false, 1).unwrap();
    assert!(img.svg.contains("&lt;symbols&gt; &amp;"));
    assert!(size(img) < short);
    p.name = "Zoë Zhang".into();
    assert!(render::hero(&p, true).unwrap().svg.contains(">Zoë</text>"));
}

#[test]
fn start_menu_and_character_navigation() {
    let (p, data) = fixture();
    let page = publish::generate(&p, &data).unwrap();
    for target in ["menu", "characters", "stats", "links"] {
        assert!(page.readme.contains(&format!("name=\"{target}\"")));
        assert!(page.readme.contains(&format!("href=\"#{target}\"")));
        assert!(page.preview.contains(&format!("id=\"{target}\"")));
    }
    for (id, name, role, _) in render::CAST {
        let key = format!("player-{id}");
        assert!(page.images[&key].alt.contains(role));
        assert!(page.images[&format!("{key}-narrow")].alt.contains(name));
        assert!(page.preview.contains(&format!("Choose {role} for {name}")));
        assert!(page.site.contains(&format!("body:has(#{id}:checked)")));
    }
    assert_eq!(page.site.matches("type=\"radio\"").count(), 3);
    assert_eq!(page.site.matches(" checked>").count(), 1);
    assert!(page.site.contains("animation-timeline:scroll(root block)"));
    assert!(page.site.contains("prefers-reduced-motion:no-preference"));
    assert!(!page.readme.contains("<script"));
    assert!(!page.readme.contains("<style"));
    for (i, proj) in p
        .projects
        .iter()
        .filter(|p| data.repositories.names.contains(&p.repo))
        .enumerate()
    {
        assert!(page.images[&proj.id]
            .alt
            .starts_with(&format!("Level {:02}", i + 1)));
        assert!(page.images.contains_key(&format!("{}-narrow", proj.id)));
    }
}

#[test]
fn compact_cards_keep_odd_entries_and_match_in_both_outputs() {
    let (p, mut data) = fixture();
    for count in 1..=p.projects.len() {
        data.repositories.names = p.projects[..count]
            .iter()
            .map(|item| item.repo.clone())
            .collect();
        data.repositories.total = count;
        data.repositories.latest.clear();
        let page = publish::generate(&p, &data).unwrap();
        assert_eq!(
            page.readme.matches(r#"width="45%""#).count(),
            count + render::CAST.len()
        );
        assert_eq!(page.readme.matches("&emsp;&ensp;").count(), 1 + count / 2);
        assert_eq!(page.readme.matches("<br><br>").count(), 1 + (count - 1) / 2);
        assert_eq!(page.site.matches("<article>").count(), count);
        assert!(!page.site.contains("featured"));
        for key in p.projects[..count]
            .iter()
            .map(|item| item.id.as_str())
            .chain(["player-leetcode", "player-codechef", "player-gfg"])
        {
            for suffix in ["", "-narrow"] {
                let base = format!("{key}{suffix}");
                let image = &page.images[&base];
                assert!(image.svg.contains("id=\"circuit\""));
                assert!(image.svg.contains("class=\"pulse\""));
                assert!(page.readme.contains(&format!("assets/{base}.svg")));
            }
        }
    }
}

#[test]
fn flashcards_share_columns_and_eight_point_baselines() {
    let (p, data) = fixture();
    for (narrow, width, inset) in [(false, 416, 24), (true, 176, 16)] {
        let cards = (0..render::CAST.len()).map(|i| render::character(&data, i, narrow).unwrap());
        let levels = p
            .projects
            .iter()
            .enumerate()
            .map(|(i, item)| render::project(item, !narrow, i + 1).unwrap());
        for card in cards.chain(levels) {
            assert_eq!(card.width, width);
            assert_eq!(card.height % 8, 0);
            let doc = roxmltree::Document::parse(&card.svg).unwrap();
            for node in doc
                .root_element()
                .children()
                .filter(|n| n.has_tag_name("text"))
            {
                let y: i32 = node.attribute("y").unwrap().parse().unwrap();
                assert_eq!(y % 8, 0, "{}", card.alt);
                if node.attribute("class") == Some("body") && node.text() != Some("solved") {
                    assert_eq!(node.attribute("x").unwrap().parse::<i32>().unwrap(), inset);
                }
            }
        }
    }
}

#[test]
fn mobile_stack_wraps_between_tools() {
    let (mut p, _) = fixture();
    let item = &mut p.projects[0];
    item.tools = "JavaScript · Browser extension".to_owned();
    let card = render::project(item, false, 1).unwrap();
    assert!(card.svg.contains(">JavaScript</text>"));
    assert!(card.svg.contains(">Browser extension</text>"));
}

#[test]
fn codechef_uses_the_mage_and_only_displays_a_real_rating() {
    let (p, mut data) = fixture();
    data.codechef = Some(data::CodeChef {
        solved: 5,
        rating: None,
    });
    let page = publish::generate(&p, &data).unwrap();
    assert!(page
        .site
        .contains(r#"class="codechef" href="https://www.codechef.com/users/all00k""#));
    assert!(page.site.contains("Choose Mage for CodeChef"));
    assert!(!page.readme.contains("player-hackerrank"));
    assert!(page.readme.contains("link-hackerrank.svg"));
    assert!(page.site.contains("cursor:default"));
    assert!(page.site.contains("cursor:pointer"));
    for narrow in [true, false] {
        let card = render::character(&data, 1, narrow).unwrap();
        assert!(card.alt.contains("5 solved"));
        assert!(!card.alt.contains("Rating"));
    }
    data.codechef.as_mut().unwrap().rating = Some(1643);
    for narrow in [true, false] {
        assert!(render::character(&data, 1, narrow)
            .unwrap()
            .alt
            .contains("Rating 1643"));
    }
}

#[test]
fn air_scene_and_card_do_not_share_gradient_ids() {
    let (p, _) = fixture();
    let air = p.projects.iter().find(|item| item.id == "air").unwrap();
    for wide in [true, false] {
        let card = render::project(air, wide, 1).unwrap();
        let doc = roxmltree::Document::parse(&card.svg).unwrap();
        let mut ids = std::collections::HashSet::new();
        for id in doc.descendants().filter_map(|node| node.attribute("id")) {
            assert!(ids.insert(id), "Duplicate id {id}");
        }
    }
}

#[test]
fn crystal_loops_without_a_jump() {
    let svg = format!("<svg>{}</svg>", engine::crystal().unwrap());
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let faces = doc
        .descendants()
        .filter(|n| n.attribute("attributeName") == Some("points"))
        .collect::<Vec<_>>();
    assert_eq!(faces.len(), 12);
    for face in faces {
        let keys = face
            .attribute("values")
            .unwrap()
            .split(';')
            .collect::<Vec<_>>();
        assert_eq!(keys.first(), keys.last());
        assert_ne!(keys[0], keys[keys.len() / 4]);
        assert_eq!(face.parent().unwrap().attribute("points"), Some(keys[0]));
    }
}
