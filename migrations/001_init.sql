-- 청주대 예비사회적기업 실무 허브 · 다중 창업팀 동시 운영 스키마 (SQLite / PostgreSQL 공용)

CREATE TABLE IF NOT EXISTS teams (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    target_district TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS users (
    id BIGINT PRIMARY KEY,
    team_id TEXT NOT NULL DEFAULT 'team-cju-care',
    name TEXT NOT NULL,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'user',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS expenses (
    id TEXT PRIMARY KEY,
    team_id TEXT NOT NULL DEFAULT 'team-cju-care',
    description TEXT NOT NULL,
    amount BIGINT NOT NULL,
    category TEXT NOT NULL,
    project TEXT NOT NULL,
    spent_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS svi_diagnoses (
    id TEXT PRIMARY KEY,
    team_id TEXT NOT NULL DEFAULT 'team-cju-care',
    beneficiary TEXT NOT NULL,
    recommended_type TEXT NOT NULL,
    score INTEGER NOT NULL,
    summary TEXT NOT NULL,
    created_at TEXT NOT NULL
);
