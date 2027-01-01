# Profile Arcade

The [reference profile](https://github.com/Sudhss) informed the type hierarchy, dark palette and copper circuitry. The [HTML template](../../src/preview.html) and [SVG renderer](../../src/render/mod.rs) share the same colors and font families.

## Start screen

Pair the Delhi skyline and pirate with a two-line name, location, one-line introduction and a single **Start game** button. Leave space above the skyline for the rotating glass cube. At 700 px and below place both under the introduction.

| Purpose | Color |
| --- | --- |
| Background and cards | `#080F19` and `#0E1C2B` |
| Main and secondary text | `#E6EDF3` and `#B6C2CF` |
| Title strokes and pulse | `#E7AE51` and `#48E6D3` |
| Knight, Mage and Ranger | `#F1BB5F`, `#B4A5FF` and `#48D8C4` |

Use fine borders and rounded panels. Reserve the pixel art for characters, collectibles and gameplay. Apply the chosen character’s accent to Continue, the progress bar and section dividers.

## Type and layout

- Build the name from single-stroke circuit traces. Fit each line to its available width. Use system text for unsupported characters.
- Use Restful Silent Regular for section headings, titles and the introduction. Set text, numbers, labels and controls in Gravitica Light. Keep the native weights and disable synthetic bold and italic.
- Use only 12, 16 and 24 px in the [shared type styles](../../src/typography.css). Use 12 px for compact details, 16 px for copy and controls and 24 px for titles and key figures. On narrow cards step down a size or wrap at a word boundary. The finished artwork scales with its container.
- Show LeetCode, CodeChef and GeeksforGeeks in that order. Keep the solved count prominent for each character. Show the CodeChef rating when available.
- Keep both card sections in two equal columns. The README centers an unpaired card. The interactive page places the selection controls beside the ranger and centers the last odd project.
- Align card content on an 8-point grid. The wide artwork uses a 416 px column and 24 px insets. Compact artwork uses a 176 px column and 16 px insets. Titles, copy and gameplay windows share the same left edge. The artwork scales with its column.
- In the interactive view use 32 px gaps on desktop, 24 px on tablets and 16 px on phones. Leave 64, 48 and 40 px respectively between sections. In the README reserve 45% per card and use a 1.5 em gap to fit both cards without custom CSS.
- Preserve the gameplay scene beneath each caption. At 700 px and below, move the level number above the title and break the stack between tool names.

## Motion and access

Keep the circuit pulses behind the text. The ambient light follows the selected character and the dot pattern shifts with scrolling. Keep the cube and circuit effects independent of the five original gameplay timelines. Use the native arrow and hand cursors. Allow keyboard selection with arrow keys, visible focus, and navigation that clears the sticky header.

Provide still frames for both layouts. Pause swaps in those frames and suppresses page movement. Reduced motion selects them by default. Preserve dimensions, descriptions, statistics and links for both modes.
