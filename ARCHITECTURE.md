# Archwire Architecture & Design

## Philosophy

Archwire is a **safety-first, intent-aware** TUI for Arch-based systems. It never runs destructive commands automatically—only shows what *would* happen and lets users decide.

Core principles:
- **Transparency**: Show exact pacman/git commands, not black-box operations
- **Intent tracking**: Understand *why* packages exist, not just that they do
- **Preview-first**: Every action is previewed and explained before execution
- **User control**: No automatic changes, no hidden side effects

## System Model

```
Machine → Profile → Intent Group → Package
```

This hierarchy answers: **"Why is this package here on this system?"**

### Components

1. **Packages Module** (`data/packages.rs`)
   - Load installed packages from pacman
   - Track explicit vs. dependency installation
   - Calculate dependency depth and risk indicators
   - Build reverse-dependency trees

2. **Dependencies Module** (planned)
   - Forward dependency trees (what's needed by this package)
   - Reverse dependency trees (what breaks if I remove this)
   - Expandable/collapsible nodes for large graphs
   - Navigation helpers for deep dependency chains

3. **Intent System** (planned)
   - Profile definitions (desktop, development, virtualization, etc.)
   - Package grouping by purpose
   - Per-package intent metadata
   - Profile sync and drift detection

4. **Scripts Module** (`ui/scripts.rs`)
   - User-defined maintenance scripts
   - Tags by purpose and machine
   - Orphan/unused dependency analysis
   - Cache and storage reporting
   - Systemd unit auditing
   - Pre-upgrade checks (kernel, DKMS, bootloader)

5. **Git Integration** (`git/`)
   - Track configs and system state
   - Detect meaningful changes
   - Preview pending changes before commit
   - Group commits by time or change window
   - No automatic commits—user approval required

6. **Snapshots & Boot Awareness** (planned)
   - Btrfs snapshot tagging before risky operations
   - Rollback readiness checks
   - Bootloader awareness (GRUB, Limine)
   - Safe migration helpers

## Current Implementation Status

### ✅ Implemented
- Basic TUI framework (ratatui + crossterm)
- Event handling (keyboard input, screen navigation)
- Package loading from pacman
- Git integration skeleton (commit, repo, status modules)
- Navigation between screens (Dashboard, Packages, Scripts, Help)
- Message display for commands

### 🔧 In Development
- Full dependency tree visualization
- Intent group management
- Script execution preview
- Git change detection and preview
- Snapshot integration

### 📋 Planned
- Reverse dependency calculation
- Risk indicator system
- Cache/storage analysis
- Systemd unit tracking
- Pre-upgrade checks
- Config diff viewing
- Snapshot management UI
- Multi-machine profile support

## Key Files

```
src/
├── main.rs           # Entry point, event loop
├── app.rs            # App state and screen management
├── events.rs         # Keyboard event handling
├── data/
│   ├── mod.rs
│   ├── packages.rs   # Package loading and info
│   ├── dashboard.rs  # System overview data
│   ├── help.rs       # Help text
│   └── snapshot.rs   # Snapshot/Btrfs integration
├── git/
│   ├── mod.rs
│   ├── repo.rs       # Git repo operations
│   ├── commit.rs     # Commit creation
│   └── status.rs     # Change detection
└── ui/
    ├── mod.rs        # Main render function
    ├── packages.rs   # Package list rendering
    ├── scripts.rs    # Scripts view rendering
    └── dashboard.rs  # Dashboard rendering
```

## Design Patterns

### No Automatic Execution
All destructive operations are shown as commands first. Users copy/paste or run manually.

### Intent Tracking
Instead of just lists, packages belong to groups that explain why they exist.

### Preview-First
Before any change:
1. Show what will happen
2. Explain the impact (dependencies, risks)
3. Show exact commands
4. Wait for user approval

### Snapshot-Aware (not required)
Btrfs snapshots are integrated but optional. System works without them.

## Next Steps

1. **Dependency Visualization**
   - Implement recursive dependency lookup
   - Build tree structures for forward/reverse deps
   - Add navigation helpers (collapse/expand, paging)

2. **Intent System**
   - Design profile format (JSON/TOML)
   - Implement profile loading and switching
   - Add per-package intent metadata

3. **Scripts Module Enhancement**
   - Add orphan detection logic
   - Implement cache analysis
   - Add pre-upgrade checks

4. **Git Integration**
   - Implement change detection from filesystem
   - Build change preview view
   - Add commit grouping logic

5. **Snapshot Support**
   - Integrate snapper API
   - Add pre-operation tagging
   - Implement rollback indicators

6. **Testing & Documentation**
   - Add unit tests for core logic
   - Document user workflows
   - Create installation guide
