# Coding Conventions

**Analysis Date:** 2026-02-12

## Naming Patterns

**Files:**
- Python modules use snake_case: `bot/unifeeder.py`, `bot/scrap.py`
- No test files present (quality gap)

**Functions:**
- snake_case for all functions: `get_vessel_schedules()`, `parse_vessel_data()`, `escape_markdown_v2()`
- Verb-first naming for actions: `create_client()`, `handle_vessel()`, `calculate_stay_duration()`
- Handler functions prefixed with `handle_`: `handle_settings_menu()`, `handle_range_callback()`

**Variables:**
- snake_case for local variables: `port_calls`, `schedule_data`, `vessel_key`
- Dictionary keys use snake_case: `'port_code'`, `'display_name'`, `'time_offset'`

**Constants:**
- UPPER_SNAKE_CASE for module-level constants: `HEADERS`, `FAVORITES_FILE`, `DEFAULT_TIME_OFFSET`, `PREFERENCES_DIR`

**Classes:**
- Not detected (procedural/functional codebase)

## Code Style

**Formatting:**
- No formal formatter configured (no Black, autopep8, or Ruff detected)
- Line length appears to follow ~100 character soft limit
- Consistent 4-space indentation

**Linting:**
- No linting configuration detected (no .pylintrc, setup.cfg, or pyproject.toml)
- README mentions PEP 8 adherence but no enforcement mechanism

**Import Organization:**
- Standard library imports first: `import os`, `from datetime import datetime`
- Third-party imports second: `import telebot`, `import httpx`, `from rich import print`
- Local imports last: `from scrap import get_vessel_schedules`

**Import Pattern Example (from `bot/unifeeder.py`):**
```python
import telebot
from telebot import types
import httpx
from scrap import get_vessel_schedules, parse_vessel_data, get_current_date
from rich import print
import os
from dotenv import load_dotenv
```

## Error Handling

**Patterns:**
- Try-except blocks wrap external API calls and file I/O
- Exception handling includes logging via `print()` with rich formatting
- Graceful degradation: returns empty lists or None on failure rather than crashing

**Pattern Example (from `bot/scrap.py`):**
```python
try:
    data = json.loads(raw_data)
    data_str = data.get('d', raw_data)
except:
    data_str = raw_data
```

**Error Reporting:**
- Uses rich console output for errors: `print(f"[red]Error parsing schedule data: {str(e)}[/red]")`
- Traceback included for debugging: `traceback.format_exc()`

## Logging

**Framework:** Rich console library (not formal logging)

**Patterns:**
- Debug logging scattered throughout: `print(f"DEBUG: Attempting to load preferences...")`
- Color-coded output for status: `[green]`, `[red]`, `[bold]`
- No structured logging or log levels

**When to Log:**
- API request/response debugging
- User preference save/load operations
- Error conditions with full tracebacks

## Comments

**When to Comment:**
- Inline comments explain complex regex patterns
- Section headers mark functional groups: `# Add after other constants`
- Docstrings for function documentation (see below)

**Docstrings:**
- Google-style docstrings observed:
```python
def get_user_preferences(user_id):
    """Get user preferences from file"""
    ...
```

- Functions generally have brief one-line descriptions
- No type hints in docstrings

## Function Design

**Size:**
- Large functions are common (100+ lines in callback handlers)
- `check_favorite_schedule()` spans ~120 lines
- Recommend refactoring large handlers into smaller helper functions

**Parameters:**
- Positional parameters preferred
- Optional parameters with defaults: `date_range=None`, `user_id=None`
- Context objects passed explicitly (client, user_id)

**Return Values:**
- Functions return None on failure
- Success returns data structures (dicts, lists)
- Boolean returns for existence checks: `remove_favorite()` returns True/False

## Module Design

**Exports:**
- No explicit `__all__` defined
- Functions imported explicitly where needed

**Barrel Files:**
- Not used (direct imports between modules)

## Type Hints

**Status:** Not detected
- No type annotations on functions
- No mypy configuration
- Variables inferred from usage

**Recommendation:** Add type hints for improved maintainability:
```python
def get_vessel_schedules(
    client: httpx.Client,
    vessel_key: str,
    date_range: Optional[Dict[str, str]] = None
) -> Optional[List[Dict]]:
```

## Security Conventions

**Sensitive Data:**
- API tokens stored in `.env` (correctly gitignored)
- User preferences stored in JSON files per user
- No encryption of stored user data

**Input Validation:**
- Date parsing with try-except: `datetime.strptime(message.text, '%d/%m/%Y')`
- Callback data parsing assumes well-formed data

---

*Convention analysis: 2026-02-12*
