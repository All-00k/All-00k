use super::{
    engine::{self, Point},
    Result, SPRITE,
};
use std::fmt::Write;

// One clock drives the C++ jumps, the map highlights and the phone display.
// The final half second belongs to the first stop, after the return jump.
const INTERVAL: f64 = 2.5;
const TAIL: f64 = 0.5;
const PERIOD: f64 = INTERVAL * STOPS.len() as f64;

struct Stop {
    name: &'static str,
    point: Point,
    color: &'static str,
    samples: [u16; 10],
}

// Illustrative AQI samples at eight-hour intervals, never live readings.
const STOPS: [Stop; 5] = [
    Stop {
        name: "Dwarka",
        point: Point(65., 156.),
        color: "#ffcf63",
        samples: [128, 144, 173, 152, 114, 93, 117, 161, 150, 136],
    },
    Stop {
        name: "Rohini",
        point: Point(140., 94.),
        color: "#ff906a",
        samples: [218, 187, 161, 177, 211, 225, 185, 140, 122, 110],
    },
    Stop {
        name: "India Gate",
        point: Point(222., 126.),
        color: "#5de3cb",
        samples: [84, 68, 77, 104, 125, 104, 133, 152, 112, 89],
    },
    Stop {
        name: "Anand Vihar",
        point: Point(323., 93.),
        color: "#ff8178",
        samples: [246, 227, 161, 142, 198, 221, 236, 216, 168, 184],
    },
    Stop {
        name: "Saket",
        point: Point(149., 186.),
        color: "#6ee6c0",
        samples: [92, 116, 136, 113, 88, 74, 81, 114, 126, 152],
    },
];

fn touchdown(i: usize) -> f64 {
    i as f64 * INTERVAL - TAIL
}

// Each stop becomes visible on contact. Only the plot interpolates between
// samples, so the app never displays two place names at the same time.
fn animate(attr: &str, states: &[String], smooth: bool) -> String {
    let mut times = vec!["0".to_owned()];
    let mut values = vec![states[0].as_str()];
    for i in 1..=STOPS.len() {
        let at = touchdown(i);
        if smooth {
            times.push(format!("{:.5}", at / PERIOD));
            values.push(&states[i - 1]);
        }
        let end = if smooth { at + 0.32 } else { at };
        times.push(format!("{:.5}", end / PERIOD));
        values.push(&states[i % STOPS.len()]);
    }
    times.push("1".into());
    values.push(&states[0]);
    let mode = if smooth { "linear" } else { "discrete" };
    format!(
        r#"<animate attributeName="{attr}" dur="{PERIOD}s" calcMode="{mode}" repeatCount="indefinite" keyTimes="{}" values="{}"/>"#,
        times.join(";"),
        values.join(";")
    )
}

fn chart(stop: &Stop) -> String {
    let y = |v: u16| 193. - (v as f64 - 40.) * 0.19;
    let dx = 152. / (stop.samples.len() - 1) as f64;
    let mut path = format!("M405 {:.1}", y(stop.samples[0]));
    for (i, pair) in stop.samples.windows(2).enumerate() {
        let middle = 405. + dx * (i as f64 + 0.5);
        let end = middle + dx / 2.;
        let (a, b) = (y(pair[0]), y(pair[1]));
        write!(
            path,
            "C{middle:.1} {a:.1} {middle:.1} {b:.1} {end:.1} {b:.1}"
        )
        .unwrap();
    }
    path
}

fn plot() -> String {
    let lines: Vec<_> = STOPS.iter().map(chart).collect();
    let fills: Vec<_> = lines.iter().map(|d| format!("{d}V194H405Z")).collect();
    let colors: Vec<_> = STOPS.iter().map(|s| s.color.to_owned()).collect();
    format!(
        r##"<g data-chart="72h">
        <path fill="{}" opacity=".52" mask="url(#air-fade)" d="{}">{}{}</path>
        <defs><path id="air-trend" stroke="{}" stroke-linecap="round" fill="none" d="{}">{}{}</path></defs>
        <use href="#air-trend" stroke-width="3.8"/>
    </g>"##,
        colors[0],
        fills[0],
        animate("d", &fills, true),
        animate("fill", &colors, true),
        colors[0],
        lines[0],
        animate("d", &lines, true),
        animate("stroke", &colors, true)
    )
}

pub(super) fn scene() -> Result<String> {
    let stops = STOPS.each_ref().map(|s| s.point);
    let player = engine::forecast(&stops, INTERVAL, TAIL)?;
    let path = stops.map(|Point(x, y)| format!("{x} {y}")).join("L");
    let mut route = format!(
        r##"<g fill="none" stroke-linejoin="round" stroke-linecap="round">
        <path d="M{path}Z" stroke="#081326" stroke-width="6" opacity=".85"/>
        <path d="M{path}Z" stroke="#ffca55" stroke-dasharray="5 8" stroke-width="3"/>
    </g>"##
    );
    let mut screen = String::new();
    for (i, stop) in STOPS.iter().enumerate() {
        let Stop {
            name,
            point: Point(x, y),
            color,
            samples,
        } = stop;
        let states: Vec<_> = (0..STOPS.len())
            .map(|j| u8::from(j == i).to_string())
            .collect();
        let show = animate("opacity", &states, false);
        let visible = &states[0];
        write!(route, r##"<g data-stop="{name}" transform="translate({x} {y})">
            <use href="#air-pad"/>
            <g opacity="{visible}">{show}<use href="#air-active"/></g>
            <text y="26" fill="#f5f9ff" font-size="16.5" text-anchor="middle" font-weight="700" stroke="#071631" stroke-width="5" stroke-linejoin="round" paint-order="stroke">{name}</text>
        </g>"##).unwrap();
        write!(screen, r##"<g data-forecast="{name}" opacity="{visible}">{show}
            <text x="480" y="83" text-anchor="middle" font-size="22" font-weight="660" fill="#f4f9ff">{name}</text>
            <text x="480" y="125" text-anchor="middle" font-weight="830" font-size="44" fill="{color}">{}<tspan dx="7" font-size="20" font-weight="650">AQI</tspan></text>
        </g>"##,samples[0]).unwrap();
    }
    screen += &plot();
    let scene = include_str!("../../art/air.svg.in")
        .replace("{{tail}}", &TAIL.to_string())
        .replace("{{interval}}", &INTERVAL.to_string())
        .replace("<!-- route -->", &route)
        .replace("<!-- forecasts -->", &screen)
        .replace("<!-- player -->", &player);
    Ok(SPRITE.replace("#p-blade", "#air-handset") + &scene)
}
