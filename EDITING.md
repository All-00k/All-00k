# Editing the profile

Open [the interactive profile](index.html) with its adjacent `assets/` directory, or open [the standalone preview](preview/index.html) after building. The preview contains the artwork and lettering in one offline file.

Select **Start Game**, pick a knight, mage or ranger, then choose **Continue** to see the five project levels. The selected character changes the profile link, accent color and scroll marker. Keyboard users can tab to the character group and use the arrow keys to switch. The marker and level entrances use CSS scroll timelines in supported browsers. Use **Pause** to switch to still illustrations and stop scroll effects without losing your place. **Resume** restores motion. The page opens with still artwork and hides the toggle when the operating system requests reduced motion.

[README.md](README.md) uses the same artwork with standard GitHub links and named anchors. Selecting a character there opens its coding profile directly. Each animated scene includes a still source for viewers that honor reduced motion in picture elements. The page-wide effects run in the HTML versions because [GitHub filters custom styles from Markdown](https://github.com/github/markup#github-markup).

## Build and test

Use stable Rust with Cargo and a C++17 compiler. On Windows, the MSVC Rust toolchain works with Visual Studio Build Tools and the Windows SDK. On Linux, install g++ or clang++. Cargo compiles the C++ code through `build.rs`. Live updates also use `curl`.

Run these commands at the repository root. The first build downloads the packages pinned in `Cargo.lock`.

```sh
cargo test --locked
cargo run --locked -- --offline
```

The offline build reads `assets/activity.json`. Once the crates are cached, use `cargo run --locked --offline -- --offline` to keep Cargo offline too. Run `cargo run --locked` to refresh public data. Each build validates the generated images before writing the README and preview.

## Edit the design

[The design guide](design-system/profile-arcade/MASTER.md) covers the palette, typography and screen layouts. The build runs independently of UI/UX Pro Max.

- Change the name, tagline, links and ordered projects in [profile.json](profile.json). Each card accepts one or two lines of copy. Its title, stack and description scale to fit their available widths.
- Edit [the start menu and character cards](src/render/menu.rs), [level layouts and typography](src/render/mod.rs) and [activity charts](src/render/stats.rs) in Rust. The README banner and HTML heading share a C++ circuit alphabet. The skyline is shared with the interactive start screen. Names outside that alphabet fall back to system fonts. Project titles, descriptions and technical labels use separate type styles.
- The [shared type styles](src/typography.css) use Gravitica Light for controls, scores and copy, and Restful Silent Regular for headings and the introduction. The three sizes are 12, 16 and 24 px. Keep font synthesis disabled. The `charge` keyframes control the teal highlight in the name.
- After changing the wording, put `Gravitica-Light.otf` and `Restful Silent.ttf` in the ignored `target/profile-fonts/` directory and run `cargo run --locked -- --lettering`. This reads the saved activity and redraws [the lettering](art/lettering.json). Commit the artwork and generated outputs. Keep the original fonts local.
- Normal and scheduled builds use the rendered phrases and can assemble new scores, ratings and dates from the counter artwork. New names or text without artwork use the browser’s font stack until you redraw the lettering.
- [The C++ cube renderer](engine/crystal.hpp) projects a glass shell and metallic core into an animated SVG. [The circuit paths](art/circuit.svg.in) carry pulses across the card backgrounds and the sides of the interactive page. Use distinct IDs for the frame and each gameplay scene because the renderer combines them into one SVG.
- [The HTML template](src/preview.html) controls the sticky navigation, radio buttons and scroll animations. The three player sprites in `art/` are shared between the cards and the progress track. Edit the template, then rebuild both HTML outputs.
- The files in [art](art) are SVG fragments. The renderer inserts the animated pirate at `<!-- player -->` and embeds [the avatar](assets/arena-player.png) at `{{avatar}}`. Keep the avatar in place when regenerating the other assets.
- [The movement code](engine/motion.hpp) sets the pirate’s route, facing, arc and pose clock. [The artwork](art/pirate.svg.in) contains the matching poses. The card timelines also control coins, crabs, the coding duel, the voice channels and form filling. When changing timing, check the associated effects and [regression tests](src/tests.rs) together.
- [The C++ renderer](engine/arcade.cpp) draws the circuit lettering and isometric commit map. [The Rust publisher](src/publish.rs) numbers the public levels in profile order. The README centers pairs of 45% cards with a 1.5 em gap and a blank line between rows. At 700 px and below captions reflow. Separate tools with ` · ` to keep each name together.
- The character and gameplay SVGs share an 8-point grid in [the renderer](src/render/mod.rs). Adjust `card_column` to change the width and text inset for both. The interactive preview uses the same column widths and an 8 px spacing unit in [the HTML template](src/preview.html).

## How the numbers work

The [Stubble Alert scene](src/render/air.rs) uses illustrative AQI values for five locations. Each forecast has ten samples, eight hours apart. The phone and enlarged screen share a trend line. Edit the stops in route order. The C++ engine uses their coordinates and the same timing as the forecast changes.

[The updater](src/data.rs) uses signed-out GitHub requests. Each listed repository is rechecked for ownership and public visibility. It skips forks and this profile repository. The city counts distinct commits credited to the account on those repositories’ default branches over 365 UTC days. Each tower represents an active day, with gold roofs marking the highest daily total. The four recent pushes use GitHub’s repository timestamps.

The Knight shows LeetCode totals by difficulty. The Mage shows CodeChef problems solved and the current rating when available. The Ranger shows GeeksforGeeks problems solved and coding score. HackerRank remains a footer link. The updater retries temporary errors and keeps the previous snapshot for a failed source. If GitHub is unavailable, the build requires a valid saved calendar and repository list for the same account.

[GitHub Actions](.github/workflows/profile.yml) runs on relevant pushes to `main`, on manual dispatch and hourly at minute 17 UTC. The job tests the renderer, refreshes the data and commits only changed outputs. Check the run summary for displayed totals and look for warnings when a service falls back to saved data. The standalone preview and local build outputs stay out of Git.
