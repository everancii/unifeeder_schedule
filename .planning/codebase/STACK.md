# Technology Stack

**Analysis Date:** 2026-02-12

## Languages

**Primary:**
- Python 3.11.9 - All bot logic, web scraping, and API interactions

**Secondary:**
- Bash - VPS deployment scripts (`deploy/setup-vps.sh`, `deploy/deploy.sh`)
- INI - systemd service configuration (`deploy/unifeeder.service`)

## Runtime

**Environment:**
- Python 3.8+ (development uses 3.11.9)
- Virtual environment at `.venv` (development) or `/opt/unifeeder_bot/.venv` (production)

**Package Manager:**
- pip (Python)
- Lockfile: Not present (consider adding `requirements.lock` or `pip freeze` output)

## Frameworks

**Core:**
- **pyTelegramBotAPI 4.12.0** - Telegram bot framework, handles webhook polling, message handlers, inline keyboards
- **httpx** - Modern async HTTP client for API calls to Unifeeder
- **requests 2.31.0** - HTTP client (legacy, some usage in codebase)

**Testing:**
- Not explicitly configured (pytest mentioned in README but no test files found)

**Build/Dev:**
- systemd - Service management on Ubuntu VPS
- Git - Version control

## Key Dependencies

**Critical:**
- `pyTelegramBotAPI==4.12.0` - Core bot functionality, message handling
- `httpx` - HTTP client for Unifeeder API calls (installed separately)
- `selectolax` - Fast HTML parsing for scraping (installed separately)

**Infrastructure:**
- `python-dotenv==1.0.0` - Environment variable management from `.env` file
- `rich` - Terminal output formatting, styled logging (installed separately)
- `beautifulsoup4==4.12.2` - HTML parsing (backup for selectolax)
- `lxml==5.3.0` - XML/HTML parser backend
- `selenium==4.16.0` - Browser automation (alternative scraping method)
- `webdriver-manager==4.0.1` - ChromeDriver management for Selenium

**Standard Library:**
- `datetime`, `timedelta` - Date manipulation for schedule ranges
- `json` - Data serialization for favorites and preferences
- `re` - Regex parsing of malformed API responses
- `pathlib` - File path handling
- `traceback` - Error logging

## Configuration

**Environment:**
- Managed via `.env` file using `python-dotenv`
- Required variable: `TELEGRAM_TOKEN` (or `TELEGRAM_BOT_TOKEN` - both used)
- File: `.env` at project root

**Build:**
- No build step - interpreted Python
- Deployment: systemd service via `deploy/unifeeder.service`

**User Data Storage:**
- `user_favorites.json` - User favorite vessels
- `user_preferences/user_{user_id}_prefs.json` - Per-user settings (date ranges, time offsets)

## Platform Requirements

**Development:**
- Python 3.8+
- pip
- Virtual environment support
- Git

**Production:**
- Ubuntu VPS (documented target)
- systemd for service management
- Python 3.8+
- Dedicated user: `unifeeder`
- Working directory: `/opt/unifeeder_bot`

**Notable:**
- No containerization (Docker mentioned as future enhancement)
- No CI/CD pipeline configured
- No database (uses JSON files)

---

*Stack analysis: 2026-02-12*
