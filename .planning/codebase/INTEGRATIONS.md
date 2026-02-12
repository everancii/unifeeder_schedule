# External Integrations

**Analysis Date:** 2026-02-12

## APIs & External Services

**Telegram Bot API:**
- Purpose: User interaction layer, message handling, inline keyboards
- SDK: `pyTelegramBotAPI` (`telebot` module)
- Auth: `TELEGRAM_TOKEN` from `.env`
- Implementation: `bot/unifeeder.py` lines 1-2, 19
- Endpoints used: Polling-based message handling, callback queries

**Unifeeder Schedule API:**
- Purpose: Fetch vessel schedules, port calls, terminal details
- Base URL: `https://schedule.unifeeder.com/Softship.Schedule/`
- Endpoints:
  - `WebServices/GetVoyagesList.asmx/GetVesselsByVesselCompletionList` - List all vessels
  - `WebServices/VoyageInfoService.asmx/GetVoyagesByVesselAndDepartureDateSpan` - Get vessel schedules
  - `default.aspx` - Session initialization (required for cookies)
- Auth: Session cookies from initial page visit (no API key)
- Implementation: `bot/scrap.py` lines 101-204, `bot/unifeeder.py` lines 866-914
- Data format: Malformed JSON requiring regex parsing

## Data Storage

**Databases:**
- Not applicable - No SQL/NoSQL database

**File Storage:**
- Local filesystem only
- JSON files for persistence:
  - `user_favorites.json` - Maps user_id to favorite vessel key/name
  - `user_preferences/user_{user_id}_prefs.json` - Per-user settings

**Caching:**
- None - All data fetched fresh from Unifeeder API on each request

## Authentication & Identity

**Auth Provider:**
- Telegram Bot API - Token-based authentication
- No user authentication required (public bot)
- User identification via Telegram `chat.id`

**Session Management:**
- Unifeeder website sessions via cookies
- Session established by visiting `default.aspx` before API calls
- Implementation: `bot/scrap.py` lines 104-114

## Monitoring & Observability

**Error Tracking:**
- None - Uses `print()` statements with `rich` formatting for errors
- Tracebacks logged to console: `bot/unifeeder.py` line 12, 556

**Logs:**
- systemd journal (production)
- Console output (development)
- Rich-formatted colored output for visibility

## CI/CD & Deployment

**Hosting:**
- Ubuntu VPS (manual deployment)
- Service managed by systemd

**CI Pipeline:**
- None - Manual deployment via scripts

**Deployment Scripts:**
- `deploy/setup-vps.sh` - Initial VPS setup, creates user, installs service
- `deploy/deploy.sh` - Post-git-pull deployment, restarts service
- `deploy/unifeeder.service` - systemd service definition

## Environment Configuration

**Required env vars:**
- `TELEGRAM_TOKEN` - Telegram Bot API token (from @BotFather)
- `TELEGRAM_BOT_TOKEN` - Alternative name (both supported in code)

**Secrets location:**
- `.env` file (development)
- `/opt/unifeeder_bot/.env` (production)
- File permissions: 600 (production setup script sets this)

**Other Configuration:**
- User preferences stored in JSON files (not env vars)
- Date ranges, time offsets configurable per-user via bot UI

## Webhooks & Callbacks

**Incoming:**
- Telegram webhook/polling for bot messages
- Inline keyboard callbacks handled via `telebot` callback handlers
- Implementation: `bot/unifeeder.py` various `@bot.callback_query_handler` decorators

**Outgoing:**
- HTTP POST to Unifeeder endpoints with JSON payloads
- No outgoing webhooks to external services

## Integration Risks

**Unifeeder API:**
- No official API documentation - reverse engineered
- Response format is malformed JSON requiring regex parsing
- Session-based authentication may break if website changes
- Rate limiting unknown

**Telegram API:**
- Standard Bot API - stable
- Polling mode used (not webhooks) - suitable for low-traffic bot

---

*Integration audit: 2026-02-12*
