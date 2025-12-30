## Current State (What’s Implemented)

- ✅ Running environment: Rust TUI using ratatui + crossterm on supported platforms
- ✅ Data loading and state tracking: pacman-based package loading; MVP Package struct includes explicit flag and basic metadata
- ✅ Delta snapshots: JSON snapshot stored by default; ARCHWIRE_SNAPSHOT override supported
- ✅ Delta preview: UI shows changes; on-demand delta refresh via 'd'; delta expansion via 'e'
- ✅ CLI delta: archwire --delta (and archwire --delta --json for machine-readable output)
- ✅ UI: Packages view and basic intent graph scaffolding; delta panel MVP integrated into UI
- ✅ Documentation: delta usage documented in README

Notes:
- This state reflects the MVP goals delivered so far and the planned roadmap adjustments will continue as features mature.
