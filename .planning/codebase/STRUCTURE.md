# Codebase Structure

**Analysis Date:** 2026-02-12

## Directory Layout

```
unifeeder_bot/
├── bot/                          # Main application code
│   ├── unifeeder.py              # Telegram bot handlers & logic
│   └── scrap.py                  # Web scraping & data parsing
├── deploy/                       # Deployment automation
│   ├── deploy.sh                 # Git pull → restart script
│   ├── setup-vps.sh              # Initial VPS setup
│   └── unifeeder.service         # Systemd service file
├── docs/                         # Documentation
│   ├── DEPLOYMENT.md             # VPS deployment guide
│   ├── TROUBLESHOOTING.md        # Issue resolution
│   └── DOCKER_ALTERNATIVE.md     # Docker setup (future)
├── openspec/                     # Specification-driven development
│   ├── project.md                # Project conventions & context
│   ├── AGENTS.md                 # OpenSpec instructions
│   └── changes/                  # Pending changes
│       └── enhance-schedule-ui/  # Active change proposal
│           └── tasks.md          # Implementation tasks
├── .github/                      # GitHub templates
│   └── prompts/                  # AI assistant prompts
│       ├── openspec-apply.prompt.md
│       ├── openspec-archive.prompt.md
│       └── openspec-proposal.prompt.md
├── .planning/                    # AI planning documents
│   └── codebase/                 # Codebase analysis
│       ├── ARCHITECTURE.md       # This directory
│       └── STRUCTURE.md
├── user_preferences/             # User settings (JSON)
│   └── user_{id}_prefs.json      # Per-user preferences
├── user_favorites.json           # User favorite vessels
├── requirements.txt              # Python dependencies
├── .env                          # Environment variables (gitignored)
├── .gitignore                    # Git ignore rules
├── AGENTS.md                     # Project AI instructions
└── README.md                     # Project overview
```

## Directory Purposes

**bot/:**
- Purpose: Core application logic
- Contains: Python source files for bot and scraper
- Key files: `unifeeder.py`, `scrap.py`

**deploy/:**
- Purpose: Production deployment automation
- Contains: Bash scripts and systemd configuration
- Key files: `setup-vps.sh`, `deploy.sh`, `unifeeder.service`

**docs/:**
- Purpose: User and developer documentation
- Contains: Markdown guides for deployment, troubleshooting
- Key files: `DEPLOYMENT.md`, `TROUBLESHOOTING.md`

**openspec/:**
- Purpose: Specification-driven development framework
- Contains: Project conventions, change proposals, specs
- Key files: `project.md`, `AGENTS.md`

**.github/prompts/:**
- Purpose: AI assistant prompt templates
- Contains: Reusable prompt files for common tasks

**.planning/codebase/:**
- Purpose: AI-generated codebase analysis
- Contains: Architecture and structure documentation

**user_preferences/:**
- Purpose: Persistent user settings storage
- Contains: JSON files per user ID
- Generated: Yes (runtime)
- Committed: No (in .gitignore)

## Key File Locations

**Entry Points:**
- `bot/unifeeder.py`: Main bot entry point (starts polling)
- `bot/scrap.py`: CLI testing entry point (main() function)

**Configuration:**
- `.env`: Environment variables (TELEGRAM_TOKEN)
- `requirements.txt`: Python package dependencies
- `deploy/unifeeder.service`: Systemd service configuration

**Core Logic:**
- `bot/unifeeder.py` (lines 1-1270+): Bot handlers, UI formatting, state management
- `bot/scrap.py` (lines 1-286): API clients, data parsers

**Data Files:**
- `user_favorites.json`: Favorites storage (root level)
- `user_preferences/user_{id}_prefs.json`: Settings storage

**Documentation:**
- `README.md`: Project overview and quick start
- `docs/DEPLOYMENT.md`: Production deployment guide
- `openspec/project.md`: Technical conventions and context

## Naming Conventions

**Files:**
- Python modules: `snake_case.py` (e.g., `unifeeder.py`, `scrap.py`)
- Scripts: `kebab-case.sh` (e.g., `setup-vps.sh`, `deploy.sh`)
- Service files: `project.service` (e.g., `unifeeder.service`)
- Documentation: `UPPERCASE.md` (e.g., `DEPLOYMENT.md`)

**Directories:**
- Code directories: `lowercase/` (e.g., `bot/`, `deploy/`, `docs/`)
- Config directories: `lowercase/` (e.g., `openspec/`, `.github/`)

**Python Naming:**
- Functions: `snake_case` (e.g., `get_vessel_schedules`, `create_port_info`)
- Variables: `snake_case` (e.g., `user_states`, `date_range`)
- Constants: `UPPER_CASE` (e.g., `TELEGRAM_TOKEN`, `HEADERS`, `FAVORITES_FILE`)
- Classes: Not used (procedural style)

**Callback Data:**
- Format: `action_target` (e.g., `menu_vessels`, `vessel_AKACIA`)
- Prefixes: `menu_`, `vessel_`, `fav_`, `schedule_`, `range_`

## Where to Add New Code

**New Bot Command:**
- Primary code: Add handler in `bot/unifeeder.py`
  - Use `@bot.message_handler(commands=['command'])` decorator
  - Add to `setup_menu_commands()` for menu visibility
- Pattern: Follow existing handlers (e.g., `/vessels` handler at line 916)

**New Callback Handler:**
- Primary code: Add handler in `bot/unifeeder.py`
  - Use `@bot.callback_query_handler(func=lambda call: call.data.startswith("prefix_"))`
- Pattern: Follow existing handlers (e.g., `handle_vessels_menu()` at line 568)

**New Scraping Function:**
- Primary code: Add function in `bot/scrap.py`
- Pattern: Accept `client` parameter, return parsed data structure
- Example: `get_vessel_schedules(client, vessel_key, date_range)`

**New Utility Function:**
- Primary code: Add to `bot/unifeeder.py` (before handlers)
- Examples: Formatting helpers like `format_datetime()`, `escape_markdown_v2()`

**New User Preference Type:**
- Data layer: Extend `get_user_preferences()` and `save_user_preferences()`
- Default value: Add to `DEFAULT_TIME_OFFSET` pattern (line 39)
- Storage: Uses `user_preferences/user_{id}_prefs.json`

**New External API Integration:**
- Primary code: Add functions to `bot/scrap.py`
- HTTP client: Use `create_client()` pattern from `unifeeder.py`
- Headers: Add to `HEADERS` constant (lines 22-30)

## Special Directories

**.venv/:**
- Purpose: Python virtual environment
- Generated: Yes (by setup-vps.sh or manual venv creation)
- Committed: No (in .gitignore)

**__pycache__/:**
- Purpose: Python bytecode cache
- Generated: Yes (by Python interpreter)
- Committed: No (in .gitignore)

**openspec/changes/:**
- Purpose: Pending change proposals
- Generated: Manually (following OpenSpec workflow)
- Committed: Yes (tracks work in progress)

**user_preferences/:**
- Purpose: Runtime user data storage
- Generated: Yes (when users change settings)
- Committed: No (in .gitignore, created by `os.makedirs()`)

---

*Structure analysis: 2026-02-12*
