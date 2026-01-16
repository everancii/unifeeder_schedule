# Unifeeder Telegram Bot

A Telegram bot for tracking Unifeeder vessel schedules. Search for vessels, set favorites, and get port call information in real-time.

## Features

✨ **Core Features**
- 🔍 Search vessel schedules by name or code
- ⭐ Set favorite vessels for quick access
- 📅 View port arrival/departure times
- 🛣️ Explore terminal details
- ⚙️ Customize date ranges and settings

## Quick Start

### Local Development

**Requirements:** Python 3.8+, pip

1. **Clone repository**
   ```bash
   git clone https://github.com/everancii/unifeeder_bot.git
   cd unifeeder_bot
   ```

2. **Create virtual environment**
   ```bash
   python3 -m venv .venv
   source .venv/bin/activate  # On Windows: .venv\Scripts\activate
   ```

3. **Install dependencies**
   ```bash
   pip install -r requirements.txt
   pip install httpx selectolax rich
   ```

4. **Configure environment**
   ```bash
   cp .env.example .env
   # Edit .env with your TELEGRAM_TOKEN from @BotFather
   ```

5. **Run the bot**
   ```bash
   python bot/unifeeder.py
   ```

### Production Deployment

Deploy to Ubuntu VPS with systemd:

```bash
# Follow the comprehensive deployment guide
cat docs/DEPLOYMENT.md
```

Or quick-start:
```bash
sudo bash deploy/setup-vps.sh
# Edit /opt/unifeeder_bot/.env with your token
sudo systemctl start unifeeder
```

## Documentation

- **[Deployment Guide](docs/DEPLOYMENT.md)** — VPS setup, service management, updates
- **[Troubleshooting](docs/TROUBLESHOOTING.md)** — Common issues and fixes
- **[Docker Alternative](docs/DOCKER_ALTERNATIVE.md)** — Future containerized deployment
- **[OpenSpec Project Context](openspec/project.md)** — Architecture and conventions

## Directory Structure

```
unifeeder_bot/
├── bot/
│   ├── unifeeder.py           # Main bot entry point
│   └── scrap.py               # Web scraping & parsing
├── deploy/
│   ├── unifeeder.service      # Systemd service file
│   ├── setup-vps.sh           # Initial VPS setup
│   └── deploy.sh              # Deployment/restart script
├── docs/
│   ├── DEPLOYMENT.md          # VPS deployment guide
│   ├── TROUBLESHOOTING.md     # Issue resolution
│   └── DOCKER_ALTERNATIVE.md  # Docker setup (future)
├── user_favorites.json        # User favorite vessels
├── user_preferences/          # User settings per user
├── requirements.txt           # Python dependencies
└── .env                       # Configuration (not in git)
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| Language | Python 3.x |
| Bot Framework | pyTelegramBotAPI 4.12.0 |
| HTTP Client | httpx, requests |
| Scraping | selectolax, beautifulsoup4 |
| Terminal UI | rich |
| Service Management | systemd (Linux) |

## Configuration

### Local Development (.env)
```bash
TELEGRAM_TOKEN=your_bot_token_from_botfather
```

### VPS Production (.env)
Same as above, stored securely at `/opt/unifeeder_bot/.env`

Get your token from [@BotFather](https://t.me/botfather) on Telegram.

## API Reference

### Unifeeder External API
- **Base**: `https://schedule.unifeeder.com/Softship.Schedule/`
- **Endpoints**: Web Services for vessel queries, schedule lookups
- **Auth**: Session cookies from main page
- **Data**: JSON responses with port calls and terminal details

## Development

### Running Tests
```bash
pytest tests/
```

### Code Style
- Python: PEP 8 / snake_case
- Constants: UPPER_CASE
- Functions: Documented with docstrings

## Deployment Workflow

1. **Local development** → Push to GitHub
2. **SSH to VPS** → `cd /opt/unifeeder_bot`
3. **Pull changes** → `git pull origin master`
4. **Deploy** → `sudo bash deploy/deploy.sh`
5. **Verify** → `sudo journalctl -u unifeeder -f`

See [DEPLOYMENT.md](docs/DEPLOYMENT.md) for detailed steps.

## Troubleshooting

Common issues?
- Bot won't start
- Commands don't work
- Deployment fails

Check [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) for step-by-step solutions.

## Future Enhancements

- [ ] Database persistence (PostgreSQL)
- [ ] Docker / Kubernetes deployment
- [ ] GitHub Actions CI/CD
- [ ] Monitoring & alerting
- [ ] Multi-language support

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## License

[Add license here]

## Support

- Issues: [GitHub Issues](https://github.com/everancii/unifeeder_bot/issues)
- Bot: [@unifeeder_bot](https://t.me/unifeeder_bot) on Telegram (when deployed)

---

**Last Updated:** January 2026  
**Maintainer:** everancii
