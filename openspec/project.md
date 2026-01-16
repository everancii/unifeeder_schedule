# Project Context

## Purpose
Telegram bot for tracking Unifeeder vessel schedules. Allows users to:
- Search for vessel schedules by name or code
- Set favorite vessels for quick access
- View arrival/departure times at various ports and terminals
- Configure custom date ranges for schedule lookups
- Get notifications about vessel movements

## Tech Stack
- **Language**: Python 3.x
- **Bot Framework**: pyTelegramBotAPI (4.12.0)
- **Web Scraping**: 
  - beautifulsoup4 (4.12.2)
  - selectolax parser (for HTML parsing)
  - selenium (4.16.0) with webdriver-manager (4.0.1)
- **HTTP Client**: httpx, requests (2.31.0)
- **Environment Management**: python-dotenv (1.0.0)
- **Data Parsing**: lxml (5.3.0)
- **Terminal Output**: rich (for colored console output)

## Project Conventions

### Code Style
- **File organization**: Bot logic in `bot/` directory
  - `unifeeder.py`: Main bot handlers and Telegram interaction
  - `scrap.py`: Web scraping and data parsing functions
- **Naming conventions**:
  - Snake_case for functions and variables
  - UPPER_CASE for constants (e.g., `TELEGRAM_TOKEN`, `HEADERS`, `DEFAULT_TIME_OFFSET`)
  - User-facing data stored in JSON files (`user_favorites.json`, `user_preferences/`)
- **State management**: In-memory dictionaries (`user_states`, `user_preferences`)
- **Data persistence**: JSON files for favorites and preferences
- **Function organization**: Helper functions defined before bot handlers

### Architecture Patterns
- **Handler-based architecture**: Command handlers (`@bot.message_handler`, `@bot.callback_query_handler`)
- **Separation of concerns**: 
  - Bot interaction logic in `unifeeder.py`
  - Data fetching/parsing in `scrap.py`
- **State machine pattern**: `user_states` dictionary tracks conversation state
- **Menu-driven UI**: Inline keyboards for user interaction
- **Data flow**:
  1. User input → Telegram handler
  2. Handler → Scraper function
  3. Scraper → External API (Unifeeder schedule website)
  4. Parse response → Format for display
  5. Send formatted message back to user

### Testing Strategy
[Not yet defined - consider adding pytest for unit tests of parsing functions and integration tests for bot handlers]

### Git Workflow
[To be defined - consider conventional commits and feature branch workflow]

### Deployment & Operations
- **VPS Setup**: Ubuntu 20.04+ with systemd service management
- **Application root**: `/opt/unifeeder_bot/` on production VPS
- **Python environment**: Isolated virtualenv at `/opt/unifeeder_bot/.venv`
- **Service user**: `unifeeder` (non-root systemd service)
- **Secrets management**: `.env` file with `TELEGRAM_TOKEN` (not committed to git)
- **Data persistence**: JSON files stored in application root
- **Deployment process**: Manual git pull → run `deploy/deploy.sh` → systemd restart
- **Logs**: Available via `journalctl -u unifeeder`
- **Backups**: JSON files in `user_favorites.json` and `user_preferences/` directory

## Domain Context

### Unifeeder Vessel Scheduling
- **Unifeeder**: Shipping company with online schedule system (schedule.unifeeder.com)
- **Vessels**: Ships identified by unique codes and display names
- **Port Calls**: Each vessel stops at multiple ports with:
  - Port code and name
  - Arrival date/time
  - Sailing (departure) date/time
  - Terminal information (optional)
  - Call type (load/discharge)
- **Date ranges**: Schedules can be queried for past or future dates using offset from current date

### API Details
- **Main endpoint**: `https://schedule.unifeeder.com/Softship.Schedule/WebServices/VoyageInfoService.asmx/GetVoyagesByVesselAndDepartureDateSpan`
- **Authentication**: ASP.NET session cookies from main page
- **Data format**: JSON responses with escaped strings containing vessel/schedule data
- **Date format**: API uses `dd-MMM-yyyy` format (e.g., "09-Feb-2025")

## Important Constraints
- **External API dependency**: Bot relies on Unifeeder's public schedule website remaining accessible
- **Session management**: Requires establishing session with main page before API calls
- **Rate limiting**: Should be mindful of request frequency to avoid blocking
- **Date parsing**: Complex regex patterns needed to extract data from malformed JSON responses
- **Telegram limits**: Message length limits require pagination for long schedules
- **Environment variables**: `TELEGRAM_TOKEN` must be set in `.env` file

## External Dependencies
- **Unifeeder Schedule API**: `https://schedule.unifeeder.com` - primary data source
- **Telegram Bot API**: For bot messaging and interaction
- **Webdriver**: ChromeDriver for Selenium-based scraping (if needed for dynamic content)
