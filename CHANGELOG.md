# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.2.0] - 2026-12-08

### Added
- English and Turkish UI, picked automatically from the system language, with a manual Auto / TR / EN switch.
- Light and dark themes that follow the system theme, with a manual Auto / Light / Dark switch.
- AI output (analysis, ideas, PRD) and backend error messages follow the selected UI language.
- Evidence verification: every file path the model cites is checked against the repo's GitHub tree and marked Verified / Unverified, with a link to the file.
- Smart key-file selection: noise (tests, docs, assets, vendored code) is filtered out and entry points, manifests and core sources are ranked first.
- Live progress steps (GitHub fetch per repo, AI analysis, saving) with a Cancel button.
- Load a past fusion back onto the canvas from History.
- Rendered Markdown PRD view, raw view, copy, and "Save as .md" to the `exports/` folder with "Show in Folder".
- License badge with three states (warning / caution / compatible) and an AI cost badge.
- AI settings: model card with context, price and JSON support; warnings when the model is missing from the list or lacks JSON output.

### Fixed
- Default model is now `openrouter/free`; the old default no longer existed.
- Synthesis and PRD no longer get cut off on low `max_tokens` settings (minimum budgets of 12288 and 8192 tokens).
- Temperature 0 is accepted; "Test" no longer saves settings; provider switch picks a valid model.
- Canvas cables are measured from the real DOM and the layout fits a 960 px window.
- Corrupt key files are moved aside instead of blocking the app.

### Security
- Content Security Policy enabled; external links are restricted to an allow-list.

## [0.1.0] - 2026-12-07

### Added
- First MVP: repo nodes, fusion engine, evidence summary, feature matrix, license warnings, three product ideas, Markdown PRD, library and history.
