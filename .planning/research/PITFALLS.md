# Pitfalls Research

**Domain:** Rust/Tauri Desktop App with Web Scraping  
**Researched:** 2026-02-13  
**Confidence:** MEDIUM (Web search verified with GitHub issues and Tauri docs, no official post-mortems found)

---

## Critical Pitfalls

### Pitfall 1: Blocking the Async Runtime with Synchronous Code

**What goes wrong:**
Background monitoring tasks freeze the entire Tauri application, causing UI to become unresponsive. The app appears to hang during scraping operations, and events stop flowing to the frontend.

**Why it happens:**
Python httpx developers often use `await` for async and synchronous code for blocking operations without understanding Rust's runtime model. In Rust, calling blocking operations (like synchronous file I/O or CPU-intensive parsing) inside `tauri::async_runtime::spawn` or tokio tasks blocks the async runtime thread. Tauri uses a multi-threaded async runtime, but if all threads are blocked, the app freezes.

**How to avoid:**
- Use `tokio::task::spawn_blocking` for any CPU-intensive work or synchronous I/O
- Keep async tasks truly non-blocking - only use `await` on async operations
- For web scraping, use `reqwest` properly with async/await, never the blocking Client in async contexts
- Test responsiveness by adding a UI heartbeat indicator during background tasks

```rust
// WRONG - blocks async runtime
#[tauri::command]
async fn scrape_data() {
    // This blocks if parse_html is CPU-intensive
    let result = parse_html(fetch_page().await);
}

// RIGHT - offload to blocking thread pool
#[tauri::command]
async fn scrape_data() {
    let result = tokio::task::spawn_blocking(|| {
        parse_html(fetch_page_blocking())
    }).await.unwrap();
}
```

**Warning signs:**
- UI becomes unresponsive during background operations
- High CPU but low actual throughput (threads blocked waiting, not working)
- Events emitted from Rust not reaching frontend during processing
- App appears to "freeze" for seconds at a time

**Phase to address:** Phase 2 (Core Infrastructure) - Async runtime architecture must be established correctly from the start.

---

### Pitfall 2: Creating New reqwest Client Per Request

**What goes wrong:**
Scraping performance degrades significantly as the number of requests increases. DNS resolution and TLS handshaking happen repeatedly, causing unnecessary latency and potential rate limiting by target servers.

**Why it happens:**
Python httpx allows creating Client instances casually because connection pooling is less critical for small scripts. In Rust with reqwest, creating a new `Client` for each request abandons connection pooling entirely - each request establishes new TCP connections, performs TLS handshake, and tears down connections after use.

**How to avoid:**
- Create a single `reqwest::Client` instance and share it across all requests
- Store the client in Tauri's state management system using `Arc<Client>`
- Configure pool settings appropriately: `pool_idle_timeout`, `pool_max_idle_per_host`
- Clone the client cheaply (Client uses Arc internally) rather than recreating

```rust
// WRONG - new connection every request
async fn fetch_url(url: &str) -> Result<String> {
    let client = reqwest::Client::new(); // Don't do this
    let resp = client.get(url).send().await?;
    Ok(resp.text().await?)
}

// RIGHT - reuse client via Tauri state
struct AppState {
    http_client: reqwest::Client,
}

async fn fetch_url(url: &str, state: tauri::State<'_, AppState>) -> Result<String> {
    let resp = state.http_client.get(url).send().await?;
    Ok(resp.text().await?)
}
```

**Warning signs:**
- Increasing latency as more URLs are processed
- High number of TCP connections visible in network monitoring
- Target servers rate limiting or blocking due to connection churn
- Performance significantly worse than equivalent Python implementation

**Phase to address:** Phase 2 (Core Infrastructure) - HTTP client architecture should be designed with proper resource management.

---

### Pitfall 3: State Management Deadlocks with std::sync::Mutex

**What goes wrong:**
Application deadlocks randomly, especially when state is accessed from both commands and background tasks. The deadlock may only manifest under specific timing conditions, making it hard to reproduce.

**Why it happens:**
Python developers use locks liberally without worrying about async boundaries. In Tauri, using `std::sync::Mutex` in the application state can deadlock if a lock is held across an `.await` point, or if a command (which runs on the async runtime) tries to acquire a lock while a background task holds it. The standard library Mutex is not compatible with async contexts.

**How to avoid:**
- Use `tokio::sync::Mutex` for state that will be accessed from async code
- Keep lock scopes as short as possible - never hold across await points
- Use `std::sync::RwLock` only for read-heavy, non-async access patterns
- Consider message-passing patterns (channels) instead of shared mutable state
- Structure state so that background tasks own their data and emit events rather than sharing

```rust
// WRONG - std::sync::Mutex in async context can deadlock
struct AppState {
    data: std::sync::Mutex<Vec<Item>>,
}

// RIGHT - tokio::sync::Mutex for async-safe locking
struct AppState {
    data: tokio::sync::Mutex<Vec<Item>>,
}

#[tauri::command]
async fn add_item(item: Item, state: tauri::State<'_, AppState>) {
    let mut data = state.data.lock().await; // .await, not .lock().unwrap()
    data.push(item);
    // Lock released here when `data` drops
}
```

**Warning signs:**
- App freezes randomly, especially during concurrent operations
- Deadlock only occurs with specific user action sequences
- Lock-related panics in logs
- Background tasks stop emitting events suddenly

**Phase to address:** Phase 2 (Core Infrastructure) - State management strategy must be decided before implementing features.

---

### Pitfall 4: Event Flooding the Frontend

**What goes wrong:**
Frontend becomes unresponsive or crashes when background scraping tasks emit frequent progress updates. The UI may hang, memory usage grows unbounded, or the webview becomes completely unresponsive.

**Why it happens:**
Tauri's event system (`app.emit()`) is powerful but not designed for high-frequency updates. Emitting events on every scraped item or every progress tick can overwhelm the frontend's event loop. Unlike Python/JavaScript where event overhead is lower, Tauri's IPC serialization and deserialization adds cost.

**How to avoid:**
- Throttle progress events - emit only every N items or every X milliseconds
- Batch updates - collect multiple items and emit as a batch
- Use debouncing for high-frequency data (like download progress)
- Consider using a command with a channel/stream for real-time data instead of events
- Profile event frequency during development

```rust
// WRONG - emitting on every item
for item in items {
    scrape(&item).await;
    app.emit("progress", item).unwrap(); // Too frequent!
}

// RIGHT - throttled batch updates
let mut batch = Vec::new();
let mut last_emit = Instant::now();

for item in items {
    scrape(&item).await;
    batch.push(item);
    
    if batch.len() >= 10 || last_emit.elapsed() > Duration::from_millis(100) {
        app.emit("progress_batch", &batch).unwrap();
        batch.clear();
        last_emit = Instant::now();
    }
}
```

**Warning signs:**
- Frontend becomes sluggish as data volume increases
- Memory usage growing linearly with scraped data
- DevTools console showing thousands of event logs
- WebView process CPU usage spiking

**Phase to address:** Phase 3 (Background Monitoring) - Event architecture must be designed when implementing monitoring features.

---

### Pitfall 5: Improperly Handling Async Runtime Boundaries

**What goes wrong:**
Panics or compiler errors when trying to spawn tasks or use async code from different contexts. "cannot spawn tasks from outside of the Tokio runtime" errors at runtime.

**Why it happens:**
Tauri manages its own async runtime. Confusion arises between `tauri::async_runtime::spawn`, `tokio::spawn`, and `std::thread::spawn`. Each has different requirements:
- `tauri::async_runtime::spawn` - for async tasks within Tauri's runtime
- `tokio::spawn` - requires tokio runtime context (Tauri uses tokio internally in v2)
- `tokio::task::spawn_blocking` - for CPU-intensive or blocking sync work

Python doesn't have this distinction - async/await works uniformly.

**How to avoid:**
- Use `tauri::async_runtime::spawn` for background tasks within Tauri commands
- Use `tokio::task::spawn_blocking` for CPU-intensive or blocking operations
- Never use `std::thread` for tasks that need to interact with Tauri APIs
- Pass `AppHandle` to spawned tasks so they can emit events
- Understand which runtime context you're in when writing async code

```rust
// WRONG - mixing runtime contexts incorrectly
#[tauri::command]
fn start_background_task() {
    // This panics if not in tokio context
    tokio::spawn(async { ... });
}

// RIGHT - use Tauri's async runtime
#[tauri::command]
fn start_background_task(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // Now in proper async context
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            app.emit("tick", ()).unwrap();
        }
    });
}
```

**Warning signs:**
- Runtime panics about "no reactor running"
- Compiler errors about Send/Sync traits when spawning tasks
- Tasks never starting or stopping unexpectedly
- Strange behavior when upgrading Tauri versions

**Phase to address:** Phase 1 (Project Setup) - Understanding Tauri's runtime model is foundational.

---

### Pitfall 6: Notification Platform Inconsistencies

**What goes wrong:**
Notifications don't appear on certain platforms or under specific conditions. macOS notifications don't show when app has focus, Windows notifications work differently than expected, Linux requires specific desktop environment support.

**Why it happens:**
Tauri's notification plugin abstracts platform differences, but underlying OS behaviors differ significantly:
- macOS: Banner notifications don't show if app is focused (Alert style required)
- Windows: Notifications may not play sound or may require specific app registration
- Linux: Requires notify-send or specific desktop notification daemon
- Mobile: Completely different permission model and behaviors

Python developers often use simple notification libraries that don't expose these platform differences.

**How to avoid:**
- Request notification permissions explicitly on first use
- Test notifications on all target platforms early
- Handle the case where notifications are disabled at OS level
- Provide in-app notification log/fallback when OS notifications unavailable
- Consider using Alert notification style on macOS if critical notifications needed while focused
- Implement proper error handling for notification failures

```rust
// Request permissions first
let permission = app.notification().permission_state()?;
if permission == PermissionState::Unknown || permission == PermissionState::Prompt {
    app.notification().request_permission()?;
}

// Always handle potential failures
if let Err(e) = app.notification().builder()
    .title("New Item Found")
    .body(&item.title)
    .show() {
    log::warn!("Failed to show notification: {}", e);
    // Fallback: emit event to show in-app notification
    app.emit("fallback_notification", &item)?;
}
```

**Warning signs:**
- Notifications work on dev machine but not on user machines
- Notifications silently failing without error
- Different behavior between debug and release builds
- macOS users reporting "notifications don't work"

**Phase to address:** Phase 4 (Notifications) - Platform testing must be part of notification implementation.

---

### Pitfall 7: Loading Large JSON Files into Memory

**What goes wrong:**
Application crashes with out-of-memory errors or extreme slowdown when importing large favorites JSON files. Memory usage spikes to hundreds of MB or GB during import.

**Why it happens:**
Python's approach of `json.load(open('file.json'))` works because Python handles large objects differently and may even use lazy loading in some cases. In Rust, `serde_json::from_reader` deserializes the entire JSON structure into memory at once. A 100MB JSON file can expand to several GB in memory depending on structure.

**How to avoid:**
- Use streaming JSON parsing for large files with `serde_json::StreamDeserializer`
- Process items one at a time instead of loading entire array
- For very large files, consider splitting the import into chunks
- Validate file size before attempting to parse
- Use memory-mapped files or buffered readers appropriately
- Monitor memory usage during development with large test datasets

```rust
// WRONG - loads entire file into memory
let file = File::open("favorites.json")?;
let favorites: Vec<Favorite> = serde_json::from_reader(file)?;

// RIGHT - streaming deserialization
let file = File::open("favorites.json")?;
let reader = BufReader::new(file);
let stream = serde_json::Deserializer::from_reader(reader).into_iter::<Favorite>();

for result in stream {
    match result {
        Ok(favorite) => process_single_favorite(favorite),
        Err(e) => log::error!("Failed to parse item: {}", e),
    }
}
```

**Warning signs:**
- App crashes during import with large files
- Memory usage growing proportional to file size
- UI freezing during import operations
- System swapping during JSON import

**Phase to address:** Phase 3 (Background Monitoring) - Import functionality needs streaming architecture.

---

### Pitfall 8: Not Handling App Lifecycle for Background Tasks

**What goes wrong:**
Background monitoring tasks continue running after app window closes or don't resume when app restarts. Tasks may panic during shutdown or leave orphaned processes.

**Why it happens:**
Tauri apps have different lifecycle than Python scripts. When the window closes, the app may keep running (especially on macOS), but background tasks may not be properly notified. Tasks spawned with `tauri::async_runtime::spawn` need explicit cleanup.

**How to avoid:**
- Use cancellation tokens (`tokio_util::sync::CancellationToken`) for graceful shutdown
- Store join handles and await them during cleanup
- Implement proper cleanup in Tauri's `RunEvent::ExitRequested` handler
- Persist monitoring state so it can resume after restart
- Test app shutdown/restart behavior explicitly

```rust
struct BackgroundState {
    cancellation_token: CancellationToken,
    task_handle: Option<JoinHandle<()>>,
}

// In setup
app.manage(BackgroundState {
    cancellation_token: CancellationToken::new(),
    task_handle: None,
});

// In background task
while !token.is_cancelled() {
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_secs(60)) => {
            // Do work
        }
        _ = token.cancelled() => {
            break; // Clean shutdown
        }
    }
}

// On exit
app.run(|app_handle, event| {
    if let RunEvent::ExitRequested { .. } = event {
        let state = app_handle.state::<BackgroundState>();
        state.cancellation_token.cancel();
        if let Some(handle) = state.task_handle.take() {
            // Optionally await with timeout
        }
    }
});
```

**Warning signs:**
- Background tasks not stopping when app closes
- Multiple task instances running after app restart
- Orphan processes visible in system monitor
- Tasks panicking during shutdown

**Phase to address:** Phase 3 (Background Monitoring) - Task lifecycle management is part of monitoring implementation.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Use blocking reqwest Client in async context | Simpler code, no async/await complexity | Deadlocks and unresponsive UI | Never in production - only for quick prototypes that get rewritten |
| Clone Tauri state for every command access | Avoids Arc/Mutex complexity | Performance degradation, potential inconsistencies | Only if state is small and read-only |
| Emit events without throttling | Simpler implementation, immediate feedback | Frontend performance issues, potential crashes | Only during initial development with small datasets |
| Skip notification permission handling | Faster implementation | Silent failures, poor UX | Never - always handle permissions |
| Load entire JSON into memory | Simpler deserialization code | OOM crashes with real user data | Only if file size is strictly bounded (< 1MB) |
| Ignore platform differences in notifications | Single code path | Broken notifications on some platforms | Never - test on all target platforms |
| Spawn tasks without cancellation tokens | Simpler task spawning | Resource leaks, unclean shutdown | Never - always implement graceful shutdown |
| Mix sync and async Mutex without thought | Uses familiar std::sync::Mutex | Deadlocks that are hard to debug | Never - always choose appropriate lock type |

---

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| **Tauri Events** | Emitting events from spawned tasks without AppHandle | Clone `AppHandle` before spawning, use it to emit |
| **Reqwest + Tauri** | Creating Client inside commands | Store Client in Tauri state, access via `tauri::State` |
| **JSON Import** | Using `serde_json::from_reader` for large files | Use `StreamDeserializer` for streaming parse |
| **Notifications** | Assuming notifications work after calling `show()` | Always check permission state, handle failures gracefully |
| **Async Runtime** | Using `std::thread` for background work | Use `tauri::async_runtime::spawn` or `tokio::task::spawn_blocking` |
| **State Mutability** | Using `std::sync::Mutex` across await points | Use `tokio::sync::Mutex` for async code, keep lock scopes minimal |
| **Error Handling** | Unwrapping in async tasks | Use proper error handling, log failures, emit error events to frontend |
| **Frontend-Rust Bridge** | Passing complex types that don't implement Serialize | Use `#[derive(Serialize)]` for all data crossing the boundary |

---

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| New reqwest Client per request | Linear latency increase, connection exhaustion | Reuse Client via Arc, configure pool settings | > 10 requests/sec |
| Unthrottled event emission | Frontend freeze, memory growth, webview crash | Throttle to < 10 events/sec, batch updates | > 100 events/sec |
| Loading large JSON whole-file | OOM crashes, swap thrashing | Streaming deserialization | Files > 10MB |
| Blocking async threads | UI freeze, unresponsive app | Use spawn_blocking for sync work | Any CPU-intensive work |
| Unbounded channels | Memory growth, eventual OOM | Use bounded channels with backpressure | Long-running background tasks |
| No connection pooling | High latency, server rate limiting | Configure reqwest pool settings, reuse Client | Any sustained scraping |
| Synchronous file I/O in async context | Thread pool exhaustion | Use tokio::fs for async file operations | Concurrent file operations |

---

## Security Mistakes

| Mistake | Risk | Prevention |
|---------|------|------------|
| Deserializing untrusted JSON without validation | Code execution via malicious payloads (if using unsafe deserializers), DoS via deeply nested structures | Use `#[serde(deny_unknown_fields)]`, validate structure depth, use `serde_json` not `serde` with arbitrary data |
| Not validating scraped URLs | SSRF attacks, requests to internal services | Parse and validate URLs, whitelist schemes, blacklist private IP ranges |
| Storing sensitive data in state without encryption | Credential exposure if app is compromised | Use OS keychain via `keyring` crate, encrypt at rest |
| Not rate limiting scraping | Getting blocked, legal issues, server overload | Implement polite delays, respect robots.txt, add jitter |
| Logging sensitive data | Credential leakage in logs | Never log API keys, tokens, or passwords; use structured logging with filtering |
| Not sanitizing data before notification | Notification injection, XSS via notifications | Sanitize content shown in notifications, don't trust scraped content |

---

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Silent failures in background tasks | Users think app is broken when nothing happens | Always emit progress events, show status indicators |
| Notifications without permission handling | Notifications don't work, users confused | Request permission on first use, explain why, provide fallback |
| No progress indication for long imports | Users think app is frozen | Show progress bar, estimated time remaining |
| App unresponsive during scraping | Users force-quit, data loss | Keep UI responsive, offload work to background |
| No offline indication | Users don't understand why scraping fails | Detect connectivity, show clear offline state |
| Overly technical error messages | Users can't understand what went wrong | Translate errors to user-friendly messages, offer solutions |

---

## "Looks Done But Isn't" Checklist

- [ ] **Background Tasks:** Often missing graceful shutdown with cancellation tokens — verify tasks stop when app exits
- [ ] **Error Handling:** Often missing proper error propagation from Rust to frontend — verify all errors show user-friendly messages
- [ ] **Notification Permissions:** Often assumed granted — verify permission handling and fallback UI
- [ ] **State Thread-Safety:** Often uses wrong Mutex type — verify all state access patterns work under concurrent load
- [ ] **Large File Handling:** Often tested only with small files — verify import works with realistic file sizes (test with 50MB+)
- [ ] **Platform Testing:** Often tested only on developer's platform — verify on Windows, macOS, and Linux
- [ ] **Connection Pooling:** Often creates new clients — verify HTTP client is shared and reused
- [ ] **Event Throttling:** Often emits on every update — verify frontend remains responsive with high-frequency updates
- [ ] **Async Boundaries:** Often mixes sync/async incorrectly — verify all blocking operations use spawn_blocking
- [ ] **Rate Limiting:** Often hammers target servers — verify polite scraping with delays

---

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Async runtime blocking | LOW | Refactor to use spawn_blocking, add responsiveness tests |
| Client per request | LOW | Extract client to state, update all call sites |
| State deadlock | MEDIUM | Replace std::sync::Mutex with tokio::sync::Mutex, audit all lock scopes |
| Event flooding | LOW | Add throttling/batching, no structural changes needed |
| Runtime boundary confusion | LOW | Audit spawn calls, use correct runtime context |
| Notification platform issues | LOW-MEDIUM | Add platform-specific handling, test on all platforms |
| Large JSON OOM | MEDIUM | Implement streaming deserialization, refactor import logic |
| Task lifecycle issues | MEDIUM | Add cancellation tokens, implement proper shutdown sequence |

---

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| Blocking Async Runtime | Phase 1 (Setup) | Stress test with CPU-intensive operations, verify UI stays responsive |
| New Client Per Request | Phase 2 (Infrastructure) | Code review all HTTP calls, verify single client instance |
| State Deadlocks | Phase 2 (Infrastructure) | Load test with concurrent operations, verify no deadlocks |
| Event Flooding | Phase 3 (Monitoring) | Profile event frequency, verify frontend performance at scale |
| Runtime Boundaries | Phase 1 (Setup) | Review all spawn calls, verify correct runtime usage |
| Notification Platform Issues | Phase 4 (Notifications) | Test notifications on all target platforms |
| Large JSON OOM | Phase 3 (Monitoring) | Test with progressively larger files (1MB, 10MB, 100MB+) |
| Task Lifecycle | Phase 3 (Monitoring) | Test app shutdown/restart behavior, verify clean task termination |

---

## Python-to-Rust Migration Specifics

### Mental Model Shifts

| Python Pattern | Rust Equivalent | Pitfall |
|----------------|-----------------|---------|
| `asyncio.create_task()` | `tauri::async_runtime::spawn()` | Must pass `AppHandle` to emit events |
| `httpx.AsyncClient()` | `reqwest::Client` | Must store in state, not recreate per request |
| `json.load()` | `serde_json::StreamDeserializer` | Must stream large files, not load whole |
| `threading.Lock()` | `tokio::sync::Mutex` | Wrong lock type causes deadlocks in async |
| `notification.notify()` | `tauri_plugin_notification` | Must handle platform differences, permissions |
| Global variables | Tauri state + `Manager` trait | Must understand Rust ownership, can't just use `static mut` |

### Common Migration Errors

1. **Assuming GIL-like behavior**: Rust has true parallelism, shared state needs explicit synchronization
2. **Expecting dynamic typing**: JSON structures must be fully typed with structs/enums
3. **Exception-based error handling**: Must use `Result` everywhere, no try/except equivalent
4. **Implicit async everywhere**: Must understand which operations are async vs sync
5. **Reference semantics**: Ownership and borrowing require restructuring data flow

---

## Sources

- Tauri Official Documentation: https://tauri.app/develop/state-management/
- Tauri Events Guide: https://tauri.app/v1/guides/features/events/
- reqwest Documentation: https://docs.rs/reqwest/
- GitHub Issue: Tauri notification not shown on Ubuntu 24.04 (#14095)
- GitHub Issue: Event emission causing frontend hang (#3021)
- Reddit r/rust: Poor performance deserializing JSON (2021)
- Stack Overflow: Reusing connections with reqwest
- GitHub Issue: Handling very large JSON array (serde-rs/json #403)
- Medium: Async Rust in Production - 7 Mistakes (Oct 2025)
- Medium: Tauri + Rust = Speed, But Here's Where It Breaks (Aug 2025)

---

*Pitfalls research for: Rust/Tauri Desktop App with Web Scraping*  
*Researched: 2026-02-13*
