# Architecture Research: Rust/Tauri Desktop App

**Domain:** Desktop monitoring application with web scraping
**Researched:** February 13, 2026
**Confidence:** HIGH

## System Overview

### Tauri Multi-Process Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                            Tauri Application                              │
├─────────────────────────────────────────────────────────────────────────┤
│                              CORE PROCESS                                 │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                        Rust Backend                               │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │   │
│  │  │  Scheduler   │  │   Scraper    │  │   State Manager      │  │   │
│  │  │  (tokio-cron)│  │  (reqwest)   │  │  (Mutex<AppState>)   │  │   │
│  │  └──────┬───────┘  └──────┬───────┘  └──────────┬───────────┘  │   │
│  │         │                 │                      │              │   │
│  │         └─────────────────┼──────────────────────┘              │   │
│  │                           ↓                                      │   │
│  │  ┌──────────────────────────────────────────────────────────┐   │   │
│  │  │               Data Storage Layer                          │   │   │
│  │  │  ┌────────────┐  ┌────────────┐  ┌────────────────────┐  │   │   │
│  │  │  │  Store     │  │  Favorites │  │  Settings          │  │   │   │
│  │  │  │ (tauri-    │  │  (JSON)    │  │  (tauri-plugin)    │  │   │   │
│  │  │  │  plugin)   │  │            │  │                    │  │   │   │
│  │  │  └────────────┘  └────────────┘  └────────────────────┘  │   │   │
│  │  └──────────────────────────────────────────────────────────┘   │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                              │                                          │
│                              ↓ IPC (Commands/Events)                    │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                      WebView Process                             │   │
│  │  ┌─────────────────────────────────────────────────────────┐   │   │
│  │  │                 Frontend (React/Vue/Svelte)              │   │   │
│  │  │  ┌────────────┐  ┌────────────┐  ┌────────────────────┐ │   │   │
│  │  │  │   UI       │  │  State     │  │  API Client        │ │   │   │
│  │  │  │Components  │  │  (Zustand/ │  │  (invoke)          │ │   │   │
│  │  │  │            │  │   Pinia)   │  │                    │ │   │   │
│  │  │  └────────────┘  └────────────┘  └────────────────────┘ │   │   │
│  │  └─────────────────────────────────────────────────────────┘   │   │
│  └─────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility | Implementation |
|-----------|----------------|----------------|
| Core Process | Rust backend, owns all system access | Tauri core + custom Rust modules |
| Scheduler | Run periodic tasks every 5 minutes | tokio-cron-scheduler |
| Scraper | HTTP requests, HTML parsing | reqwest + scraper |
| State Manager | Shared state between threads | Mutex<AppState> via Manager API |
| Store | Persistent key-value storage | tauri-plugin-store |
| Notifications | OS native notifications | tauri-plugin-notification |
| WebView | UI rendering | System WebView (WKWebView/Edge WebView2/WebKitGTK) |
| Frontend State | UI state management | Zustand (React) / Pinia (Vue) |

## Recommended Project Structure

```
my-tauri-app/
├── src/                              # Frontend (React/Vue/Svelte)
│   ├── components/                   # UI components
│   ├── stores/                       # Frontend state (Zustand/Pinia)
│   ├── api/                          # Rust command wrappers
│   │   └── scraper.ts                # invoke() calls to backend
│   ├── App.tsx                       # Main app component
│   └── main.tsx                      # Entry point
├── src-tauri/                        # Rust backend
│   ├── src/
│   │   ├── main.rs                   # Desktop entry point
│   │   ├── lib.rs                    # Main library + mobile entry
│   │   ├── commands/                 # Tauri command handlers
│   │   │   ├── mod.rs
│   │   │   ├── scraper.rs            # Scraper commands
│   │   │   └── settings.rs           # Settings commands
│   │   ├── scraper/                  # Web scraping logic
│   │   │   ├── mod.rs
│   │   │   ├── client.rs             # HTTP client setup
│   │   │   ├── parser.rs             # HTML parsing
│   │   │   └── models.rs             # Scraper data types
│   │   ├── scheduler/                # Background task scheduler
│   │   │   ├── mod.rs
│   │   │   └── task_scheduler.rs     # 5-min interval tasks
│   │   ├── state/                    # Application state
│   │   │   ├── mod.rs
│   │   │   └── app_state.rs          # Shared state definition
│   │   └── error.rs                  # Error types
│   ├── capabilities/
│   │   └── default.json              # Permission capabilities
│   ├── icons/                        # App icons
│   ├── Cargo.toml
│   └── tauri.conf.json               # Tauri configuration
├── package.json
└── index.html
```

### Structure Rationale

- **`src/` (Frontend):** Standard frontend project structure. Uses standard framework patterns (React/Vue/Svelte) with stores for UI state.
- **`src-tauri/src/commands/`:** Tauri commands are the bridge between frontend and backend. Grouped by domain (scraper, settings).
- **`src-tauri/src/scraper/`:** Isolated scraping logic. Easy to test and maintain separately from Tauri-specific code.
- **`src-tauri/src/scheduler/`:** Background task management. Runs independently of UI interactions.
- **`src-tauri/src/state/`:** Global application state shared across threads using Tauri's `Manager` API.

## Architectural Patterns

### Pattern 1: Command-Based IPC

**What:** Frontend invokes Rust functions via Commands using `invoke()`. Commands are fire-and-request with type-safe JSON serialization.

**When to use:** User-initiated actions, fetching data, saving settings.

**Trade-offs:**
- ✅ Type-safe, auto-generated bindings
- ✅ Request/response pattern
- ❌ Not suitable for one-way notifications (use Events)

**Example:**
```rust
// src-tauri/src/commands/scraper.rs
#[tauri::command]
pub async fn run_scraper(url: String) -> Result<ScrapeResult, String> {
    let client = reqwest::Client::new();
    let html = client.get(&url).send().await
        .map_err(|e| e.to_string())?
        .text().await
        .map_err(|e| e.to_string())?;
    
    let document = Html::parse_document(&html);
    // ... parse logic
    Ok(ScrapeResult { /* ... */ })
}
```

```typescript
// src/api/scraper.ts
import { invoke } from '@tauri-apps/api/core';

export async function runScraper(url: string): Promise<ScrapeResult> {
  return invoke('run_scraper', { url });
}
```

### Pattern 2: Event-Driven Updates

**What:** Backend emits events to frontend using Tauri's event system. Fire-and-forget pattern for state changes and notifications.

**When to use:** Background task completion, real-time updates, notifications.

**Trade-offs:**
- ✅ One-way communication, no response needed
- ✅ Multiple listeners can subscribe
- ❌ No acknowledgment from frontend

**Example:**
```rust
// src-tauri/src/scheduler/task_scheduler.rs
use tauri::Emitter;

pub fn notify_scrape_complete(app_handle: &AppHandle, result: ScrapeResult) {
    app_handle.emit("scrape-complete", result).unwrap();
}
```

```typescript
// src/stores/scraper.ts
import { listen } from '@tauri-apps/api/event';

listen('scrape-complete', (event) => {
  console.log('Scraping finished:', event.payload);
  // Update UI state
});
```

### Pattern 3: Shared State with Mutex

**What:** Global state managed by Tauri's `Manager` API, wrapped in `Mutex` for thread-safe access.

**When to use:** Shared configuration, cached data, runtime state shared between commands and background tasks.

**Trade-offs:**
- ✅ Thread-safe by design
- ✅ Accessible from any command or background thread
- ⚠️ Must handle locking properly to avoid deadlocks

**Example:**
```rust
// src-tauri/src/state/app_state.rs
use std::sync::Mutex;
use serde::{Serialize, Deserialize};

#[derive(Default)]
pub struct AppStateInner {
    pub is_monitoring: bool,
    pub last_scrape: Option<String>,
    pub favorites: Vec<String>,
}

pub type AppState = Mutex<AppStateInner>;
```

```rust
// src-tauri/src/lib.rs
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(AppStateInner::default()))
        .invoke_handler(tauri::generate_handler![
            commands::scraper::run_scraper,
            commands::settings::get_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Pattern 4: Background Task Scheduler

**What:** Use tokio-cron-scheduler to run periodic tasks (every 5 minutes) in the background.

**When to use:** Monitoring, periodic data fetching, scheduled maintenance.

**Trade-offs:**
- ✅ Integrated with Tokio async runtime
- ✅ Persistent across app restarts (optional)
- ⚠️ Must handle task failures gracefully

**Example:**
```rust
// src-tauri/src/scheduler/task_scheduler.rs
use tokio_cron_scheduler::{JobScheduler, Job};
use tauri::AppHandle;

pub async fn start_scheduler(app_handle: AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let sched = JobScheduler::new().await?;
    
    let job = Job::new_async("0 1/5 * * * *", move |_uuid, _l| {
        let app_handle = app_handle.clone();
        Box::pin(async move {
            // Run scraper every 5 minutes
            let result = run_background_scrape(&app_handle).await;
            if let Err(e) = result {
                eprintln!("Background scrape failed: {}", e);
            }
        })
    })?;
    
    sched.add(job).await?;
    sched.start().await?;
    
    Ok(())
}
```

## Data Flow

### Scraping Flow

```
[Scheduler Trigger]
        ↓
[Scheduler Task] (every 5 min)
        ↓
[Scraper Module] → [reqwest HTTP] → [Target Website]
        ↓                          ↓
[scraper crate] ← [HTML Response]
        ↓
[Parse Data]
        ↓
[Store Results] → [tauri-plugin-store]
        ↓
[Emit Event] → "scrape-complete"
        ↓
[Frontend Listener]
        ↓
[Update UI State] → [Zustand/Pinia]
        ↓
[React/Vue Re-render]
```

### User Action Flow

```
[User Click]
        ↓
[Frontend Component]
        ↓
[API Wrapper] → invoke('command_name')
        ↓
[IPC Bridge]
        ↓
[Rust Command Handler]
        ↓
[Business Logic / State Update]
        ↓
[Return Result]
        ↓
[Promise Resolution]
        ↓
[Update UI]
```

### Settings Persistence Flow

```
[User Changes Setting]
        ↓
[Frontend Store]
        ↓
invoke('save_setting', { key, value })
        ↓
[Rust Command]
        ↓
[tauri-plugin-store] → settings.json
        ↓
[Return Success]
        ↓
[Frontend Confirms]
```

## Build Order Implications

Based on component dependencies, recommended build order:

| Phase | Components | Rationale |
|-------|------------|-----------|
| 1 | Core Tauri setup, Commands framework | Foundation - must work first |
| 2 | State management, Store plugin | Required by all other features |
| 3 | Scraper module (reqwest, scraper) | Core functionality, independent |
| 4 | Scheduler integration | Depends on scraper, needs testing |
| 5 | Notification plugin | Depends on scheduler events |
| 6 | Frontend UI, State management | Can be built in parallel to backend |
| 7 | Integration testing | All components together |

**Key Dependencies:**
- Scheduler → Scraper (scheduler calls scraper)
- Scraper → Store (scraper saves results)
- Notifications → Scheduler (notifications triggered by scheduler events)
- Frontend → Commands → State/Store (frontend depends on backend APIs)

## Scaling Considerations

| Concern | Small Scale (1-10 monitored items) | Medium Scale (10-100 items) | Large Scale (100+ items) |
|---------|-----------------------------------|----------------------------|-------------------------|
| Scraper | Single thread, sequential | Concurrent requests with semaphore | Distributed scraping, rate limiting |
| Storage | JSON file (tauri-plugin-store) | SQLite (tauri-plugin-sql) | External database |
| Scheduler | In-process tokio-cron | Persistent scheduler (with Postgres/Nats) | External job queue |
| State | Mutex<AppState> | RwLock for read-heavy ops | State sharding |

### Scaling Priorities

1. **First bottleneck:** Concurrent scraper requests. Use `tokio::sync::Semaphore` to limit concurrent connections.
2. **Second bottleneck:** State contention. If many background tasks access state simultaneously, consider `RwLock` instead of `Mutex` for read-heavy workloads.

## Anti-Patterns to Avoid

### Anti-Pattern 1: Blocking the Main Thread

**What people do:** Run long-running scraping operations in a command without async.

**Why it's wrong:** Freezes the UI, poor user experience.

**Do this instead:** Use `async` commands and Tokio for concurrent operations.

```rust
// BAD - blocks thread
#[tauri::command]
fn slow_operation() -> String {
    std::thread::sleep(Duration::from_secs(10));
    "done".to_string()
}

// GOOD - non-blocking
#[tauri::command]
async fn slow_operation() -> String {
    tokio::time::sleep(Duration::from_secs(10)).await;
    "done".to_string()
}
```

### Anti-Pattern 2: Holding Mutex Lock Across Await

**What people do:** Lock a Mutex and then perform async operations while holding the lock.

**Why it's wrong:** Blocks other threads from accessing state unnecessarily, potential deadlocks.

**Do this instead:** Release lock before await, or use Tokio's async Mutex if holding across await is necessary.

```rust
// BAD - holding lock across await
#[tauri::command]
async fn bad_example(state: State<'_, Mutex<AppState>>) {
    let mut state = state.lock().unwrap();
    let data = fetch_data().await; // Lock held during await!
    state.data = data;
}

// GOOD - release before await
#[tauri::command]
async fn good_example(state: State<'_, Mutex<AppState>>) {
    let url = {
        let state = state.lock().unwrap();
        state.url.clone() // Clone data, release lock
    };
    let data = fetch_data(&url).await; // No lock held
    let mut state = state.lock().unwrap();
    state.data = data; // Re-acquire only when needed
}
```

### Anti-Pattern 3: Frontend Business Logic

**What people do:** Process scraped data in JavaScript/TypeScript.

**Why it's wrong:** Duplicates logic, slower (JS vs Rust), larger attack surface.

**Do this instead:** Do all processing in Rust backend, send structured data to frontend.

### Anti-Pattern 4: Direct State Mutation from Multiple Sources

**What people do:** Multiple background tasks directly mutate shared state without coordination.

**Why it's wrong:** Race conditions, inconsistent state.

**Do this instead:** Centralize state mutations through a single module with proper locking.

## Porting Python Scraping to Rust

### Python → Rust Mapping

| Python Library | Rust Equivalent | Purpose |
|----------------|-----------------|---------|
| `requests` | `reqwest` | HTTP client |
| `beautifulsoup4` | `scraper` | HTML parsing with CSS selectors |
| `lxml` | `scraper` (via html5ever) | HTML/XML parsing |
| `schedule` | `tokio-cron-scheduler` | Periodic task scheduling |
| `sqlite3` | `tauri-plugin-sql` or `sqlx` | Database access |

### Migration Strategy

1. **Direct translation first:** Port Python scraping logic 1:1 to Rust
2. **Leverage Rust strengths:** Add proper error handling, concurrency
3. **Type safety:** Define structs for scraped data instead of dicts
4. **Testing:** Unit test scraper logic independently of Tauri

**Example migration:**

```python
# Python (before)
import requests
from bs4 import BeautifulSoup

def scrape_prices(url):
    resp = requests.get(url)
    soup = BeautifulSoup(resp.text, 'html.parser')
    items = soup.select('.price-item')
    return [{'name': i.select_one('.name').text, 'price': i.select_one('.price').text} for i in items]
```

```rust
// Rust (after)
use reqwest::Client;
use scraper::{Html, Selector};
use serde::Serialize;

#[derive(Serialize)]
struct PriceItem {
    name: String,
    price: String,
}

async fn scrape_prices(client: &Client, url: &str) -> Result<Vec<PriceItem>, Box<dyn std::error::Error>> {
    let resp = client.get(url).send().await?;
    let html = resp.text().await?;
    let document = Html::parse_document(&html);
    
    let item_selector = Selector::parse(".price-item").unwrap();
    let name_selector = Selector::parse(".name").unwrap();
    let price_selector = Selector::parse(".price").unwrap();
    
    let items: Vec<PriceItem> = document.select(&item_selector)
        .filter_map(|el| {
            Some(PriceItem {
                name: el.select(&name_selector).next()?.text().collect(),
                price: el.select(&price_selector).next()?.text().collect(),
            })
        })
        .collect();
    
    Ok(items)
}
```

## Integration Points

### External Services

| Service | Integration Pattern | Notes |
|---------|---------------------|-------|
| Target Websites | HTTP polling via reqwest | Respect robots.txt, add delays, rotate User-Agent |
| OS Notifications | tauri-plugin-notification | Request permissions first, works on all platforms |
| Local Storage | tauri-plugin-store | JSON file storage, async API |
| SQL Database | tauri-plugin-sql | Use for structured data instead of key-value |

### Internal Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| Frontend ↔ Commands | IPC via invoke() | Type-safe JSON serialization |
| Commands ↔ State | Direct Mutex access | Keep lock duration minimal |
| Scheduler ↔ Scraper | Direct function calls | Both in Core process |
| Scraper ↔ Store | Plugin API | Async operations |

## Sources

- [Tauri v2 Architecture Documentation](https://v2.tauri.app/concept/architecture/) - Official Tauri architecture guide
- [Tauri v2 Process Model](https://v2.tauri.app/concept/process-model/) - Multi-process architecture details
- [Tauri State Management](https://v2.tauri.app/develop/state-management/) - Official state management patterns
- [Tauri Inter-Process Communication](https://v2.tauri.app/concept/inter-process-communication/) - IPC patterns
- [Tauri Notification Plugin](https://v2.tauri.app/plugin/notification/) - Native notifications
- [Tauri Store Plugin](https://v2.tauri.app/plugin/store/) - Persistent storage
- [reqwest documentation](https://docs.rs/reqwest/) - HTTP client
- [scraper documentation](https://docs.rs/scraper/) - HTML parsing
- [tokio-cron-scheduler](https://docs.rs/tokio-cron-scheduler/) - Background task scheduling

---
*Architecture research for: Rust/Tauri Desktop Monitoring App*
*Researched: February 13, 2026*
