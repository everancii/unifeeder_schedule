# Unifeeder Schedule Monitor - Requirements

## V1 Requirements

### From PROJECT.md (Active Section)

| ID | Requirement | Category | Phase | Status |
|----|-------------|----------|-------|--------|
| RUST-01 | Rust/Tauri desktop application with modern UI | Core | Phase 1 | ✓ Complete |
| RUST-02 | Port Python scraping logic to Rust (HTTP client, parsing, session management) | Core | Phase 2 | Pending |
| RUST-03 | Background monitoring service (5-minute intervals) | Core | Phase 3 | Pending |
| RUST-04 | Native OS notifications for schedule changes | Core | Phase 4 | Pending |
| RUST-05 | Import favorites from existing user_favorites.json | Core | Phase 5 | Pending |
| RUST-06 | Search and select vessels to monitor | Core | Phase 5 | Pending |
| RUST-07 | Multiple view modes: table, cards, timeline/Gantt | Core | Phase 6 | Pending |
| RUST-08 | Display full schedule details (ports, times, duration, status) | Core | Phase 6 | Pending |
| RUST-09 | Settings panel for notification preferences | Core | Phase 4 | Pending |
| RUST-10 | System tray integration | Core | Phase 3 | Pending |

---

## Phase Requirements

### Phase 1: Project Setup & Core Infrastructure

| ID | Requirement | Notes | Status |
|----|-------------|-------|--------|
| SETUP-01 | Initialize Tauri 2.0 project with vanilla TypeScript frontend | Foundation | ✓ Complete |
| SETUP-02 | Configure tauri-plugin-store for settings persistence | Settings storage | ✓ Complete |
| SETUP-03 | Set up tokio async runtime with proper configuration | Async foundation | ✓ Complete |
| SETUP-04 | Implement logging with tauri-plugin-log | Debugging | ✓ Complete |
| SETUP-05 | Create basic project structure (commands/, scraper/, scheduler/, state/ modules) | Organization | ✓ Complete |
| SETUP-06 | Verify empty shell builds and runs on Windows | Build verification | ✓ Complete |

### Phase 2: Scraper & HTTP Infrastructure

| ID | Requirement | Notes |
|----|-------------|-------|
| SCRAP-01 | Implement reqwest HTTP client with cookie session management | From Python bot |
| SCRAP-02 | Port Python scraping logic to Rust (HTML parsing with scraper crate) | Core value |
| SCRAP-03 | Create data models for vessel schedules (ports, times, duration, status) | Type safety |
| SCRAP-04 | Implement error handling and retry logic for failed requests | Reliability |
| SCRAP-05 | Add rate limiting to respect Unifeeder website | Polite scraping |
| SCRAP-06 | Create Tauri commands for manual scrape trigger | User control |

### Phase 3: Background Monitoring & Scheduling

| ID | Requirement | Notes |
|----|-------------|-------|
| MON-01 | Implement tokio-cron-scheduler for 5-minute interval monitoring | Core feature |
| MON-02 | Add system tray integration with minimize-to-tray behavior | Background UX |
| MON-03 | Create start/pause toggle for monitoring control | User control |
| MON-04 | Implement task cancellation tokens for graceful shutdown | Reliability |
| MON-05 | Add status indicators (active/paused/error states) | Visual feedback |
| MON-06 | Persist monitoring state across app restarts | State survival |
| MON-07 | Handle app lifecycle (resume monitoring on restart) | Continuity |

### Phase 4: Notifications & Polish

| ID | Requirement | Notes |
|----|-------------|-------|
| NOTIF-01 | Integrate tauri-plugin-notification for OS notifications | Primary touchpoint |
| NOTIF-02 | Request notification permissions on first use | Permission handling |
| NOTIF-03 | Detect and notify on schedule changes (new, modified, cancelled) | Core value |
| NOTIF-04 | Implement quiet hours / Do Not Disturb configuration | User preference |
| NOTIF-05 | Add notification action buttons (View Changes opens app) | UX |
| NOTIF-06 | Handle notification failures gracefully with fallback UI | Robustness |

### Phase 5: Data Import & Favorites

| ID | Requirement | Notes |
|----|-------------|-------|
| FAV-01 | Implement JSON streaming import from existing user_favorites.json | Migration |
| FAV-02 | Integrate tauri-plugin-sql with SQLite for favorites storage | Persistence |
| FAV-03 | Create favorites management UI (add/remove vessels) | User control |
| FAV-04 | Implement search functionality for vessel selection | Usability |
| FAV-05 | Add vessel selection UI for choosing which to monitor | User control |
| FAV-06 | Validate imported data and handle duplicates | Data quality |

### Phase 6: UI Views & Frontend Polish

| ID | Requirement | Notes |
|----|-------------|-------|
| UI-01 | Implement table view for vessel schedules | Primary view |
| UI-02 | Implement card view for visual scanning | Alternative view |
| UI-03 | Implement timeline/Gantt view for schedule visualization | Alternative view |
| UI-04 | Add data freshness indicators (last updated timestamps) | Transparency |
| UI-05 | Add keyboard shortcuts (Ctrl+Shift+M minimize, Ctrl+, settings) | Power user |
| UI-06 | Implement view mode switching and persist preference | User preference |
| UI-07 | Display full schedule details (ports, times, duration, status) | Information |
| UI-08 | Add settings panel for notification preferences | Configuration |

---

## Traceability

### V1 Requirements → Phase Mapping

| Requirement | Phase | Supporting Requirements |
|-------------|-------|-------------------------|
| RUST-01: Rust/Tauri desktop | Phase 1 | SETUP-01, SETUP-06 |
| RUST-02: Port scraping | Phase 2 | SCRAP-01, SCRAP-02, SCRAP-03, SCRAP-04, SCRAP-05, SCRAP-06 |
| RUST-03: Background monitoring | Phase 3 | MON-01, MON-03, MON-04, MON-06, MON-07 |
| RUST-04: OS notifications | Phase 4 | NOTIF-01, NOTIF-02, NOTIF-03, NOTIF-05, NOTIF-06 |
| RUST-05: Import favorites | Phase 5 | FAV-01, FAV-02, FAV-06 |
| RUST-06: Search vessels | Phase 5 | FAV-03, FAV-04, FAV-05 |
| RUST-07: Multiple views | Phase 6 | UI-01, UI-02, UI-03, UI-06 |
| RUST-08: Full details | Phase 6 | UI-07 |
| RUST-09: Settings panel | Phase 4, 6 | NOTIF-04, UI-08 |
| RUST-10: System tray | Phase 3 | MON-02, MON-05 |

---

## Coverage Validation

- **Total V1 Requirements:** 10
- **Mapped to Phases:** 10/10 ✓
- **Orphaned Requirements:** 0 ✓
- **Duplicate Mappings:** 0 ✓

---

## Notes

- All v1 requirements from PROJECT.md mapped to exactly one phase
- Phase dependencies ensure correct ordering (Phase 2 before 3, etc.)
- Success criteria defined for each phase (2-5 observable behaviors)
- Research flags identified for Phase 3 (task lifecycle) and Phase 4 (notifications)

---

*Requirements created: 2026-02-13*
*Ready for planning: Yes*
