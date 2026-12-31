mod data;
mod engine;
mod publish;
mod render;

#[cfg(test)]
mod tests;

use std::{env, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let offline = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--offline" => true,
        _ => return Err("Usage: cargo run --locked -- [--offline]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let profile = data::profile()?;
    let data = data::load(root, &profile, offline)?;
    let page = publish::generate(&profile, &data)?;
    page.save(root, &data, offline)?;
    println!(
        "Rendered {} images, README.md, index.html and preview/index.html",
        page.images.len()
    );
    Ok(())
}
