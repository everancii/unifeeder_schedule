# Technology Stack Research

**Project:** Unifeeder Desktop Monitor (Rust/Tauri)  
**Researched:** 2026-02-13  
**Research Mode:** Ecosystem Survey

## Executive Summary

For a Rust/Tauri desktop monitoring application in 2025, the standard stack is **Tauri 2.0** as the framework, **reqwest** for HTTP scraping, **tokio-cron-scheduler** for background tasks, **tauri-plugin-notification** for native notifications, and **SQLite** or **redb** for local storage. This stack represents the current best practice and is actively maintained by the core Rust and Tauri teams.

**Key Decision:** Tauri 2.0 is the clear choice over Tauri 1.x or alternatives like Electron, as it brings mobile support, improved security, and better plugin architecture. For the HTTP client, reqwest dominates the ecosystem with 23M+ monthly downloads despite being heavier than alternatives—it's the standard that tutorials and community resources reference.

---

## Recommended Stack

### Core Framework

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| **Tauri** | 2.0+ | Desktop app framework | Tauri 2.0 is the current stable release (as of Feb 2026). ~600KB binaries, native OS webview, cross-platform (Windows/macOS/Linux/Android/iOS). Replaces Electron's 150MB+ bundles. |
| **@tauri-apps/cli** | 2.0+ | Build tooling | Required for development server, building, and bundling. |

### Backend (Rust)

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| **reqwest** | 0.13+ | HTTP client for scraping | Industry standard (23M+ downloads/month). Async by default, connection pooling, cookie support, HTTP/2, automatic JSON handling. The ecosystem default despite being heavier than ureq. |
| **scraper** | 0.25+ | HTML parsing | CSS selector-based parsing with html5ever backend. 666K downloads/month, actively maintained, excellent CSS selector support comparable to Python's BeautifulSoup. |
| **tokio** | 1.43+ | Async runtime | Required for reqwest async. Use `rt-multi-thread` feature. |
| **tokio-cron-scheduler** | 0.15+ | Background scheduling | Native tokio integration, cron expressions, persistence support. 68K downloads/month. Designed specifically for this use case. |
| **serde + serde_json** | 1.0+ | Serialization | Required for Tauri IPC, config files, and JSON API responses. |
| **chrono** | 0.4+ | Date/time handling | Schedule parsing, timestamp comparison for monitoring. Industry standard. |
| **thiserror** | 2.0+ | Error handling | Clean error enums with minimal boilerplate. |
| **tracing** | 0.1+ | Logging/observability | Structured logging, works with tokio ecosystem. |

### Tauri Plugins

| Plugin | Version | Purpose | Why |
|--------|---------|---------|-----|
| **tauri-plugin-notification** | 2.3+ | Native OS notifications | Official Tauri plugin. Cross-platform (Windows/macOS/Linux/Android/iOS), requires Rust 1.77.2+. 147K downloads/month. |
| **tauri-plugin-store** | 2.2+ | Simple key-value storage | Official plugin for app settings/preferences. Uses JSON files, good for simple data. |
| **tauri-plugin-sql** | 2.2+ | SQLite database | Official plugin for relational data. Better for favorites/history with complex queries. |
| **tauri-plugin-log** | 2.2+ | File logging | Structured logging to file, integrates with tracing. |
| **tauri-plugin-shell** | 2.2+ | Open external URLs | Open browser when user clicks notification or schedule link. |

### Frontend (Choose One)

| Framework | Recommendation | Why |
|-----------|----------------|-----|
| **Vanilla TypeScript** | Recommended for monitoring dashboard | Lightweight, no framework overhead for a dashboard app. Direct DOM manipulation for table/card/timeline views is straightforward. |
| **React** | If team prefers components | Well-supported by Tauri, large ecosystem. |
| **Vue** | Good middle ground | Tauri has good Vue starter templates. |
| **Svelte** | Minimal bundle size | Popular in Tauri community for performance. |

**Recommendation:** Start with Vanilla TypeScript. The app has three view modes (table, cards, timeline) which are primarily data display concerns—framework overhead adds complexity without significant benefit. You can always migrate later if the UI grows complex.

### Data Storage

| Technology | Use Case | Why |
|------------|----------|-----|
| **tauri-plugin-store (JSON)** | User settings, preferences | Simple key-value, good for window state, theme, notification preferences. |
| **tauri-plugin-sql (SQLite)** | Favorites, scrape history | Relational data, queryable, migration from JSON imports straightforward. |
| **redb** (alternative) | Pure Rust embedded DB | If you want Rust-native solution without SQLite C dependency. Good performance, ACID transactions. |

**Recommendation:** Use tauri-plugin-store for settings and tauri-plugin-sql for favorites/history. SQLite is battle-tested, has excellent Tauri integration, and supports complex queries for "show all favorites with changes in last 24h" type features.

---

## Detailed Rationale

### Why reqwest over ureq?

**Confidence: HIGH**

| Criterion | reqwest | ureq |
|-----------|---------|------|
| Downloads/month | 23M+ | ~300K |
| Async support | Native | Blocking only |
| Connection pooling | Yes | Basic |
| HTTP/2 | Yes | No |
| Middleware ecosystem | Rich | Minimal |
| Learning resources | Extensive | Sparse |
| Binary size impact | Larger (~500KB) | Smaller (~100KB) |

**Verdict:** Use reqwest. For a desktop app, the binary size difference is negligible (Tauri apps are already ~600KB vs Electron's 150MB). The async requirement is actually a benefit—you'll need tokio anyway for tokio-cron-scheduler. The ecosystem around reqwest is vastly larger, meaning more Stack Overflow answers, more examples, and more maintained middleware.

**Use ureq only if:** You're building a simple CLI tool where binary size is critical and you don't need async.

### Why tokio-cron-scheduler over alternatives?

**Confidence: HIGH**

The Rust scheduling ecosystem has several options:

| Library | Approach | Best For |
|---------|----------|----------|
| **tokio-cron-scheduler** | Cron expressions + tokio | Your use case—fixed intervals with optional persistence |
| **tokio_schedule** | Human-readable API | Simple "every 5 minutes" without cron syntax |
| **async-cron-scheduler** | Runtime-agnostic | If not using tokio (you are) |
| **cron_tab** | Thread-based | Non-async contexts |

**Verdict:** tokio-cron-scheduler is designed specifically for tokio-based applications like yours. It supports:
- Cron expressions ("*/5 * * * *" for every 5 minutes)
- Simple duration-based scheduling as alternative
- Optional PostgreSQL/Redis persistence for job state
- Native integration with tokio runtime

For monitoring every 5 minutes, you can use either cron syntax or `Job::new_repeated(Duration::from_secs(300), ...)`.

### Why Tauri 2.0 over Tauri 1.x?

**Confidence: HIGH**

Tauri 2.0 (released ~late 2024, stable by 2025) brings:
- Mobile support (iOS/Android) - future-proof if you want mobile app later
- New plugin architecture - easier to add native functionality
- Improved security model - capability-based permissions
- Better IPC performance - faster frontend-backend communication
- Tray icon improvements - better API for system tray

**Tauri 1.x is effectively deprecated.** New projects should not use it.

---

## Installation Commands

```bash
# Create new Tauri 2.0 app
npm create tauri-app@latest unifeeder-desktop -- --template vanilla-ts

cd unifeeder-desktop/src-tauri

# Core dependencies
cargo add reqwest --features "rustls-tls,json,cookies"
cargo add tokio --features "rt-multi-thread,macros,time"
cargo add scraper
cargo add tokio-cron-scheduler
cargo add serde serde_json
cargo add chrono --features "serde"
cargo add thiserror
cargo add tracing tracing-subscriber

# Tauri plugins
cargo add tauri-plugin-notification
cargo add tauri-plugin-store
cargo add tauri-plugin-sql --features "sqlite"
cargo add tauri-plugin-log
cargo add tauri-plugin-shell

# Dev dependencies
cargo add --dev tokio-test
```

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend (Tauri Webview)                  │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────────────────┐ │
│  │  Table View │ │  Card View  │ │      Timeline View      │ │
│  └─────────────┘ └─────────────┘ └─────────────────────────┘ │
│                          │                                   │
│              Tauri IPC Commands                              │
└──────────────────────────┬───────────────────────────────────┘
                           │
┌──────────────────────────┼───────────────────────────────────┐
│                    Backend (Rust)                            │
│                          │                                   │
│  ┌───────────────────────┴─────────────────────────────┐    │
│  │                 Tauri App (tokio runtime)            │    │
│  │                                                      │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌───────────────┐ │    │
│  │  │   HTTP      │  │  Scheduler  │  │  Notifications│ │    │
│  │  │  Scraping   │  │ (5-min cron)│  │    Plugin     │ │    │
│  │  │  (reqwest)  │  │             │  │               │ │    │
│  │  └─────────────┘  └─────────────┘  └───────────────┘ │    │
│  │                                                      │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌───────────────┐ │    │
│  │  │   HTML      │  │    Store    │  │     SQL       │ │    │
│  │  │  Parsing    │  │  (settings) │  │  (favorites)  │ │    │
│  │  │ (scraper)   │  │             │  │               │ │    │
│  │  └─────────────┘  └─────────────┘  └───────────────┘ │    │
│  │                                                      │    │
│  └──────────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────┘
```

---

## Anti-Patterns to Avoid

### ❌ Don't Use blocking reqwest in async context

```rust
// BAD - Blocking in async
let body = reqwest::blocking::get("...")?; // Blocks tokio thread!

// GOOD - Use async
let body = reqwest::get("...").await?.text().await?;
```

### ❌ Don't Create New HTTP Client Per Request

```rust
// BAD - No connection reuse
let client = reqwest::Client::new(); // Created every request

// GOOD - Reuse client
let client = reqwest::Client::new(); // Created once, cloned to tasks
let client_clone = client.clone();
tokio::spawn(async move { client_clone.get("...").await });
```

### ❌ Don't Store Large Data in tauri-plugin-store

The store plugin loads everything into memory on startup. For favorites (potentially hundreds of items), use SQLite instead.

### ❌ Don't Use Native-TLS on Windows

Use `rustls-tls` feature instead of `native-tls` for better cross-platform consistency and easier deployment.

---

## Confidence Assessment

| Component | Confidence | Reasoning |
|-----------|------------|-----------|
| **Tauri 2.0** | **HIGH** | Verified via official docs (v2.tauri.app). Stable release, official recommendation. |
| **reqwest** | **HIGH** | Verified via docs.rs (v0.13.2), lib.rs stats. Dominant ecosystem position. |
| **scraper** | **HIGH** | Verified via docs.rs (v0.25.0). 666K downloads/month, standard for HTML parsing. |
| **tokio-cron-scheduler** | **HIGH** | Verified via docs.rs (v0.15.1). Designed for this exact use case. |
| **tauri-plugin-notification** | **HIGH** | Official Tauri plugin, verified via docs.rs (v2.3.3). |
| **SQLite (tauri-plugin-sql)** | **HIGH** | Official Tauri plugin, widely used. |
| **redb** | **MEDIUM** | Not directly verified, but known in Rust embedded DB space. Good fallback option. |

---

## Migration from Python

| Python | Rust Equivalent | Notes |
|--------|-----------------|-------|
| httpx | reqwest | Similar API, both async-first |
| BeautifulSoup | scraper | CSS selectors work identically |
| apscheduler | tokio-cron-scheduler | Cron expressions are compatible |
| plyer/notifications | tauri-plugin-notification | Better integration, native look |
| JSON file storage | tauri-plugin-store | Similar API, automatic persistence |
| SQLite | tauri-plugin-sql | Same SQLite, different driver |

---

## Sources

- **Tauri 2.0:** https://v2.tauri.app/ (verified Feb 2026)
- **Tauri Notifications Plugin:** https://tauri.app/plugin/notification/
- **Tauri System Tray:** https://tauri.app/learn/system-tray/
- **reqwest:** https://docs.rs/reqwest/0.13.2/reqwest/ (verified Feb 2026)
- **scraper:** https://docs.rs/scraper/0.25.0/scraper/ (verified Feb 2026)
- **tokio-cron-scheduler:** https://docs.rs/tokio-cron-scheduler/0.15.1/tokio_cron_scheduler/
- **Tauri Stack Comparisons:** Various 2025 articles (Tauri vs Electron 2025)

---

## Open Questions for Phase-Specific Research

1. **Frontend framework:** Vanilla TS vs React decision can be deferred until UI prototyping phase
2. **Data migration:** Specific JSON import logic from Python bot needs implementation details
3. **Error recovery:** Retry logic for failed scrapes (exponential backoff strategy)
4. **Rate limiting:** HTTP request throttling to avoid being blocked by target website
