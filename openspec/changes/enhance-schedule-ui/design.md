# Design: Schedule UI Enhancement

## Context
- **Problem:** Users want 2-day scheduling option; separators break formatting
- **Current state:** Fixed 35-character separator width causes misalignment
- **User feedback:** Visual clutter from oversized separators; gap between 1-day and 3-day options
- **Scope:** UI-only changes, no backend modifications needed

## Goals
- Provide 2-day as quick-check option between 3-day and 7-day
- Fix separator visual alignment by dynamically calculating width
- Maintain message readability and professional appearance

## Non-Goals
- Complete UI redesign
- Pagination system changes
- New scheduling algorithms

## Decisions

### 1. 2-Day Option Placement
**Decision:** Add as third option (3 days, **2 days**, 7 days)
- Positioned between quick-check (3 days) and full week (7 days)
- Stored in user preferences same as other range options
- Default remains 3 days for backward compatibility

**Rationale:** Logical progression for user choice

### 2. Separator Width Calculation
**Decision:** Calculate width based on longest line in port info
- Instead of fixed 35 chars, measure actual text width
- Apply to terminal detail boxes to align properly
- Use dynamic calculation function `calculate_separator_width()`

**Alternatives considered:**
- Fixed width (current): Simple but breaks alignment ❌
- Always max width: Wastes space on short text
- Smart calculation: Adaptive, professional ✅

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|-----------|
| Terminal names longer than expected | Separator too long | Calculate max during rendering |
| Non-ASCII characters affect width | Separator misaligned | Handle UTF-8 properly with len() |
| Message length exceeds Telegram limit | Message fails to send | Paginate if needed (already implemented) |

## Implementation Sequence
1. Add 2-day option to default preferences
2. Create dynamic separator calculation function
3. Update settings handlers to include 2-day button
4. Apply dynamic separators to port display functions
5. Test with various vessel names and terminal lengths

## Open Questions
- Should 2-day be selected by default for any users? (No, keep 3 days)
- Max separator width limit? (Use actual text width, no artificial limit)
