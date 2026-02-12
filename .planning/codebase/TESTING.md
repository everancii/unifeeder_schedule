# Testing Patterns

**Analysis Date:** 2026-02-12

## Test Framework

**Status:** NOT CONFIGURED

No testing framework is currently set up in this codebase.

**Missing Components:**
- No `pytest.ini`, `pyproject.toml`, or `setup.cfg` with test configuration
- No `tests/` directory
- No test files (no `*_test.py` or `test_*.py` files)
- No test runner in `requirements.txt`

**README Claims vs Reality:**
- README.md mentions: `pytest tests/` under "Running Tests"
- Actual state: No tests directory exists, pytest not in requirements

## Recommended Test Framework

**Primary Recommendation: pytest**

Install and configure:
```bash
pip install pytest pytest-asyncio pytest-mock httpx
```

**Configuration (`pytest.ini`):**
```ini
[pytest]
testpaths = tests
python_files = test_*.py
python_classes = Test*
python_functions = test_*
addopts = -v --tb=short
```

## Test File Organization

**Recommended Structure:**
```
unifeeder_schedule/
├── tests/
│   ├── __init__.py
│   ├── conftest.py          # Shared fixtures
│   ├── test_scrap.py        # Tests for scrap.py
│   ├── test_unifeeder.py    # Tests for unifeeder.py
│   └── fixtures/
│       ├── vessel_data.json
│       └── schedule_data.json
```

**Naming Convention:**
- Test files: `test_<module>.py`
- Test functions: `test_<function_name>_<scenario>()`
- Example: `test_parse_vessel_data_valid_input()`, `test_get_vessel_schedules_api_error()`

## Test Structure

**Recommended Pattern:**
```python
import pytest
from bot.scrap import parse_vessel_data, get_vessel_schedules

class TestParseVesselData:
    """Test suite for vessel data parsing"""
    
    def test_parse_valid_vessel_data(self, sample_vessel_response):
        """Should correctly parse valid vessel API response"""
        result = parse_vessel_data(sample_vessel_response)
        
        assert len(result) > 0
        assert result[0]['key'] == 'AKACIA'
        assert 'display_name' in result[0]
    
    def test_parse_empty_response(self):
        """Should return empty list for empty response"""
        result = parse_vessel_data({'d': ''})
        assert result == []
    
    def test_parse_malformed_json(self):
        """Should handle malformed JSON gracefully"""
        result = parse_vessel_data({'d': 'invalid{json'})
        assert result == []
```

## Mocking Strategy

**External Dependencies to Mock:**
- `httpx.Client` - HTTP requests to Unifeeder API
- `telebot.TeleBot` - Telegram bot interactions
- File system operations (JSON file I/O)
- `datetime.now()` for deterministic date testing

**Mocking Pattern (pytest-mock):**
```python
def test_get_vessel_schedules_success(mocker):
    """Test successful schedule fetch"""
    # Mock httpx client
    mock_client = mocker.Mock()
    mock_client.get.return_value.status_code = 200
    mock_client.post.return_value.status_code = 200
    mock_client.post.return_value.json.return_value = {
        'd': '{"PortCode": "TEST", ...}'
    }
    
    result = get_vessel_schedules(mock_client, 'AKACIA', None)
    
    assert result is not None
    mock_client.post.assert_called_once()
```

## Fixtures and Factories

**Recommended Fixtures (`tests/conftest.py`):**
```python
import pytest
import json
from pathlib import Path

@pytest.fixture
def sample_vessel_response():
    """Sample API response for vessel list"""
    return {
        'd': '({"Key": "AKACIA", "Value": ["AKACIA", "AKACIA Vessel"]})'
    }

@pytest.fixture
def sample_schedule_response():
    """Sample API response for schedule data"""
    return {
        'd': '{"PortCode": "CMB", "PortName": "Colombo", ...}'
    }

@pytest.fixture
def mock_httpx_client(mocker):
    """Mock httpx client with default success responses"""
    client = mocker.Mock()
    client.get.return_value.status_code = 200
    client.get.return_value.cookies = {}
    client.post.return_value.status_code = 200
    return client

@pytest.fixture
def temp_preferences_dir(tmp_path, monkeypatch):
    """Temporary directory for user preferences"""
    monkeypatch.setattr('bot.unifeeder.PREFERENCES_DIR', str(tmp_path))
    return tmp_path
```

## Critical Test Coverage Areas

**High Priority:**

1. **scrap.py functions:**
   - `parse_vessel_data()` - Complex regex parsing
   - `parse_schedule_data()` - Port/terminal extraction
   - `get_vessel_schedules()` - API integration

2. **unifeeder.py utilities:**
   - `escape_markdown_v2()` - Markdown escaping
   - `format_datetime()` - Date formatting with offsets
   - `calculate_stay_duration()` - Duration calculation
   - `create_port_info()` - Message formatting

3. **State management:**
   - `get_user_preferences()` / `save_user_preferences()`
   - `load_favorites()` / `save_favorites()`
   - User state transitions

**Test Data Files:**
Store sample API responses in `tests/fixtures/`:
- `vessel_list_response.json`
- `schedule_response.json`
- `empty_response.json`
- `malformed_response.json`

## Integration Testing

**Scope:** Test full bot flow with mocked Telegram API

**Pattern:**
```python
@pytest.mark.integration
def test_vessel_search_flow(mock_telebot, mock_httpx_client):
    """Test complete vessel search user flow"""
    # Setup mock responses
    # Simulate user commands
    # Verify bot responses
```

## Coverage Requirements

**Target Coverage:** 70% minimum, 80% recommended

**Command:**
```bash
pytest --cov=bot --cov-report=html --cov-report=term-missing
```

**Exclusions:**
- `if __name__ == "__main__":` blocks
- Debug print statements
- Telegram bot polling loop

## Test Commands

**Run all tests:**
```bash
pytest
```

**Run with coverage:**
```bash
pytest --cov=bot --cov-report=html
```

**Run specific test file:**
```bash
pytest tests/test_scrap.py -v
```

**Run specific test:**
```bash
pytest tests/test_scrap.py::TestParseVesselData::test_parse_valid_vessel_data -v
```

**Watch mode (pytest-watch):**
```bash
ptw  # Requires: pip install pytest-watch
```

## Testing Checklist

Before adding new features, ensure:
- [ ] Unit tests for new functions
- [ ] Tests for error conditions (API failures, malformed data)
- [ ] Tests for edge cases (empty inputs, boundary dates)
- [ ] Integration tests for user flows
- [ ] All tests pass: `pytest`
- [ ] Coverage maintained: `pytest --cov=bot`

## Current Testing Gaps

**Critical Untested Areas:**

1. **API Response Parsing** - No tests for regex patterns in `parse_vessel_data()` and `parse_schedule_data()`
2. **Date Calculations** - `calculate_stay_duration()` has complex logic with multiple date formats
3. **User Preference Persistence** - File I/O operations untested
4. **Telegram Callback Handlers** - Complex state management untested
5. **Error Recovery** - No tests for network failures, API errors

**Risk:** Changes to parsing logic could break the bot without detection.

---

*Testing analysis: 2026-02-12*
