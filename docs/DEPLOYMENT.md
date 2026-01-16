# VPS Deployment Guide

## Overview
This guide covers deploying the Unifeeder Telegram bot to an Ubuntu VPS using systemd service management and Python virtualenv.

## Prerequisites
- Ubuntu 20.04 LTS or newer (other Debian-based distros may work)
- SSH access to your VPS with sudo privileges
- Git installed on VPS
- Domain/IP address for your VPS
- Telegram Bot Token from [@BotFather](https://t.me/botfather)

## Initial VPS Setup (One-Time)

### Step 1: SSH into Your VPS
```bash
ssh user@your-vps-ip
```

### Step 2: Clone the Repository
```bash
cd /tmp
git clone https://github.com/everancii/unifeeder_bot.git
cd unifeeder_bot
```

### Step 3: Run Setup Script
```bash
sudo bash deploy/setup-vps.sh
```

This script will:
- Install Python 3, pip, venv, and git
- Create a `unifeeder` system user
- Set up `/opt/unifeeder_bot` directory
- Clone/pull the bot repository
- Create a Python virtual environment
- Install all Python dependencies
- Install the systemd service file
- Create an `.env` template file

### Step 4: Configure Environment Variables
Edit the `.env` file with your Telegram token:
```bash
sudo nano /opt/unifeeder_bot/.env
```

Add your TELEGRAM_TOKEN:
```
TELEGRAM_TOKEN=your_actual_token_here
```

Save (Ctrl+X, then Y, then Enter).

### Step 5: Start the Bot
```bash
sudo systemctl start unifeeder
```

### Step 6: Verify It's Running
```bash
sudo systemctl status unifeeder
```

You should see:
```
● unifeeder.service - Unifeeder Telegram Bot
   Loaded: loaded (/etc/systemd/system/unifeeder.service; enabled; vendor preset: enabled)
   Active: active (running) since ...
```

## Updating the Bot

After you pull changes from GitHub, restart the bot:

```bash
cd /opt/unifeeder_bot
git pull origin master
sudo bash deploy/deploy.sh
```

The `deploy.sh` script will:
1. Update Python dependencies
2. Gracefully restart the systemd service
3. Verify the service is running

## Service Management

### Start the Bot
```bash
sudo systemctl start unifeeder
```

### Stop the Bot
```bash
sudo systemctl stop unifeeder
```

### Restart the Bot
```bash
sudo systemctl restart unifeeder
```

### Check Status
```bash
sudo systemctl status unifeeder
```

### View Recent Logs
```bash
sudo journalctl -u unifeeder -n 50
```

### Follow Live Logs (tail -f style)
```bash
sudo journalctl -u unifeeder -f
```

### Enable/Disable Auto-Start on Boot
```bash
# Enable (default)
sudo systemctl enable unifeeder

# Disable
sudo systemctl disable unifeeder
```

## Directory Structure

```
/opt/unifeeder_bot/              # Application root
├── .venv/                       # Python virtual environment
├── .env                         # Secrets (TELEGRAM_TOKEN)
├── bot/                         # Bot code
│   ├── unifeeder.py           # Main bot handler
│   └── scrap.py               # Web scraping logic
├── user_favorites.json        # User data
├── user_preferences/          # User preference files
├── requirements.txt           # Python dependencies
├── deploy/                    # Deployment scripts
│   ├── unifeeder.service     # Systemd service file
│   ├── setup-vps.sh          # Initial setup
│   └── deploy.sh             # Deployment/restart
└── docs/                      # Documentation
```

## Data Persistence

User data is stored as JSON files:
- `user_favorites.json` — User favorite vessels
- `user_preferences/` — User preference settings

These files persist across service restarts and are backed by the systemd service.

## Backup Recommendations

Regularly backup user data:
```bash
# Backup to local machine
scp -r user@vps:/opt/unifeeder_bot/user_*.json ~/backups/unifeeder/
scp -r user@vps:/opt/unifeeder_bot/user_preferences/ ~/backups/unifeeder/
```

Or create a simple cron job on the VPS:
```bash
# Add to crontab (crontab -e)
0 2 * * * tar -czf /backups/unifeeder_$(date +\%Y\%m\%d).tar.gz /opt/unifeeder_bot/user_* /opt/unifeeder_bot/user_preferences/
```

## Troubleshooting

See [TROUBLESHOOTING.md](./TROUBLESHOOTING.md) for common issues and solutions.

## Next Steps

- Read [TROUBLESHOOTING.md](./TROUBLESHOOTING.md) for common issues
- Explore Docker alternative: [DOCKER_ALTERNATIVE.md](./DOCKER_ALTERNATIVE.md)
- Check bot logs regularly to ensure healthy operation
