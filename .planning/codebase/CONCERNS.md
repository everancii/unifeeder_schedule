# Codebase Concerns

**Analysis Date:** 2026-02-12

## Tech Debt

**Monolithic Architecture:**
- Issue: `bot/unifeeder.py` is 1,667 lines with no module separation
- Impact: Difficult to maintain, test, and extend; high risk of merge conflicts
- Fix approach: Split into modules (handlers/, services/, models/, utils/)

**Code Duplication - Deduplication Logic:**
- Issue: Duplicate removal logic appears 4+ times (lines 695-713, 986-1001, 1104-1119, 1262-1280)
```python
# Same pattern in handle_schedule, check_favorite_schedule, handle_favorite_schedule_page
def deduplicate_schedules(schedules):
    seen = set()
    unique = []
    for schedule in schedules:
        terminals_key = tuple(
            (t['code'], t['arrival'], t['departure'])
            for t in sorted(schedule['terminals'], key=lambda x: x['code'])
        )
        schedule_key = (schedule['port_code'], schedule['arrival'], 
                       schedule['departure'], terminals_key)
        if schedule_key not in seen:
            seen.add(schedule_key)
            unique.append(schedule)
    return unique
```
- Fix approach: Extract to shared utility function

**Global State Management:**
- Issue: Using in-memory dictionaries (`user_states`, `user_preferences`) for state
- Files: `bot/unifeeder.py` lines 33-36
- Impact: State lost on restart; not thread-safe; memory leaks with many users
- Fix approach: Use Redis or database for state persistence

**Hardcoded Values:**
- Issue: Fixed date in `bot/scrap.py` line 13: `datetime(2025, 2, 9, 13, 23, 8)`
- Impact: Stale data; caching issues; tests may fail
- Fix approach: Use `datetime.now()` consistently

**DEBUG Print Statements in Production:**
- Issue: 17 DEBUG print statements scattered throughout `bot/unifeeder.py` (lines 411-556, 1649)
- Impact: Log pollution; potential info leakage; no log levels
- Fix approach: Replace with proper logging framework (logging module)

## Known Bugs

**Incorrect Keyboard in handle_settings_range:**
- Issue: Lines 509-522 create keyboard with only 3 Days and 7 Days buttons, but 2 Days was added
- Code: Keyboard doesn't match selected_days == '2' case
- Trigger: User selects 2-day range in settings
- Impact: UI inconsistency; broken button layout

**Unused Import - parse_vessel_data in add_favorite_command:**
- Issue: Line 1552 calls `parse_vessel_data(client)` but function signature doesn't match import
- Import: `from scrap import get_vessel_schedules, parse_vessel_data, get_current_date`
- `parse_vessel_data` expects `raw_data` dict, not `client` - will crash
- Trigger: `/addfav <vessel_code>` command
- Impact: Command fails with TypeError

**Missing httpx Import:**
- Issue: `scrap.py` uses `httpx` but it's not in `requirements.txt`
- Fix: Add `httpx>=0.27.0` to requirements

**Incomplete requirements.txt:**
- Issue: `selectolax`, `rich`, `httpx` missing from requirements.txt but used in code
- README mentions installing them separately (line 35)
- Impact: Deployment failures on fresh installs

## Security Considerations

**Exposed Telegram Token:**
- Risk: Telegram bot token committed in `.env` file
- Files: `.env` (lines 1-2)
- Current mitigation: None - token is in git history
- Recommendations: 
  - Rotate token immediately via @BotFather
  - Add `.env` to `.gitignore` (already present but file committed)
  - Use environment-specific config loading

**No Input Validation:**
- Risk: User input directly parsed without sanitization
- Files: `bot/unifeeder.py` lines 828-837 (date parsing), 1540 (vessel_code)
- Attack vector: Command injection via date strings or vessel codes
- Current mitigation: try/except blocks catch ValueError only
- Recommendations: Add regex validation for dates (`^\d{2}/\d{2}/\d{4}$`)

**No Rate Limiting:**
- Risk: Bot vulnerable to spam/flood attacks
- Files: All message handlers in `bot/unifeeder.py`
- Impact: API quota exhaustion; bot unresponsive
- Recommendations: Implement per-user rate limiting (e.g., 10 commands/minute)

**Plain Text User Data Storage:**
- Risk: User favorites and preferences stored in unencrypted JSON
- Files: `user_favorites.json`, `user_preferences/*.json`
- Data exposed: User IDs, preferences, favorite vessels
- Recommendations: Use database with proper access controls

**Sensitive Data in Logs:**
- Risk: DEBUG prints may expose user data in logs
- Files: Lines 411-434 print user IDs and preferences
- Recommendations: Sanitize logs; don't print user-identifiable info

## Performance Bottlenecks

**Synchronous HTTP Blocking:**
- Problem: All HTTP requests are synchronous, blocking the bot
- Files: `bot/scrap.py` lines 106, 162, 247; `bot/unifeeder.py` lines 869, 962
- Cause: Using `httpx.Client` without async/await pattern
- Improvement path: Convert to async bot handlers with `python-telegram-bot` async or `aiogram`

**No Caching:**
- Problem: Vessel list fetched on every `/vessels` command
- Files: `bot/unifeeder.py` `show_vessels()` function
- Cause: No cache layer
- Impact: Slow response; unnecessary API load
- Improvement path: Add TTL cache (e.g., 5 minutes) for vessel list

**Repeated Deduplication:**
- Problem: Same deduplication runs on every page navigation
- Files: `handle_favorite_schedule_page` (lines 1100-1122)
- Improvement path: Cache deduplicated results per request

## Fragile Areas

**Regex-Based HTML/JSON Parsing:**
- Files: `bot/scrap.py` lines 27, 60, 71
- Pattern: Using regex to parse semi-structured data
- Why fragile: External site changes break parsing silently
- Safe modification: Add validation that expected fields exist; fallback error messages
- Test coverage: No tests for parsing logic

**External API Dependency:**
- Files: `bot/scrap.py` lines 115, 234
- Endpoint: `https://schedule.unifeeder.com/Softship.Schedule/`
- Risk: Site changes, rate limiting, downtime break bot
- Safe modification: Add health checks; graceful degradation
- Test coverage: No integration tests

**State Machine Complexity:**
- Files: `bot/unifeeder.py` lines 770-862 (date range state handling)
- Why fragile: Multiple state transitions; edge cases in date validation
- Safe modification: Add comprehensive state validation; unit tests

**Error Handling Inconsistency:**
- Pattern mix: Some handlers catch generic `Exception`, others catch specific
- Files: Lines 67, 487, 544, 555 vs lines 836, 1344
- Why fragile: Inconsistent error recovery; some errors silently swallowed

## Scaling Limits

**File-Based Storage:**
- Current capacity: JSON files in filesystem
- Limit: Concurrent writes cause corruption; slow with many users
- Scaling path: Migrate to PostgreSQL or SQLite with proper locking

**Single Process Architecture:**
- Current: One bot process handles all users
- Limit: Python GIL limits true parallelism
- Scaling path: Use webhooks with load balancer; multiple bot instances

**Memory Usage:**
- Current: User states stored in memory (`user_states` dict)
- Limit: Unbounded growth as user base increases
- Scaling path: External state store (Redis)

## Dependencies at Risk

**pyTelegramBotAPI (telebot) 4.12.0:**
- Risk: Version from 2023; may have unpatched security issues
- Impact: Bot framework vulnerabilities
- Migration plan: Upgrade to latest (4.26+) or migrate to `python-telegram-bot` v20+

**Deprecated beautifulsoup4 + lxml:**
- Risk: Listed in requirements but not actively used (selectolax preferred)
- Impact: Unnecessary dependency bloat
- Migration plan: Remove from requirements.txt if truly unused

**selenium + webdriver-manager:**
- Risk: Listed but unused (4.16.0 from 2023)
- Impact: Security surface area; installation time
- Migration plan: Verify usage; remove if unused

## Missing Critical Features

**Database Layer:**
- Problem: Using JSON files for persistence
- Blocks: User analytics; data integrity; concurrent access
- Priority: High

**Test Suite:**
- Problem: No tests directory; no test files
- Blocks: Safe refactoring; CI/CD confidence
- Priority: High

**Health Check Endpoint:**
- Problem: No way to verify bot is functioning programmatically
- Blocks: Monitoring; automated recovery
- Priority: Medium

**Configuration Management:**
- Problem: Hardcoded URLs, magic numbers throughout
- Blocks: Environment-specific deployments
- Priority: Medium

## Test Coverage Gaps

**Parsing Logic:**
- What's not tested: `parse_vessel_data`, `parse_schedule_data` in `bot/scrap.py`
- Files: `bot/scrap.py` lines 17-98
- Risk: External site changes break bot silently
- Priority: High

**Date Formatting:**
- What's not tested: `format_datetime`, `calculate_stay_duration`
- Files: `bot/unifeeder.py` lines 249-324
- Risk: Incorrect time calculations; display errors
- Priority: Medium

**State Transitions:**
- What's not tested: User state machine for date input
- Files: `bot/unifeeder.py` lines 777-862
- Risk: Users get stuck in invalid states
- Priority: Medium

**Error Scenarios:**
- What's not tested: API failures, network timeouts, malformed responses
- Files: All API call locations
- Risk: Bot crashes or hangs on external errors
- Priority: High

---

*Concerns audit: 2026-02-12*
