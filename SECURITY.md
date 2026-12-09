# Security Policy

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.2.x   | Yes       |
| < 0.2   | No        |

## Reporting a vulnerability

Please do not open a public issue for security problems. Report them privately through GitHub's
"Report a vulnerability" button on this repository, or contact the product owner on X:
[@umutc6230](https://x.com/umutc6230).

Include the affected version, steps to reproduce and the impact. You will get a reply within 7 days.

## How RepoFusion handles your data

- API keys never reach the web UI. They are stored by the Rust backend in `data/secrets.bin`.
- On Windows the key file is encrypted with DPAPI and bound to your user account. On macOS and Linux it is only protected by file permissions (`0600`); the settings screen warns about this. Use an environment variable (for example `OPENROUTER_API_KEY`) for stronger protection.
- Keys are masked everywhere they are shown (`sk-o...7c1e`) and are never written to logs.
- Only `github.com`, `x.com` and `openrouter.ai` links, plus files inside the app's `exports/` folder, can be opened from the app.
- The webview runs under a strict Content Security Policy with no remote scripts.
- README and file names from analyzed repos are treated as data; the AI prompt tells the model to ignore instructions found inside them.
