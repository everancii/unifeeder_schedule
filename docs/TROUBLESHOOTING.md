# Troubleshooting Guide

## Common Issues and Solutions

### Bot Service Won't Start

**Symptom:** `systemctl status unifeeder` shows "failed" or "inactive"

**Solution:**
1. Check the error logs:
   ```bash
   sudo journalctl -u unifeeder -n 50
   ```

2. Common causes:
   - **Missing `.env` file or TELEGRAM_TOKEN**
     ```bash
     sudo cat /opt/unifeeder_bot/.env
     # Verify TELEGRAM_TOKEN is set
     ```
   - **Port conflict** (unlikely, but bot listens for Telegram webhooks)
   - **Permission issues**
     ```bash
     ls -la /opt/unifeeder_bot/.env
     # Should be rw------- (600) owned by unifeeder
     ```
   - **Python dependencies missing**
     ```bash
     sudo /opt/unifeeder_bot/.venv/bin/pip install -r /opt/unifeeder_bot/requirements.txt
     ```

**Recovery:**
```bash
# Try to start manually and see error
sudo -u unifeeder /opt/unifeeder_bot/.venv/bin/python /opt/unifeeder_bot/bot/unifeeder.py
```

### Bot Crashes After a Few Minutes

**Symptom:** Service keeps restarting, never stays running

**Causes:**
- **Invalid TELEGRAM_TOKEN:** Double-check token format at [@BotFather](https://t.me/botfather)
- **Network issues:** VPS can't reach Telegram servers
- **Memory/CPU limits:** Rare on modern VPS

**Debug:**
```bash
sudo journalctl -u unifeeder -f
# Watch logs in real-time as bot starts
```

### Deployment Script Fails

**Symptom:** `bash deploy/deploy.sh` exits with error

**Solution:**
1. Check you're running from the bot directory:
   ```bash
   pwd
   # Should end with: /opt/unifeeder_bot
   ```

2. Verify virtualenv exists:
   ```bash
   ls -la /opt/unifeeder_bot/.venv/
   ```

3. Re-run setup if needed:
   ```bash
   sudo bash deploy/setup-vps.sh
   ```

### Bot Doesn't Respond to Commands

**Symptom:** Bot is running but doesn't respond to Telegram messages

**Causes:**
- **Bot not running or crashed**
- **TELEGRAM_TOKEN incorrect or expired**
- **Network/firewall blocking Telegram API**

**Check:**
```bash
# Verify service is active
sudo systemctl is-active unifeeder

# Check logs for errors
sudo journalctl -u unifeeder -n 100 | grep -i error

# Verify token
sudo grep TELEGRAM_TOKEN /opt/unifeeder_bot/.env
```

### Changes Not Taking Effect After Deployment

**Symptom:** Code changes on GitHub don't appear after `deploy.sh`

**Solution:**
1. Verify git pull worked:
   ```bash
   cd /opt/unifeeder_bot
   git log --oneline -n 5
   # Should show your recent commits
   ```

2. Check if service restarted properly:
   ```bash
   sudo systemctl status unifeeder
   ```

3. Manually restart:
   ```bash
   sudo systemctl restart unifeeder
   sudo journalctl -u unifeeder -n 20
   ```

### Permission Denied Errors

**Symptom:** 
```
Permission denied: /opt/unifeeder_bot/...
```

**Solution:**
```bash
# Fix ownership
sudo chown -R unifeeder:unifeeder /opt/unifeeder_bot

# Fix permissions
sudo chmod 755 /opt/unifeeder_bot
sudo chmod 644 /opt/unifeeder_bot/requirements.txt
sudo chmod 600 /opt/unifeeder_bot/.env
```

### Virtual Environment Corrupted

**Symptom:** Strange Python errors, or `.venv/bin/python` not found

**Solution:**
1. Remove and recreate:
   ```bash
   sudo rm -rf /opt/unifeeder_bot/.venv
   sudo bash deploy/setup-vps.sh
   ```

2. Restart service:
   ```bash
   sudo systemctl restart unifeeder
   ```

### Out of Disk Space

**Symptom:** Deployment fails with disk space errors

**Solution:**
```bash
# Check disk usage
df -h

# Clear logs if needed (be careful)
sudo journalctl --vacuum=50M

# Clean old Python cache
sudo find /opt/unifeeder_bot -type d -name __pycache__ -exec rm -rf {} \;
```

## Diagnostics

### Full Health Check
```bash
echo "=== Bot Health Check ==="
echo ""
echo "1. Service Status:"
sudo systemctl status unifeeder --no-pager | head -n 3

echo ""
echo "2. Recent Logs (last 10 lines):"
sudo journalctl -u unifeeder -n 10 --no-pager

echo ""
echo "3. Python Version:"
/opt/unifeeder_bot/.venv/bin/python --version

echo ""
echo "4. Dependencies:"
/opt/unifeeder_bot/.venv/bin/pip list | grep -E "pyTelegramBotAPI|httpx|selectolax|rich"

echo ""
echo "5. Environment:"
sudo grep TELEGRAM /opt/unifeeder_bot/.env

echo ""
echo "6. Disk Space:"
df -h /opt/unifeeder_bot
```

## Getting Help

If you're stuck:

1. **Check the full logs:**
   ```bash
   sudo journalctl -u unifeeder --all
   ```

2. **Try restarting from scratch:**
   ```bash
   sudo systemctl stop unifeeder
   sleep 5
   sudo systemctl start unifeeder
   sudo journalctl -u unifeeder -f
   ```

3. **Check GitHub issues:** https://github.com/everancii/unifeeder_bot/issues

4. **Common fixes:**
   - Always verify `.env` file exists and has correct token
   - Check logs first before troubleshooting
   - Try full restart: `sudo systemctl restart unifeeder`
