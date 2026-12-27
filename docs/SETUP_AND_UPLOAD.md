# Syncing Your Local Files & Uploading to GitHub

Follow these steps after extracting `tempad-os-repo.zip`.

---

## Step 1 — Pull Your Real Local Project Files Into `tempad-os/`

### A. From Ubuntu (WSL 2) — Android Client Sources
If you unpacked the zip to `C:\Users\Aditya\Desktop\tempad-os` (adjust path if placed elsewhere):

```bash
cd /mnt/c/Users/Aditya/Desktop/tempad-os
chmod +x scripts/sync-from-local.sh
./scripts/sync-from-local.sh
```

This copies `AndroidManifest.xml`, `build.sh`, and `src/` from `~/tempad-tablet/` into `tempad-os/tempad-tablet/`, while skipping `build/`, `*.apk`, and `debug.keystore`.

### B. From Windows PowerShell — Debloat Backups
```powershell
cd "$env:USERPROFILE\Desktop\tempad-os"
.\scripts\sync-from-local.ps1
```

This copies `blocked_packages.txt` and `undo_debloat.ps1` from `Documents\tempad-backup\` into `debloat/` and checks `tempad-pc/src/main.rs` for placeholder hygiene.

> **Keep your working `C:\Users\Aditya\tempad-pc\` untouched** if you don't want to edit your serial back in or rebuild. This repo's `tempad-pc/src/main.rs` already has the sanitized `REPLACE_WITH_TABLET_SERIAL` value for safe publishing.

---

## Step 2 — Security Check Before Committing

If creating a **public** repository:
- Confirm `debug.keystore`, `*.apk`, `*.exe`, `build/`, and `target/` are **not** staged (`git status`).
- Confirm `tempad-pc/src/main.rs` does not expose your real tablet serial if you want to keep it private.
- Replace `SHARED_SECRET` in your live setup and `TemPadData.java` (or redact it inside the repo copy) if you'd rather not publish your actual key string.

---

## Step 3 — Create & Push the GitHub Repository

1. Go to GitHub → **New repository** → name it `tempad-os` (Private or Public; do **not** check "Add a README" or ".gitignore" since this repo already has them).
2. Run in PowerShell (or WSL 2) inside the `tempad-os` folder:

```powershell
git init -b main
git status
git add .
git commit -m "Initial commit: TemPad OS desk launcher and Rust USB daemon"
git remote add origin https://github.com/<your-username>/tempad-os.git
git push -u origin main
```

**Alternative with GitHub CLI (`gh`), if installed:**

```powershell
git init -b main
git add .
git commit -m "Initial commit: TemPad OS desk launcher and Rust USB daemon"
gh repo create tempad-os --private --source=. --remote=origin --push
```
*(Swap `--private` for `--public` only after checking Step 2.)*

---

## Optional — Auto-Start `tempad-pc.exe` on Windows Login

1. Press `Win + R`, type `shell:startup`, hit Enter.
2. Create a shortcut pointing to `C:\Users\Aditya\tempad-pc\target\release\tempad-pc.exe` (set **Run: Minimized** if you prefer it out of sight).
