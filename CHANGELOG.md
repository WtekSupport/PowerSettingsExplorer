# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.3.0] — 2026-12-21

### Added

- Modernized Windows 11-inspired light UI with DPI-aware `Segoe UI` typography, top toolbar, description card, and live status bar.
- Live search (`Ctrl+F`, `Esc` to clear), visibility/catalog filters, and Expand/Collapse buttons above the tree.
- One-click **On / Off / Auto** owner-draw toggle buttons, metadata line (`Section • GUID • Attributes`), and **Copy GUID** button.
- Quick **Refresh** (`F5`) and **Power Options** (`powercfg.cpl`) toolbar actions.
- Native Explorer TreeView theme with right-aligned subgroup count badges and colored visibility dots.
- RTF-rendered description card with accent-blue section headers, horizontal dividers, and bullet lists.
- Panic hook with crash log (`%LOCALAPPDATA%\PowerSettingsExplorer\crash.log`) and explicit error dialogs for window creation, RTF streaming fallback, preset save/load, and clipboard copy.

### Fixed

- Fixed `0xc0000005` crash in `riched20.dll` by packing `EDITSTREAM` with `#[repr(C, packed(4))]` (20 bytes on x64).
- Fixed `CHARFORMAT2W_SIZE` (116 bytes) and TreeView text clipping on subgroup labels.
- Rewrote overview/section/fallback descriptions in clearer Russian and English.

## [0.1.0] — 2026-10-11

### Added

- Product name: **Power Settings Explorer**.
- Win32 UI: tree of power settings from the registry, EN/RU UI, visibility control.
- Visibility modes: **On** / **Off** / **Auto** (`Attributes` = show / hide / delete for Windows default).
- Self-elevation via UAC (`requireAdministrator` + `runas` fallback).
- Zero crate dependencies (`std` + Win32 FFI only).
- Generated Russian catalog (~154 settings) with sectioned descriptions.
