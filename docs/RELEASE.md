# Release Process

## Current Version: 2.0.5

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

The release workflow runs on GitHub-hosted Windows after a maintainer pushes to
`release`. Both installers share Cargo's build output within that job.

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
   - Check both the Windows Full and Update installers

## Post-Release Tasks

- [ ] Verify the release was created on GitHub
- [ ] Test the installer/updater
- [ ] Update any deployment documentation if needed
- [ ] Announce the release (if applicable)

## Notes

- The GitHub workflow is configured in `.github/workflows/publish.yaml`
- The release workflow builds Windows x64 installers
- The workflow creates updater artifacts automatically

## Troubleshooting

### Common Issues

- **Version mismatch**: Ensure all 4 files have the same version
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

## Local-only production checks

The production website is a static Vercel deployment. Desktop releases and
signed updates are distributed through GitHub. The old application backend and
hosted PostgreSQL database have been retired. Dictations and dictionary entries
remain in the desktop app's local SQLite file.

1. Publish the signed Windows Full and Update installers. Check the signed
   update manifest and the legacy redirect described in [Desktop updates](UPDATER.md).
2. Check the production home, download, contact and privacy pages. Verify that
   the Download button points to the current Full MSI and that the site builds
   without an application server.
3. On Windows, test a fresh install and an upgrade. After model setup, verify
   onboarding, dictation, history, and the dictionary with the network disabled.

The encrypted legacy database export is held privately by the maintainer.
