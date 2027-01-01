mod data;
mod engine;
mod lettering;
mod publish;
mod render;

#[cfg(test)]
mod tests;

use std::{env, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let (offline, draw_type) = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => (false, false),
        [flag] if flag == "--offline" => (true, false),
        [flag] if flag == "--lettering" => (true, true),
        _ => return Err("Usage: cargo run --locked -- [--offline|--lettering]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let profile = data::profile()?;
    let data = data::load(root, &profile, offline)?;
    let page = if draw_type {
        publish::draw_lettering(&profile, &data, root)?
    } else {
        publish::generate(&profile, &data)?
    };
    page.save(root, &data, offline)?;
    println!(
        "Rendered {} images, README.md, index.html and preview/index.html",
        page.images.len()
    );
    Ok(())
}
