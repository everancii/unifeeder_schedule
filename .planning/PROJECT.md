# Unifeeder Schedule Monitor

## What This Is

A Rust/Tauri desktop application that monitors vessel schedules from the Unifeeder shipping line. The app periodically checks for schedule updates and notifies users when monitored vessels have changes. Users can view current schedules in multiple formats and manage which vessels to track.

## Core Value

Users stay informed about vessel schedule changes without manually checking the website or Telegram bot — they get notified immediately when something important changes.

## Requirements

### Validated

- ✓ Vessel schedule data scraping from Unifeeder API — `bot/scrap.py`
- ✓ Session-based authentication with Unifeeder website — `bot/scrap.py`
- ✓ Vessel list fetching and parsing — `bot/scrap.py`
- ✓ Schedule data extraction with regex parsing — `bot/scrap.py`
- ✓ User favorites persistence (JSON) — `user_favorites.json`
- ✓ Date range configuration — `user_preferences/`

### Active

- [ ] Rust/Tauri desktop application with modern UI
- [ ] Port Python scraping logic to Rust (HTTP client, parsing, session management)
- [ ] Background monitoring service (5-minute intervals)
- [ ] Native OS notifications for schedule changes
- [ ] Import favorites from existing `user_favorites.json`
- [ ] Search and select vessels to monitor
- [ ] Multiple view modes: table, cards, timeline/Gantt
- [ ] Display full schedule details (ports, times, duration, status)
- [ ] Settings panel for notification preferences
- [ ] System tray integration

### Out of Scope

- Mobile app — Desktop focus for v1
- Real-time WebSocket updates — Polling-based is sufficient
- Multiple user accounts — Single user desktop app
- Telegram bot replacement — Complements existing bot
- Historical data tracking — Current schedule only

## Context

**Existing Codebase:**
- Python Telegram bot (`bot/unifeeder.py`, `bot/scrap.py`)
- Working scraping logic for Unifeeder website
- User favorites stored in `user_favorites.json`
- User preferences in `user_preferences/user_{id}_prefs.json`

**Porting Strategy:**
- Migrate HTTP client logic from Python `httpx` to Rust `reqwest`
- Port regex-based parsing functions
- Replicate session cookie management
- Import existing user favorites as starting point

**Tech Stack:**
- **Frontend:** Tauri (WebView-based desktop UI)
- **Backend:** Rust with tokio for async
- **HTTP Client:** reqwest with cookie store
- **UI Framework:** React/Vue/Svelte (Tauri default)
- **Notifications:** notify-rust (cross-platform)
- **Storage:** Local JSON or SQLite for settings

## Constraints

- **Tech Stack:** Rust + Tauri (user preference)
- **Monitoring Interval:** 5 minutes (reasonable for shipping schedules)
- **Compatibility:** Windows, macOS, Linux support via Tauri
- **Data Source:** Unifeeder public website (no API changes)

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Port scraping to Rust vs call Python | Better integration, single binary, no Python dependency | — Pending |
| Native notifications vs in-app only | User wants desktop alerts without app in focus | — Pending |
| Specific vessels only vs all | Focused monitoring, less noise | — Pending |
| Multiple view modes | User wants flexibility in viewing schedules | — Pending |
| Import existing favorites | Leverage existing user data, smooth migration | — Pending |

---
*Last updated: 2026-02-13 after initialization*
