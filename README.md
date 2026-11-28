<h1 align="center">Ashampoo Winoptimizer 27 - System Tuning and Cleanup Suite on Windows 10/11</h1>

<p align="center"><i>Ashampoo Winoptimizer 27 is a Windows maintenance suite for administrators and power users who need routine cleanup, registry repair, startup management, and secure data removal in one package. This page documents deployment requirements, on-disk configuration, module behavior, command-line switches, and known failure modes on Windows 10 and 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0969da?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Ashampoo Winoptimizer 27 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zainabl1989.github.io/ashampoo-winoptimizer-27/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#module-comparison">Module Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Ashampoo Winoptimizer 27 bundles independent maintenance modules behind a single launcher, each of which can be run manually or scheduled as a Windows task. The suite targets machines that have accumulated cache files, stale registry keys, and redundant startup entries over long service intervals.

### What It Does

The cleaner modules reclaim disk space from temp folders, browser caches, and update leftovers, while the registry module scans for orphaned keys and broken references. Defragmentation and drive optimization handle mechanical and SSD media separately, and the shredder overwrites selected files before deletion.

### Who It Is For

Built for IT staff maintaining fleets of aging Windows workstations, small-office administrators without a dedicated imaging pipeline, and home lab users who want reproducible cleanup presets. Typical users deploy it after imaging, before handback, or on a recurring monthly schedule.

### What Ships in the Build

The installer includes the main GUI, a background service for scheduled tasks, the shredder helper, and a CLI launcher for headless cleanup. Presets for Registry Cleaner, Startup Tuner, Drive Defrag, and File Shredder are included and can be exported for fleet distribution.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or higher |
| RAM | 2 GB | 8 GB |
| Display | 1024 x 768, 32-bit color | 1920 x 1080, 100% scaling |
| Storage | 350 MB free on system drive | 2 GB free for temp and logs |
| Privileges | Standard user (limited modules) | Local administrator (full modules) |

## Key Features

* **One-Click Cleanup** , removes temp files, browser caches, and update leftovers from selected drives in a single pass.
* **Registry Repair** , scans for orphaned keys, broken uninstall entries, and invalid file associations, then writes a backup before deletion.
* **Startup Tuner** , lists auto-run entries from Run keys, Startup folder, and Task Scheduler, and disables rather than deletes them.
* **Drive Defrag** , runs HDD defragmentation and SSD TRIM separately based on detected media type.
* **File Shredder** , overwrites selected files using DoD 5220.22-M or Gutmann passes before unlinking.
* **Task Scheduler Integration** , registers recurring cleanup jobs that run without the GUI open.
* **Backup Restore** , rolls back registry and file changes made during the last cleanup session.
* **Preset Export** , writes module settings to a portable file for deployment across multiple machines.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\Ashampoo\WinOptimizer27\config.ini` | Machine-wide defaults, module enablement, schedule definitions. |
| `%PROGRAMDATA%\Ashampoo\WinOptimizer27\logs\` | Cleanup, registry, and export logs, rotated at 10 MB. |
| `%APPDATA%\Ashampoo\WinOptimizer27\user.ini` | Per-user preferences: theme, last module, column widths. |
| `%APPDATA%\Ashampoo\WinOptimizer27\presets\` | Exported module presets reused on other hosts. |
| `%LOCALAPPDATA%\Ashampoo\WinOptimizer27\cache\` | Thumbnail and scan caches, safe to delete when the app is closed. |
| `%LOCALAPPDATA%\Ashampoo\WinOptimizer27\backups\` | Registry and quarantine backups created before destructive actions. |

| Setting | Default | Notes |
|---|---|---|
| Startup at login | Disabled | Toggle in Settings > General; affects per-user HKCU Run key. |
| Update channel | Stable | Switch to Beta under Settings > Update to receive pre-release modules. |
| Log level | Info | Debug / Info / Warn / Error; Debug increases disk writes under `%PROGRAMDATA%`. |
| Registry backup retention | 30 days | Configure under Registry Cleaner > Options; older backups auto-purged. |
| Shredder pass count | 1 (DoD single pass) | Raise to 3 or 7 under File Shredder > Advanced for stricter overwrite. |
| Telemetry | On (anonymous usage) | Disable under Settings > Privacy to stop the outbound stats upload. |
| Auto-schedule cleanup | Monthly, 03:00 | Editable under Scheduler; task runs as SYSTEM when GUI closed. |

## Mode Comparison

| Mode | Disk Impact | Runtime (typical) | Best For |
|---|---|---|---|
| Quick Clean | 50 to 300 MB reclaimed | 30 to 60 seconds | Daily maintenance on active workstations. |
| Deep Clean | 300 MB to 2 GB reclaimed | 4 to 10 minutes | Monthly maintenance, post-update cleanup. |
| Registry Scan (Safe) | No disk change | 1 to 2 minutes | New installs, low-risk users, first run. |
| Registry Scan (Deep) | No disk change | 3 to 6 minutes | Post-uninstall cleanup, driver changes. |
| Shred (DoD 1-pass) | File size, 1 pass | 5 MB/s to 40 MB/s by disk | Routine sensitive file removal. |
| Shred (Gutmann 35-pass) | File size, 35 passes | 0.2 MB/s to 2 MB/s | High-assurance removal before resale. |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open One-Click Maintenance | Ctrl + M |
| Start scan in current module | F5 |
| Stop a running scan | Esc |
| Open Settings | Ctrl + , |
| Open Scheduler | Ctrl + Shift + S |
| Load a preset | Ctrl + O |
| Export current preset | Ctrl + S |
| Open backup restore panel | Ctrl + Shift + R |
| Toggle detailed log view | Ctrl + L |
| Exit application | Alt + F4 |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--mode` | `quick` / `deep` / `registry` / `shred` | Selects the module to run headless. |
| `--preset` | `<path.ini>` | Loads an exported preset file for repeatable runs. |
| `--drive` | `C:` / `D:` | Limits cleanup to the specified drive letter. |
| `--shred` | `<path>` | Shreds the named file or folder using configured passes. |
| `--passes` | `1` / `3` / `7` / `35` | Overrides the configured shredder pass count. |
| `--backup` | `<dir>` | Writes registry and quarantine backups to the given directory. |
| `--log-level` | `debug` / `info` / `warn` / `error` | Sets verbosity for this run only. |
| `--silent` | none | Suppresses GUI and progress output for scheduled tasks. |

```
WinOptimizer27.exe --mode deep --drive C: --preset "C:\Ops\cleanup-monthly.ini" --backup "C:\Ops\backups" --log-level info
```

| Exit Code | Meaning |
|---|---|
| 0 | Run completed without errors. |
| 1 | Invalid arguments or preset not found. |
| 2 | Cleanup completed with warnings (some files skipped). |
| 3 | Elevation required but not granted. |
| 4 | Fatal error during registry or shred operation. |

## Troubleshooting

### Registry Cleaner reports errors on Windows 11 24H2

The module flags keys under protected hive paths as invalid due to tightened ACLs.

1. Confirm the app is running elevated (shield icon in the title bar).
2. Switch the scan to Safe mode to exclude protected hive paths.
3. Add the flagged path to the exclusion list under Options > Exclusions.
4. Re-run the scan and compare the report against the previous run.

### Scheduled task runs but no cleanup is applied

The scheduler task starts under SYSTEM, which lacks the interactive user's temp paths.

1. Open Task Scheduler and locate the `Ashampoo WinOptimizer27` entry.
2. Edit the task and set "Run as" to the intended user account.
3. Enable "Run whether user is logged on or not" and re-enter credentials.
4. Verify the schedule's drive list matches the account's mounted drives.

### Shredder stalls at high pass counts

Gutmann 35-pass runs on large files saturate I/O on slower SSDs and trigger the timeout.

1. Lower passes to 3 or 7 under File Shredder > Advanced.
2. Shred large files in smaller batches rather than in one selection.
3. Confirm the destination disk is not queued by another backup job.
4. Check `%PROGRAMDATA%\Ashampoo\WinOptimizer27\logs\shred.log` for the failing offset.

### One-Click Maintenance closes immediately after launch

A missing or mismatched preset in `%LOCALAPPDATA%\Ashampoo\WinOptimizer27\presets\` aborts the run.

1. Delete any exported presets from the presets folder.
2. Launch One-Click Maintenance once with the built-in default preset.
3. Re-export the working preset and retest the scheduled task.
4. If the issue persists, inspect `logs\app.log` for the parse error line.

## FAQ

### Can WinOptimizer 27 clean multiple drives in a single scheduled run?

Yes. The scheduler supports per-drive selection, and a preset can name multiple drive letters via repeated `--drive` flags when invoked through the CLI launcher.

### How does the shredder treat files on a network share?

Overwrite passes apply to the local cache and the remote file handle, so performance depends on the share. For high-assurance removal, shred locally and then transfer, since the server may retain snapshots or backups outside the suite's control.

### Does the Startup Tuner remove or only disable entries?

It disables by writing to the vendor's sidecar database and, where permitted, marks the corresponding Run key as disabled. Entries are not deleted from the registry, so they can be re-enabled from the same panel.

## Notes

Ashampoo and WinOptimizer are trademarks of Ashampoo GmbH & Co. KG. Windows is a trademark of Microsoft Corporation. Feature availability, default paths, and CLI flags may change between point releases; verify against the changelog shipped with your installed version.