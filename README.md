# DreamLog

A desktop app combining a **dream & mood journal** with a **deep idle game** (Sun & Moon). Built with Tauri 2 + Svelte 5 + SQLite — fully offline, no accounts, no cloud.

## Features

### Journal
- Daily dream entries
- Multi-dimensional mood tracking with custom sliders
- Custom tags with color coding
- Month-view calendar with mood heatmap
- Streak tracking and weekly writing goals
- Pattern analysis — mood history charts, tag frequency (Chart.js)
- Full-text search

### Sun & Moon (Idle Game)
- Day/Night phase cycle with two parallel resource economies (Light & Stars)
- 11 building tiers per side, T6–T11 unlock at prestige milestones
- 19 upgrades forming a progression ladder (T1 doublers → ×10 endgame all-buildings)
- Auto-buy per building with resource buffer
- Boost — 2× production + 2× time acceleration
- **Eclipse Prestige** — reset for Eclipse Shards; threshold scales ×4 per run
- **Void Ascension** — second prestige layer at 5+ prestiges, earns Void Crystals
- **Skill Tree** — 12 nodes across Solar / Lunar / Eclipse paths
- **Crafting** — forge resources into permanent Artifacts with unique effects
- **Shard Shop** — 8 permanent shard upgrades surviving all resets
- **Expeditions** — real-time missions (30 min → 24 h) with animated UI; costs and rewards scale with prestige
- **Achievements** — 13 milestones with production-scaled rewards
- **Constellations** — unlock by combining journal entry count with resources (journal ↔ game bridge)
- **Daily Offering** — 24h sacrifice → production burst scaling with prestige
- Visual: orbiting dot rings, perspective bird flocks, clickable meteor showers, float text

<img width="1195" height="806" alt="Screenshot_20260609_141333" src="https://github.com/user-attachments/assets/e2617dc0-8413-4367-b893-7c11d86bd3cf" /><img width="1190" height="875" alt="Screenshot_20260609_160909" src="https://github.com/user-attachments/assets/9f7c844e-f9af-4dce-a2cc-6a504feba16e" />


### App
- 12 themes: Dark, Light, AMOLED, Vaporwave, Cyberpunk, Midnight, Forest, Sunset, Sakura, Nord, Ocean, Rose
- Accent color, font, border radius, density modes
- Customizable profile with avatar and bio
- Linux .desktop launcher

## Stack

| Layer | Technology |
|-------|-----------|
| Desktop shell | [Tauri 2](https://tauri.app/) |
| Frontend | [Svelte 5](https://svelte.dev/) + SvelteKit |
| Language | TypeScript + Rust |
| Database | SQLite via `rusqlite` (bundled) |
| Charts | Chart.js |

## Building

**Prerequisites:** Node 18+, Rust stable, [Tauri system deps](https://tauri.app/start/prerequisites/)

```bash
git clone https://github.com/viktorjaxez/dreamlog-idle
cd dreamlog-idle
npm install

# Dev
npm run tauri dev

# Release binary
npm run tauri build
# → src-tauri/target/release/dreamlog
```

### Linux desktop launcher

Copy `dreamlog.desktop` to `~/.local/share/applications/` and update the `Exec=` path.

## Data

Local SQLite, no telemetry, no network.

- Linux: `~/.local/share/dreamlog/dreamlog.db`
- macOS: `~/Library/Application Support/dreamlog/dreamlog.db`
- Windows: `%APPDATA%\dreamlog\dreamlog.db`

## License

MIT

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) + [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).
