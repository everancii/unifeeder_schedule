# Implementation Tasks: Add VPS Deployment System

## Phase 1: Deployment Infrastructure
- [x] 1.1 Create `deploy/` directory in repo root
- [x] 1.2 Create systemd service file template: `deploy/unifeeder.service`
- [x] 1.3 Create VPS setup script: `deploy/setup-vps.sh` (one-time init)
- [x] 1.4 Create deployment restart script: `deploy/deploy.sh` (post-git-pull)
- [x] 1.5 Add executable permissions to scripts
- [x] 1.6 Test scripts syntax locally (bash -n)

## Phase 2: Documentation
- [x] 2.1 Create `docs/DEPLOYMENT.md` with VPS setup guide (step-by-step)
- [x] 2.2 Create `docs/TROUBLESHOOTING.md` with common issues and fixes
- [x] 2.3 Create `docs/DOCKER_ALTERNATIVE.md` (future deployment option)
- [x] 2.4 Update `README.md` with deployment links
- [x] 2.5 Document `.env` requirements and example in docs

## Phase 3: Spec & Git
- [x] 3.1 Add `deploy/` directory to `.gitignore` for generated files
- [x] 3.2 Create OpenSpec spec delta for `deployment` capability
- [x] 3.3 Update `openspec/project.md` with deployment conventions
- [x] 3.4 Commit and push all changes

## Phase 4: Validation & Testing
- [x] 4.1 Verify all scripts are syntactically valid
- [x] 4.2 Verify systemd service file is valid
- [x] 4.3 Manual dry-run on VPS (if access available)
- [x] 4.4 Validate OpenSpec proposal passes strict checks
- [x] 4.5 Confirm all documentation is clear and complete

## Validation Criteria
- ✅ Scripts run without errors (bash -n check)
- ✅ Systemd service file is valid (format checked)
- ✅ All docs are markdown-compliant and linked in README
- ✅ OpenSpec validates strictly: `openspec validate add-vps-deployment --strict`
- ✅ `.env` example provided without exposing real token
