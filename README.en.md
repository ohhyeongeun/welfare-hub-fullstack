[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

# welfare-hub-fullstack (Integrated Hub for Social Enterprises and Public-Interest Practice)

An open-source full-stack web application that integrates a Rust (`axum`, `sqlx`) backend, an HTML/JS (`vite`) frontend, and Google Apps Script integration code.

## Key Features

- **Preliminary social enterprise designation and SVI self-diagnosis**: checks designation requirements, simulates SVI indicators, and assists with drafting a business plan
- **Receipt expense eligibility verification and evidence packaging**: rule-based verification and optional Gemini API integration (`GEMINI_API_KEY`)
- **Support program announcements and policy fund lookup**: integrates with the Public Data Portal API (`DATA_GO_KR_API_KEY`), with a built-in JSON fallback when it is not configured
- **Spatial analysis of regional care demand and a startup team workspace**: manages team, sponsorship, and volunteer data on SQLite/PostgreSQL
- **Google Sheets integration (`apps_script/Code.gs`)**: automatically loads diagnosis and verification records through an Apps Script web app

## Project Structure

```text
.
├── Cargo.toml                 # Rust backend dependencies and package settings
├── src/
│   ├── main.rs                # Axum API server and router (see the Drive original if a local git push is needed)
│   └── db.rs                  # SQLite / PostgreSQL integration layer
├── migrations/
│   └── 001_init.sql           # Initial database schema
├── index.html                 # Frontend web UI (see the Drive original if a local git push is needed)
├── package.json               # Vite development/build settings
├── vite.config.ts             # /api proxy settings
├── data/                      # Built-in announcement and indicator reference data
├── apps_script/
│   └── Code.gs                # Google Sheets integration script (SPREADSHEET_ID must be set)
├── .env.example               # Environment variable template
├── LICENSE                    # Apache License 2.0
└── NOTICE                     # Copyright notice
```

## Getting Started

### 1. Set environment variables

Copy `.env.example` to create a `.env` file and enter your own API keys and settings. (`.env` is included in `.gitignore` and is not committed to the repository.)

```bash
cp .env.example .env
```

Key environment variables:
- `DATA_GO_KR_API_KEY`: general authentication key for the Public Data Portal (falls back to the built-in announcement data if not set)
- `GEMINI_API_KEY`: (optional) Gemini API key (uses rule-based analysis if not set)
- `ADMIN_EMAILS`: list of administrator account emails (comma-separated, e.g. `admin@example.com`)
- `DATABASE_URL`: defaults to a SQLite database at `sqlite://data/social_hub.db`
- `HOST` / `PORT`: defaults are `127.0.0.1` / `3000`

### 2. Run the backend + web UI

```bash
cargo run
```

After starting it, open `http://127.0.0.1:3000` in your browser.

### 3. Run the frontend development server (optional)

```bash
npm install
npm run dev
```

`vite.config.ts` proxies `/api` requests to `http://127.0.0.1:3000`.

### 4. Google Apps Script integration (optional)

1. Create a Google spreadsheet and paste `apps_script/Code.gs` into **Extensions > Apps Script**.
2. Register `SPREADSHEET_ID` under **Project Settings > Script Properties**, or replace `YOUR_SPREADSHEET_ID_HERE` in the code with your own spreadsheet ID.
3. Enter the URL deployed as a web app in the frontend settings screen to connect it.

## License

This project is licensed under the **Apache License 2.0**. See the [LICENSE](LICENSE) and [NOTICE](NOTICE) files for details.
