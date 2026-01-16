# Change: Add VPS Deployment System

## Why
Currently, deploying bot updates to the Ubuntu VPS requires manual steps and coordination. The user must manually pull from GitHub and restart the bot service. A structured deployment system with clear guides, automation scripts, and service configuration will:
- Reduce manual error during deployments
- Enable quick rollback and restart after code changes
- Document the production environment setup
- Make deployments repeatable and reliable

## What Changes
- **New capability:** `deployment` — VPS setup, service management, and deployment workflow
- Add systemd service file for 24/7 bot operation
- Add deployment/restart script for post-git-pull automation
- Add VPS setup guide (traditional virtualenv approach)
- Add Docker alternative documentation for future consideration
- Include secrets management best practices (.env file handling)

## Impact
- **Affected specs:** New `deployment` capability
- **Affected code:** 
  - New files: `deploy/`, systemd service file, setup scripts
  - No changes to existing bot code
- **Breaking changes:** None
- **User impact:** Easier, more reliable deployments with documented procedure

## Scope
- **In scope:** Traditional virtualenv + systemd setup, deployment scripts, guides
- **Out of scope:** GitHub Actions CI/CD, Docker implementation (documented as future alternative)
- **Manual process:** User manually pulls git changes; script handles restart
