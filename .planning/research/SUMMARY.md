# Project Research Summary

**Project:** Unifeeder Schedule Monitor  
**Domain:** Rust/Tauri Desktop Monitoring Application with Web Scraping  
**Researched:** 2026-02-13  
**Confidence:** HIGH

## Executive Summary

The Unifeeder Schedule Monitor is a desktop background application that periodically scrapes vessel schedules and notifies users of changes. Research confirms that **Tauri 2.0 with Rust** is the optimal stack for this use case, offering ~600KB binaries (vs Electron's 150MB+), native OS integration, and modern async capabilities through tokio. This represents current best practice for cross-platform desktop apps as of early 2026.

The recommended approach is a **Tauri Core + WebView** architecture with `reqwest` for HTTP scraping, `tokio-cron-scheduler` for 5-minute interval monitoring, and official Tauri plugins for notifications and storage. Vanilla TypeScript is recommended for the frontend to minimize overhead for a data-display-heavy dashboard application.

Key risks center on **async runtime management** and **state synchronization** — common pitfalls when migrating from Python's simpler concurrency model. These can be mitigated by using `tokio::sync::Mutex` (not std::sync), sharing a single `reqwest::Client` via Tauri state, and properly handling cancellation tokens for background task lifecycle management.

## Key Findings

### Recommended Stack

The research strongly recommends **Tauri 2.0** as the foundation — it's the current stable release with mobile support, improved security model, and better plugin architecture than v1.x. For HTTP scraping, `reqwest` dominates the Rust ecosystem (23M+ monthly downloads) despite being heavier than alternatives; it's the industry standard with extensive documentation and middleware support.

**Core technologies:**
- **Tauri 2.0+**: Desktop framework — ~600KB binaries, native webview, cross-platform (Windows/macOS/Linux/Android/iOS)
- **reqwest 0.13+**: HTTP client — Async-first, connection pooling, HTTP/2, cookie support. Ecosystem default.
- **scraper 0.25+**: HTML parsing — CSS selector-based with html5ever backend, comparable to Python's BeautifulSoup
- **tokio 1.43+**: Async runtime — Required for reqwest and scheduler, use `rt-multi-thread` feature
- **tokio-cron-scheduler 0.15+**: Background scheduling — Native tokio integration, cron expressions, designed for this use case
- **tauri-plugin-notification 2.3+**: OS notifications — Official plugin, cross-platform, handles Windows/macOS/Linux differences
- **tauri-plugin-sql 2.2+**: SQLite storage — For favorites/history with complex queries
- **tauri-plugin-store 2.2+**: Key-value storage — For settings/preferences
- **Vanilla TypeScript**: Frontend — Lightweight for dashboard app; React/Vue can be added later if needed

### Expected Features

Research into desktop monitoring applications reveals clear user expectations and differentiation opportunities.

**Must have (table stakes):**
- **Background monitoring service** — Core purpose; must work when window closed
- **Desktop notifications** — Primary user touchpoint when changes occur
- **System tray integration** — Essential for background app UX; minimize-to-tray behavior
- **Table view of schedules** — Familiar format for schedule data
- **Settings persistence** — User preferences must survive restarts
- **Import existing favorites** — Migration path from existing Python bot
- **Start/pause toggle** — Basic user control over monitoring

**Should have (competitive):**
- **Card view alternative** — Visual scanning for different user preferences
- **Quiet hours / Do Not Disturb** — Respect user focus time; configurable schedules
- **Timeline view** — See change history visually; identify vessel schedule patterns
- **Data freshness indicators** — Know when data was last updated
- **Status indicators** — Visual feedback that monitoring is working

**Defer (v2+):**
- **Smart notification batching** — Can be emulated with quiet hours initially
- **Per-vessel check intervals** — Global interval sufficient for MVP
- **Visual change highlighting** — Raw data sufficient initially
- **Offline mode indicator** — Assume always-online for initial users

### Architecture Approach

The architecture follows **Tauri's multi-process model**: a Rust Core Process handling all system access (scraping, scheduling, storage) and a WebView Process for the UI. Communication happens via type-safe IPC commands and events.

**Major components:**
1. **Scheduler** (`tokio-cron-scheduler`) — Runs periodic scraping every 5 minutes
2. **Scraper** (`reqwest` + `scraper`) — HTTP requests and HTML parsing
3. **State Manager** (`Mutex<AppState>`) — Shared state between commands and background tasks
4. **Store Layer** (`tauri-plugin-store` + `tauri-plugin-sql`) — Persistent settings and favorites
5. **Notification System** (`tauri-plugin-notification`) — Cross-platform OS notifications
6. **Frontend** (Vanilla TS) — Table/card/timeline views with state management

**Key patterns:**
- **Command-based IPC** for user-initiated actions (type-safe request/response)
- **Event-driven updates** for background task completion (fire-and-forget)
- **Shared state with tokio::sync::Mutex** for thread-safe access across async boundaries
- **Background task scheduler** for periodic monitoring with cancellation token support

### Critical Pitfalls

Based on analysis of GitHub issues, Stack Overflow discussions, and Tauri community patterns, these pitfalls commonly affect Rust/Tauri scraping applications:

1. **Blocking the async runtime with synchronous code** — CPU-intensive parsing or sync I/O in async contexts freezes the UI. Use `tokio::task::spawn_blocking` for blocking work.

2. **Creating new reqwest Client per request** — Abandons connection pooling, causing DNS/TLS overhead and potential rate limiting. Store one Client in Tauri state and clone it (cheap — uses Arc internally).

3. **State management deadlocks with std::sync::Mutex** — Holding std locks across await points causes deadlocks. Use `tokio::sync::Mutex` for async code and keep lock scopes minimal.

4. **Event flooding the frontend** — Emitting events on every scraped item overwhelms the UI. Throttle to <10 events/sec or batch updates.

5. **Improper async runtime boundaries** — Mixing `tauri::async_runtime::spawn`, `tokio::spawn`, and `std::thread` incorrectly causes panics. Use `tauri::async_runtime::spawn` for Tauri tasks and `tokio::task::spawn_blocking` for CPU/sync work.

6. **Notification platform inconsistencies** — macOS doesn't show banners if app is focused; Linux requires notification daemon. Always request permissions and provide fallback UI.

7. **Loading large JSON into memory** — `serde_json::from_reader` loads entire file into memory. Use `StreamDeserializer` for streaming parsing of favorites imports.

8. **App lifecycle issues** — Background tasks may not stop on app exit or resume properly. Use cancellation tokens and implement cleanup in `RunEvent::ExitRequested`.

## Implications for Roadmap

Based on research, suggested phase structure:

### Phase 1: Project Setup & Core Infrastructure
**Rationale:** Foundation must be solid before building features. Tauri 2.0 setup and async runtime architecture decisions made here affect everything else.
**Delivers:** Working Tauri 2.0 app shell, project structure, CI/CD pipeline
**Addresses:** Settings persistence foundation
**Uses:** Tauri 2.0, tauri-plugin-store, tokio runtime
**Avoids:** Runtime boundary confusion (Pitfall #5), async runtime blocking (Pitfall #1)

### Phase 2: Scraper & HTTP Infrastructure
**Rationale:** The scraper is the core value proposition. Building it early allows testing against real Unifeeder data before adding scheduling complexity.
**Delivers:** Working HTTP client, HTML parsing, data models, error handling
**Addresses:** Table view data source
**Uses:** reqwest, scraper, serde, thiserror
**Implements:** Scraper module, HTTP client state management
**Avoids:** New Client per request (Pitfall #2), state deadlocks (Pitfall #3)

### Phase 3: Background Monitoring & Scheduling
**Rationale:** Background monitoring depends on working scraper but is required for notifications. System tray integration must be built alongside this.
**Delivers:** 5-minute interval scheduler, system tray with minimize-to-tray, background task lifecycle management
**Addresses:** Background monitoring, system tray integration, start/pause toggle, status indicators
**Uses:** tokio-cron-scheduler, tauri-plugin-notification
**Implements:** Scheduler module, task cancellation tokens, tray icon
**Avoids:** Event flooding (Pitfall #4), task lifecycle issues (Pitfall #8), large JSON OOM (Pitfall #7)

### Phase 4: Notifications & Polish
**Rationale:** Notifications depend on monitoring working first. Platform testing is critical here.
**Delivers:** Cross-platform notifications, quiet hours foundation, error handling
**Addresses:** Desktop notifications, quiet hours configuration
**Uses:** tauri-plugin-notification
**Avoids:** Notification platform inconsistencies (Pitfall #6)

### Phase 5: Data Import & Favorites
**Rationale:** Importing existing favorites is a migration feature that requires both scraper and storage working.
**Delivers:** JSON streaming import, favorites management, SQLite storage
**Addresses:** Import existing favorites, favorites persistence
**Uses:** tauri-plugin-sql, serde_json StreamDeserializer
**Avoids:** Large JSON OOM (Pitfall #7)

### Phase 6: UI Views & Frontend Polish
**Rationale:** Frontend can be built in parallel to backend but final integration and polish comes after core features work.
**Delivers:** Table view, card view, timeline view, keyboard shortcuts
**Addresses:** Multiple data views, keyboard shortcuts, data freshness indicators
**Implements:** Frontend state management (Zustand/Pinia if framework used)
**Avoids:** Event flooding (Pitfall #4) — ensure frontend remains responsive

### Phase Ordering Rationale

- **Scraper before Scheduler:** You can't schedule what doesn't work. Testing scraper independently validates the port from Python before adding async complexity.
- **Scheduler before Notifications:** Notifications triggered by monitoring; need monitoring working first to test notification flow.
- **System Tray with Scheduler:** Background monitoring requires tray integration — users expect minimize-to-tray behavior for background apps.
- **Import after Storage:** Favorites import requires storage layer decisions (JSON vs SQLite) to be made first.
- **Frontend parallel but last:** Frontend can be prototyped early, but final integration should happen after backend APIs are stable.

This order minimizes rework: core infrastructure decisions are made first, then features are built on stable foundations.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 3 (Background Monitoring):** Task cancellation and graceful shutdown patterns need validation with Tauri 2.0 lifecycle. May need `/gsd-research-phase` for lifecycle management specifics.
- **Phase 4 (Notifications):** Platform-specific notification behaviors vary significantly. Testing on all three platforms (Windows/macOS/Linux) is required; may need platform-specific handling research.
- **Phase 5 (Import):** Streaming JSON parsing with `serde_json::StreamDeserializer` needs validation with actual `user_favorites.json` file sizes.

Phases with standard patterns (skip research-phase):
- **Phase 1 (Setup):** Tauri 2.0 project setup is well-documented with official templates.
- **Phase 2 (Scraper):** reqwest + scraper combination is standard; extensive examples exist.
- **Phase 6 (Frontend):** Data display patterns (tables, cards) are standard frontend work.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| **Stack** | **HIGH** | Verified with official Tauri 2.0 docs, docs.rs for all crates, lib.rs download stats. All core technologies actively maintained with stable APIs. |
| **Features** | **HIGH** | Based on analysis of desktop monitoring apps, notification UX guidelines, and Tauri plugin capabilities. Feature dependencies validated. |
| **Architecture** | **HIGH** | Follows official Tauri v2 architecture patterns. Multi-process model, IPC patterns, and state management documented in official guides. |
| **Pitfalls** | **MEDIUM** | Based on GitHub issues, Stack Overflow, and community discussions. No official post-mortems found, but patterns are consistent across multiple sources. |

**Overall confidence:** **HIGH**

All core technology choices are validated with official sources. Architecture follows established patterns. Main uncertainty is in Python→Rust migration specifics, but the mapping is well-understood (requests→reqwest, BeautifulSoup→scraper, apscheduler→tokio-cron-scheduler).

### Gaps to Address

1. **Frontend framework decision:** Vanilla TS recommended but React/Vue/Svelte decision can be deferred until UI prototyping phase. Default to Vanilla unless team has strong preference.

2. **JSON import streaming:** Need to validate actual `user_favorites.json` file sizes to determine if streaming is necessary. If files are small (<1MB), simple deserialization is acceptable.

3. **Error recovery strategy:** Research mentions need for retry logic with exponential backoff for failed scrapes. Specific strategy should be defined during Phase 2 planning.

4. **Rate limiting:** HTTP request throttling to avoid being blocked by Unifeeder website needs implementation details during Phase 2.

5. **Migration validation:** Need to test port of Python regex parsing logic to Rust's regex crate. Patterns should be compatible but edge cases need validation.

## Sources

### Primary (HIGH confidence)
- **Tauri v2 Official Documentation** (v2.tauri.app) — Architecture, process model, IPC patterns, plugin system
- **Tauri Notifications Plugin** (tauri.app/plugin/notification/) — Cross-platform notification API
- **Tauri Store Plugin** (tauri.app/plugin/store/) — Persistent storage patterns
- **reqwest docs.rs (v0.13.2)** — HTTP client API, connection pooling, async patterns
- **scraper docs.rs (v0.25.0)** — HTML parsing, CSS selectors
- **tokio-cron-scheduler docs.rs (v0.15.1)** — Background task scheduling API

### Secondary (MEDIUM confidence)
- **Microsoft Windows Notification Guidelines (2025)** — Notification UX best practices
- **freedesktop.org Notification Spec (v1.3, 2024)** — Linux notification standards
- **GitHub Issues:** Tauri event emission causing frontend hang (#3021), notification issues on Ubuntu (#14095)
- **Medium: "Tauri + Rust = Speed, But Here's Where It Breaks" (Aug 2025)** — Common pitfalls
- **Medium: "Async Rust in Production - 7 Mistakes" (Oct 2025)** — Runtime management patterns
- **Stack Overflow:** Reusing reqwest connections, Rust async state management patterns

### Tertiary (LOW confidence)
- **Reddit r/rust:** Large JSON deserialization performance discussions — Streaming patterns inferred, need validation with actual data
- **GitHub serde-rs/json #403:** Handling large JSON arrays — Streaming approach validated but edge cases unknown

---

*Research completed: 2026-02-13*  
*Ready for roadmap: yes*
