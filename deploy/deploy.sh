#!/bin/bash
#
# Deployment Script for Unifeeder Bot
# Run this script after pulling git changes to restart the bot service
# Usage: bash deploy/deploy.sh (from bot directory)
#

set -e

VENV_PATH="/opt/unifeeder_bot/.venv"
APP_PATH="/opt/unifeeder_bot"
SERVICE_NAME="unifeeder"

echo "=== Unifeeder Bot Deployment ==="
echo ""

# Check if running from correct directory
if [ ! -f "requirements.txt" ]; then
    echo "ERROR: requirements.txt not found. Run this script from the bot directory."
    exit 1
fi

# Check if virtualenv exists
if [ ! -d "$VENV_PATH" ]; then
    echo "ERROR: Virtual environment not found at $VENV_PATH"
    echo "Run setup-vps.sh first to initialize the VPS."
    exit 1
fi

# Activate virtualenv and install dependencies
echo "Step 1: Updating Python dependencies..."
$VENV_PATH/bin/pip install --upgrade pip
$VENV_PATH/bin/pip install -r requirements.txt
echo "  ✓ Dependencies updated"

# Restart service
echo "Step 2: Restarting bot service..."
if systemctl is-active --quiet $SERVICE_NAME; then
    echo "  → Service is running, restarting..."
    systemctl restart $SERVICE_NAME
    sleep 2
else
    echo "  → Service is not running, starting..."
    systemctl start $SERVICE_NAME
    sleep 2
fi

# Check service status
echo "Step 3: Verifying service status..."
if systemctl is-active --quiet $SERVICE_NAME; then
    echo "  ✓ Service is running"
else
    echo "  ✗ Service failed to start!"
    echo "  Check logs: journalctl -u $SERVICE_NAME -n 50"
    exit 1
fi

echo ""
echo "=== Deployment Complete ==="
echo ""
echo "Service status:"
systemctl status $SERVICE_NAME --no-pager | head -n 5
echo ""
echo "Recent logs:"
journalctl -u $SERVICE_NAME -n 10 --no-pager
echo ""
