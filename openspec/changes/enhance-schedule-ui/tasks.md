# Implementation Tasks: Enhance Schedule UI

## Phase 1: Core Changes
- [x] 1.1 Create `calculate_separator_width()` function in unifeeder.py
- [x] 1.2 Update `create_port_info()` to use dynamic separators
- [x] 1.3 Update terminal detail formatting with dynamic widths
- [x] 1.4 Add 2-day option to `DEFAULT_TIME_OFFSET` initialization

## Phase 2: Settings & Preferences
- [x] 2.1 Add "2 Days" button to settings menu handler
- [x] 2.2 Update `handle_settings_range_*` callbacks to handle `range_2`
- [x] 2.3 Store 2-day preference in user preferences file
- [x] 2.4 Add 2-day option to quick-range callbacks

## Phase 3: Testing & Validation
- [x] 3.1 Test separator width with short names (≤10 chars)
- [x] 3.2 Test separator width with long names (>30 chars)
- [x] 3.3 Test 2-day option in settings menu
- [x] 3.4 Test 2-day schedules load correctly
- [x] 3.5 Verify message length still within Telegram limits

## Phase 4: Deployment
- [x] 4.1 Validate code style and formatting
- [x] 4.2 Update spec deltas in openspec/
- [x] 4.3 Commit with descriptive message
- [x] 4.4 Push to GitHub

## Validation Criteria
- ✅ Separators align with text (no overflow)
- ✅ 2-day option appears in settings and works
- ✅ Existing 3-day and 7-day options still work
- ✅ No breaking changes to API or data structures
- ✅ All messages stay within Telegram 4096 char limit
