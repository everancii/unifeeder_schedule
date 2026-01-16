#!/bin/bash
#
# VPS Setup Script for Unifeeder Telegram Bot
# Run this script once on a fresh Ubuntu VPS to initialize the bot service
# Usage: sudo bash deploy/setup-vps.sh
#

set -e

echo "=== Unifeeder Bot VPS Setup ==="
echo ""

# Check if running as root
if [[ $EUID -ne 0 ]]; then
   echo "ERROR: This script must be run as root (use: sudo bash deploy/setup-vps.sh)"
   exit 1
fi

# Install Python and dependencies
echo "Step 1: Installing system dependencies..."
apt-get update
apt-get install -y python3 python3-venv python3-pip git

# Create unifeeder user
echo "Step 2: Creating unifeeder system user..."
if id "unifeeder" &>/dev/null; then
    echo "  → unifeeder user already exists, skipping..."
else
    useradd -r -s /bin/bash -d /opt/unifeeder_bot -m unifeeder
    echo "  → unifeeder user created"
fi

# Create app directory
echo "Step 3: Setting up application directory..."
if [ ! -d "/opt/unifeeder_bot" ]; then
    mkdir -p /opt/unifeeder_bot
fi
chown -R unifeeder:unifeeder /opt/unifeeder_bot

# Pull repository (assuming git is already configured or we clone)
echo "Step 4: Setting up repository..."
cd /opt/unifeeder_bot

if [ ! -d ".git" ]; then
    echo "  → Cloning repository from GitHub..."
    # USER MUST UPDATE THIS WITH THEIR ACTUAL REPO
    sudo -u unifeeder git clone https://github.com/everancii/unifeeder_bot.git .
else
    echo "  → Repository already exists, pulling latest changes..."
    sudo -u unifeeder git pull origin master
fi

# Create virtual environment
echo "Step 5: Setting up Python virtual environment..."
if [ ! -d "/opt/unifeeder_bot/.venv" ]; then
    sudo -u unifeeder python3 -m venv /opt/unifeeder_bot/.venv
    echo "  → Virtual environment created"
else
    echo "  → Virtual environment already exists"
fi

# Install dependencies
echo "Step 6: Installing Python dependencies..."
sudo -u unifeeder /opt/unifeeder_bot/.venv/bin/pip install --upgrade pip
sudo -u unifeeder /opt/unifeeder_bot/.venv/bin/pip install -r /opt/unifeeder_bot/requirements.txt
sudo -u unifeeder /opt/unifeeder_bot/.venv/bin/pip install httpx selectolax rich

# Create .env file
echo "Step 7: Setting up environment variables..."
if [ ! -f "/opt/unifeeder_bot/.env" ]; then
    cat > /opt/unifeeder_bot/.env << 'EOF'
# Telegram Bot Token
# Get this from @BotFather on Telegram
TELEGRAM_TOKEN=your_telegram_bot_token_here
EOF
    chown unifeeder:unifeeder /opt/unifeeder_bot/.env
    chmod 600 /opt/unifeeder_bot/.env
    echo "  → .env file created (IMPORTANT: Add your TELEGRAM_TOKEN!)"
else
    echo "  → .env file already exists, skipping..."
fi

# Install systemd service
echo "Step 8: Installing systemd service..."
cp /opt/unifeeder_bot/deploy/unifeeder.service /etc/systemd/system/unifeeder.service
systemctl daemon-reload
systemctl enable unifeeder
echo "  → Service installed and enabled"

# Create log directory (optional, for convenience)
echo "Step 9: Setting up log directory..."
mkdir -p /var/log/unifeeder
chown unifeeder:unifeeder /var/log/unifeeder

echo ""
echo "=== Setup Complete ==="
echo ""
echo "Next steps:"
echo "1. Edit /opt/unifeeder_bot/.env and add your TELEGRAM_TOKEN"
echo "2. Start the service: systemctl start unifeeder"
echo "3. Check status: systemctl status unifeeder"
echo "4. View logs: journalctl -u unifeeder -f"
echo ""
