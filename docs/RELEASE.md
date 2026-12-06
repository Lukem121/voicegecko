# Release Process

## Current Version: 2.0.3

## Overview

This document outlines the step-by-step process for creating a new release of Voice Gecko.

For details on the desktop updater, see `docs/UPDATER.md`.

## 🚀 Quick Release (Automated)

For a fully guided release process:

```bash
pnpm release
```

This interactive script will:

- Help you choose the version number
- Run pre-release validation
- Update all version files
- Commit changes and push to release branch

## 📋 Manual Release Process

## Pre-Release Checklist

### 1. Version Updates Required

Before creating a release, the following files must be updated with the new version number:

- [ ] `apps/desktop/package.json` (line 4)
- [ ] `apps/desktop/src-tauri/Cargo.toml` (line 3)
- [ ] `apps/desktop/src-tauri/tauri.conf.json` (line 3)
- [ ] `apps/web/package.json` (line 3)

### 2. Automated Version Update (Recommended)

```bash
# Check current version status
pnpm version:check

# Run pre-release validation
pnpm pre-release

# Interactive version bump (prompts for version choice)
pnpm version:bump

# Verify the update
pnpm version:check
```

**Or specify version directly:**

```bash
pnpm version:bump 0.0.8
```

### 3. Manual Version Update (Legacy)

If you prefer manual updates:

1. **Choose the new version number** (following semantic versioning):
   - Patch: `0.0.8` (bug fixes)
   - Minor: `0.1.0` (new features, backwards compatible)
   - Major: `1.0.0` (breaking changes)

2. **Update version in all files**:

   ```bash
   # Desktop app package.json
   # Change line 4: "version": "0.1.0" → "version": "0.1.0"

   # Tauri Cargo.toml
   # Change line 3: version = "0.1.0" → version = "0.1.0"

   # Tauri config
   # Change line 3: "version": "0.1.0" → "version": "0.1.0"

   # Web app package.json (sync with desktop)
   # Change line 3: "version": "0.1.0" → "version": "0.1.0"
   ```

3. **Verify all changes**:
   ```bash
   pnpm version:check
   ```

## GitHub Actions Release Process

### Self-Hosted Runner Setup

The release process uses a self-hosted GitHub Actions runner.

**Security (especially once the repo is public):** only let this runner pick up trusted workflows (e.g. pushes to `release` by maintainers). Do **not** enable it for `pull_request` from forks — untrusted code on a self-hosted runner can steal secrets and compromise the machine. Prefer GitHub-hosted runners for PR CI (`ci.yml`); keep the self-hosted runner scoped to `publish.yaml` on `release`.

1. **Navigate to runner directory**:

   ```bash
   # TODO: Add the actual path to your runner directory
   cd path/to/github-actions-runner
   ```

2. **Start the runner** (if not already running):
   ```bash
   # TODO: Add the specific command you use to start the runner
   ./run.sh  # or ./run.cmd on Windows
   ```

### Trigger Release

1. **Commit version changes**:

   ```bash
   git add .
   git commit -m "chore: bump version to 0.0.8"
   ```

2. **Push to release branch**:

   ```bash
   git checkout release
   git merge main  # or merge your current branch
   git push origin release
   ```

3. **Monitor the workflow**:
   - Go to GitHub Actions tab
   - Watch the "publish" workflow execution
   - The workflow will build for the self-hosted platform

## Post-Release Tasks

- [ ] Verify the release was created on GitHub
- [ ] Test the installer/updater
- [ ] Update any deployment documentation if needed
- [ ] Announce the release (if applicable)

## Notes

- The GitHub workflow is configured in `.github/workflows/publish.yaml`
- Currently only builds for self-hosted platform
- Other platforms (macOS, Ubuntu, Windows) are commented out
- The workflow creates updater artifacts automatically

## Troubleshooting

### Common Issues

- **Version mismatch**: Ensure all 4 files have the same version
- **Runner not available**: Check if self-hosted runner is online
- **Build fails**: Check GitHub Actions logs for specific errors

### Quick Commands

```bash
# 🔍 Check version consistency
pnpm version:check

# 🚀 Full interactive release process
pnpm release

# 📦 Interactive version bump
pnpm version:bump

# ✅ Pre-release validation
pnpm pre-release

# 🔍 Find all version references (manual)
grep -r "0\.0\.7" . --exclude-dir=node_modules --exclude-dir=target --exclude=Cargo.lock
```

## 🛠️ Available Scripts

| Script             | Command              | Description                                          |
| ------------------ | -------------------- | ---------------------------------------------------- |
| **Version Check**  | `pnpm version:check` | Verify all files have consistent versions            |
| **Version Bump**   | `pnpm version:bump`  | Interactive version selection and update all 4 files |
| **Pre-release**    | `pnpm pre-release`   | Run linting, type checking, and build validation     |
| **Release Helper** | `pnpm release`       | Interactive guided release process                   |

## Local-only cutover

The production website is on Vercel. The hosted PostgreSQL database is the Neon project
named **voicegecko** (project ID **calm-river-39197308**). The desktop stores
dictations and dictionary entries in a SQLite file on the user's PC.

### Release and verification order

1. Publish the signed Windows Full and Update installers for a new version. The
   public releases repository must serve the signed GitHub update manifest
   before the new site takes production traffic.
2. Deploy the static Vercel site using the existing domain. Check the home,
   download and contact pages on the production domain. Check the legacy
   updater URL from the previous public Windows build and confirm it offers
   the signed upgrade. See [Desktop updates](UPDATER.md).
3. On Windows, check a fresh install and an upgrade with network access
   disabled after model setup. Confirm onboarding, dictation, local history
   and dictionary work with the previous sign-in setting enabled in the
   upgrade profile. Check the old backend logs for any remaining traffic
   before retiring it.

### Luke's final review

- Review any existing Stripe subscriptions and customer records. Decide how
  to handle ongoing charges, subscriber communications, and any records
  you want to export or retain. Any remaining billing changes and customer
  communications are yours to approve and perform.
- Review the legacy account, billing, privacy and security wording on the
  site before promoting the static deployment. Confirm the support inbox
  works for former subscribers and data requests.
- Once the desktop upgrade is verified and the billing and records review
  is complete, remove the legacy Vercel backend and related scheduled jobs,
  disable obsolete Stripe webhooks and OAuth applications, and remove
  unused credentials from Vercel. Keep the website project, domain and
  GitHub release signing credentials.
- Delete the Neon **voicegecko** project once you've confirmed what data you
  need to keep and that no remaining service uses it. Keep the local
  desktop SQLite file to preserve existing dictations and dictionary entries.
