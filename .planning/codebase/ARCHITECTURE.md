# Architecture

**Analysis Date:** 2026-02-12

## Pattern Overview

**Overall:** Telegram Bot with Web Scraping Layer

**Key Characteristics:**
- Event-driven architecture with message/callback handlers
- Separation between bot interaction logic and data fetching
- State machine pattern for conversation flow management
- External API integration with session-based authentication
- File-based persistence (JSON) for user data

## Layers

**Presentation Layer (Bot Interface):**
- Purpose: Handle Telegram user interactions and message formatting
- Location: `bot/unifeeder.py`
- Contains: Message handlers, callback handlers, UI formatting, command definitions
- Depends on: Scraping layer, user preferences storage
- Used by: Telegram Bot API

**Data Access Layer (Scraping):**
- Purpose: Fetch and parse data from Unifeeder external API
- Location: `bot/scrap.py`
- Contains: HTTP clients, data parsing functions, API endpoints
- Depends on: External Unifeeder API, httpx library
- Used by: Bot interface layer

**Storage Layer:**
- Purpose: Persist user favorites and preferences
- Location: `user_favorites.json`, `user_preferences/` directory
- Contains: JSON files for per-user data
- Depends on: Python standard library (json, pathlib)
- Used by: Bot interface layer

**Configuration Layer:**
- Purpose: Environment and deployment configuration
- Location: `.env`, `deploy/` directory
- Contains: Environment variables, systemd service config, deployment scripts
- Depends on: python-dotenv, bash scripts
- Used by: All other layers

## Data Flow

**Schedule Query Flow:**

1. User sends `/vessels` or selects vessel from menu
2. `show_vessels()` handler in `unifeeder.py` is triggered
3. Handler calls `get_vessel_schedules()` in `scrap.py`
4. `scrap.py` establishes session with Unifeeder main page
5. `scrap.py` POSTs to API endpoint with vessel key and date range
6. Response is parsed using regex patterns in `parse_schedule_data()`
7. Parsed data returned to handler
8. Handler formats message with MarkdownV2
9. Formatted message sent via Telegram Bot API

**Favorite Management Flow:**

1. User clicks "⭐ Add to Favorites" callback
2. `handle_favorite()` callback handler receives vessel key
3. Handler calls `add_favorite()` utility function
4. Favorite saved to `user_favorites.json` file
5. Confirmation sent to user

**Settings Flow:**

1. User clicks "⚙️ Settings" in menu
2. `handle_settings_menu()` displays current preferences
3. User selects date range option
4. `handle_settings_range_*()` saves preference to `user_preferences/user_{id}_prefs.json`
5. Confirmation shown to user

## State Management

**User States Dictionary:**
- Global variable: `user_states = {}`
- Stores temporary conversation state (waiting for input)
- Keys: chat_id → state object
- Values: `{ 'waiting_for': 'date_range|start_date|end_date', 'date_range': {...} }`

**User Preferences Dictionary:**
- In-memory cache: `user_preferences = {}`
- Persists to `user_preferences/user_{user_id}_prefs.json`
- Contains: default_range, time_offset
- Functions: `get_user_preferences()`, `save_user_preferences()`

**Favorites Storage:**
- File: `user_favorites.json`
- Structure: `{ "user_id": { "key": "vessel_key", "display_name": "..." } }`
- Functions: `load_favorites()`, `save_favorites()`, `get_user_favorite()`, `add_favorite()`, `remove_favorite()`

## Key Abstractions

**Bot Handler Pattern:**
- Purpose: Route Telegram events to appropriate functions
- Examples: `bot/unifeeder.py` (lines 741-756 for /start, 916-919 for /vessels)
- Pattern: Decorator-based (`@bot.message_handler`, `@bot.callback_query_handler`)

**HTTP Client Factory:**
- Purpose: Create configured httpx clients with session management
- Example: `create_client()` in `unifeeder.py` (lines 233-239)
- Pattern: Context manager pattern with shared headers

**Data Parser Functions:**
- Purpose: Extract structured data from malformed JSON responses
- Examples: `parse_vessel_data()`, `parse_schedule_data()` in `scrap.py`
- Pattern: Regex-based extraction with error handling

**Message Formatter:**
- Purpose: Format schedule data for Telegram display
- Examples: `create_port_info()`, `format_datetime()`, `calculate_stay_duration()`
- Pattern: String building with MarkdownV2 escaping

**Callback Router:**
- Purpose: Handle inline keyboard button presses
- Examples: `@bot.callback_query_handler(func=lambda call: call.data == "menu_vessels")`
- Pattern: Data-encoded routing (`callback_data="vessel_KEY_NAME"`)

## Entry Points

**Main Entry Point:**
- Location: `bot/unifeeder.py`
- Triggered by: `python bot/unifeeder.py`
- Responsibilities:
  - Load environment variables from `.env`
  - Initialize TeleBot instance
  - Setup menu commands via `setup_menu_commands()`
  - Start polling with `bot.polling()`

**CLI Testing Entry Point:**
- Location: `bot/scrap.py` → `main()` function
- Triggered by: `python bot/scrap.py`
- Responsibilities:
  - Test vessel fetching and parsing
  - Debug API responses
  - Example schedule retrieval

**Deployment Entry Points:**
- Location: `deploy/setup-vps.sh`, `deploy/deploy.sh`
- Triggered by: Manual execution on VPS
- Responsibilities:
  - Setup system user and directories
  - Install dependencies
  - Manage systemd service

## Error Handling

**Strategy:** Try-catch at handler level with user-friendly messages

**Patterns:**
- API errors: Log to console with rich print, show "Sorry, could not fetch..." to user
- Parsing errors: Return empty list or None, logged with debug info
- Session errors: Retry with fresh session cookie
- Message formatting errors: Fall back to plain text

**Example Pattern:**
```python
@bot.callback_query_handler(func=lambda call: call.data.startswith("vessel_"))
def handle_vessel(call):
    try:
        # ... logic ...
    except Exception as e:
        print(f"Error in handle_vessel: {e}")
        bot.edit_message_text(
            "Error fetching schedule. Please try again later.",
            chat_id=call.message.chat.id,
            message_id=call.message.message_id
        )
```

## Cross-Cutting Concerns

**Logging:**
- Approach: rich.print for colored console output
- Locations: Scraping functions, error handlers
- Format: `[red]Error message[/red]` or `print(f"Debug - {variable}")`

**Validation:**
- Approach: Inline validation with early returns
- Examples: Date parsing in `handle_start_date()`, regex validation in parsers

**Authentication:**
- Approach: Environment variable for Telegram token
- Session cookies from Unifeeder main page for API access
- No user authentication (public bot)

**Rate Limiting:**
- Approach: None explicit
- Implicit: HTTP client timeouts set to 30s

**Message Pagination:**
- Approach: Page-based splitting for long schedules
- Implementation: `handle_favorite_schedule_page()` with `PAGE_SIZE` constant
- Storage: State passed via callback_data (page numbers)

---

*Architecture analysis: 2026-02-12*
