# Editing the profile

Open [the interactive profile](index.html) with its adjacent `assets/` directory, or use [the standalone preview](preview/index.html) after building. The preview embeds the images and uses local system fonts so it works as a single offline file.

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
- Set the system sans-serif and monospace fonts in both [the template](src/preview.html) and [the SVG renderer](src/render/mod.rs). The name uses SVG strokes and terminals with a teal highlight. The `charge` keyframes in both files control its timing.
- [The HTML template](src/preview.html) controls the sticky navigation, radio buttons and scroll animations. The three player sprites in `art/` are shared between the cards and the progress track. Edit the template, then rebuild both HTML outputs.
- The files in [art](art) are SVG fragments. The renderer inserts the animated pirate at `<!-- player -->` and embeds [the avatar](assets/arena-player.png) at `{{avatar}}`. Keep the avatar in place when regenerating the other assets.
- [The movement code](engine/motion.hpp) sets the pirate’s route, facing, arc and pose clock. [The artwork](art/pirate.svg.in) contains the matching poses. The card timelines also control coins, crabs, the coding duel, the voice channels and form filling. When changing timing, check the associated effects and [regression tests](src/tests.rs) together.
- [The C++ renderer](engine/arcade.cpp) draws the circuit lettering and isometric commit map. [The Rust publisher](src/publish.rs) selects public projects and numbers the levels in profile order. When the count is odd, the first level fills the row. The other levels appear in pairs on desktop. Screens up to 700 px wide get compact layouts, and paired README images always use compact captions.

## How the numbers work

[The updater](src/data.rs) uses signed-out GitHub requests. Each listed repository is rechecked for ownership and public visibility. It skips forks and this profile repository. The city counts distinct commits credited to the account on those repositories’ default branches over 365 UTC days. Each tower represents an active day, with gold roofs marking the highest daily total. The four recent pushes use GitHub’s repository timestamps.

LeetCode provides the difficulty counts. GeeksforGeeks provides problems solved and coding score. HackerRank provides Problem Solving challenges and points. If a coding service is unavailable, its last saved values remain. A failed GitHub refresh stops the update.

[GitHub Actions](.github/workflows/profile.yml) runs on relevant pushes to `main`, manually, and every six hours. It runs the tests, rebuilds online and commits the updated README, root HTML and assets. The standalone preview and local build outputs stay out of Git.
