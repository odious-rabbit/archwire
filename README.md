# Archwire

Archwire is a safety-first TUI for Arch-based systems that tracks packages,
configuration drift, and system intent — without executing destructive actions.

MVP goals (short-term):
- Ingest pacman outputs to capture explicit vs implicit installs
- Build a simple intent graph: Machine -> Profile -> IntentGroup -> Package
- Surface a UI view with packages and their dependency relationships (expandable in future)
- Detect meaningful changes since last run and surface a preview
- Document usage and set up minimal docs

How it works (not a replacement for pacman):
- It shows what would happen and requires user confirmation to run commands
- It tracks why packages are present and how they relate to other packages

Current status: functional TUI focused on packages and basic state tracking. Long-term goals include optional GUI, plugin system, and migration aids.

## What Archwire Is For

- Reinstalling and managing multiple Arch machines without losing context
- Tracking intent and provenance for configuration and packages
- Safer upgrades and cleaner rebuilds

## Controls

- `1` Dashboard
- `2` Packages
- `3` Scripts
- `4` Show Intent Graph
- `↑ ↓` Navigate
- `x` Print remove command
- `i` Print reinstall command
- `q` Quit

## Status

This is **v0.3 (active development)**.

## Delta Snapshots and CLI

- Snapshot path can be overridden with ARCHWIRE_SNAPSHOT environment variable. If not set, the default path is `~/.cache/archwire/state.json`.
- On-demand delta: run `archwire --delta` to print a concise delta summary and exit.
- Example:
  - ARCHWIRE_SNAPSHOT=/tmp/archwire/state.json archwire --delta
  - ARCHWIRE_SNAPSHOT=/tmp/archwire/state.json archwire

## What Archwire Is For (revisited)

- ... (existing content) 
