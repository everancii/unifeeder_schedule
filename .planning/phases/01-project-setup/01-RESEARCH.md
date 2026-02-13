# Phase 1: Project Setup & Core Infrastructure - Research

**Researched:** 2026-02-13
**Domain:** Tauri 2.0 Desktop Application Setup
**Confidence:** HIGH

## Summary

Phase 1 establishes the foundational infrastructure for the Unifeeder Schedule Monitor desktop application using Tauri 2.0 with vanilla TypeScript frontend. The research confirms the technology stack from STACK.md is current and correct: Tauri 2.0 as the framework (stable as of 2026), tauri-plugin-store for settings persistence, tauri-plugin-log for structured logging, and tokio for async runtime.

The key implementation details discovered: Tauri 2.0 provides a built-in tokio runtime that should be used (not recreated), plugins are registered via `Builder::default().plugin()` pattern, and the recommended project structure follows a modular approach with commands/, scraper/, scheduler/, and state/ directories.

**Primary recommendation:** Use `npm create tauri-app@latest` with vanilla-ts template, then add plugins via `npm run tauri add` commands for automatic capability configuration. Do NOT use `#[tokio::main]` - Tauri manages the runtime.

## Standard Stack

The established libraries/tools for Phase 1:

### Core Framework
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| **Tauri** | 2.0+ | Desktop app framework | Current stable (Feb 2026), ~600KB binaries, native webview, cross-platform |
| **@tauri-apps/cli** | 2.0+ | Build tooling | Required for dev/build, official CLI |
| **@tauri-apps/api** | 2.0+ | Frontend IPC | Type-safe invoke system |

### Tauri Plugins (Phase 1 Required)
| Plugin | Version | Purpose | Configuration |
|--------|---------|---------|---------------|
| **tauri-plugin-store** | 2.2+ | Settings persistence | JSON key-value in app data folder |
| **tauri-plugin-log** | 2.8+ | Structured logging | File + stdout, rotation support |

### Rust Backend Dependencies
| Library | Version | Purpose | Why |
|---------|---------|---------|-----|
| **tokio** | 1.43+ | Async runtime | Required for async operations, use via Tauri runtime |
| **serde** | 1.0+ | Serialization | Required for Tauri IPC |
| **serde_json** | 1.0+ | JSON handling | Settings, API responses |
| **thiserror** | 2.0+ | Error handling | Clean error enums |
| **tracing** | 0.1+ | Logging facade | Works with tauri-plugin-log |

### Frontend (Vanilla TypeScript)
| Library | Version | Purpose | Why |
|---------|---------|---------|-----|
| **typescript** | 5.0+ | Type safety | Recommended for maintainability |
| **vite** | 5.0+ | Bundler | Default with vanilla-ts template |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| **vanilla-ts** | react, vue, svelte | More complex, unnecessary for data display app |
| **tauri-plugin-store** | raw JSON files | Plugin provides sync/async API, automatic persistence |
| **custom tokio runtime** | #[tokio::main] | Tauri manages runtime - using #[tokio::main] conflicts |

## Architecture Patterns

### Recommended Project Structure
```
unifeeder-schedule/
├── src/                      # Frontend (TypeScript)
│   ├── main.ts              # Entry point
│   ├── styles.css           # Global styles
│   └── index.html          # HTML template
├── src-tauri/               # Backend (Rust)
│   ├── src/
│   │   ├── main.rs         # Entry point
│   │   ├── lib.rs          # App builder + commands
│   │   ├── commands/       # Tauri command handlers
│   │   │   ├── mod.rs
│   │   │   └── scrape.rs   # Example command module
│   │   ├── scraper/        # HTTP scraping logic
│   │   │   └── mod.rs
│   │   ├── scheduler/      # Background task scheduling
│   │   │   └── mod.rs
│   │   └── state/          # App state management
│   │       └── mod.rs
│   ├── Cargo.toml          # Rust dependencies
│   ├── tauri.conf.json     # Tauri configuration
│   └── capabilities/       # Permission definitions
├── package.json             # Frontend dependencies
├── tsconfig.json           # TypeScript config
├── vite.config.ts          # Vite config
└── SPEC.md                 # Project specification
```

### Pattern 1: Plugin Registration
**What:** Register Tauri plugins in lib.rs during app initialization
**When to use:** Every Tauri plugin must be registered
**Example:**
```rust
// src-tauri/src/lib.rs
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_log::Builder::new()
            .target(tauri_plugin_log::Target::new(
                tauri_plugin_log::TargetKind::Stdout,
            ))
            .target(tauri_plugin_log::Target::new(
                tauri_plugin_log::TargetKind::LogDir { file_name: None },
            ))
            .build())
        .setup(|app| {
            // App initialization
            log::info!("Unifeeder starting up");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```
**Source:** https://v2.tauri.app/plugin/logging/

### Pattern 2: Async Commands
**What:** Define Tauri commands that can handle async operations
**When to use:** Any command that performs I/O (HTTP requests, file operations)
**Example:**
```rust
// src-tauri/src/commands/scrape.rs
use tauri::command;

#[command]
pub async fn fetch_schedule(url: String) -> Result<Vec<ScheduleItem>, String> {
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let body = response.text().await.map_err(|e| e.to_string())?;
    // Parse and return schedule items
    Ok(items)
}
```
**Source:** https://v2.tauri.app/develop/calling-rust/

### Pattern 3: State Management
**What:** Share application state across commands using Tauri State
**When to use:** Need shared state (HTTP client, cache, config)
**Example:**
```rust
use tauri::State;
use std::sync::Mutex;

pub struct AppState {
    pub http_client: reqwest::Client,
    pub config: Mutex<AppConfig>,
}

#[command]
fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    let config = state.config.lock().map_err(|e| e.to_string())?;
    Ok(config.clone())
}
```
**Source:** https://v2.tauri.app/develop/state-management/

### Pattern 4: Plugin Store Usage
**What:** Persist and retrieve settings using tauri-plugin-store
**When to use:** User preferences, app configuration
**Example (Rust):**
```rust
use tauri_plugin_store::StoreExt;

fn load_settings(app: &tauri::AppHandle) -> Result<AppSettings, String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    let settings: AppSettings = store
        .get("settings")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    Ok(settings)
}
```
**Example (TypeScript):**
```typescript
import { load } from '@tauri-apps/plugin-store';

const store = await load('settings.json');
const refreshInterval = await store.get<number>('refreshInterval');
```
**Source:** https://docs.rs/tauri-plugin-store/latest/tauri_plugin_store/

### Anti-Patterns to Avoid

- **Don't use #[tokio::main]:** Tauri manages the tokio runtime. Using `#[tokio::main]` will conflict and cause runtime errors. Use regular `fn main()` and spawn async tasks via `tauri::async_runtime::spawn()`.

- **Don't create new HTTP client per request:** Create one `reqwest::Client` and reuse it for connection pooling:
  ```rust
  // BAD: Creates connection every request
  let response = reqwest::get(url).await;
  
  // GOOD: Reuse client
  pub struct AppState {
      pub client: reqwest::Client,
  }
  ```

- **Don't use blocking I/O in async context:** Never use `reqwest::blocking` in async commands - it blocks the tokio worker thread.

- **Don't skip plugin capabilities:** Tauri 2.0 uses capability-based permissions. Each plugin needs a capability file or must be added via `npm run tauri add <plugin>`.

## Don't Hand-Roll

Problems that look simple but have existing solutions:

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| **Settings persistence** | Manual JSON file read/write | tauri-plugin-store | Automatic sync, handles errors, cross-platform paths |
| **Application logging** | println!/eprintln! | tauri-plugin-log | Structured, file rotation, log levels, stdout + file |
| **Async runtime** | Create new tokio runtime | Use Tauri runtime | Tauri manages runtime lifecycle; conflicts if you create your own |
| **Window management** | Custom title bar | Native window controls | Better UX, less code, platform-consistent |

**Key insight:** Tauri 2.0's plugin ecosystem handles most "infrastructure" concerns. Don't recreate what the framework provides - it will conflict with Tauri lifecycle management.

## Common Pitfalls

### Pitfall 1: Runtime Boundary Confusion
**What goes wrong:** Using `#[tokio::main]` causes "runtime already set" panic
**Why it happens:** Tauri 2.0 initializes its own tokio runtime. Adding `#[tokio::main]` tries to create a second one.
**How to avoid:** Use synchronous `fn main()` and spawn async work via `tauri::async_runtime::spawn()`:
```rust
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            tauri::async_runtime::spawn(async {
                // async work here
            });
            Ok(())
        })
        .run(...)
}
```
**Warning signs:** "The runtime was already set" error message

### Pitfall 2: Missing Plugin Capabilities
**What goes wrong:** Plugin commands fail with "not permitted" error
**Why it happens:** Tauri 2.0 uses capability-based security. Plugins must be explicitly permitted.
**How to avoid:** Run `npm run tauri add store` and `npm run tauri add log` which auto-configures capabilities, or manually add to `capabilities/default.json`:
```json
{
  "identifier": "default",
  "description": "Default capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "store:default",
    "log:default"
  ]
}
```
**Warning signs:** "Permission denied" or "command not found" errors in console

### Pitfall 3: Frontend Build Path Mismatch
**What goes wrong:** White screen or 404 errors after build
**Why it happens:** Tauri config `build.devPath` and `build.distDir` don't match actual frontend output
**How to avoid:** Verify in `tauri.conf.json`:
```json
{
  "build": {
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  }
}
```
Run `npm run dev` to verify frontend builds first.

### Pitfall 4: Windows Code Signing Errors
**What goes wrong:** Build fails at end with code signing error
**Why it happens:** Windows build attempts code signing even when not configured
**How to avoid:** For development, disable signing in `tauri.conf.json`:
```json
{
  "bundle": {
    "windows": {
      "nsis": {
        "signing": null
      }
    }
  }
}
```
**Warning signs:** NSIS installer build succeeds but final step fails

### Pitfall 5: Blocking Async Runtime
**What goes wrong:** App freezes or performs poorly
**Why it happens:** Using blocking I/O (`std::thread::sleep`, `reqwest::blocking`) in async context
**How to avoid:** Use async alternatives:
```rust
// BAD
std::thread::sleep(std::time::Duration::from_secs(5));

// GOOD
tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
```
**Warning signs:** High CPU usage, unresponsive UI, "task panicked" errors

## Code Examples

### Initialize Tauri 2.0 Project
```bash
# Create new project with vanilla TypeScript
npm create tauri-app@latest unifeeder-schedule -- --template vanilla-ts

# Navigate to project
cd unifeeder-schedule

# Add plugins (auto-configures capabilities)
npm run tauri add store
npm run tauri add log
```

### Cargo.toml Dependencies
```toml
[dependencies]
tauri = { version = "2.0", features = [] }
tauri-plugin-store = "2.2"
tauri-plugin-log = "2.8"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.43", features = ["rt-multi-thread", "macros", "time"] }
thiserror = "2.0"
log = "0.4"

[dependencies.reqwest]
version = "0.13"
features = ["rustls-tls", "json", "cookies"]
```

### Basic lib.rs with Plugins
```rust
use tauri::Manager;
use tauri_plugin_log::{Target, TargetKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                ])
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            log::info!("Application starting...");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Tauri.conf.json Essentials
```json
{
  "productName": "Unifeeder Schedule",
  "version": "0.1.0",
  "identifier": "com.unifeeder.schedule",
  "build": {
    "devtools": true,
    "frontendDist": "../dist",
    "devUrl": "http://localhost:5173"
  },
  "app": {
    "windows": [
      {
        "title": "Unifeeder Schedule Monitor",
        "width": 1200,
        "height": 800,
        "resizable": true,
        "fullscreen": false
      }
    ]
  }
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Tauri 1.x | Tauri 2.0 | Late 2024 | Mobile support, better plugins, improved security |
| Manual JSON storage | tauri-plugin-store | Tauri 2.0 | Cleaner API, automatic persistence |
| Custom logging | tauri-plugin-log | Tauri 2.0 | Structured logging, file rotation |
| React/Vue required | vanilla-ts supported | Always | Lighter weight for data display apps |

**Deprecated/outdated:**
- **Tauri 1.x:** No longer recommended for new projects
- **tauri-plugin-notification v1.x:** Replaced by v2.x with different API
- **web-sys approach:** Tauri 2.0 plugin ecosystem is the recommended path

## Open Questions

1. **CI/CD Platform Selection**
   - What we know: Need GitHub Actions or similar for automated builds
   - What's unclear: Best practice for Tauri 2.0 Windows builds on GitHub Actions
   - Recommendation: Use official `tauri-action` from GitHub Marketplace

2. **Windows Installer Signing**
   - What we know: NSIS installer can be generated without signing for development
   - What's unclear: Whether self-signed certs work for local testing
   - Recommendation: Skip signing for development builds

3. **Runtime Configuration Tuning**
   - What we know: Default tokio multi-thread runtime works for most apps
   - What's unclear: Whether 5-minute scrape interval needs special worker thread configuration
   - Recommendation: Start with defaults, tune only if profiling shows issues

## Sources

### Primary (HIGH confidence)
- **Tauri 2.0 Create Project:** https://v2.tauri.app/start/create-project/
- **Tauri 2.0 Logging Plugin:** https://v2.tauri.app/plugin/logging/
- **tauri-plugin-store (docs.rs):** https://docs.rs/tauri-plugin-store/latest/
- **tauri-plugin-log (docs.rs):** https://docs.rs/tauri-plugin-log/latest/
- **Tauri State Management:** https://v2.tauri.app/develop/state-management/
- **Tauri Async Runtime:** https://docs.rs/tauri/latest/tauri/async_runtime/

### Secondary (MEDIUM confidence)
- **Tauri Commands:** https://v2.tauri.app/develop/calling-rust/
- **Stack Overflow - Tauri daily log rotation:** Verified fern-based rotation pattern

### Tertiary (LOW confidence)
- **WebSearch - Tauri 2.0 pitfalls:** Community-reported issues, need validation

## Metadata

**Confidence breakdown:**
- Standard Stack: HIGH - Verified via official Tauri docs and crates.io (Feb 2026)
- Architecture: HIGH - Official Tauri patterns, well-documented
- Pitfalls: HIGH - Documented in official docs and community discussions

**Research date:** 2026-02-13
**Valid until:** 2026-04-13 (Tauri 2.0 is stable, plugins change infrequently)
