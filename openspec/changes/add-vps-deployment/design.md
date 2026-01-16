# Design: VPS Deployment System

## Context
- **Problem:** Manual deployments are error-prone and lack documentation
- **Constraint:** User prefers manual git pull (not automated CI/CD)
- **Environment:** Ubuntu VPS with SSH access
- **Scale:** Single bot instance, low-resource footprint

## Goals
- Provide clear, repeatable VPS setup procedure
- Enable quick restart after code changes
- Document service management and troubleshooting
- Allow future migration to Docker without breaking existing setup

## Non-Goals
- GitHub Actions automation (user does git pull manually)
- Multi-instance load balancing
- Database persistence beyond JSON files
- Monitoring/alerting system

## Decisions

### 1. Service Management: Systemd vs Other
**Decision:** Use systemd service file
- Systemd is standard on modern Ubuntu, no additional dependencies
- Integrates with system restart/crash recovery
- Easy to manage with `systemctl` commands
- Logs available via `journalctl`

**Alternatives considered:**
- Supervisor: Extra package, more configuration
- Docker: Adds complexity, not requested at this stage
- Cron/screen: Less reliable for 24/7 operation

### 2. Virtualenv Location
**Decision:** `/opt/unifeeder_bot/` with `.venv` subdirectory
- Keeps bot isolated from system Python
- Standard location for system services
- Separates code from data

### 3. Secrets Management
**Decision:** `.env` file on VPS, manually maintained
- Simple, no extra tooling
- User has direct control
- Can exclude from git (already in `.gitignore`)

**Future:** GitHub Secrets + CI/CD can inject at deploy time

### 4. Deployment Script Approach
**Decision:** Simple bash script post-git-pull
- Shell script runs `source .venv/bin/activate`, pip install, systemctl restart
- No Python dependencies needed for deployment
- User can inspect/modify easily

### 5. Data Persistence
**Decision:** Store JSON files in app directory
- `user_favorites.json`, `user_preferences/` stay alongside code
- No separate database required
- Survives service restarts

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|-----------|
| `.env` file accidentally committed | Exposes token | Keep in `.gitignore`, document in setup |
| Service crashes without restart | Bot offline until manual intervention | Systemd auto-restart on failure |
| Old process still running during restart | Port conflict, startup fails | Systemd handles graceful shutdown |
| User modifies deployment files incorrectly | Breaks service | Provide clear docs with validation steps |

## Migration Plan
1. **Initial setup:** Follow VPS setup guide once (creates service, .env, directories)
2. **Each update:** Git pull → run restart script → service restarts automatically
3. **Future Docker:** When/if needed, Docker setup documented separately; can coexist with systemd

## Implementation Sequence
1. Create systemd service file template
2. Create setup guide (one-time, initial VPS config)
3. Create restart/deploy script (used after each git pull)
4. Create troubleshooting guide
5. Document Docker alternative for future

## Open Questions
- Should setup guide include firewall/UFW rules?
- Should we include log rotation for systemd journal?
- Should we provide health check script?
