# Change: Enhance Schedule UI with 2-Day Option and Dynamic Separators

## Why
Users requested two improvements to the schedule display experience:
1. **2-Day schedule option** — For quick checks of nearby ports (between 1-day and 3-day options)
2. **Dynamic separator widths** — Fix message formatting where fixed-width separators (35 chars) extend beyond text, breaking visual alignment

These improvements enhance readability and provide more granular scheduling options.

## What Changes
- **Add 2-day schedule option** to user preferences (3 days, **2 days**, 7 days)
- **Implement dynamic separator widths** — Calculate separator length based on actual text width
- **Update settings menu** to include 2-day option with visual indicator
- **Fix port info formatting** — Apply dynamic separators to terminal details boxes

## Impact
- **Affected specs:** New `schedule-options` capability
- **Affected code:** 
  - `bot/unifeeder.py` — Settings handlers, separator logic, port display functions
  - No changes to API or scraping logic
- **Breaking changes:** None (backward compatible)
- **User impact:** Better visual formatting, more scheduling flexibility

## Scope
- **In scope:** 2-day option, dynamic separator calculation, UI fixes
- **Out of scope:** Major UI redesign, pagination changes, new features
- **Backward compatible:** Existing users unaffected; new option is additive
