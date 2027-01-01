use crate::Result;
use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::Path,
    process::Command,
    time::SystemTime,
};

#[derive(Deserialize)]
pub struct Project {
    pub id: String,
    pub repo: String,
    pub name: String,
    pub tools: String,
    pub copy: Vec<String>,
}
#[derive(Deserialize)]
pub struct Profile {
    pub github: String,
    pub name: String,
    pub tagline: String,
    pub location: String,
    pub links: BTreeMap<String, String>,
    pub projects: Vec<Project>,
}
pub fn profile() -> Result<Profile> {
    let p: Profile = serde_json::from_str(include_str!("../profile.json"))?;
    let mut ids = HashSet::new();
    if !github_name(&p.github) || p.name.trim().is_empty() {
        return Err("Missing name or GitHub account".into());
    }
    for item in &p.projects {
        if !ids.insert(&item.id)
            || !matches!(
                item.id.as_str(),
                "air" | "arena" | "voice" | "jump" | "form"
            )
            || !github_name(&item.repo)
            || item.copy.is_empty()
            || item.copy.len() > 2
        {
            return Err(format!("Check project {}", item.id).into());
        }
    }
    for url in p.links.values() {
        if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
            return Err("Expected HTTPS profile link".into());
        }
    }
    Ok(p)
}
fn github_name(s: &str) -> bool {
    !matches!(s, "" | "." | "..")
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
#[derive(Serialize, Deserialize, Default)]
pub struct Repositories {
    pub total: usize,
    pub names: Vec<String>,
    pub latest: Vec<(String, String)>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LeetCode {
    pub all: u32,
    pub easy: u32,
    pub medium: u32,
    pub hard: u32,
}
#[derive(Serialize, Deserialize)]
pub struct Gfg {
    pub solved: u32,
    pub score: u32,
}
#[derive(Serialize, Deserialize)]
pub struct CodeChef {
    pub solved: u32,
    pub rating: Option<u32>,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Data {
    pub github: String,
    pub calendar: Vec<(String, u32)>,
    pub repositories: Repositories,
    pub leetcode: Option<LeetCode>,
    pub gfg: Option<Gfg>,
    pub codechef: Option<CodeChef>,
}
impl Data {
    pub fn check(&self, account: &str) -> Result<()> {
        let r = &self.repositories;
        if self.github != account
            || self.calendar.len() != 365
            || r.total != r.names.len()
            || r.names
                .iter()
                .any(|n| !github_name(n) || n.eq_ignore_ascii_case(account))
            || r.latest
                .iter()
                .any(|(name, date)| !r.names.contains(name) || date.parse::<NaiveDate>().is_err())
        {
            return Err("Invalid activity snapshot or account mismatch".into());
        }
        let first = self.calendar[0].0.parse::<NaiveDate>()?;
        for (i, (date, _)) in self.calendar.iter().enumerate() {
            if first + Days::new(i as u64) != date.parse::<NaiveDate>()? {
                return Err("Calendar must contain consecutive UTC dates".into());
            }
        }
        Ok(())
    }
}

// curl runs without a user config, cookies or authentication. Never use the
// workflow token to discover repositories for a public-facing README.
fn request(url: &str, body: Option<Value>) -> Result<Option<String>> {
    let mut cmd = Command::new("curl");
    cmd.args([
        "--disable",
        "--silent",
        "--show-error",
        "--location",
        "--proto",
        "=https",
        "--max-time",
        "20",
        "--retry",
        "2",
        "--retry-delay",
        "2",
        "--retry-max-time",
        "35",
        "--user-agent",
        "Mozilla/5.0 (All-00k-profile)",
        "--write-out",
        "\n%{http_code}",
    ]);
    if let Some(body) = body {
        cmd.args([
            "--header",
            "Content-Type: application/json",
            "--data",
            &body.to_string(),
        ]);
    }
    let result = cmd.arg(url).output()?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned().into());
    }
    let text = String::from_utf8(result.stdout)?;
    let (response, status) = text.rsplit_once('\n').ok_or("Missing HTTP status")?;
    match status {
        "200" => Ok(Some(response.to_owned())),
        "404" => Ok(None),
        _ => Err(format!("HTTP {status} fetching {url}").into()),
    }
}

fn pages(url: &str, mut process: impl FnMut(&Value)) -> Result<()> {
    for page in 1.. {
        let text = request(&format!("{url}&per_page=100&page={page}"), None)?
            .ok_or("GitHub resource missing")?;
        let rows: Vec<Value> = serde_json::from_str(&text)?;
        for row in &rows {
            process(row);
        }
        if rows.len() < 100 {
            break;
        }
    }
    Ok(())
}

fn public(repo: &Value, user: &str) -> bool {
    repo["private"] == false
        && repo["fork"] == false
        && repo["visibility"] == "public"
        && repo["owner"]["login"]
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(user))
        && repo["name"]
            .as_str()
            .is_some_and(|s| github_name(s) && !s.eq_ignore_ascii_case(user))
}

fn add_commit(
    row: &Value,
    user: &str,
    seen: &mut HashSet<String>,
    days: &mut BTreeMap<String, u32>,
) {
    let Some(sha) = row["sha"].as_str() else {
        return;
    };
    let Some(day) = row["commit"]["author"]["date"]
        .as_str()
        .and_then(|d| d.get(..10))
    else {
        return;
    };
    if !row["author"]["login"]
        .as_str()
        .is_some_and(|s| s.eq_ignore_ascii_case(user))
    {
        return;
    }
    if let Some(count) = days.get_mut(day) {
        if seen.insert(sha.to_string()) {
            *count += 1;
        }
    }
}

fn github(data: &mut Data) -> Result<()> {
    let user = &data.github;
    let mut listed = Vec::new();
    let api = "https://api.github.com";
    pages(&format!("{api}/users/{user}/repos?type=owner"), |repo| {
        if public(repo, user) {
            listed.push(repo.clone());
        }
    })?;
    let today = DateTime::<Utc>::from(SystemTime::now()).date_naive();
    let first = today - Days::new(364);
    let mut calendar: BTreeMap<_, u32> = (0..365)
        .map(|i| ((first + Days::new(i)).to_string(), 0))
        .collect();
    let mut seen = HashSet::new();
    let mut records = Vec::new();
    for repo in listed {
        let name = repo["name"].as_str().ok_or("Missing name")?;
        let url = format!("{api}/repos/{user}/{name}");
        let Some(text) = request(&url, None)? else {
            continue;
        };
        let current: Value = serde_json::from_str(&text)?;
        if !public(&current, user) || current["id"] != repo["id"] || current["name"] != name {
            continue;
        }
        if current["size"].as_u64().unwrap_or(0) > 0 {
            pages(
                &format!("{url}/commits?author={user}&since={first}T00:00:00Z"),
                |row| {
                    add_commit(row, user, &mut seen, &mut calendar);
                },
            )?;
        }
        records.push((
            name.to_owned(),
            current["pushed_at"].as_str().unwrap_or("").to_owned(),
        ));
    }
    if records.is_empty() {
        return Err("No public original repositories confirmed, stopping refresh".into());
    }
    records.sort_by(|a, b| b.1.cmp(&a.1));
    data.repositories = Repositories {
        total: records.len(),
        names: records.iter().map(|r| r.0.clone()).collect(),
        latest: records
            .into_iter()
            .filter_map(|(name, date)| Some((name, date.get(..10)?.to_owned())))
            .take(4)
            .collect(),
    };
    data.calendar = calendar.into_iter().collect();
    Ok(())
}

fn leetcode(user: &str) -> Result<LeetCode> {
    let body = json!({"query":"query($u: String!){matchedUser(username:$u){submitStatsGlobal{acSubmissionNum{difficulty count}}}}","variables":{"u":user}});
    leetcode_stats(
        &request("https://leetcode.com/graphql/", Some(body))?.ok_or("No LeetCode data")?,
    )
}

fn leetcode_stats(response: &str) -> Result<LeetCode> {
    let v: Value = serde_json::from_str(response)?;
    let mut stats = json!({});
    for row in v["data"]["matchedUser"]["submitStatsGlobal"]["acSubmissionNum"]
        .as_array()
        .ok_or("Missing counts")?
    {
        stats[row["difficulty"].as_str().ok_or("Missing difficulty")?] = row["count"].clone();
    }
    Ok(serde_json::from_value(stats)?)
}

fn gfg_stats(html: &str) -> Result<Gfg> {
    let html = html.replace("\\\"", "\"");
    let read = |key: &str, suffix: &str| -> Result<u32> {
        for item in html.split(key).skip(1) {
            let Some(v) = item.trim_start().strip_prefix(':') else {
                continue;
            };
            let v = v.trim_start();
            let i = v.bytes().take_while(u8::is_ascii_digit).count();
            if i > 0 && v[i..].trim_start().starts_with(suffix) {
                return Ok(v[..i].parse()?);
            }
        }
        Err("Incomplete GeeksforGeeks data".into())
    };
    Ok(Gfg {
        solved: read("\"total_problems_solved\"", "")?,
        score: read("\"score\"", ",\"monthly_score\"")?,
    })
}

fn codechef_stats(html: &str) -> Result<CodeChef> {
    let solved = html
        .split_once("Total Problems Solved")
        .and_then(|(_, tail)| tail.trim_start().strip_prefix(':'))
        .and_then(|tail| tail.split('<').next())
        .ok_or("Missing CodeChef solved count")?
        .trim()
        .replace(',', "")
        .parse()?;

    // The star badge is also present on unrated accounts. Only use the
    // displayed rating or the latest entry in the public contest history.
    let displayed = [r#"class="rating-number""#, "class='rating-number'"]
        .iter()
        .find_map(|attr| {
            html.split_once(attr)?
                .1
                .split_once('>')?
                .1
                .split('<')
                .next()
        })
        .and_then(|s| s.trim().parse::<u32>().ok());
    let rating = if displayed.is_some() {
        displayed
    } else if let Some((_, script)) = html.split_once("var all_rating") {
        let raw = script
            .trim_start()
            .strip_prefix('=')
            .ok_or("Missing rating history")?;
        let history: Vec<Value> = serde_json::from_str(raw.split(';').next().unwrap_or(""))?;
        history
            .last()
            .map(|last| {
                let r = &last["rating"];
                r.as_str()
                    .and_then(|s| s.parse().ok())
                    .or_else(|| r.as_u64().and_then(|n| n.try_into().ok()))
                    .ok_or("Invalid CodeChef rating")
            })
            .transpose()?
    } else {
        None
    };
    Ok(CodeChef {
        solved,
        rating: rating.filter(|&r| r > 0),
    })
}

fn warn(key: &str, err: &dyn std::error::Error) {
    eprintln!("{key} refresh failed ({err})");
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        eprintln!("::warning title={key} refresh failed::Using the last saved data where available. Check the refresh log.");
    }
}

fn update<T>(key: &str, dest: &mut Option<T>, result: Result<T>) {
    match result {
        Ok(v) => {
            *dest = Some(v);
            println!("{key} refreshed");
        }
        Err(e) => warn(key, e.as_ref()),
    }
}

pub fn load(root: &Path, p: &Profile, offline: bool) -> Result<Data> {
    let file = root.join("assets/activity.json");
    let mut data: Data = if file.exists() {
        serde_json::from_slice(&fs::read(file)?)?
    } else {
        Data::default()
    };
    if !offline {
        if data.github != p.github {
            data = Data {
                github: p.github.clone(),
                ..Data::default()
            };
        }
        // GitHub only replaces its snapshot after every repository was checked.
        // A transient failure need not block the independent coding platforms.
        if let Err(err) = github(&mut data) {
            if data.check(&p.github).is_err() {
                return Err(err);
            }
            warn("GitHub", err.as_ref());
        }
        let handle = |key: &str| p.links.get(key)?.trim_end_matches('/').rsplit('/').next();
        if let Some(user) = handle("leetcode") {
            update("LeetCode", &mut data.leetcode, leetcode(user));
        }
        if let Some(url) = p.links.get("gfg") {
            update(
                "GeeksforGeeks",
                &mut data.gfg,
                request(url, None).and_then(|r| gfg_stats(&r.ok_or("Profile missing")?)),
            );
        }
        if let Some(url) = p.links.get("codechef") {
            update(
                "CodeChef",
                &mut data.codechef,
                request(url, None).and_then(|r| codechef_stats(&r.ok_or("Profile missing")?)),
            );
        }
    }
    data.check(&p.github)?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codechef_ignores_stars_and_reads_only_current_rating() {
        let html = "<span>1&#9733;</span><h3>Total Problems Solved: 5</h3>";
        let empty = codechef_stats(&format!("{html} var all_rating = [];")).unwrap();
        assert_eq!((empty.solved, empty.rating), (5, None));
        let history = r#"var all_rating = [{"rating":1600},{"rating":"1432"}];"#;
        assert_eq!(
            codechef_stats(&format!("{html}{history}")).unwrap().rating,
            Some(1432)
        );
        let badge = r#"<div class="rating-number">1520<span>details</span></div>"#;
        assert_eq!(
            codechef_stats(&format!("{html}{badge}{history}"))
                .unwrap()
                .rating,
            Some(1520)
        );
        assert!(codechef_stats("Sign in").is_err());
    }

    #[test]
    fn incomplete_leetcode_response_keeps_previous_counts() {
        let mut saved = Some(LeetCode {
            all: 4,
            easy: 3,
            medium: 1,
            hard: 0,
        });
        update(
            "LeetCode",
            &mut saved,
            leetcode_stats(r#"{"data":{"matchedUser":null}}"#),
        );
        assert_eq!(saved.as_ref().unwrap().all, 4);
        let counts = json!({"data":{"matchedUser":{"submitStatsGlobal":{"acSubmissionNum":[
            {"difficulty":"Medium","count":2},{"difficulty":"All","count":7},
            {"difficulty":"Easy","count":4},{"difficulty":"Hard","count":1}
        ]}}}});
        update("LeetCode", &mut saved, leetcode_stats(&counts.to_string()));
        let stats = saved.unwrap();
        assert_eq!(
            (stats.all, stats.easy, stats.medium, stats.hard),
            (7, 4, 2, 1)
        );
    }
    #[test]
    fn only_public_originals() {
        let repo = json!({"name":"demo","owner":{"login":"me"},"fork":false,"private":false,"visibility":"public"});
        assert!(public(&repo, "me"));
        for (field, value) in [
            ("name", json!("ME")),
            ("private", json!(true)),
            ("fork", json!(true)),
            ("visibility", Value::Null),
            ("owner", json!({"login":"elsewhere"})),
        ] {
            let mut bad = repo.clone();
            bad[field] = value;
            assert!(!public(&bad, "me"));
        }
    }
    #[test]
    fn correct_author_only_once() {
        let mut days = BTreeMap::from([("2026-12-01".into(), 0)]);
        let mut seen = HashSet::new();
        for (author, sha) in [("me", "a"), ("me", "a"), ("you", "b"), ("ME", "c")] {
            add_commit(
                &json!({"sha":sha,"author":{"login":author},"commit":{"author":{"date":"2026-12-01T00:00:00Z"}}}),
                "me",
                &mut seen,
                &mut days,
            );
        }
        assert_eq!(days["2026-12-01"], 2);
    }
    #[test]
    fn gfg_score_is_not_an_unrelated_score() {
        let stats = gfg_stats(
            "{\"score\":4,\"total_problems_solved\": 8,\"score\":17,\"monthly_score\":1}",
        )
        .unwrap();
        assert_eq!((stats.solved, stats.score), (8, 17));
    }
}
