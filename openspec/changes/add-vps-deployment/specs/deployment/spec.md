# Deployment Capability Specification

## ADDED Requirements

### Requirement: VPS Service Setup
The system SHALL provide a systemd service file that enables the Telegram bot to run as a system service on Ubuntu VPS, start automatically on system reboot, and restart automatically on failure.

#### Scenario: Service initialization
- **WHEN** systemd service file is installed on Ubuntu VPS
- **THEN** bot service starts automatically on system boot
- **AND** service can be controlled via `systemctl start/stop/restart unifeeder`
- **AND** service logs are available via `journalctl -u unifeeder`

#### Scenario: Auto-restart on crash
- **WHEN** bot process crashes or exits unexpectedly
- **THEN** systemd automatically restarts the service within 10 seconds
- **AND** service respects max restart limit to prevent restart loops

### Requirement: Initial VPS Setup Guide
The system SHALL provide a clear, step-by-step guide for initial VPS deployment that covers Python environment setup, directory structure, systemd configuration, and secrets management.

#### Scenario: First-time deployment
- **WHEN** user follows the VPS setup guide on a fresh Ubuntu VPS
- **THEN** all required directories are created
- **AND** Python virtualenv is initialized with dependencies
- **AND** `.env` file is created with placeholder values
- **AND** systemd service is installed and enabled
- **AND** user can start the bot via `systemctl start unifeeder`

#### Scenario: Secrets configuration
- **WHEN** setup guide is followed
- **THEN** user is instructed to create `.env` file with `TELEGRAM_TOKEN`
- **AND** example `.env.example` is provided showing required variables
- **AND** documentation warns against committing `.env` to git

### Requirement: Deployment/Restart Script
The system SHALL provide a bash script that automates the restart process after code changes are pulled from GitHub.

#### Scenario: Post-git-pull deployment
- **WHEN** user runs `./deploy/deploy.sh` after git pull
- **THEN** script activates virtualenv
- **AND** script runs `pip install -r requirements.txt` to update dependencies
- **AND** script restarts systemd service gracefully
- **AND** script confirms service is running and displays status

#### Scenario: Error handling
- **WHEN** deployment script encounters an error
- **THEN** script exits with non-zero status
- **AND** script displays clear error message
- **AND** systemd service remains in previous working state (no partial restart)

### Requirement: Deployment Documentation
The system SHALL provide comprehensive documentation covering VPS setup, common troubleshooting, and future alternatives like Docker.

#### Scenario: Setup documentation
- **WHEN** user reads `docs/DEPLOYMENT.md`
- **THEN** documentation includes step-by-step VPS setup instructions
- **AND** commands are copy-paste ready
- **AND** expected output examples are shown

#### Scenario: Troubleshooting
- **WHEN** bot fails to start or deploy script fails
- **THEN** user can reference `docs/TROUBLESHOOTING.md`
- **AND** documentation covers common issues (port conflicts, missing .env, permission errors)
- **AND** each issue includes diagnosis steps and resolution

#### Scenario: Future alternatives
- **WHEN** user wants to explore Docker deployment
- **THEN** `docs/DOCKER_ALTERNATIVE.md` provides Docker Compose example
- **AND** documentation explains pros/cons vs systemd approach

### Requirement: Project Configuration Updates
The system SHALL update project documentation and conventions to reflect deployment practices.

#### Scenario: Project documentation
- **WHEN** user reviews `openspec/project.md`
- **THEN** deployment practices are documented
- **AND** `.env` handling conventions are specified
- **AND** VPS directory structure is explained

#### Scenario: README integration
- **WHEN** user views `README.md`
- **THEN** deployment section links to `docs/DEPLOYMENT.md`
- **AND** quick-start guide mentions deployment considerations
