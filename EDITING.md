# Alok’s GitHub profile

Open [the animated preview](preview/index.html) locally in a browser. The theme button switches between a Delhi sunrise and a night skyline. The preview embeds the images so you can open it offline. [README.md](README.md) contains the GitHub version, which uses the SVGs in `assets/`. GitHub determines the available width and wrapping.

## Editing the profile

Edit `profile.json` for the name, introduction, links, tools, project copy and order. Each project ID selects an illustration in `scripts/projects.mjs`. Add an illustration for any new ID. Edit `scripts/delhi.mjs` for the skyline and `scripts/stats.mjs` for the activity charts.

Use Node.js 22 or later. The generator uses built-in modules. From this folder, run the following to rebuild using the saved public data and run the checks.

```powershell
node scripts/build.mjs --offline
node --test scripts/check.test.mjs
```

To recheck repository visibility and refresh the data online, use `node scripts/build.mjs`. An offline build uses the saved snapshot from the last online run.

## What the numbers mean

- The GitHub requests are signed out. Only original public repositories owned by All-00k count. The profile repository and forks are excluded. The updater checks each project individually before including it.
- The city plots commits credited to All-00k on those repositories’ default branches, by UTC author date, over 365 days. Each tower is one active day. Gold marks the highest count. The standard GitHub calendar covers more types of activity.
- The recent push chart uses the four most recently pushed public projects. Dates come from GitHub’s repository metadata.
- LeetCode reports solved problems by difficulty. GeeksforGeeks reports solved problems and coding score. HackerRank shows challenges and points in Problem Solving. CodeChef and LinkedIn are direct links.
- If a coding service is unavailable, the build keeps that service’s last saved values. GitHub visibility checks must succeed for a fresh online build.

## Updates

The included GitHub Actions file is inactive on your computer. In a future `All-00k/All-00k` repository with Actions enabled and write access to `main`, it runs every six hours or on demand. It commits changed README and asset files only after testing. Local preview files are excluded from Git. The profile has no dependency on an external stats card service.
