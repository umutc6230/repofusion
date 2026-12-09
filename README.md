<div align="center">

<img src="src-tauri/icons/icon.png" width="96" alt="RepoFusion icon" />

# RepoFusion

**Combine GitHub repos into new product ideas, with evidence you can check.**

A lightweight desktop studio that analyzes 2+ GitHub repositories, verifies every cited file against the real repo tree, flags license risks, and turns the best idea into a Markdown PRD.

[Features](#features) · [Screenshots](#screenshots) · [Getting started](#getting-started) · [Configuration](#configuration) · [Architecture](#architecture) · [Security](#security-and-data)

![Version](https://img.shields.io/badge/version-0.2.0-0ea5e9)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-backend-B7410E?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4-38BDF8?logo=tailwindcss&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-local-003B57?logo=sqlite&logoColor=white)
![OpenRouter](https://img.shields.io/badge/AI-OpenRouter_%7C_Ollama-6366F1)
![Platforms](https://img.shields.io/badge/platform-Windows_%7C_macOS_%7C_Linux-475569)
![License](https://img.shields.io/badge/license-MIT-22c55e)

</div>

---

## Features

- **Repo fusion canvas** - add GitHub repos as nodes (`owner/repo` or full URL), run the synthesis and get three product ideas that combine them, each with target audience, value proposition, difficulty and potential.
- **Evidence you can verify** - every feature the AI cites points to a real file. RepoFusion checks each path against the repo's GitHub tree and marks it **Verified** (with a link to the file) or **Unverified**.
- **Smart file selection** - tests, docs, assets and vendored code are filtered out; entry points, manifests and core sources are sent to the model first.
- **Feature matrix and similarity analysis** - a side-by-side table of capabilities (Yes / Partial / No) and a summary of where the repos overlap and complement each other.
- **Deterministic license warnings** - rule-based checks for AGPL network copyleft, GPL-2.0 + Apache-2.0 incompatibility, strong and weak copyleft, and missing licenses. No AI guessing.
- **Markdown PRD** - turn any idea into a PRD with an MVP scope, architecture plan, license notes and a phased task list. View it rendered or raw, copy it, or save it as `.md`.
- **Library and history** - analyzed repos and past fusions are stored locally in SQLite. Load a past fusion back onto the canvas or reopen a PRD.
- **Live progress with cancel** - see each GitHub fetch and the AI step as it happens, and cancel at any time.
- **English and Turkish** - the UI language follows your system language, with a manual Auto / TR / EN switch. AI output and error messages follow the same language.
- **Light and dark themes** - follows your system theme, with a manual Auto / Light / Dark switch.
- **Bring your own model** - OpenRouter (default, free models included), Ollama, OpenAI, DeepSeek, Groq or any OpenAI-compatible endpoint. Live model list with prices, context size and JSON support.
- **Portable** - one small binary, no installer. All data lives in a `data/` folder next to the app.

## Screenshots

### Canvas

| Dark | Light |
| --- | --- |
| ![Canvas with ideas, dark](docs/screenshots/en-dark/03-canvas-ideas.png) | ![Canvas with ideas, light](docs/screenshots/en-light/03-canvas-ideas.png) |

### Synthesis and results

| Live progress | Evidence summary |
| --- | --- |
| ![Synthesis progress](docs/screenshots/en-dark/02-synthesis-progress.png) | ![Evidence summary](docs/screenshots/en-dark/04-evidence-summary.png) |
| **Feature matrix** | **License warnings** |
| ![Feature matrix](docs/screenshots/en-light/05-feature-matrix.png) | ![License warnings](docs/screenshots/en-dark/06-licenses.png) |
| **Markdown PRD** | **History** |
| ![PRD](docs/screenshots/en-light/07-prd.png) | ![History](docs/screenshots/en-dark/08-history.png) |
| **AI settings** | **Small window (960 px)** |
| ![AI settings](docs/screenshots/en-dark/09-ai-settings.png) | ![960 px window](docs/screenshots/en-dark/10-min-window-960.png) |

### Turkish UI

| Dark | Light |
| --- | --- |
| ![Turkish UI, dark](docs/screenshots/tr-dark/03-canvas-ideas.png) | ![Turkish UI, light](docs/screenshots/tr-light/04-evidence-summary.png) |

<details>
<summary>Native Windows window</summary>

![RepoFusion on Windows](docs/screenshots/00-windows-app.png)

</details>

All screenshots come from a real run against `tauri-apps/tauri`, `ollama/ollama` and `sqlite/sqlite` (free OpenRouter model, $0 cost).

## Getting started

### Portable build (Windows)

1. Download or build `RepoFusion.exe` (see below).
2. Put it in any writable folder (for example your Desktop or Documents) and run it.
3. Open **AI Settings**, add an OpenRouter API key (a free account is enough) and keep the default `openrouter/free` model.
4. Pick a preset or enter repos, then click **Run Synthesis**.

No installer and no admin rights are needed. The app creates `data/` (database, encrypted keys, model cache) and `exports/` (saved PRDs) next to the executable.

### Build from source

Requirements: [Node.js](https://nodejs.org/) 20+, [Rust](https://rustup.rs/) 1.77+, and the [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```bash
npm install
npm run tauri dev      # run in development
npm run tauri build    # release binary in src-tauri/target/release/
```

### Tests

```bash
npm run build                                       # i18n check + TypeScript + Vite build
cargo test --manifest-path src-tauri/Cargo.toml     # Rust unit tests
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
```

## Configuration

| Setting | Where | Notes |
| --- | --- | --- |
| AI provider and model | AI Settings | OpenRouter by default. Ollama works fully offline at `http://127.0.0.1:11434/v1`. |
| API key | AI Settings, or env var | `OPENROUTER_API_KEY`, `OPENAI_API_KEY`, `DEEPSEEK_API_KEY`, `GROQ_API_KEY`. Env vars take priority. |
| GitHub token | AI Settings (optional) | Raises the GitHub API rate limit from 60 to 5,000 requests/hour. Or set `GITHUB_TOKEN`. |
| Temperature, max tokens | AI Settings > Advanced | Synthesis and PRD use at least 12,288 / 8,192 output tokens so JSON is never cut off. |
| Language and theme | Header buttons | Auto follows the system. Your choice is remembered. |
| Data folder | `REPOFUSION_DATA_DIR` env var | Overrides the default `data/` next to the executable. |

## Architecture

```mermaid
flowchart LR
    subgraph UI["React 19 + Tailwind (webview)"]
        C[Canvas] --> P[Panels: Summary, Matrix, Licenses, PRD, Library, History]
        S[AI Settings]
    end
    subgraph Core["Rust backend (Tauri v2)"]
        G[github.rs<br/>repo metadata, tree, README,<br/>smart file selection]
        A[ai.rs<br/>OpenAI-compatible client,<br/>fusion + PRD prompts]
        V[Evidence check<br/>paths vs. repo tree]
        L[license.rs<br/>rule-based warnings]
        D[(SQLite<br/>data/repofusion.db)]
        K[secrets.rs<br/>DPAPI-encrypted keys]
    end
    UI -- "invoke + progress events" --> Core
    G -- GitHub REST API --> GH[(github.com)]
    A -- chat/completions --> LLM[(OpenRouter / Ollama / OpenAI ...)]
    G --> A --> V --> L --> D
    K --> A
```

1. `github.rs` fetches metadata, the file tree, README and manifests for each repo, then ranks the most informative files.
2. `ai.rs` sends one structured prompt and asks for strict JSON (analyses, matrix, ideas).
3. The result is post-processed deterministically: evidence paths are verified, the matrix is aligned to the repo count and idea IDs are normalized.
4. `license.rs` adds license warnings from SPDX IDs, and everything is saved to SQLite.

### Project structure

```text
repofusion/
├── src/                     # React UI
│   ├── App.tsx              # layout, header, dock, overlays, toasts
│   ├── prefs.ts             # t() translations, language and theme preferences
│   ├── locales/en.json      # Turkish -> English UI strings
│   └── components/          # Canvas, Panels, AiSettingsModal, Markdown renderer
├── src-tauri/src/           # Rust backend
│   ├── lib.rs               # Tauri commands, progress/cancel, export, safe link opener
│   ├── github.rs            # GitHub API client and file ranking
│   ├── ai.rs                # AI providers, prompts, JSON parsing and evidence check
│   ├── license.rs           # license rule engine
│   ├── db.rs                # SQLite storage
│   ├── secrets.rs           # API key storage (DPAPI on Windows)
│   ├── i18n.rs              # backend TR/EN messages
│   └── paths.rs             # portable data/ and exports/ folders
├── scripts/check-i18n.mjs   # fails the build on missing or unwrapped strings
└── docs/screenshots/        # README images (en/tr, dark/light)
```

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Enter` in a repo field | Run the synthesis |
| `Esc` | Close the open panel or settings |

## Security and data

- API keys never reach the web UI. On Windows they are encrypted with DPAPI; on macOS and Linux they are protected by file permissions only, and the app says so.
- Everything stays on your machine except the GitHub API calls and the prompt sent to the AI provider you choose. With Ollama, the AI step is fully local.
- The app can only open `github.com`, `x.com` and `openrouter.ai` links and files inside its own `exports/` folder.
- License warnings are based on GitHub's SPDX IDs and are not legal advice.

See [SECURITY.md](SECURITY.md) for details and how to report a vulnerability.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Product Owner

**Product Owner: Umut Çelik** - [X @umutc6230](https://x.com/umutc6230) · [GitHub @umutc6230](https://github.com/umutc6230)

## License

[MIT](LICENSE) © 2026 Umut Çelik
