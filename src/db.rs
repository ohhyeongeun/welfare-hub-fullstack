use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{PgPool, Row, SqlitePool};
use std::env;

const MIGRATION_SQL: &str = include_str!("../migrations/001_init.sql");

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbTeamRecord {
    pub id: String,
    pub name: String,
    pub category: String,
    pub target_district: String,
    pub created_at: String,
}

#[derive(Clone)]
pub enum DbBackend {
    Sqlite(SqlitePool),
    Postgres(PgPool),
    JsonFallback,
}

impl DbBackend {
    pub async fn connect_from_env() -> Self {
        let raw_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/social_hub.db?mode=rwc".to_string());
        let url = raw_url.trim();

        if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            match PgPoolOptions::new().max_connections(10).connect(url).await {
                Ok(pool) => {
                    let backend = DbBackend::Postgres(pool);
                    if let Err(err) = backend.init_schema().await {
                        eprintln!("PostgreSQL 스키마 초기화 실패 (JSON 폴백 전환): {err}");
                        return DbBackend::JsonFallback;
                    }
                    return backend;
                }
                Err(err) => {
                    eprintln!("PostgreSQL 연결 실패 (JSON 폴백 전환): {err}");
                    return DbBackend::JsonFallback;
                }
            }
        }

        match SqlitePoolOptions::new().max_connections(5).connect(url).await {
            Ok(pool) => {
                let backend = DbBackend::Sqlite(pool);
                if let Err(err) = backend.init_schema().await {
                    eprintln!("SQLite 스키마 초기화 실패 (JSON 폴백 전환): {err}");
                    return DbBackend::JsonFallback;
                }
                backend
            }
            Err(err) => {
                eprintln!("SQLite 연결 실패 (JSON 폴백 전환): {err}");
                DbBackend::JsonFallback
            }
        }
    }

    pub fn engine_label(&self) -> &'static str {
        match self {
            DbBackend::Sqlite(_) => "SQLite",
            DbBackend::Postgres(_) => "PostgreSQL",
            DbBackend::JsonFallback => "JSON Fallback",
        }
    }

    pub fn is_relational(&self) -> bool {
        !matches!(self, DbBackend::JsonFallback)
    }

    async fn init_schema(&self) -> Result<(), sqlx::Error> {
        let statements = MIGRATION_SQL
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("--"));

        for stmt in statements {
            match self {
                DbBackend::Sqlite(pool) => {
                    sqlx::query(stmt).execute(pool).await?;
                }
                DbBackend::Postgres(pool) => {
                    sqlx::query(stmt).execute(pool).await?;
                }
                DbBackend::JsonFallback => {}
            }
        }
        Ok(())
    }

    pub async fn upsert_team(&self, team: &DbTeamRecord) -> Result<(), sqlx::Error> {
        let sql = "INSERT INTO teams (id, name, category, target_district, created_at)
                   VALUES ($1, $2, $3, $4, $5)
                   ON CONFLICT (id) DO UPDATE SET
                     name = EXCLUDED.name,
                     category = EXCLUDED.category,
                     target_district = EXCLUDED.target_district";
        match self {
            DbBackend::Sqlite(pool) => {
                sqlx::query(sql)
                    .bind(&team.id)
                    .bind(&team.name)
                    .bind(&team.category)
                    .bind(&team.target_district)
                    .bind(&team.created_at)
                    .execute(pool)
                    .await?;
            }
            DbBackend::Postgres(pool) => {
                sqlx::query(sql)
                    .bind(&team.id)
                    .bind(&team.name)
                    .bind(&team.category)
                    .bind(&team.target_district)
                    .bind(&team.created_at)
                    .execute(pool)
                    .await?;
            }
            DbBackend::JsonFallback => {}
        }
        Ok(())
    }

    pub async fn list_teams(&self) -> Option<Vec<DbTeamRecord>> {
        let sql = "SELECT id, name, category, target_district, created_at FROM teams ORDER BY created_at ASC";
        match self {
            DbBackend::Sqlite(pool) => {
                let rows = sqlx::query(sql).fetch_all(pool).await.ok()?;
                Some(
                    rows.into_iter()
                        .map(|r| DbTeamRecord {
                            id: r.get("id"),
                            name: r.get("name"),
                            category: r.get("category"),
                            target_district: r.get("target_district"),
                            created_at: r.get("created_at"),
                        })
                        .collect(),
                )
            }
            DbBackend::Postgres(pool) => {
                let rows = sqlx::query(sql).fetch_all(pool).await.ok()?;
                Some(
                    rows.into_iter()
                        .map(|r| DbTeamRecord {
                            id: r.get("id"),
                            name: r.get("name"),
                            category: r.get("category"),
                            target_district: r.get("target_district"),
                            created_at: r.get("created_at"),
                        })
                        .collect(),
                )
            }
            DbBackend::JsonFallback => None,
        }
    }

    pub async fn insert_expense(
        &self,
        id: &str,
        team_id: &str,
        description: &str,
        amount: i64,
        category: &str,
        project: &str,
        spent_at: &str,
    ) -> Result<(), sqlx::Error> {
        let sql = "INSERT INTO expenses (id, team_id, description, amount, category, project, spent_at)
                   VALUES ($1, $2, $3, $4, $5, $6, $7)
                   ON CONFLICT (id) DO NOTHING";
        match self {
            DbBackend::Sqlite(pool) => {
                sqlx::query(sql)
                    .bind(id)
                    .bind(team_id)
                    .bind(description)
                    .bind(amount)
                    .bind(category)
                    .bind(project)
                    .bind(spent_at)
                    .execute(pool)
                    .await?;
            }
            DbBackend::Postgres(pool) => {
                sqlx::query(sql)
                    .bind(id)
                    .bind(team_id)
                    .bind(description)
                    .bind(amount)
                    .bind(category)
                    .bind(project)
                    .bind(spent_at)
                    .execute(pool)
                    .await?;
            }
            DbBackend::JsonFallback => {}
        }
        Ok(())
    }
}
