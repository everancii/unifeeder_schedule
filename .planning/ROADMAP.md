# Unifeeder Schedule Monitor - Roadmap

## Overview

Desktop application that monitors Unifeeder vessel schedules, periodically checks for updates, and notifies users when monitored vessels have changes. Built with Rust/Tauri for cross-platform support with native OS notifications and system tray integration.

**Total Phases:** 7  
**Depth:** Standard  
**Coverage:** 10/10 requirements mapped

---

## Phase 1: Project Setup & Core Infrastructure

**Goal:** Establish foundation with working Tauri 2.0 app shell, project structure, and CI/CD pipeline.

### Dependencies
- None (first phase)

### Requirements
- SETUP-01: Initialize Tauri 2.0 project with vanilla TypeScript frontend
- SETUP-02: Configure tauri-plugin-store for settings persistence
- SETUP-03: Set up tokio async runtime with proper configuration
- SETUP-04: Implement logging with tauri-plugin-log
- SETUP-05: Create basic project structure (commands/, scraper/, scheduler/, state/ modules)
- SETUP-06: Verify empty shell builds and runs on Windows

### Success Criteria
1. User can run `npm run tauri dev` and see a blank window application launch
2. Application starts without errors and displays basic window
3. Settings can be saved and loaded using tauri-plugin-store
4. Logging outputs to file via tauri-plugin-log
5. Project builds successfully with `npm run tauri build`

### Plans
- [x] 01-01-PLAN.md — Initialize Tauri 2.0 project with vanilla TypeScript
- [x] 01-02-PLAN.md — Configure plugins and create module structure
- [x] 01-03-PLAN.md — Verify empty shell builds and runs

---

## Phase 2: Scraper & HTTP Infrastructure

**Goal:** Working HTTP client, HTML parsing, and data models for fetching vessel schedules from Unifeeder.

### Dependencies
- Phase 1 complete

### Requirements
- SCRAP-01: Implement reqwest HTTP client with cookie session management
- SCRAP-02: Port Python scraping logic to Rust (HTML parsing with scraper crate)
- SCRAP-03: Create data models for vessel schedules (ports, times, duration, status)
- SCRAP-04: Implement error handling and retry logic for failed requests
- SCRAP-05: Add rate limiting to respect Unifeeder website
- SCRAP-06: Create Tauri commands for manual scrape trigger

### Success Criteria
1. User can invoke a command to fetch vessel schedules and receive structured data
2. Scraped data includes vessel name, port, arrival/departure times, duration, status
3. Failed requests are retried with exponential backoff (up to 3 attempts)
4. HTTP client is shared across requests (connection pooling works)
5. Parsing errors are logged with helpful messages for debugging

### Plans
- [x] 02-01-PLAN.md — Add dependencies (reqwest, regex) and create data models
- [x] 02-02-PLAN.md — Implement HTTP client with cookie session management
- [x] 02-03-PLAN.md — Port vessel and schedule parsing logic from Python
- [x] 02-04-PLAN.md — Add retry logic and create Tauri commands

---

## Phase 3: Background Monitoring & Scheduling

**Goal:** Background monitoring with 5-minute intervals, system tray integration, and task lifecycle management.

### Dependencies
- Phase 2 complete

### Requirements
- MON-01: Implement tokio-cron-scheduler for 5-minute interval monitoring
- MON-02: Add system tray integration with minimize-to-tray behavior
- MON-03: Create start/pause toggle for monitoring control
- MON-04: Implement task cancellation tokens for graceful shutdown
- MON-05: Add status indicators (active/paused/error states)
- MON-06: Persist monitoring state across app restarts
- MON-07: Handle app lifecycle (resume monitoring on restart)

### Success Criteria
1. Application continues monitoring in background when window is minimized to tray
2. User can toggle monitoring on/off from tray menu
3. Tray icon shows current status (green=active, yellow=paused, red=error)
4. Closing window does not stop monitoring (continues in background)
5. Application cleanly shuts down monitoring tasks on app exit
6. Monitoring state persists after app restart (remembers favorites being monitored)

### Plans
- [x] 03-01-PLAN.md — Background scheduler and monitoring state
- [x] 03-02-PLAN.md — System tray integration
- [x] 03-03-PLAN.md — State persistence

---

## Phase 4: Notifications & Polish

**Goal:** Cross-platform native OS notifications for schedule changes with quiet hours configuration.

### Dependencies
- Phase 3 complete

### Requirements
- NOTIF-01: Integrate tauri-plugin-notification for OS notifications
- NOTIF-02: Request notification permissions on first use
- NOTIF-03: Detect and notify on schedule changes (new, modified, cancelled)
- NOTIF-04: Implement quiet hours / Do Not Disturb configuration
- NOTIF-05: Add notification action buttons (View Changes opens app)
- NOTIF-06: Handle notification failures gracefully with fallback UI

### Success Criteria
1. User receives native OS notification when monitored vessel schedule changes
2. Notifications include vessel name and summary of changes
3. User can configure quiet hours (e.g., 10pm-8am) in settings
4. Notifications respect quiet hours settings
5. Clicking notification opens the application to relevant view
6. Notification permission denied shows in-app alternative

### Plans (Gap Closure)
- [x] 04-01-PLAN.md — Notification plugin integration
- [x] 04-02-PLAN.md — Permission request commands
- [x] 04-03-PLAN.md — Change detection and quiet hours
- [x] 04-04-PLAN.md — Notification UI and status
- [x] 04-05-PLAN.md — Wire scheduler loop (gap closure)
- [x] 04-06-PLAN.md — Interactive UI callbacks (gap closure)
- [x] 04-07-PLAN.md — Notification click handler (gap closure)

---

## Phase 5: Data Import & Favorites

**Goal:** Import existing favorites from Python bot, favorites management, and SQLite storage.

### Dependencies
- Phase 2 complete (requires scraper working)

### Requirements
- FAV-01: Implement JSON streaming import from existing user_favorites.json
- FAV-02: Integrate tauri-plugin-sql with SQLite for favorites storage
- FAV-03: Create favorites management UI (add/remove vessels)
- FAV-04: Implement search functionality for vessel selection
- FAV-05: Add vessel selection UI for choosing which to monitor
- FAV-06: Validate imported data and handle duplicates

### Success Criteria
1. User can import existing favorites from user_favorites.json file
2. Large JSON files (>10MB) import without memory issues (streaming)
3. User can add/remove vessels from favorites via UI
4. User can search for vessels by name to add to favorites
5. Favorites persist in SQLite and survive app restarts
6. Import shows progress indicator for large files

### Plans
- [ ] 05-01-PLAN.md — Add SQLite plugin and database schema
- [ ] 05-02-PLAN.md — JSON import with streaming
- [ ] 05-03-PLAN.md — Favorites management UI

---

## Phase 6: UI Views & Frontend Polish

**Goal:** Multiple view modes (table, cards, timeline), keyboard shortcuts, and data freshness indicators.

### Dependencies
- Phase 3 complete (requires data from monitoring)

### Requirements
- UI-01: Implement table view for vessel schedules
- UI-02: Implement card view for visual scanning
- UI-03: Implement timeline/Gantt view for schedule visualization
- UI-04: Add data freshness indicators (last updated timestamps)
- UI-05: Add keyboard shortcuts (Ctrl+Shift+M minimize, Ctrl+, settings)
- UI-06: Implement view mode switching and persist preference
- UI-07: Display full schedule details (ports, times, duration, status)
- UI-08: Add settings panel for notification preferences

### Success Criteria
1. User can view all monitored vessels in table format with sortable columns
2. User can switch to card view for visual scanning
3. User can view timeline/Gantt visualization of schedules
4. UI shows "Last updated: X minutes ago" with color coding for stale data
5. Keyboard shortcut Ctrl+Shift+M minimizes to tray
6. Keyboard shortcut Ctrl+, opens settings panel
7. Clicking a vessel shows full schedule details (ports, times, duration, status)
8. Settings panel allows configuring notification preferences (quiet hours, sound)

### Plans
- [ ] 06-01-PLAN.md — Multiple View Modes (Table, Card, Timeline)
- [ ] 06-02-PLAN.md — Keyboard Shortcuts and Freshness Indicators
- [ ] 06-03-PLAN.md — Schedule Details and Final Polish

---

## Phase 7: Rewrite GUI into Slint

**Goal:** Replace the current vanilla TypeScript frontend with Slint for better Rust integration and declarative UI.

### Dependencies
- Phase 1 complete (requires Tauri setup)

### Requirements
- [ ] Evaluate Slint vs other UI frameworks (Slint, Yew, Leptos, Dioxus)
- [ ] Set up Slint project structure within Tauri
- [ ] Migrate existing UI components to Slint
- [ ] Integrate Slint frontend with Rust backend commands
- [ ] Verify all existing functionality works with new UI

### Success Criteria
1. Application builds successfully with Slint frontend
2. All existing features accessible via Slint UI
3. Better Rust-UI integration achieved

### Plans
- [x] 07-01-PLAN.md — Set up Slint and basic window

---

## Phase 7: Slint with Tauri

**Goal:** Use Slint UI framework within Tauri for better Rust integration - Slint renders in Tauri WebView, providing the bridge between Rust backend and Slint UI.

### Dependencies
- Phase 1 complete (requires Tauri setup)

### Requirements
- [ ] Set up Slint project structure within Tauri
- [ ] Configure Tauri to work with Slint
- [ ] Wire Slint UI callbacks to Tauri commands
- [ ] Verify all existing functionality works with new UI

### Success Criteria
1. Application builds successfully with Tauri + Slint frontend
2. All existing features accessible via Slint UI
3. Better Rust-UI integration achieved via Tauri commands

### Plans
- [ ] 07-01-PLAN.md — Set up Tauri + Slint project structure
- [ ] 07-02-PLAN.md — Configure Tauri commands for backend
- [ ] 07-03-PLAN.md — Wire Slint UI to Tauri commands
- [ ] 07-04-PLAN.md — Build and verify native executable

---

## Phase 8: Improve Timeline UI

**Goal:** Make timeline view more polished with port details and expandable terminal information. Keep only Timeline view and Favorites.

### Dependencies
- Phase 5 complete (favorites)
- Phase 6 complete (timeline)

### Requirements
- UI-POLISH-01: Make timeline view look like Python bot output
- UI-POLISH-02: Add click on port to see all terminals
- UI-POLISH-03: Simplify to only Timeline view (remove Table/Cards)
- UI-POLISH-04: Show favorites list in sidebar or dropdown

### Success Criteria
1. Timeline shows ports with all terminals for each port
2. Clicking a port expands to show all terminal details
3. User can select which favorite vessel to view
4. UI is clean and shows only essential information

### Plans
- [x] 08-01-PLAN.md — Improve timeline with port/terminal details (all-in-one plan)

---

## Coverage Map

| Phase | Requirements | Status |
|-------|--------------|--------|
| Phase 1 | SETUP-01 through SETUP-06 | ✓ Complete |
| Phase 2 | SCRAP-01 through SCRAP-06 | ✓ Complete |
| Phase 3 | MON-01 through MON-07 | ✓ Complete |
| Phase 4 | NOTIF-01 through NOTIF-06 | ✓ Complete |
| Phase 5 | FAV-01 through FAV-06 | ✓ Complete |
| Phase 6 | UI-01 through UI-08 | ✓ Complete |
| Phase 7 | Pure Slint (No WebView) | ✓ Complete |
| Phase 8 | UI-POLISH-01 through UI-POLISH-04 | ✓ Complete |

---

## Phase Dependencies

```
Phase 1 (Setup)
    ↓
Phase 2 (Scraper) ← Phase 1
    ↓         ↓
Phase 3   Phase 5
(Monitor) (Favorites)
    ↓
Phase 4 (Notifications)
    ↓
Phase 6 (UI Views)
```

**Note:** Phase 5 (Data Import) can proceed after Phase 2 since it only requires scraper working, not monitoring. Phase 6 (UI Views) depends on Phase 3 for monitoring data.

---

## Progress

| Phase | Goal | Progress |
|-------|------|----------|
| 1 | Project Setup & Core Infrastructure | [▓▓▓▓▓▓▓▓▓▓] 100% (3/3 plans) - COMPLETE |
| 2 | Scraper & HTTP Infrastructure | [▓▓▓▓▓▓▓▓▓▓] 100% (4/4 plans) - COMPLETE |
| 3 | Background Monitoring & Scheduling | [▓▓▓▓▓▓▓▓▓▓] 100% (3/3 plans) - COMPLETE |
| 4 | Notifications & Polish | [▓▓▓▓▓▓▓▓▓▓] 100% (7/7 plans) - COMPLETE |
| 5 | Data Import & Favorites | [▓▓▓▓▓▓▓▓▓▓] 100% (6/6 plans) - COMPLETE |
| 6 | UI Views & Frontend Polish | [▓▓▓▓▓▓▓▓▓▓] 100% (3/3 plans) - COMPLETE |
| 7 | Pure Slint (No WebView) | [▓▓▓▓▓▓▓▓▓▓] 100% (7/7 plans) - COMPLETE |
| 8 | Improve Timeline UI | [▓▓▓▓▓▓▓▓▓▓] 100% (1/1 plans) - COMPLETE |

---

*Roadmap created: 2026-02-13*
*Next: `/gsd-plan-phase 1` to start planning Phase 1*
