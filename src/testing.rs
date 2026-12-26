use std::time::Duration;

use laravel::Application;
use laravel::config::database::Source;
use laravel::db::{self, DatabaseError, DatabaseManager};
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    unrefreshed().refresh_database()
}

fn unrefreshed() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}

/// Return the name of the constraint that made the database refuse a write.
pub fn violated_constraint(error: &laravel::Error) -> Option<&str> {
    error
        .downcast_ref::<DatabaseError>()?
        .as_server_error()?
        .constraint
        .as_deref()
}

/// Run a write that the database must refuse, and return the violated constraint's name, or the
/// whole message when no constraint is named. The savepoint keeps the test's transaction usable.
pub async fn rejected_by<T>(write: impl IntoFuture<Output = laravel::Result<T>>) -> String {
    let Err(error) = db::transaction(async |_| write.await).await else {
        panic!("the database accepted a write that it must refuse");
    };

    violated_constraint(&error).map_or_else(|| error.to_string(), str::to_owned)
}

/// Run `test` on a database of its own, where writes really commit. Laravel wraps every connection
/// of a refreshed database in a transaction, so two of them never see each other's rows.
pub async fn on_own_database<T>(test: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    let mut config = db::default_connection()?.configuration().clone();
    config.source = other_database(&config.source, "postgres");
    config.max_connections = 1;
    let server = laravel::resolve::<DatabaseManager>().await?.connect(config)?;
    // Held until `server` drops, so that tests take turns with the one database.
    db::query!(server, "SELECT pg_advisory_lock(hashtext('laravel_race'))")
        .statement()
        .await?;
    db::query!(server, "DROP DATABASE IF EXISTS laravel_race WITH (FORCE)")
        .statement()
        .await?;
    db::query!(server, "CREATE DATABASE laravel_race").statement().await?;

    let app = unrefreshed()
        .with_config(|config, _| {
            let connection = config
                .database
                .connections
                .get_mut(&config.database.default)
                .expect("the default connection is configured");
            connection.source = other_database(&connection.source, "laravel_race");
        })
        .create();

    app.scope(async || {
        db::migrate().await?;
        test().await
    })
    .await
}

/// The same server's address with another database's name.
fn other_database(source: &Source, name: &str) -> Source {
    let Source::Url(url) = source else {
        panic!("tests need a DATABASE_URL");
    };
    let (address, _) = url.rsplit_once('/').expect("DATABASE_URL names a database");

    Source::Url(format!("{address}/{name}"))
}

/// Start `second` while `first` still holds its locks, and commit `first` once `second` waits for
/// one. Returns what `second` got. Call it inside [`on_own_database`].
pub async fn overlap<T, U>(
    first: impl AsyncFnOnce() -> laravel::Result<T>,
    second: impl AsyncFnOnce() -> laravel::Result<U>,
) -> laravel::Result<laravel::Result<U>> {
    let connection = db::default_connection()?;
    let mut winner = connection.begin().await?;
    winner.scope(async |_| first().await).await?;

    let (outcome, committed) = tokio::join!(connection.transaction(async |_| second().await), async {
        wait_for_blocked_write().await?;
        winner.commit().await
    });
    committed?;

    Ok(outcome)
}

async fn wait_for_blocked_write() -> laravel::Result<()> {
    const ATTEMPTS: u32 = 100;
    const PAUSE: Duration = Duration::from_millis(20);

    for _ in 0..ATTEMPTS {
        let is_blocked = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM pg_stat_activity WHERE datname = current_database() AND wait_event_type = 'Lock'
            )"
        )
        .scalar::<bool>()
        .await?;
        if is_blocked == Some(true) {
            return Ok(());
        }
        tokio::time::sleep(PAUSE).await;
    }

    panic!("the second write never waited for the first");
}

/// Run two conflicting writes at the same time, and return the constraint that refused `second`.
/// Call it inside [`on_own_database`].
pub async fn race<T, U>(
    first: impl AsyncFnOnce() -> laravel::Result<T>,
    second: impl AsyncFnOnce() -> laravel::Result<U>,
) -> laravel::Result<String> {
    let Err(error) = overlap(first, second).await? else {
        panic!("the database accepted both of two conflicting writes");
    };

    Ok(violated_constraint(&error).map_or_else(|| error.to_string(), str::to_owned))
}

/// Build an in-memory `.xlsx` workbook with one worksheet from plain string rows.
pub fn xlsx(sheet: &str, rows: &[&[&str]]) -> Vec<u8> {
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name(sheet).expect("valid worksheet name");
    for (row_index, row) in rows.iter().enumerate() {
        for (column_index, value) in row.iter().enumerate() {
            worksheet
                .write_string(row_index as u32, column_index as u16, *value)
                .expect("valid worksheet cell");
        }
    }
    workbook.save_to_buffer().expect("in-memory workbook")
}
