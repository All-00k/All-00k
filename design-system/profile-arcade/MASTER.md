# Profile Arcade

The [reference profile](https://github.com/Sudhss) informed the type hierarchy, dark palette and copper circuitry. The [HTML template](../../src/preview.html) and [SVG renderer](../../src/render/mod.rs) share the same colors and font families.

## Start screen

Pair the Delhi skyline and pirate with a two-line name, location, one-line introduction and a single **Start game** button. Keep the skyline clear of the text. At 700 px and below, place it under the introduction.

| Purpose | Color |
| --- | --- |
| Background and cards | `#0D1117` and `#111821` |
| Main and secondary text | `#E6EDF3` and `#B6C2CF` |
| Title strokes and pulse | `#E7AE51` and `#48E6D3` |
| Knight, Mage and Ranger | `#F1BB5F`, `#B4A5FF` and `#48D8C4` |

Use fine borders and rounded panels. Reserve the pixel art for characters, collectibles and gameplay. Apply the chosen character’s accent to Continue, the progress bar and section dividers.

## Type and layout

- Build the name from single-stroke circuit traces. Fit each line to its available width. Use system text for unsupported characters.
- Use the system sans-serif family for headings, scores and descriptions. Use monospace for technical details, class names and navigation buttons.
- Keep scores prominent beside the character illustrations. Display the three cards in a row on desktop and a stack on phones.
- Present project levels in reading order. An odd number of levels puts the first game in a full-width feature. Pair the rest above 920 px and switch to a single column below that breakpoint.

## Motion and access

Keep navigation and the scroll marker on a steady timeline. Ease in the sword movement and ease out the card entrances. Keep the original scene clocks intact. Allow keyboard selection with arrow keys, visible focus, and navigation that clears the sticky header.

Provide still frames for both layouts. Pause swaps in those frames and suppresses page movement. Reduced motion selects them by default. Preserve dimensions, descriptions, statistics and links for both modes.
