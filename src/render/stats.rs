use super::*;
use crate::{data::Data, engine::Point};
use chrono::{Datelike, NaiveDate};

pub fn activity(data: &Data, narrow: bool) -> Result<Image> {
    let counts: Vec<_> = data.calendar.iter().map(|v| v.1).collect();
    let total: u32 = counts.iter().sum();
    let active = counts.iter().filter(|&&n| n > 0).count();
    let peak = counts.iter().max().copied().unwrap_or(0);
    let first = data.calendar[0].0.parse::<NaiveDate>()?;
    let start = first.weekday().num_days_from_sunday();
    let (w, h) = if narrow { (640, 482) } else { (1200, 512) };
    let mut s = frame(w, h) + SPRITE;
    for (i, (name, n)) in [
        ("Commits", total),
        ("Active days", active as u32),
        ("Most in a day", peak),
        ("Public projects", data.repositories.total as u32),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as i32;
        let (x, y) = if narrow {
            (31 + i % 2 * 313, 51 + i / 2 * 98)
        } else {
            (40 + i * 294, 66)
        };
        if i % 2 == 1 || (!narrow && i > 0) {
            s += &format!(
                r##"<path d="M{} {}v71" stroke="#2b3745" stroke-width="2"/>"##,
                x - 22,
                y - 33
            );
        }
        s += &text(
            x,
            y,
            &n.to_string(),
            Metric,
            DISPLAY,
            235,
            [MINT, INK, GOLD, INK][i as usize],
        );
        s += &text(x, y + 34, name, Body, REGULAR, 256, BODY);
    }
    let mut city = engine::city(&counts, start)?;
    let mut last = -5;
    for (i, (date, _)) in data.calendar.iter().enumerate() {
        let week = (i as i32 + start as i32) / 7;
        if !date.ends_with("-01") || week - last < if narrow { 10 } else { 3 } {
            continue;
        }
        let month = date.parse::<NaiveDate>()?.format("%b").to_string();
        city += &label(
            60 + week * 19,
            257 + week * 8 / 5,
            &month,
            Label,
            if narrow { DISPLAY } else { REGULAR },
            if narrow { 110 } else { 56 },
            DIM,
            "middle",
        );
        last = week;
    }
    let transform = if narrow {
        "translate(0 195) scale(.5333)"
    } else {
        "translate(0 107)"
    };
    s += &format!(r#"<g transform="{transform}">{city}</g>"#);
    let end = &data.calendar.last().unwrap().0;
    s += &text(
        33,
        h - 29,
        "Commits over 365 days",
        Body,
        REGULAR,
        345,
        BODY,
    );
    s += &label(w - 34, h - 29, end, Label, REGULAR, 210, DIM, "end");
    Ok(svg(w,h,&format!("{total} commits on my public repositories over {active} active days. Peak of {peak} commits in one day."),s))
}

fn island(x: i32, y: i32, color: &str, narrow: bool) -> String {
    let scale = if narrow { ".38 .72" } else { "1 1" };
    let mut body = format!(
        r##"<g transform="scale({scale})">
<path fill="#172332" d="M-100 0H100V17H81V24H58V31H28V36H-32V31H-67V24H-86V17H-100Z"/>
<path fill="#2d435a" d="M-100 0H100V14H90V19H67V13H43V24H18V16H-11V25H-31V18H-56V12H-75V21H-91V14H-100Z"/>
<path fill="{color}" d="M-100 0H100V6H92V9H84V6H51V12H45V6H2V10H-7V6H-41V11H-50V6H-86V10H-91V6H-100Z"/>
<path fill="#fff" opacity=".45" d="M-100 0H100V2H-100Z"/></g>"##
    );
    if !narrow {
        body += &format!(
            r##"<path fill="#889bad" d="M-87 0V-48H-83V0Z"/><path fill="{color}" d="M-83-47H-52V-42H-45V-27H-65V-32H-83Z"/><rect x="-89" y="-52" width="8" height="8" fill="{GOLD}"/>"##
        );
    }
    group(x, y, body)
}
pub fn recent(data: &Data, narrow: bool) -> Result<Image> {
    let rows = &data.repositories.latest[..data.repositories.latest.len().min(4)];
    let (w, h) = if narrow {
        (540, 85 + rows.len() as i32 * 106)
    } else {
        (1200, 317)
    };
    let mut body = frame(w, h) + SPRITE + &text(29, 48, "Recent pushes", Title, DISPLAY, 360, INK);
    let mut stops = Vec::new();
    let mut alt = vec![];
    for (i, (repo, date)) in rows.iter().enumerate() {
        let x = if narrow {
            [55, 141][i % 2]
        } else {
            30 + 570 * (2 * i as i32 + 1) / rows.len() as i32
        };
        let y = if narrow {
            138 + i as i32 * 106
        } else {
            [177, 147, 184, 152][i]
        };
        stops.push(Point(x.into(), y.into()));
        body += &island(x, y, [MINT, GOLD, SKY, LILAC][i], narrow);
        let (lx, ly, anchor) = if narrow {
            (207, y - 23, "start")
        } else {
            (x, y + 69, "middle")
        };
        let mut name = repo.chars().take(20).collect::<String>();
        if name != *repo {
            name.push('…');
        }
        body += &label(
            lx,
            ly,
            &name,
            Label,
            REGULAR,
            if narrow { 309 } else { 264 },
            INK,
            anchor,
        );
        body += &label(lx, ly + 34, date, Label, REGULAR, 216, BODY, anchor);
        alt.push(format!("{repo} {date}"));
    }
    body += &engine::islands(&stops, narrow)?;
    Ok(svg(
        w,
        h,
        &format!("Latest project pushes. {}", alt.join(", ")),
        body,
    ))
}
