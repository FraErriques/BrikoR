use jiff::{ToSpan, civil::Date};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MercurioFilter {
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub row_nature: Option<String>,
    pub function_name: Option<String>,
    pub log_content_like: Option<String>,
    pub default_limit: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct MercurioLogRow {
    pub id: i64,
    pub when_time: String,
    pub row_nature: String,
    pub stack_depth: i32,
    pub function_name: String,
    pub log_content: String,
}

#[derive(Debug, Clone)]
pub struct BuiltQuery {
    pub sql: String,
    pub bind_values: Vec<String>,
}

impl MercurioFilter {
    pub fn has_any_filter(&self) -> bool {
        self.start_date.is_some()
            || self.end_date.is_some()
            || self.row_nature.as_deref().is_some_and(|s| !s.trim().is_empty())
            || self.function_name.as_deref().is_some_and(|s| !s.trim().is_empty())
            || self.log_content_like.as_deref().is_some_and(|s| !s.trim().is_empty())
    }

    /// Builds a parameterized SQL statement and ordered bind values for PostgreSQL.
    pub fn build_parameterized_sql(&self) -> BuiltQuery {
        if !self.has_any_filter() {
            let limit = self.default_limit.unwrap_or(2).max(1);
            return BuiltQuery {
                sql: "SELECT id, when_time::text, row_nature, stack_depth, function_name, log_content \
                      FROM logging.mercurio ORDER BY when_time DESC LIMIT $1;"
                    .to_owned(),
                bind_values: vec![limit.to_string()],
            };
        }

        let mut sql = String::from(
            "SELECT id, when_time::text, row_nature, stack_depth, function_name, log_content \
             FROM logging.mercurio el WHERE 1=1",
        );
        let mut binds: Vec<String> = Vec::new();
        let mut idx = 1usize;

        if let Some(start) = self.start_date {
            sql.push_str(&format!("\n  AND el.when_time >= ${}::timestamptz", idx));
            binds.push(format!("{start} 00:00:00"));
            idx += 1;
        }

        if let Some(end) = self.end_date {
            let exclusive_end = end.saturating_add(1.day());
            sql.push_str(&format!("\n  AND el.when_time < ${}::timestamptz", idx));
            binds.push(format!("{exclusive_end} 00:00:00"));
            idx += 1;
        }

        if let Some(nature) = self.row_nature.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(&format!("\n  AND el.row_nature = ${}", idx));
            binds.push(nature.to_owned());
            idx += 1;
        }

        if let Some(func) = self.function_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(&format!("\n  AND el.function_name = ${}", idx));
            binds.push(func.to_owned());
            idx += 1;
        }

        if let Some(pattern) = self
            .log_content_like
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            sql.push_str(&format!("\n  AND el.log_content LIKE ${}", idx));
            binds.push(format!("%{pattern}%"));
            let _ = idx;
        }

        sql.push_str("\nORDER BY el.when_time DESC;");

        BuiltQuery {
            sql,
            bind_values: binds,
        }
    }
}

/// Executes the query against PostgreSQL (wire your `sqlx::PgPool` or `tokio_postgres::Client`
/// here so `main.rs` only calls this function).
pub fn fetch_mercurio_logs(filter: &MercurioFilter) -> Result<Vec<MercurioLogRow>, String> {
    let query = filter.build_parameterized_sql();
    let _ = query;

    // Replace with your live PostgreSQL execution using `query.sql` and `query.bind_values`
    Ok(vec![
        MercurioLogRow {
            id: 467,
            when_time: "2026-12-04 13:31:04.000 +0100".to_string(),
            row_nature: "Rust".to_string(),
            stack_depth: 1,
            function_name: "main".to_string(),
            log_content: "namespace nesting==db.schema==logging.log".to_string(),
        },
        MercurioLogRow {
            id: 466,
            when_time: "2026-12-04 13:31:01.000 +0100".to_string(),
            row_nature: "Rust".to_string(),
            stack_depth: 1,
            function_name: "main".to_string(),
            log_content: "namespace nesting==db.schema==logging.log".to_string(),
        },
    ])
}