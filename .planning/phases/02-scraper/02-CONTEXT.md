# Phase 2: Scraper & HTTP Infrastructure - Context

**Gathered:** 2026-02-13
**Status:** Ready for planning

<domain>
## Phase Boundary

Building HTTP client and HTML/API parsing to fetch vessel schedules from Unifeeder. This delivers:
- reqwest HTTP client with cookie session management
- Ported scraping logic from Python bot to Rust
- Data models for vessel schedules
- Error handling with retry logic
- Rate limiting
- Tauri commands for manual scrape trigger

Background monitoring, notifications, and UI are separate phases.
</domain>

<decisions>
## Implementation Decisions

### Approach
- **Port existing Python bot approach** — Use the same HTTP patterns from `bot/scrap.py`
- Do NOT design from scratch — replicate the working Python approach in Rust

### Session Handling
- Reuse HTTP client with cookies across requests (like httpx.Client context manager)
- Establish session by visiting main page first, then make API calls
- Store cookies in client for subsequent requests

### Data Extraction
- Use regex parsing (like Python) — port the regex patterns from scrap.py
- Target the same API endpoints:
  - `GetVesselsByVesselCompletionList` for vessel list
  - `GetVoyagesByVesselAndDepartureDateSpan` for schedules
- Parse the same JSON response structure

### Error Handling
- Basic try/catch returning Option/Result
- Return None on failure (same as Python bot)
- Log errors with descriptive messages

### Rate Limiting
- No explicit rate limiting in Python bot — keep same approach
- Use connection pooling via shared reqwest Client

### Data Models
Port from Python dataclasses:
- Vessel: key, name, display_name
- PortCall: port_code, port_name, port_call_id, arrival, departure, type, terminals
- Terminal: code, name, arrival, departure

</decisions>

<specifics>
## Specific Ideas

- "Use Telegram bot approach" — port existing `bot/scrap.py` logic to Rust
- Target Unifeeder API endpoints:
  - `https://schedule.unifeeder.com/Softship.Schedule/WebServices/GetVoyagesList.asmx/GetVesselsByVesselCompletionList`
  - `https://schedule.unifeeder.com/Softship.Schedule/WebServices/VoyageInfoService.asmx/GetVoyagesByVesselAndDepartureDateSpan`
- Same headers and payload structure as Python version

</specifics>

<deferred>
## Deferred Ideas

- Advanced rate limiting — not needed for v1
- Sophisticated error recovery beyond basic retry — follow Python pattern

</deferred>

---

*Phase: 02-scraper*
*Context gathered: 2026-02-13*
