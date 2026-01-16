# Schedule Options Capability Specification

## ADDED Requirements

### Requirement: 2-Day Schedule Option
The system SHALL provide a 2-day schedule option as a user preference, positioned between 3-day and 7-day options.

#### Scenario: User selects 2-day option
- **WHEN** user opens settings menu
- **THEN** "2 Days" button is available alongside "3 Days" and "7 Days"
- **AND** user can select "2 Days" and see confirmation
- **AND** preference is saved to user preferences file

#### Scenario: 2-day schedule loads
- **WHEN** user has 2-day preference set and requests a schedule
- **THEN** bot fetches schedule for exactly 2 days (48 hours)
- **AND** port calls within that window are displayed
- **AND** date range calculation is correct (today + 2 days)

### Requirement: Dynamic Separator Widths
The system SHALL calculate separator box widths dynamically based on content length, eliminating fixed-width overflow issues.

#### Scenario: Short terminal name separator
- **WHEN** port info displays a short terminal name (≤15 chars)
- **THEN** separator width matches terminal name length (not 35 fixed)
- **AND** visual alignment is clean with no overflow

#### Scenario: Long terminal name separator
- **WHEN** port info displays a long terminal name (>20 chars)
- **THEN** separator width adapts to terminal name length
- **AND** message remains readable and properly formatted

#### Scenario: Multi-line separator calculation
- **WHEN** terminal details contain multiple lines of varying lengths
- **THEN** separator width matches the longest line in the block
- **AND** entire terminal box remains aligned

### Requirement: Settings Menu Integration
The system SHALL integrate 2-day option into existing settings menu with visual indicator for current selection.

#### Scenario: Settings menu display
- **WHEN** user opens settings menu
- **THEN** three buttons are shown: "3 Days", "2 Days", "7 Days"
- **AND** current selection has "✅" indicator
- **AND** user can easily switch between options

#### Scenario: 2-day default persistence
- **WHEN** user selects 2-day option
- **THEN** selection persists across sessions
- **AND** subsequent schedule requests use 2-day range
- **AND** user can change back to 3-day or 7-day anytime

## MODIFIED Requirements

### Requirement: Port Information Display
The system SHALL format port information with properly-aligned terminal detail boxes using dynamic separator widths.

#### Scenario: Terminal details box formatting
- **WHEN** port call includes terminal details
- **THEN** each terminal is shown in a box with dynamic-width separators
- **AND** box separators align flush with content (not extending beyond)
- **AND** visual appearance is clean and professional
