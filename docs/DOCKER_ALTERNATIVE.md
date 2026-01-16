# Docker Deployment Alternative

This document provides a Docker-based deployment approach as a future alternative to the traditional virtualenv + systemd setup.

## Why Docker?

**Advantages:**
- ✅ Complete isolation from host system
- ✅ Easier version management and rollback
- ✅ Consistent environment across machines
- ✅ Built-in restart policies and health checks
- ✅ Simple container orchestration with Docker Compose

**Disadvantages:**
- ❌ Slightly higher resource overhead
- ❌ Additional setup complexity
- ❌ Requires learning Docker concepts

## When to Switch to Docker

Consider Docker when:
- You want to run multiple bots or services on the same VPS
- You prefer immutable deployments
- You want automated backup/restore capabilities
- You're scaling to multiple servers

## Docker Setup (Future Implementation)

### Prerequisites
- Docker and Docker Compose installed on VPS
- Basic familiarity with Docker

### Installation
```bash
# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Install Docker Compose
sudo curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
sudo chmod +x /usr/local/bin/docker-compose
```

### Dockerfile (Example Structure)
```dockerfile
FROM python:3.11-slim

WORKDIR /app

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

COPY bot/ ./bot/
COPY .env .

CMD ["python", "bot/unifeeder.py"]
```

### Docker Compose (Example Structure)
```yaml
version: '3.8'

services:
  unifeeder:
    build: .
    restart: unless-stopped
    environment:
      - TELEGRAM_TOKEN=${TELEGRAM_TOKEN}
    volumes:
      - ./user_favorites.json:/app/user_favorites.json
      - ./user_preferences:/app/user_preferences
    logging:
      driver: "json-file"
      options:
        max-size: "10m"
        max-file: "3"
```

### Deployment with Docker
```bash
# Build image
docker-compose build

# Start container
docker-compose up -d

# View logs
docker-compose logs -f

# Restart after code changes
git pull origin master
docker-compose build
docker-compose up -d
```

## Comparison: Traditional vs Docker

| Aspect | Traditional | Docker |
|--------|-----------|--------|
| **Setup time** | ~5 min | ~10 min (first time) |
| **Memory overhead** | Minimal | ~50-100MB |
| **Restart time** | ~2 sec | ~3-5 sec |
| **Backup complexity** | Copy JSON files | Commit image + volumes |
| **Logging** | journalctl | Docker logs / mounted volumes |
| **Port mapping** | N/A (bot uses Telegram) | Configurable in docker-compose |

## Migration Path

1. **Current state:** Traditional systemd setup (recommended for now)
2. **When ready:** Create Dockerfile and docker-compose.yml
3. **Test:** Run Docker locally before deploying to VPS
4. **Deploy:** Use docker-compose on VPS alongside traditional setup
5. **Cutover:** Stop systemd service, start Docker containers
6. **Cleanup:** Optional—remove systemd service files

## Future Enhancements

Docker enables advanced features:
- **Health checks:** Automatic restart on unhealthy state
- **Multi-container setup:** Bot + database + monitoring
- **Load balancing:** Run multiple bot instances with round-robin
- **Orchestration:** Kubernetes for scaled deployments
- **CI/CD:** Automated Docker builds on GitHub pushes

## Resources

- [Docker Documentation](https://docs.docker.com/)
- [Docker Compose Documentation](https://docs.docker.com/compose/)
- [Python Docker Best Practices](https://docs.docker.com/language/python/)

## Questions?

Refer back to the traditional setup in [DEPLOYMENT.md](./DEPLOYMENT.md) for now. Docker migration will be addressed in a future enhancement.
