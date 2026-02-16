---
phase: 08
plan: 01
subsystem: UI
tags: [slint, favorites, tauri, timeline, native-ui]
---

# Phase 8 Plan 1: Improve Timeline UI Summary

## Goal
Make timeline view more polished with port details and expandable terminal information. Simplify UI to only Timeline view and Favorites.

## One-Liner
Improved timeline UI with expandable terminal details and favorites selector dropdown for quick vessel access

---

## Dependency Graph

| Direction | Details |
|-----------|---------|
| **requires** | Phase 7 (Pure Slint) - existing UI structure, callbacks |
| **provides** | Enhanced TimelineItem component with expand/collapse, favorites selector |
| **affects** | Future UI improvements - can build on expanded terminals pattern |

---

## Tech Stack

### Added
- None (all features use existing Slint/Tauri stack)

### Patterns Established
- Expandable/collapsible UI sections using toggle buttons
- Property-based array length tracking for model iteration

---

## Key Files

### Created
- None

### Modified
| File | Changes |
|------|---------|
| `src-tauri/src/ui/app.slint` | Added expandable terminal details, favorites dropdown, toggle button for expand/collapse |
| `src-tauri/src/lib.rs` | Added `remove_favorite` callback to Rust backend |

---

## Decisions Made

| Decision | Rationale |
|----------|-----------|
| Use toggle button for expand/collapse | Slint Rectangle doesn't support cursor/clicked - using Button is more compatible |
| Add separate `schedule-count` property | Slint arrays don't support `.length` in property expressions - need explicit counter |
| Favorites dropdown in separate section | Makes favorites easily accessible without loading all vessels |

---

## Implementation Details

### TimelineItem Enhancements
- Added `expanded` property for toggle state
- Added `toggle-expand()` callback for button click
- Terminal details shown in indented section when expanded
- Each terminal displays: name, code, arrival, departure

### Favorites Section
- ComboBox dropdown for selecting favorite vessel
- "Load Favorites" button to fetch favorites from database
- "Remove" button to delete selected favorite
- "Load Schedule" button to quickly view selected favorite's schedule

### Bug Fixes
- Fixed `property <PortCall>` to `property <[PortCall]>` for array type
- Fixed `current-schedule.length` references to use `schedule-count` property

---

## Metrics

| Metric | Value |
|--------|-------|
| **Duration** | ~5 minutes |
| **Completed** | 2026-02-16 |
| **Tasks** | 1/1 |
| **Commits** | 1 |

---

## Deviations from Plan

### Auto-Fixed Issues

**1. [Rule 3 - Blocking] Slint property type mismatch**
- **Found during:** Build compilation
- **Issue:** `property <PortCall> current-schedule: []` used wrong type for array
- **Fix:** Changed to `property <[PortCall]> current-schedule: []`
- **Files modified:** `src-tauri/src/ui/app.slint`
- **Commit:** 6f8a66a

**2. [Rule 3 - Blocking] Slint doesn't support .length on arrays in expressions**
- **Found during:** Build compilation
- **Issue:** `current-schedule.length` used in property expressions
- **Fix:** Added `schedule-count` property to track array length
- **Files modified:** `src-tauri/src/ui/app.slint`
- **Commit:** 6f8a66a

**3. [Rule 1 - Bug] Rectangle doesn't support cursor/clicked in Slint**
- **Found during:** Build compilation
- **Issue:** Tried to use `cursor: pointer` and `clicked` on Rectangle
- **Fix:** Replaced with Button component for expand/collapse toggle
- **Files modified:** `src-tauri/src/ui/app.slint`
- **Commit:** 6f8a66a

---

## Authentication Gates

None - no authentication required for this plan.

---

## Next Steps

1. Test the expandable timeline in the running application
2. Verify favorites can be loaded and selected from dropdown
3. Test removing a favorite vessel
4. Consider adding animation for expand/collapse (if supported in Slint)
