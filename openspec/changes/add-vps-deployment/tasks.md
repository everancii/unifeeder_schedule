# Implementation Tasks: Add VPS Deployment System

## Phase 1: Deployment Infrastructure
- [ ] 1.1 Create `deploy/` directory in repo root
- [ ] 1.2 Create systemd service file template: `deploy/unifeeder.service`
- [ ] 1.3 Create VPS setup script: `deploy/setup-vps.sh` (one-time init)
- [ ] 1.4 Create deployment restart script: `deploy/deploy.sh` (post-git-pull)
- [ ] 1.5 Add executable permissions to scripts
- [ ] 1.6 Test scripts syntax locally (bash -n)

## Phase 2: Documentation
- [ ] 2.1 Create `docs/DEPLOYMENT.md` with VPS setup guide (step-by-step)
- [ ] 2.2 Create `docs/TROUBLESHOOTING.md` with common issues and fixes
- [ ] 2.3 Create `docs/DOCKER_ALTERNATIVE.md` (future deployment option)
- [ ] 2.4 Update `README.md` with deployment links
- [ ] 2.5 Document `.env` requirements and example in docs

## Phase 3: Spec & Git
- [ ] 3.1 Add `deploy/` directory to `.gitignore` for generated files
- [ ] 3.2 Create OpenSpec spec delta for `deployment` capability
- [ ] 3.3 Update `openspec/project.md` with deployment conventions
- [ ] 3.4 Commit and push all changes

## Phase 4: Validation & Testing
- [ ] 4.1 Verify all scripts are syntactically valid
- [ ] 4.2 Verify systemd service file is valid
- [ ] 4.3 Manual dry-run on VPS (if access available)
- [ ] 4.4 Validate OpenSpec proposal passes strict checks
- [ ] 4.5 Confirm all documentation is clear and complete

## Validation Criteria
- ✅ Scripts run without errors (bash -n check)
- ✅ Systemd service file is valid (systemd-analyze verify)
- ✅ All docs are markdown-compliant and linked in README
- ✅ OpenSpec validates strictly: `openspec validate add-vps-deployment --strict`
- ✅ `.env` example provided without exposing real token
