# Contributing to RepoFusion

Thanks for your interest in improving RepoFusion.

## Workflow

1. Create a branch from `main`: `feature/<name>`, `fix/<name>` or `refactor/<name>`.
2. Keep commits small and focused, with an imperative message.
3. Open a pull request describing what changed and how you tested it.

## Before you open a pull request

```bash
npm install
npm run build                                   # i18n check + TypeScript + Vite build
cargo test --manifest-path src-tauri/Cargo.toml # Rust unit tests
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
```

All three must pass with no warnings.

## UI text and translations

- UI strings are written in Turkish and wrapped in `t("...")` from `src/prefs.ts`.
- Every key needs an English value in `src/locales/en.json`. `npm run build` runs `scripts/check-i18n.mjs`, which fails on missing keys, unused keys and unwrapped Turkish text.
- Backend messages that reach the user use the `tl!("Turkish", "English")` macro in `src-tauri/src/i18n.rs`.

## Themes

Light and dark themes share the same Tailwind classes. The light theme remaps Tailwind color variables in `src/index.css`. Use `text-slate-50` (not `text-white`) for text on neutral surfaces so it flips in the light theme. Keep `text-white` only on filled color buttons.

## Live test

`live_fusion_e2e` calls GitHub and your configured AI provider, so it is ignored by default:

```bash
REPOFUSION_DATA_DIR=/path/to/data LIVE_LANG=en cargo test --manifest-path src-tauri/Cargo.toml --lib live -- --ignored --nocapture
```
