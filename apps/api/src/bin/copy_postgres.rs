use anyhow::{Context, Result};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealStore};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

struct TableCopy {
    name: &'static str,
    time_fields: &'static [&'static str],
}

const TABLES: [TableCopy; 8] = [
    TableCopy {
        name: "tenants",
        time_fields: &["created_at"],
    },
    TableCopy {
        name: "jobs",
        time_fields: &["scheduled_at", "started_at", "completed_at", "created_at"],
    },
    TableCopy {
        name: "usage_records",
        time_fields: &["recorded_at"],
    },
    TableCopy {
        name: "products",
        time_fields: &["created_at", "updated_at", "launched_at"],
    },
    TableCopy {
        name: "product_snapshots",
        time_fields: &["captured_at"],
    },
    TableCopy {
        name: "ads",
        time_fields: &["created_at"],
    },
    TableCopy {
        name: "techniques",
        time_fields: &["created_at"],
    },
    TableCopy {
        name: "videos",
        time_fields: &["created_at", "updated_at"],
    },
];

#[tokio::main]
async fn main() -> Result<()> {
    let database_url = std::env::var("DATABASE_URL").context("Set DATABASE_URL.")?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .context("Could not connect to Postgres.")?;
    let store = SurrealStore::connect(&SurrealConfig::from_env()?)
        .await
        .context("Could not connect to SurrealDB.")?;
    for table in &TABLES {
        let copied = copy_table(&pool, &store, table).await?;
        println!("Copied {copied} rows from {}.", table.name);
    }
    Ok(())
}

async fn copy_table(pool: &PgPool, store: &SurrealStore, table: &TableCopy) -> Result<usize> {
    let query = format!("SELECT row_to_json(t) FROM {} t", table.name);
    let rows: Vec<Value> = sqlx::query_scalar(&query)
        .fetch_all(pool)
        .await
        .with_context(|| format!("Could not read the {} table.", table.name))?;
    let statement = build_copy_statement(table.time_fields);
    for row in &rows {
        let (id, content) = split_row(row)?;
        let vars = json!({ "table": table.name, "id": id, "content": content });
        store
            .run(&statement, vars)
            .await
            .with_context(|| format!("Could not copy {} row {id}.", table.name))?;
    }
    Ok(rows.len())
}

fn build_copy_statement(time_fields: &[&str]) -> String {
    let casts: Vec<String> = time_fields
        .iter()
        .map(|field| format!("{field} = IF {field} THEN <datetime>{field} ELSE NULL END"))
        .collect();
    format!(
        "UPSERT type::record($table, <uuid>$id) CONTENT $content; \
         UPDATE type::record($table, <uuid>$id) SET {};",
        casts.join(", ")
    )
}

fn split_row(row: &Value) -> Result<(String, Value)> {
    let mut content = row.clone();
    let fields = content
        .as_object_mut()
        .context("A Postgres row was not an object.")?;
    let id = fields
        .remove("id")
        .and_then(|value| value.as_str().map(str::to_string))
        .context("A Postgres row had no id.")?;
    Ok((id, content))
}
