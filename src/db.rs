//! The database connection.

use toasty::Db;
use topcoat::context::{Cx, context};

/// The local SQLite database file, created when it is first opened. Used when the
/// `DATABASE_URL` environment variable is not set.
const DEFAULT_DATABASE_URL: &str = "sqlite:data.db";

/// Opens the database at `DATABASE_URL` with every model in the application.
///
/// The tables come from migrations. After changing a model, generate a migration with
/// `cargo run -- toasty migration generate` and apply it with
/// `cargo run -- toasty migration apply`.
pub async fn connect() -> toasty::Result<Db> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_owned());
    Db::builder()
        .models(toasty::models!(crate::*))
        .connect(&url)
        .await
}

/// Clones the database handle stored in the context. The clone uses the same
/// connection pool, so it is cheap to create.
pub fn db(cx: &Cx) -> Db {
    context::<Db>(cx).clone()
}
