use std::sync::{Arc, Mutex};

use kemable_core::CallOptions;
use kemable_core::registry::DriverRegistry;
use kemable_core::sql::{SqlGrammar, split};
use kemable_driver_mssql::MssqlDriver;
use kemable_driver_postgres::PostgresDriver;
use serde_json::Value as Json;
use tauri::ipc::{Channel, InvokeResponseBody};
use tokio_util::sync::CancellationToken;

use crate::run::{self, Run, Statement};
use crate::state::{AppState, OpenServer};

/// Runs `script` the way `run_query` does and returns its events as JSON.
async fn run_script(state: &Arc<AppState>, server: &Arc<OpenServer>, script: &str, grammar: SqlGrammar) -> Vec<Json> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let collected = Arc::clone(&events);
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            collected
                .lock()
                .unwrap()
                .push(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let statements = crate::run::statements_to_run(script, split(script, grammar), Some(grammar), true)
        .iter()
        .map(|span| Statement {
            text: span.text(script).to_owned(),
            kind: span.kind,
        })
        .collect();
    let run = Run {
        id: 1,
        server: Arc::clone(server),
        database: None,
        grammar: Some(grammar),
        statements,
        follow_created_database: true,
        row_limit: Some(500_000),
        record: false,
        cancel: CancellationToken::new(),
        channel,
    };
    run::execute(Arc::clone(state), run).await;
    events.lock().unwrap().clone()
}

fn of_type<'a>(events: &'a [Json], kind: &str) -> Vec<&'a Json> {
    events.iter().filter(|event| event["type"] == kind).collect()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn a_script_runs_on_in_the_database_it_creates() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state
        .registry
        .get("postgres")
        .cloned()
        .expect("the driver is registered");
    let first = driver
        .connect(&config, CallOptions::default())
        .await
        .expect("the server accepts the connection");
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let home = server.home.clone();
    let created = format!("kemable_follow_{}", std::process::id());

    let script = format!(
        "CREATE DATABASE {upper};\n\
         create table followed (x int);\n\
         select to_regclass('public.followed') is not null as here;\n\
         \\c {home}\n\
         select to_regclass('public.followed') is null as not_here;\n\
         drop database {created};",
        upper = created.to_uppercase(),
    );
    let events = run_script(&state, &server, &script, SqlGrammar::Postgres).await;

    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");
    let switches: Vec<_> = of_type(&events, "databaseChanged")
        .iter()
        .map(|event| {
            (
                event["statement"].as_u64().unwrap(),
                event["database"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    // The unquoted name folds to lower case, as PostgreSQL does.
    assert_eq!(switches, [(0, created.clone()), (3, home.clone())]);

    // Each check read one boolean: the table is in the new database, not the home one.
    let answers: Vec<_> = of_type(&events, "setStarted")
        .iter()
        .map(|event| {
            let store = state.result(event["result"].as_u64().unwrap()).unwrap();
            store.cell_text(0, 0).unwrap()
        })
        .collect();
    assert_eq!(answers, [Some("true".to_owned()), Some("true".to_owned())]);
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn a_sql_server_script_follows_create_database_and_use() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().expect("the driver is registered");
    let first = driver
        .connect(&config, CallOptions::default())
        .await
        .expect("the server accepts the connection");
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let created = format!("kemable_follow_{}", std::process::id());

    // GO splits the batches; the table lands in the new database, then
    // USE master moves back and the drop is not refused by our own session.
    let script = format!(
        "CREATE DATABASE [{created}]\nGO\n\
         create table followed (x int)\nGO\n\
         select db_name()\nGO\n\
         use master\nGO\n\
         select case when db_id('{created}') is not null then 1 else 0 end\nGO\n\
         drop database [{created}]"
    );
    let events = run_script(&state, &server, &script, SqlGrammar::SqlServer).await;

    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");
    let switches: Vec<_> = of_type(&events, "databaseChanged")
        .iter()
        .map(|event| event["database"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(switches, [created.clone(), "master".to_owned()]);
    let answers: Vec<_> = of_type(&events, "setStarted")
        .iter()
        .map(|event| {
            state
                .result(event["result"].as_u64().unwrap())
                .unwrap()
                .cell_text(0, 0)
                .unwrap()
        })
        .collect();
    assert_eq!(answers, [Some(created.clone()), Some("1".to_owned())]);
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn a_use_inside_a_sql_server_batch_leaves_the_first_database_where_it_was() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().expect("the driver is registered");
    let first = driver
        .connect(&config, CallOptions::default())
        .await
        .expect("the server accepts the connection");
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let home = server.home.clone();
    assert_ne!(home, "tempdb", "the test needs a login whose database is not tempdb");

    // The USE is not the batch's first word: only the server can tell it moved.
    let events = run_script(
        &state,
        &server,
        "select 1;\nuse tempdb;\nselect db_name()",
        SqlGrammar::SqlServer,
    )
    .await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");
    let switches: Vec<_> = of_type(&events, "databaseChanged")
        .iter()
        .map(|event| event["database"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(switches, ["tempdb".to_owned()]);
    assert_eq!(first_rows(&state, &events)[1], [Some("tempdb".to_owned())]);

    // The home session, which the tree and table tabs use, is still in its own database.
    let after = run_script(&state, &server, "select db_name()", SqlGrammar::SqlServer).await;
    assert_eq!(first_rows(&state, &after), [vec![Some(home.clone())]]);
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn a_sql_server_batch_that_creates_a_database_runs_the_rest_in_it() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().expect("the driver is registered");
    let first = driver
        .connect(&config, CallOptions::default())
        .await
        .expect("the server accepts the connection");
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let created = format!("kemable_batch_{}", std::process::id());

    // One batch, no GO, as a selection run with Ctrl+Enter sends it.
    let script = format!(
        "CREATE DATABASE [{created}];
  create table bang_thu (id int);
  select db_name(), case when object_id('bang_thu') is not null then 1 else 0 end
GO
         use master
GO
         drop database [{created}]"
    );
    let events = run_script(&state, &server, &script, SqlGrammar::SqlServer).await;

    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");
    let switches: Vec<_> = of_type(&events, "databaseChanged")
        .iter()
        .map(|event| event["database"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(switches, [created.clone(), "master".to_owned()]);
    assert_eq!(
        first_rows(&state, &events),
        [vec![Some(created.clone()), Some("1".to_owned())]]
    );
    server.close().await;
}

/// The first row's cells of each result set the events started.
fn first_rows(state: &AppState, events: &[Json]) -> Vec<Vec<Option<String>>> {
    of_type(events, "setStarted")
        .iter()
        .map(|event| {
            state
                .result(event["result"].as_u64().unwrap())
                .unwrap()
                .row_texts(0)
                .unwrap_or_default()
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn a_sorted_statement_runs_on_postgres_and_orders_before_the_limit() {
    use kemable_core::sql::{SortColumn, sorted_statement};
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));

    // m descending, then n: the LIMIT now takes the five rows that order first.
    let original = "select g as n, g % 3 as m from generate_series(1, 9) g limit 5 -- five rows";
    let keys = [
        SortColumn {
            column: 1,
            descending: true,
        },
        SortColumn {
            column: 0,
            descending: false,
        },
    ];
    let sql =
        sorted_statement(original, SqlGrammar::Postgres, &["n".into(), "m".into()], &keys).expect("it can run again");
    let events = run_script(&state, &server, &sql, SqlGrammar::Postgres).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{sql}\n{events:#?}");
    assert_eq!(
        first_rows(&state, &events),
        [vec![Some("2".to_owned()), Some("2".to_owned())]]
    );
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn a_sorted_statement_runs_on_sql_server_with_top_and_option() {
    use kemable_core::sql::{SortColumn, sorted_statement};
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));

    let original =
        "SELECT TOP 3 n, n % 2 AS parity FROM (VALUES (1), (2), (3), (4)) AS v(n) ORDER BY n OPTION (RECOMPILE)";
    let keys = [SortColumn {
        column: 0,
        descending: true,
    }];
    let sql = sorted_statement(original, SqlGrammar::SqlServer, &["n".into(), "parity".into()], &keys)
        .expect("it can run again");
    let events = run_script(&state, &server, &sql, SqlGrammar::SqlServer).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{sql}\n{events:#?}");
    assert_eq!(
        first_rows(&state, &events),
        [vec![Some("4".to_owned()), Some("0".to_owned())]]
    );
    server.close().await;
}

/// The same table on each engine, read through the statements a table tab
/// writes (docs/decisions/0006-table-browsing.md). The expected rows are
/// worked out here, so a wrong page or count on any engine fails.
async fn browse_checks(state: &Arc<AppState>, server: &Arc<OpenServer>, grammar: SqlGrammar) {
    use kemable_core::catalog::TableRef;
    use kemable_core::sql::{BrowseQuery, BrowseSort, Filter, FilterOp, count_statement, page_statement};

    let name = format!("kemable_browse_{}", std::process::id());
    let code = |id: u32| {
        if id == 7 {
            "50%_off".to_owned()
        } else {
            format!("C-{id:02}")
        }
    };
    let total = |id: u32| (id * 37) % 100;
    let rows: Vec<String> = (1..=25)
        .map(|id| {
            let note = if id % 5 == 0 {
                "NULL".to_owned()
            } else {
                format!("'n{id}'")
            };
            format!("({id}, '{}', {}, {note})", code(id), total(id))
        })
        .collect();
    let text_type = if grammar == SqlGrammar::SqlServer {
        "nvarchar(50)"
    } else {
        "varchar(50)"
    };
    let setup = format!(
        "create table {name} (id int primary key, code {text_type} not null, total decimal(10, 2) not null, note {text_type});\n\
         insert into {name} values {};",
        rows.join(", ")
    );
    let events = run_script(state, server, &setup, grammar).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");

    let query = |filters: Vec<Filter>| BrowseQuery {
        table: TableRef {
            schema: None,
            name: name.clone(),
        },
        filters,
        match_any: false,
        sort: Vec::new(),
        key: vec!["id".into()],
        offset: 0,
        limit: 100,
    };
    let filter = |column: &str, op: FilterOp, value: &str, second: &str| Filter {
        column: column.into(),
        op,
        value: value.into(),
        second: second.into(),
    };
    let count = |browse: BrowseQuery| {
        let sql = count_statement(grammar, &browse).expect("a count statement");
        async move {
            let events = run_script(state, server, &sql, grammar).await;
            assert!(of_type(&events, "statementFailed").is_empty(), "{sql}\n{events:#?}");
            first_rows(state, &events)[0][0].clone().unwrap_or_default()
        }
    };

    let cases: Vec<(Vec<Filter>, usize)> = vec![
        (vec![filter("code", FilterOp::Contains, "%_", "")], 1),
        (vec![filter("code", FilterOp::Contains, "c-1", "")], 10),
        (vec![filter("note", FilterOp::IsNull, "", "")], 5),
        (vec![filter("id", FilterOp::Equals, "7", "")], 1),
        (vec![filter("id", FilterOp::In, "3, 4, 99", "")], 2),
        (vec![filter("code", FilterOp::Equals, "O'x", "")], 0),
        (vec![filter("", FilterOp::Raw, "id % 2 = 0 -- even", "")], 12),
        (
            vec![
                filter("total", FilterOp::Between, "20", "40"),
                filter("code", FilterOp::StartsWith, "C-1", ""),
            ],
            (10..=19).filter(|id| (20..=40).contains(&total(*id))).count(),
        ),
    ];
    for (filters, expected) in cases {
        let shown = format!("{filters:?}");
        assert_eq!(count(query(filters)).await, expected.to_string(), "{grammar:?} {shown}");
    }

    // The second page of five, by total descending, ties broken by id.
    let mut order: Vec<u32> = (1..=25).collect();
    order.sort_by_key(|id| (std::cmp::Reverse(total(*id)), *id));
    let mut page = query(Vec::new());
    page.sort = vec![BrowseSort {
        column: "total".into(),
        descending: true,
    }];
    page.offset = 5;
    page.limit = 5;
    let sql = page_statement(grammar, &page).expect("a page statement");
    let events = run_script(state, server, &sql, grammar).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{sql}\n{events:#?}");
    let finished = of_type(&events, "setFinished");
    assert_eq!(finished[0]["total"], 5, "{grammar:?}");
    let first = first_rows(state, &events)[0][0].clone();
    assert_eq!(first, Some(order[5].to_string()), "{grammar:?}\n{sql}");

    run_script(state, server, &format!("drop table {name};"), grammar).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_table_tab_pages_and_filters_on_sqlite() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let driver = state.registry.get("sqlite").cloned().unwrap();
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    browse_checks(&state, &server, SqlGrammar::Sqlite).await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn a_table_tab_pages_and_filters_on_postgres() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    browse_checks(&state, &server, SqlGrammar::Postgres).await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn a_table_tab_pages_and_filters_on_sql_server() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    browse_checks(&state, &server, SqlGrammar::SqlServer).await;
    server.close().await;
}

/// Completion read through the app's catalog cache from a real catalog
/// (docs/decisions/0007-autocomplete.md).
async fn completion_checks(state: &Arc<AppState>, server: &Arc<OpenServer>, grammar: SqlGrammar, schema: &str) {
    use kemable_core::sql::{completion_context, completions};

    let suffix = std::process::id();
    let orders = format!("pc_orders_{suffix}");
    let customers = format!("pc_customers_{suffix}");
    let (spaced, text_type) = match grammar {
        SqlGrammar::SqlServer => ("[Total Amount]", "nvarchar(50)"),
        SqlGrammar::Postgres | SqlGrammar::Sqlite => ("\"Total Amount\"", "varchar(50)"),
    };
    let setup = format!(
        "create table {customers} (id int primary key, full_name {text_type});\n\
         create table {orders} (id int primary key, customer_id int, {spaced} decimal(10, 2));"
    );
    let events = run_script(state, server, &setup, grammar).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");

    let labels = |text: String| {
        let session = Arc::clone(server);
        async move {
            let cursor = text.find('|').unwrap_or(text.len());
            let text = text.replacen('|', "", 1);
            let context = completion_context(&text, cursor, grammar).expect("a context");
            let session = session.session(None, &CallOptions::default()).await.expect("a session");
            let view = state.catalog.view(7, None, session, &context).await;
            completions(&context, &view, grammar)
                .into_iter()
                .map(|item| (item.label, item.apply))
                .collect::<Vec<_>>()
        }
    };

    let tables = labels("select * from |".to_owned()).await;
    for name in [&orders, &customers] {
        assert!(tables.iter().any(|(label, _)| label == name), "{grammar:?} {tables:?}");
    }
    let qualified = labels(format!("select * from {schema}.|")).await;
    assert!(
        qualified.iter().any(|(label, _)| *label == orders),
        "{grammar:?} {qualified:?}"
    );

    let aliased = labels(format!("select o.| from {orders} o")).await;
    let names: Vec<&str> = aliased.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(names, ["id", "customer_id", "Total Amount"], "{grammar:?}");
    assert_eq!(aliased[2].1, spaced, "{grammar:?}");

    let joined = labels(format!(
        "select | from {orders} o join {customers} c on c.id = o.customer_id"
    ))
    .await;
    let names: Vec<&str> = joined.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(
        names,
        ["id", "customer_id", "Total Amount", "full_name", "o", "c"],
        "{grammar:?}"
    );

    // A table made after the first lookup shows once the catalog is forgotten, as after a run.
    let later = format!("pc_later_{suffix}");
    run_script(state, server, &format!("create table {later} (x int);"), grammar).await;
    let before = labels("select * from |".to_owned()).await;
    assert!(
        !before.iter().any(|(label, _)| *label == later),
        "{grammar:?}: the cache keeps the first read"
    );
    state.catalog.forget(7);
    let after = labels("select * from |".to_owned()).await;
    assert!(after.iter().any(|(label, _)| *label == later), "{grammar:?} {after:?}");

    run_script(
        state,
        server,
        &format!("drop table {orders};\ndrop table {customers};\ndrop table {later};"),
        grammar,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn completion_reads_the_sqlite_catalog() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let driver = state.registry.get("sqlite").cloned().unwrap();
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    completion_checks(&state, &server, SqlGrammar::Sqlite, "main").await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn completion_reads_the_postgres_catalog() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    completion_checks(&state, &server, SqlGrammar::Postgres, "public").await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn completion_reads_the_sql_server_catalog() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    completion_checks(&state, &server, SqlGrammar::SqlServer, "dbo").await;
    server.close().await;
}

/// A table tab's edits on each engine: from the page's rows to the statements
/// to the saved table, and a save that names a gone row changing nothing
/// (docs/decisions/0010-editing-rows.md).
async fn edit_checks(state: &Arc<AppState>, server: &Arc<OpenServer>, grammar: SqlGrammar) {
    use crate::commands::{CellEdit, EditRequest, RowUpdate, edit_statements};
    use kemable_core::ErrorCode;
    use kemable_core::catalog::TableRef;
    use kemable_core::sql::NewValue;

    let name = format!("kemable_edit_{}", std::process::id());
    let text_type = if grammar == SqlGrammar::SqlServer {
        "nvarchar(50)"
    } else {
        "varchar(50)"
    };
    let setup = format!(
        "create table {name} (id int primary key, name {text_type}, qty int);\n\
         insert into {name} values (1, 'a', 1), (2, 'b', 2), (3, 'c', 3);"
    );
    let events = run_script(state, server, &setup, grammar).await;
    assert!(of_type(&events, "statementFailed").is_empty(), "{events:#?}");
    let page = run_script(state, server, &format!("select * from {name} order by id"), grammar).await;
    let result = of_type(&page, "setStarted")[0]["result"].as_u64().unwrap();

    let text = |value: &str| NewValue::Text(value.to_owned());
    let request = |updates: Vec<RowUpdate>, deletes: Vec<u64>, inserts: Vec<Vec<CellEdit>>| EditRequest {
        result,
        table: TableRef {
            schema: None,
            name: name.clone(),
        },
        key: vec!["id".into()],
        updates,
        deletes,
        inserts,
    };
    let session = server.session(None, &CallOptions::default()).await.unwrap();
    let rows = |sql: String| async move {
        let events = run_script(state, server, &sql, grammar).await;
        let result = of_type(&events, "setStarted")[0]["result"].as_u64().unwrap();
        let store = state.result(result).unwrap();
        (0..store.state().total_rows)
            .map(|row| store.row_texts(row).unwrap_or_default())
            .collect::<Vec<_>>()
    };
    let cells = |values: &[Option<&str>]| values.iter().map(|value| value.map(str::to_owned)).collect::<Vec<_>>();

    let saved = request(
        vec![RowUpdate {
            row: 0,
            cells: vec![
                CellEdit {
                    column: 1,
                    value: text("A'1 chào"),
                },
                CellEdit {
                    column: 2,
                    value: NewValue::Null,
                },
            ],
        }],
        vec![1],
        vec![vec![
            CellEdit {
                column: 0,
                value: text("4"),
            },
            CellEdit {
                column: 1,
                value: text("d"),
            },
            CellEdit {
                column: 2,
                value: NewValue::Default,
            },
        ]],
    );
    let statements = edit_statements(state, grammar, &saved).unwrap();
    assert_eq!(statements.len(), 3, "{statements:#?}");
    session
        .apply_edits(&statements, CallOptions::default())
        .await
        .unwrap_or_else(|error| panic!("{grammar:?}: {error:?}\n{statements:#?}"));
    assert_eq!(
        rows(format!("select id, name, qty from {name} order by id")).await,
        [
            cells(&[Some("1"), Some("A'1 chào"), None]),
            cells(&[Some("3"), Some("c"), Some("3")]),
            cells(&[Some("4"), Some("d"), None]),
        ],
        "{grammar:?}"
    );

    // Row 1 of the page (id 2) is gone now: the update before it is rolled back too.
    let gone = request(
        vec![
            RowUpdate {
                row: 2,
                cells: vec![CellEdit {
                    column: 1,
                    value: text("changed"),
                }],
            },
            RowUpdate {
                row: 1,
                cells: vec![CellEdit {
                    column: 1,
                    value: text("x"),
                }],
            },
        ],
        Vec::new(),
        Vec::new(),
    );
    let statements = edit_statements(state, grammar, &gone).unwrap();
    let error = session.apply_edits(&statements, CallOptions::default()).await.err();
    assert_eq!(error.map(|error| error.code), Some(ErrorCode::RowGone), "{grammar:?}");
    assert_eq!(
        rows(format!("select name from {name} where id = 3")).await,
        [cells(&[Some("c")])],
        "{grammar:?}: nothing was saved"
    );
    // The session is out of the transaction: the next run works.
    let after = run_script(state, server, &format!("drop table {name};"), grammar).await;
    assert!(of_type(&after, "statementFailed").is_empty(), "{after:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_save_on_sqlite() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let driver = state.registry.get("sqlite").cloned().unwrap();
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    edit_checks(&state, &server, SqlGrammar::Sqlite).await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn edits_save_on_postgres() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    edit_checks(&state, &server, SqlGrammar::Postgres).await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn edits_save_on_sql_server() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    edit_checks(&state, &server, SqlGrammar::SqlServer).await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_test_connection_reports_the_server_and_keeps_nothing_open() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_driver_sqlite::SqliteDriver;
    let state = AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver)));
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let tested = crate::commands::try_connection(&state.registry, &config).await.unwrap();
    let json = serde_json::to_value(&tested).unwrap();
    assert!(
        json["serverVersion"]
            .as_str()
            .is_some_and(|version| !version.is_empty())
    );
    // SQLite has no databases to count.
    assert!(json["databases"].is_null());
    assert!(state.server(1).is_err(), "a test registers no server");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_test_connection_fails_with_the_drivers_code() {
    use kemable_core::ErrorCode;
    use kemable_core::config::{ConnectionConfig, Secret, Target, TlsMode};
    let state = AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver)));
    let mut config = ConnectionConfig {
        engine: "postgres".into(),
        // Port 1 on this machine refuses at once.
        target: Target::Network {
            host: "127.0.0.1".into(),
            port: Some(1),
            user: Some("nobody".into()),
            password: Secret::new("x"),
            database: None,
            tls: TlsMode::Disable,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let refused = crate::commands::try_connection(&state.registry, &config)
        .await
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Connect);

    config.engine = "nosuch".into();
    let unknown = crate::commands::try_connection(&state.registry, &config)
        .await
        .unwrap_err();
    assert_eq!(unknown.code, ErrorCode::Unsupported);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_forms_database_list_says_why_it_has_none() {
    use kemable_core::ErrorCode;
    use kemable_core::config::{ConnectionConfig, Secret, Target, TlsMode};
    use kemable_driver_sqlite::SqliteDriver;
    let state = AppState::new(
        DriverRegistry::new()
            .with(Arc::new(PostgresDriver))
            .with(Arc::new(SqliteDriver)),
    );
    // A server that refuses: the picker shows the driver's code, not an empty list.
    let refused = ConnectionConfig {
        engine: "postgres".into(),
        target: Target::Network {
            host: "127.0.0.1".into(),
            port: Some(1),
            user: Some("nobody".into()),
            password: Secret::new("x"),
            database: None,
            tls: TlsMode::Disable,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let error = crate::commands::form_databases(&state.registry, &refused)
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Connect);

    // An engine without databases connects, says so, and keeps nothing open.
    let file = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let error = crate::commands::form_databases(&state.registry, &file)
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Unsupported);
    assert!(state.server(1).is_err(), "listing registers no server");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_script_file_saves_back_in_the_encoding_it_was_read_in() {
    use kemable_core::text_file::{LineEnding, TextEncoding};
    let folder = std::env::temp_dir().join(format!("kemable-script-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("tạo bảng.sql");
    let path_text = path.to_string_lossy().into_owned();
    // SSMS's UTF-16 with CRLF.
    let original: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain("select N'ký'\r\nGO\r\n".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    std::fs::write(&path, &original).unwrap();

    let read = crate::commands::read_text_file(path_text.clone()).await.unwrap();
    assert_eq!(read.text, "select N'ký'\nGO\n");
    assert_eq!(
        (read.encoding, read.line_ending),
        (TextEncoding::Utf16Le, LineEnding::Crlf)
    );

    crate::commands::write_text_file(
        path_text.clone(),
        format!("{}select 2\n", read.text),
        read.encoding,
        read.line_ending,
    )
    .await
    .unwrap();
    let written = std::fs::read(&path).unwrap();
    let expected: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(
            "select N'ký'\r\nGO\r\nselect 2\r\n"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        )
        .collect();
    assert_eq!(written, expected);
    assert!(
        !folder.join("tạo bảng.kemable-save.tmp").exists(),
        "no temporary file is left"
    );

    let missing = crate::commands::read_text_file(folder.join("gone.sql").to_string_lossy().into_owned())
        .await
        .unwrap_err();
    assert_eq!(missing.code, kemable_core::ErrorCode::Io);
    let _ = std::fs::remove_dir_all(&folder);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_names_its_table_and_brings_its_where_as_filters() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let driver = state.registry.get("sqlite").cloned().unwrap();
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let events = run_script(
        &state,
        &server,
        "create table customer (id integer primary key, city text);\n\
         insert into customer (city) values ('Miami'), ('Hà Nội');\n\
         select * from customer c where c.city = 'Hà Nội';\n\
         select city, count(*) from customer group by city;",
        SqlGrammar::Sqlite,
    )
    .await;
    let sets: Vec<u64> = of_type(&events, "setStarted")
        .iter()
        .map(|event| event["result"].as_u64().unwrap())
        .collect();
    assert_eq!(sets.len(), 2);

    let source = crate::commands::source_of(&state, sets[0]).unwrap();
    let json = serde_json::to_value(&source).unwrap();
    assert_eq!(json["table"]["name"], "customer");
    assert_eq!(json["filters"][0]["column"], "city");
    assert_eq!(json["filters"][0]["op"], "equals");
    assert_eq!(json["filters"][0]["value"], "Hà Nội");
    assert_eq!(json["whereLeft"], false);
    // A grouped result is no table's rows.
    assert!(crate::commands::source_of(&state, sets[1]).is_none());
    server.close().await;
}

/// A SQLite file in the temp folder, removed at the end, as one open server.
async fn sqlite_server(state: &Arc<AppState>, name: &str) -> (Arc<OpenServer>, std::path::PathBuf) {
    use kemable_core::config::{ConnectionConfig, Target};
    let folder = std::env::temp_dir().join(format!("kemable-jobs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let driver = state.registry.get("sqlite").cloned().unwrap();
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: folder.join("data.db"),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    (Arc::new(OpenServer::new(driver, config, first, "test".into())), folder)
}

/// The events of a job, collected until it ends.
fn job_channel() -> (Channel<crate::jobs::JobEvent>, Arc<Mutex<Vec<Json>>>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let collected = Arc::clone(&events);
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            collected
                .lock()
                .unwrap()
                .push(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    (channel, events)
}

/// The rows of a SQLite table numbered from 1 with no gaps: one past the last rowid, less one.
async fn count(server: &Arc<OpenServer>, table: &str) -> i64 {
    let session = server.session(None, &CallOptions::default()).await.unwrap();
    let table = kemable_core::catalog::TableRef {
        schema: None,
        name: table.into(),
    };
    crate::jobs::key_start(&session, SqlGrammar::Sqlite, &table, "rowid")
        .await
        .unwrap()
        - 1
}

#[tokio::test(flavor = "multi_thread")]
async fn import_generate_and_export_move_rows_and_a_cancel_leaves_nothing() {
    use kemable_core::catalog::TableRef;
    use kemable_core::export::{ExportFormat, ExportOptions};
    use kemable_core::import::NewColumn;
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let (server, folder) = sqlite_server(&state, "all").await;
    run_script(
        &state,
        &server,
        "create table khach (id integer primary key, ma text not null, ten text, so_du real)",
        SqlGrammar::Sqlite,
    )
    .await;
    let session = server.session(None, &CallOptions::default()).await.unwrap();
    let khach = TableRef {
        schema: None,
        name: "khach".into(),
    };

    // Import into the table: fields by name, a field it lacks left out, codes keep their zeros.
    let csv = "Ma;TEN;ghi_chu;so_du\r\n01121212;\"Nguyễn \"\"An\"\"\";x;12.5\r\n02;Bình;;\r\n";
    let columns = session.fetch_columns(&khach, CallOptions::default()).await.unwrap();
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    let id = state.add_run(cancel.clone());
    crate::jobs::run_import(
        Arc::clone(&state),
        crate::jobs::ImportJob {
            id,
            session: Arc::clone(&session),
            grammar: SqlGrammar::Sqlite,
            transactional: true,
            text: csv.into(),
            options: crate::jobs::CsvOptions {
                delimiter: ';',
                header: true,
                empty_is_null: true,
            },
            target: crate::jobs::ImportTarget::Existing { table: khach.clone() },
            columns,
            cancel,
            channel,
        },
    )
    .await;
    let last = events.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last["type"], "finished", "{last}");
    assert_eq!(last["rows"], 2);
    assert_eq!(count(&server, "khach").await, 2);

    // Into a new table: it is made first, in the same transaction.
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    let id = state.add_run(cancel.clone());
    crate::jobs::run_import(
        Arc::clone(&state),
        crate::jobs::ImportJob {
            id,
            session: Arc::clone(&session),
            grammar: SqlGrammar::Sqlite,
            transactional: true,
            text: "a,b\n1,x\n2,y\n3,z\n".into(),
            options: crate::jobs::CsvOptions {
                delimiter: ',',
                header: true,
                empty_is_null: true,
            },
            target: crate::jobs::ImportTarget::New {
                table: TableRef {
                    schema: None,
                    name: "moi".into(),
                },
                columns: vec![
                    NewColumn {
                        name: "a".into(),
                        type_name: "INTEGER".into(),
                    },
                    NewColumn {
                        name: "b".into(),
                        type_name: "TEXT".into(),
                    },
                ],
            },
            columns: Vec::new(),
            cancel,
            channel,
        },
    )
    .await;
    assert_eq!(events.lock().unwrap().last().unwrap()["rows"], 3);
    assert_eq!(count(&server, "moi").await, 3);

    // A cancelled import rolls back: the new table is not there.
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let id = state.add_run(cancel.clone());
    crate::jobs::run_import(
        Arc::clone(&state),
        crate::jobs::ImportJob {
            id,
            session: Arc::clone(&session),
            grammar: SqlGrammar::Sqlite,
            transactional: true,
            text: "a\n1\n".into(),
            options: crate::jobs::CsvOptions {
                delimiter: ',',
                header: true,
                empty_is_null: true,
            },
            target: crate::jobs::ImportTarget::New {
                table: TableRef {
                    schema: None,
                    name: "bo_di".into(),
                },
                columns: vec![NewColumn {
                    name: "a".into(),
                    type_name: "INTEGER".into(),
                }],
            },
            columns: Vec::new(),
            cancel,
            channel,
        },
    )
    .await;
    assert_eq!(events.lock().unwrap().last().unwrap()["type"], "cancelled");
    let objects = session.list_objects(None, CallOptions::default()).await.unwrap();
    assert!(!objects.iter().any(|object| object.name == "bo_di"));

    // Generate Rows: 1,234 rows in batches, the key counted from the next free number.
    let columns = session.fetch_columns(&khach, CallOptions::default()).await.unwrap();
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    let id = state.add_run(cancel.clone());
    crate::jobs::run_generate(
        Arc::clone(&state),
        crate::jobs::GenerateJob {
            id,
            session: Arc::clone(&session),
            grammar: SqlGrammar::Sqlite,
            transactional: true,
            table: khach.clone(),
            columns,
            count: 1234,
            seed: 42,
            key_start: 3,
            cancel,
            channel,
        },
    )
    .await;
    assert_eq!(events.lock().unwrap().last().unwrap()["rows"], 1234);
    assert_eq!(count(&server, "khach").await, 1236);

    // Export every row to CSV; the file takes its name only when done.
    let target = folder.join("khach.csv");
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    let id = state.add_run(cancel.clone());
    crate::export::run(
        Arc::clone(&state),
        crate::export::Export {
            id,
            session: Arc::clone(&session),
            statement: "SELECT * FROM \"khach\" ORDER BY \"id\"".into(),
            grammar: SqlGrammar::Sqlite,
            table: khach.clone(),
            options: ExportOptions {
                format: ExportFormat::Csv,
                delimiter: ',',
                header: true,
                bom: true,
            },
            path: target.clone(),
            cancel,
            channel,
        },
    )
    .await;
    assert_eq!(events.lock().unwrap().last().unwrap()["rows"], 1236);
    let written = std::fs::read_to_string(&target).unwrap();
    assert!(written.starts_with("\u{feff}id,ma,ten,so_du\r\n"), "{}", &written[..60]);
    assert!(
        written.contains("01121212,\"Nguyễn \"\"An\"\"\",12.5"),
        "the import's row, quoted again"
    );
    assert_eq!(written.lines().count(), 1237);
    assert!(!folder.join("khach.csv.part").exists());

    // A cancelled export leaves no file at all.
    let stopped = folder.join("stopped.json");
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let id = state.add_run(cancel.clone());
    crate::export::run(
        Arc::clone(&state),
        crate::export::Export {
            id,
            session,
            statement: "SELECT * FROM \"khach\"".into(),
            grammar: SqlGrammar::Sqlite,
            table: khach,
            options: ExportOptions {
                format: ExportFormat::Json,
                delimiter: ',',
                header: true,
                bom: false,
            },
            path: stopped.clone(),
            cancel,
            channel,
        },
    )
    .await;
    assert_eq!(events.lock().unwrap().last().unwrap()["type"], "cancelled");
    assert!(!stopped.exists() && !folder.join("stopped.json.part").exists());

    server.close().await;
    let _ = std::fs::remove_dir_all(&folder);
}

// --- The data folder (docs/decisions/0019-data-folder.md) -------------------

fn data_folder(name: &str) -> crate::data::DataFolder {
    let path = std::env::temp_dir().join(format!("kemable-data-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let local = path.join("local");
    let own = path.join("own");
    crate::data::DataFolder {
        path,
        beside_app: true,
        store: false,
        local,
        own,
    }
}

#[test]
fn a_store_install_is_known_by_its_package_folder() {
    use std::path::Path;
    let family = |exe: &str| crate::data::package_family(Path::new(exe));
    assert_eq!(
        family(
            r"C:\Program Files\WindowsApps\SoleBuilt.KemableSoleBuilt_0.1.0.0_x64__vv226n5pnhj8m\kemable-windows.exe"
        )
        .as_deref(),
        Some("SoleBuilt.KemableSoleBuilt_vv226n5pnhj8m")
    );
    // An installer's folder, a folder that only looks like a package, a development build.
    assert_eq!(family(r"D:\Apps\kemable\kemable-windows.exe"), None);
    assert_eq!(
        family(r"D:\Apps\SoleBuilt.KemableSoleBuilt_0.1.0.0_x64__vv226n5pnhj8m\kemable-windows.exe"),
        None
    );
    assert_eq!(
        family(r"C:\Program Files\WindowsApps\Kemable\kemable-windows.exe"),
        None
    );
}

#[test]
fn a_store_install_keeps_its_data_in_the_profiles_kemable_folder() {
    use std::path::Path;
    let package = Path::new(r"C:\Users\a\AppData\Local\Packages\SoleBuilt.KemableSoleBuilt_vv226n5pnhj8m");
    let folder = crate::data::DataFolder::in_package(package, Some(Path::new(r"C:\Users\a")));
    assert_eq!(folder.path, Path::new(r"C:\Users\a\.kemable"));
    assert_eq!(folder.own, folder.path);
    assert_eq!(folder.webview(), package.join("LocalCache").join("webview"));
    assert!(folder.store && !folder.beside_app);
    // No profile folder known: the package's own folder still keeps everything.
    let folder = crate::data::DataFolder::in_package(package, None);
    assert_eq!(folder.path, package.join("LocalState"));
}

#[test]
fn pages_and_prefs_come_back_as_written_and_only_for_their_key() {
    let folder = data_folder("pages");
    assert_eq!(folder.prefs().unwrap(), None);
    folder
        .write_prefs(&serde_json::json!({ "settings": { "theme": "dark" } }))
        .unwrap();
    assert_eq!(folder.prefs().unwrap().unwrap()["settings"]["theme"], "dark");

    let kept = serde_json::json!({ "pages": [{ "number": 1, "text": "select 1", "cursor": 3 }], "active": 0, "at": 1 });
    folder.write_pages("saved:abc", kept.clone()).unwrap();
    assert_eq!(folder.pages("saved:abc").unwrap(), Some(kept));
    assert_eq!(folder.pages("saved:other").unwrap(), None);
    // A long file path is a key like any other.
    let long = format!("file:{}", r"D:\folder\".repeat(60));
    folder.write_pages(&long, serde_json::json!({ "pages": [] })).unwrap();
    assert!(folder.pages(&long).unwrap().is_some());
    // Nothing is left half written.
    let leftovers = std::fs::read_dir(folder.path.join("pages"))
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().extension().unwrap() == "tmp")
        .count();
    assert_eq!(leftovers, 0);
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn only_the_forty_connections_written_last_keep_their_pages() {
    let folder = data_folder("prune");
    for index in 0..45 {
        folder
            .write_pages(&format!("saved:{index}"), serde_json::json!({ "pages": [] }))
            .unwrap();
        // File times need to differ for the order to show.
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert_eq!(std::fs::read_dir(folder.path.join("pages")).unwrap().count(), 40);
    assert!(folder.pages("saved:44").unwrap().is_some());
    assert!(folder.pages("saved:0").unwrap().is_none());
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn past_the_limit_pages_with_unsaved_text_are_never_dropped() {
    let folder = data_folder("prune-unsaved");
    // The oldest five hold text kept nowhere else: a query, or a file's unsaved change.
    for index in 0..45 {
        let kept = match index {
            0..3 => serde_json::json!({ "pages": [{ "number": 1, "text": "select 1", "cursor": 0 }] }),
            3..5 => serde_json::json!({ "pages": [{ "number": 1, "text": "x", "cursor": 0,
                "file": { "path": "D:\\a.sql", "encoding": "utf8", "lineEnding": "crlf", "dirty": true } }] }),
            5..7 => serde_json::json!({ "pages": [{ "number": 1, "text": "x", "cursor": 0,
                "file": { "path": "D:\\a.sql", "encoding": "utf8", "lineEnding": "crlf", "dirty": false } }] }),
            _ => serde_json::json!({ "pages": [{ "number": 1, "text": "  ", "cursor": 0 }] }),
        };
        folder.write_pages(&format!("saved:{index}"), kept).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert_eq!(std::fs::read_dir(folder.path.join("pages")).unwrap().count(), 40);
    for index in 0..5 {
        assert!(
            folder.pages(&format!("saved:{index}")).unwrap().is_some(),
            "{index} kept"
        );
    }
    // The oldest without unsaved text went instead: two saved files' pages, three empty ones.
    for index in 5..10 {
        assert!(
            folder.pages(&format!("saved:{index}")).unwrap().is_none(),
            "{index} dropped"
        );
    }
    assert!(folder.pages("saved:10").unwrap().is_some());
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn a_kept_file_that_cannot_be_read_is_set_aside_and_never_written_over() {
    let folder = data_folder("aside");
    folder
        .write_pages("saved:abc", serde_json::json!({ "pages": [] }))
        .unwrap();
    let page_file = std::fs::read_dir(folder.path.join("pages"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(&page_file, b"{ half a file").unwrap();
    let error = folder.pages("saved:abc").unwrap_err();
    assert_eq!(error.code, kemable_core::ErrorCode::Unreadable);
    assert!(error.message.contains("kept as"), "{}", error.message);
    // The bytes are still there, beside, and the next write does not touch them.
    folder
        .write_pages("saved:abc", serde_json::json!({ "pages": [] }))
        .unwrap();
    let aside: Vec<_> = std::fs::read_dir(folder.path.join("pages"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().contains(".unreadable-"))
        .collect();
    assert_eq!(aside.len(), 1);
    assert_eq!(std::fs::read(&aside[0]).unwrap(), b"{ half a file");

    // ui.json too, and the startup script says what was set aside.
    std::fs::write(folder.path.join("ui.json"), b"not json").unwrap();
    let script = folder.startup_script();
    assert!(script.contains("\"setAside\":[\"cannot understand"), "{script}");
    assert!(script.contains("\"prefs\":null"), "{script}");
    assert_eq!(folder.prefs().unwrap(), None);
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn a_new_data_folder_takes_what_the_old_one_kept_once_and_leaves_it_there() {
    let old = data_folder("old");
    std::fs::write(old.path.join("connections.json"), b"[1]").unwrap();
    std::fs::write(old.path.join("history.db"), b"db").unwrap();
    let folder = data_folder("new");
    folder.carry_over(&old.path);
    assert_eq!(std::fs::read(folder.path.join("connections.json")).unwrap(), b"[1]");
    assert_eq!(std::fs::read(folder.path.join("history.db")).unwrap(), b"db");
    assert!(old.path.join("connections.json").exists());
    // Once the new folder has its own, the old one is not read again.
    std::fs::write(old.path.join("connections.json"), b"[2]").unwrap();
    folder.carry_over(&old.path);
    assert_eq!(std::fs::read(folder.path.join("connections.json")).unwrap(), b"[1]");
    // The folder in the profile is the old one itself: nothing to carry.
    let profile = crate::data::DataFolder {
        path: old.path.clone(),
        beside_app: false,
        store: false,
        local: old.local.clone(),
        own: old.path.clone(),
    };
    profile.carry_over(&folder.path);
    assert_eq!(std::fs::read(old.path.join("connections.json")).unwrap(), b"[2]");
    let _ = std::fs::remove_dir_all(&old.path);
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn the_startup_script_carries_the_preferences_and_the_folder() {
    let folder = data_folder("webview");
    folder
        .write_prefs(&serde_json::json!({ "settings": { "theme": "dark" } }))
        .unwrap();
    let script = folder.startup_script();
    assert!(script.starts_with("window.__KEMABLE__ = {"), "{script}");
    assert!(script.contains("\"theme\":\"dark\""), "{script}");
    assert!(script.contains("\"besideApp\":true"), "{script}");
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn the_webview_folder_is_the_users_own_even_when_the_data_folder_is_shared() {
    let folder = data_folder("own-webview");
    assert!(folder.beside_app);
    assert_eq!(folder.webview(), folder.local.join("webview"));
    assert!(!folder.webview().starts_with(folder.path.join("webview")));
    // So are the SSH host keys it trusts (docs/decisions/0033-bound-passwords.md).
    assert_eq!(folder.known_hosts(), folder.own.join("known_hosts"));
    assert!(!folder.known_hosts().starts_with(folder.path.join("known_hosts")));
    // The startup script names the shared folder, never the user's own.
    assert!(!folder.startup_script().contains("\"local\""));
    let _ = std::fs::remove_dir_all(&folder.path);
}

#[test]
fn a_window_is_on_screen_when_any_corner_is() {
    use tauri::{PhysicalPosition, PhysicalSize};
    let screen = PhysicalPosition::new(0, 0);
    let size = PhysicalSize::new(1920u32, 1080u32);
    let window = PhysicalSize::new(1000u32, 700u32);
    assert!(crate::window::on_screen(&screen, &size, 150, 120, window));
    assert!(crate::window::on_screen(&screen, &size, -900, -600, window));
    assert!(!crate::window::on_screen(&screen, &size, -30_000, -30_000, window));
    assert!(!crate::window::on_screen(&screen, &size, 1920, 0, window));
    let maximized = crate::window::Place {
        x: -8,
        y: -8,
        width: 1000,
        height: 700,
        maximized: true,
        prev_x: 150,
        prev_y: 120,
    };
    assert_eq!(maximized.restore_at(), (150, 120));
}

// --- Connect and save from the connect form ----------------------------------

#[tokio::test]
async fn the_connect_form_keeps_a_connection_only_once_it_connects() {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_storage::SavedConnection;
    let state = Arc::new(AppState::new(
        DriverRegistry::new().with(Arc::new(kemable_driver_sqlite::SqliteDriver)),
    ));
    let folder = std::env::temp_dir().join(format!("kemable-keep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let config = |path: std::path::PathBuf| ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File { path, read_only: true },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let saved = |name: &str| SavedConnection {
        id: "kept-1".into(),
        name: name.into(),
        config: config(folder.join("a.db")),
        save_password: false,
        last_used: None,
        profile_id: None,
        color: None,
    };

    // A server that does not answer (here, a read-only file that is not there): nothing is kept.
    let kept = std::sync::atomic::AtomicUsize::new(0);
    let missing = crate::commands::open_then_keep(&state, config(folder.join("not-there.db")), "x".into(), || {
        kept.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(saved("never"))
    })
    .await;
    assert!(missing.is_err());
    assert_eq!(kept.load(std::sync::atomic::Ordering::SeqCst), 0);

    // It connects: then it is kept, and the page names it as saved.
    rusqlite_file(&folder.join("a.db"));
    let opened = crate::commands::open_then_keep(&state, config(folder.join("a.db")), "x".into(), || Ok(saved("Shop")))
        .await
        .unwrap();
    assert_eq!(opened.saved_id.as_deref(), Some("kept-1"));
    assert_eq!(opened.title, "Shop");
    assert!(state.server(opened.id).is_ok());

    // Keeping fails: the connection does not stay open behind the error.
    let failed = crate::commands::open_then_keep(&state, config(folder.join("a.db")), "x".into(), || {
        Err(kemable_core::DriverError::config("a saved connection needs a name"))
    })
    .await;
    assert!(failed.is_err());
    // Ids count up: the one it opened came next, and is gone; the kept one stays.
    assert!(state.server(opened.id + 1).is_err());
    assert!(state.server(opened.id).is_ok());
    let _ = std::fs::remove_dir_all(&folder);
}

/// An empty SQLite database at `path`.
fn rusqlite_file(path: &std::path::Path) {
    std::fs::write(path, b"").unwrap();
}

// --- The Live tab (docs/decisions/0020-live-tab.md) -----------------------------

/// A driver whose `listen` gives `events` rows at once, then waits to be
/// stopped, or fails as a lost link does.
struct Listener {
    events: i64,
    then_lost: bool,
}

#[async_trait::async_trait]
impl kemable_core::driver::Driver for Listener {
    fn info(&self) -> &'static kemable_core::engine::EngineInfo {
        &kemable_driver_sqlite::INFO
    }

    async fn connect(
        &self,
        _config: &kemable_core::config::ConnectionConfig,
        _options: CallOptions,
    ) -> kemable_core::Result<Arc<dyn kemable_core::connection::Connection>> {
        Err(kemable_core::DriverError::unsupported("this driver only listens"))
    }

    async fn listen(
        &self,
        _config: &kemable_core::config::ConnectionConfig,
        topics: &[kemable_core::live::LiveTopic],
        sink: Arc<dyn kemable_core::sink::ResultSink>,
        options: CallOptions,
    ) -> kemable_core::Result<kemable_core::sink::ExecOutcome> {
        use kemable_core::value::{Value, ValueKind};
        sink.notice(&format!("listening to {}", topics[0].name));
        sink.begin_set(vec![kemable_core::catalog::ColumnMeta {
            name: "n".into(),
            type_name: String::new(),
            kind: ValueKind::Int,
        }]);
        for n in 0..self.events {
            if !sink.push_rows(&[Value::Int(n)]) {
                sink.end_set();
                return Ok(kemable_core::sink::ExecOutcome { limited: true });
            }
        }
        if self.then_lost {
            sink.end_set();
            return Err(kemable_core::DriverError::new(kemable_core::ErrorCode::Lost, "gone"));
        }
        options.stopped().await;
        sink.end_set();
        Err(options.stop_reason())
    }
}

struct LiveTab {
    state: Arc<AppState>,
    server: Arc<OpenServer>,
    run: u64,
    events: tokio::sync::mpsc::UnboundedReceiver<Json>,
    listening: tokio::task::JoinHandle<()>,
}

impl LiveTab {
    /// The events up to and with the first one `last` accepts.
    async fn until(&mut self, last: impl Fn(&Json) -> bool) -> Vec<Json> {
        let mut seen = Vec::new();
        loop {
            let event = self.events.recv().await.expect("the listening is still reporting");
            let done = last(&event);
            seen.push(event);
            if done {
                return seen;
            }
        }
    }

    async fn finished(&mut self) -> Json {
        let mut seen = self.until(|event| event["type"] == "finished").await;
        seen.pop().unwrap()
    }
}

/// A Live tab on `listener`, as `start_live` starts one, keeping `max_events`.
async fn live_tab(listener: Listener, max_events: u64) -> LiveTab {
    use kemable_core::config::{ConnectionConfig, Target};
    let state = Arc::new(AppState::new(
        DriverRegistry::new().with(Arc::new(kemable_driver_sqlite::SqliteDriver)),
    ));
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let sqlite = state.registry.get("sqlite").cloned().unwrap();
    let first = sqlite.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(Arc::new(listener), config, first, "test".into()));

    let (sender, events) = tokio::sync::mpsc::unbounded_channel();
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            let _ = sender.send(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let cancel = server.closing.child_token();
    let run = state.add_run(cancel.clone());
    let live = crate::live::Live {
        id: run,
        server: Arc::clone(&server),
        database: None,
        topics: kemable_core::live::topics("orders", ""),
        realtime: None,
        max_events,
        cancel,
        channel,
    };
    let listening = tokio::spawn(crate::live::listen(Arc::clone(&state), live));
    LiveTab {
        state,
        server,
        run,
        events,
        listening,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_live_tab_counts_its_events_in_a_few_reports_and_a_stop_ends_it_clean() {
    let listener = Listener {
        events: 1000,
        then_lost: false,
    };
    let mut tab = live_tab(listener, crate::live::MAX_EVENTS).await;
    // The last count arrives though nothing follows it to push it out.
    let seen = tab
        .until(|event| event["type"] == "events" && event["total"] == 1000)
        .await;
    assert_eq!(seen[0]["type"], "notice");
    assert_eq!(seen[0]["text"], "listening to orders");
    assert_eq!(seen[1]["type"], "listening");
    assert_eq!(seen[1]["columns"][0]["name"], "n");
    assert!(
        of_type(&seen, "events").len() <= 10,
        "one report an event: {}",
        seen.len()
    );
    let result = seen[1]["result"].as_u64().unwrap();
    assert_eq!(
        tab.state.result(result).unwrap().cell_text(999, 0),
        Some(Some("999".into()))
    );

    tab.state.cancel_run(tab.run);
    let finished = tab.finished().await;
    assert_eq!(finished["total"], 1000);
    assert_eq!(finished["shown"], 1000);
    assert_eq!(finished["limited"], false);
    assert!(finished["error"].is_null(), "a stop is not an error: {finished}");
    tab.listening.await.unwrap();
    // The events stay to read after the listening ends, until the tab releases them.
    assert!(tab.state.result(result).unwrap().state().finished);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_live_tab_stops_at_its_cap_and_says_so() {
    let listener = Listener {
        events: 50,
        then_lost: false,
    };
    let mut tab = live_tab(listener, 10).await;
    let finished = tab.finished().await;
    assert_eq!(finished["total"], 10);
    assert_eq!(finished["limited"], true);
    assert!(finished["error"].is_null());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_live_tab_whose_link_fails_keeps_its_events_and_reports_the_error() {
    let listener = Listener {
        events: 3,
        then_lost: true,
    };
    let mut tab = live_tab(listener, crate::live::MAX_EVENTS).await;
    let finished = tab.finished().await;
    assert_eq!(finished["total"], 3);
    assert_eq!(finished["error"]["code"], "driver.lost");
    assert_eq!(finished["error"]["message"], "gone");
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_a_connection_stops_its_live_tabs() {
    let listener = Listener {
        events: 1,
        then_lost: false,
    };
    let mut tab = live_tab(listener, crate::live::MAX_EVENTS).await;
    tab.until(|event| event["type"] == "listening").await;
    tab.server.close().await;
    let finished = tab.finished().await;
    assert!(finished["error"].is_null());
    tab.listening.await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_beside_the_sessions_goes_to_the_database_asked_for() {
    use kemable_core::config::{ConnectionConfig, Secret, Target, TlsMode};
    let state = Arc::new(AppState::new(
        DriverRegistry::new().with(Arc::new(kemable_driver_sqlite::SqliteDriver)),
    ));
    let (server, folder) = sqlite_server(&state, "config-for").await;
    // SQLite has no databases: a name is not put into its config.
    assert_eq!(server.config_for(Some("other")), server.config_for(None));
    server.close().await;
    let _ = std::fs::remove_dir_all(folder);

    let config = ConnectionConfig {
        engine: "postgres".into(),
        target: Target::Network {
            host: "db".into(),
            port: None,
            user: None,
            password: Secret::default(),
            database: Some("home".into()),
            tls: TlsMode::Disable,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let moved = crate::state::with_database(&config, "other");
    assert!(matches!(moved.target, Target::Network { database: Some(name), .. } if name == "other"));
}

/// Runs `script` on `server` as a query page does, with the default row cap.
async fn run_capped(state: &Arc<AppState>, server: &Arc<OpenServer>, script: &str) -> Vec<Json> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let collected = Arc::clone(&events);
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            collected
                .lock()
                .unwrap()
                .push(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let statements = split(script, SqlGrammar::Postgres)
        .iter()
        .map(|span| Statement {
            text: span.text(script).to_owned(),
            kind: span.kind,
        })
        .collect();
    let run = Run {
        id: state.add_run(CancellationToken::new()),
        server: Arc::clone(server),
        database: None,
        grammar: Some(SqlGrammar::Postgres),
        statements,
        follow_created_database: true,
        row_limit: Some(1_000),
        record: false,
        cancel: CancellationToken::new(),
        channel,
    };
    run::execute(Arc::clone(state), run).await;
    events.lock().unwrap().clone()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn a_live_tab_keeps_hearing_notify_after_a_filter_and_a_sort() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));

    let (sender, mut events) = tokio::sync::mpsc::unbounded_channel();
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            let _ = sender.send(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let cancel = server.closing.child_token();
    let id = state.add_run(cancel.clone());
    let live = crate::live::Live {
        id,
        server: Arc::clone(&server),
        database: None,
        topics: kemable_core::live::topics("orders", ""),
        realtime: None,
        max_events: crate::live::MAX_EVENTS,
        cancel,
        channel,
    };
    tokio::spawn(crate::live::listen(Arc::clone(&state), live));
    let result = loop {
        let event = events.recv().await.unwrap();
        if event["type"] == "listening" {
            break event["result"].as_u64().unwrap();
        }
    };
    let store = state.result(result).unwrap();
    // Waits for the reports to say `total` events are held.
    async fn reach(events: &mut tokio::sync::mpsc::UnboundedReceiver<Json>, total: u64) -> Json {
        let wait = async {
            loop {
                let event = events.recv().await.unwrap();
                assert_ne!(event["type"], "finished", "the listening ended: {event}");
                if event["type"] == "events" && event["total"].as_u64() == Some(total) {
                    return event;
                }
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(10), wait)
            .await
            .unwrap_or_else(|_| panic!("never reached {total} events"))
    }

    let sent = run_capped(
        &state,
        &server,
        // A DO block, not a SELECT: under the row cap a SELECT computes only the
        // rows it keeps and one more, so it would send 1,001 (ADR 0004, The row cap).
        "NOTIFY orders, 'xin chào';\ndo $$ begin perform pg_notify('orders', g::text) from generate_series(1, 5000) g; end $$;\n\
         NOTIFY Orders, 'chữ hoa';\nNOTIFY khac, 'x';\nNOTIFY orders, 'a';\nNOTIFY orders, 'b';",
    )
    .await;
    assert!(of_type(&sent, "statementFailed").is_empty(), "{sent:?}");
    reach(&mut events, 5004).await;

    store
        .filter(
            &[kemable_core::sql::ResultFilter {
                column: 2,
                op: kemable_core::sql::FilterOp::Contains,
                value: "99".into(),
                second: String::new(),
            }],
            false,
        )
        .unwrap();
    run_capped(&state, &server, "NOTIFY orders, '1990';\nNOTIFY orders, 'abc';").await;
    let counts = reach(&mut events, 5006).await;
    let shown = counts["shown"].as_u64().unwrap();
    assert_eq!(
        store.cell_text(shown - 1, 2),
        Some(Some("1990".into())),
        "the newest match is last"
    );

    store.sort(&[kemable_store::SortKey {
        column: 0,
        descending: false,
    }]);
    run_capped(&state, &server, "NOTIFY orders, 'abc';\nNOTIFY Orders, '6000';").await;
    reach(&mut events, 5008).await;
    server.close().await;
}

#[test]
fn the_installer_carries_the_license_and_the_notices_about_opens() {
    let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let resources = config["bundle"]["resources"].as_object().unwrap();
    let installed: Vec<&str> = resources.values().filter_map(serde_json::Value::as_str).collect();
    assert!(installed.contains(&crate::commands::LICENSE_FILE), "{installed:?}");
    assert!(installed.contains(&crate::commands::NOTICES), "{installed:?}");
    // The source of each is there, and the license is the AGPL's text.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (from, to) in resources {
        assert!(folder.join(from).is_file(), "{from} for {to}");
    }
    let license = std::fs::read_to_string(folder.join("../../../LICENSE")).unwrap();
    assert!(license.contains("GNU AFFERO GENERAL PUBLIC LICENSE"));
}

#[test]
fn a_connection_is_named_by_its_saved_id_its_file_or_its_engine_and_title() {
    use kemable_core::config::{ConnectionConfig, Target};
    let file = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: r"D:\data\shop.db".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    assert_eq!(
        crate::commands::connection_key(&file, "shop.db", None),
        r"file:D:\data\shop.db"
    );
    assert_eq!(
        crate::commands::connection_key(&file, "shop.db", Some("abc")),
        "saved:abc"
    );
    let mut network = file.clone();
    network.engine = "postgres".into();
    network.target = Target::Network {
        host: "db".into(),
        port: Some(5432),
        user: None,
        password: Default::default(),
        database: None,
        tls: Default::default(),
    };
    assert_eq!(
        crate::commands::connection_key(&network, "db:5432", None),
        "postgres:db:5432"
    );
}

#[test]
fn the_window_may_call_only_the_permissions_the_ui_uses() {
    let capability: serde_json::Value = serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
    let granted: Vec<&str> = capability["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|permission| permission.as_str().unwrap())
        .collect();
    // A whole set (`core:default`, `dialog:default`) grants menus, trays and more the UI never calls.
    assert!(
        granted.iter().all(|permission| !permission.ends_with(":default")),
        "{granted:?}"
    );
    assert!(
        granted.iter().all(|permission| permission.contains(":allow-")),
        "{granted:?}"
    );
    // What lib/ipc.ts and the title bar call: getVersion, onResized and onCloseRequested (events),
    // the window's buttons and drag region, the zoom, and the file dialogs.
    for needed in [
        "core:app:allow-version",
        "core:event:allow-listen",
        "core:event:allow-unlisten",
        "core:window:allow-close",
        "core:window:allow-destroy",
        "core:window:allow-is-maximized",
        "core:window:allow-start-dragging",
        "core:window:allow-internal-toggle-maximize",
        "core:webview:allow-set-webview-zoom",
        "dialog:allow-open",
        "dialog:allow-save",
    ] {
        assert!(granted.contains(&needed), "{needed}");
    }
}

/// Imports `csv` into `table` on the server's session; the job's last event.
async fn import_into(
    state: &Arc<AppState>,
    server: &Arc<OpenServer>,
    grammar: SqlGrammar,
    table: &kemable_core::catalog::TableRef,
    csv: &str,
) -> Json {
    use kemable_core::catalog::ColumnInfo;
    let column = |ordinal: u32, name: &str, type_name: &str| ColumnInfo {
        ordinal,
        name: name.into(),
        type_name: type_name.into(),
        nullable: ordinal != 1,
        default: None,
        primary_key: (ordinal == 1).then_some(1),
        generated: false,
    };
    let (channel, events) = job_channel();
    let cancel = CancellationToken::new();
    let id = state.add_run(cancel.clone());
    crate::jobs::run_import(
        Arc::clone(state),
        crate::jobs::ImportJob {
            id,
            session: server.session(None, &CallOptions::default()).await.unwrap(),
            grammar,
            transactional: true,
            text: csv.into(),
            options: crate::jobs::CsvOptions {
                delimiter: ',',
                header: true,
                empty_is_null: true,
            },
            target: crate::jobs::ImportTarget::Existing { table: table.clone() },
            columns: vec![column(1, "id", "int"), column(2, "a", "varchar(10)")],
            cancel,
            channel,
        },
    )
    .await;
    events.lock().unwrap().last().cloned().unwrap()
}

/// An import inside the user's open transaction: kept or failed, it never
/// commits or rolls back the user's work, and the transaction goes on.
async fn import_checks_inside_the_users_transaction(
    state: &Arc<AppState>,
    server: &Arc<OpenServer>,
    grammar: SqlGrammar,
    table: kemable_core::catalog::TableRef,
    begin: &str,
    rollback: &str,
) {
    let name = kemable_core::sql::table_name(grammar, &table);
    let count = format!("select count(*) from {name}");
    let script = |sql: String| async move {
        let events = run_script(state, server, &sql, grammar).await;
        assert!(of_type(&events, "statementFailed").is_empty(), "{sql}: {events:#?}");
        first_rows(state, &events)
    };
    script(format!("create table {name} (id int primary key, a varchar(10))")).await;
    script(format!("{begin}; insert into {name} values (1, 'a')")).await;

    let kept = import_into(state, server, grammar, &table, "id,a\n2,b\n3,c\n").await;
    assert_eq!(kept["type"], "finished", "{grammar:?}: {kept}");
    let failed = import_into(state, server, grammar, &table, "id,a\n4,d\n1,dup\n").await;
    assert_eq!(failed["type"], "failed", "{grammar:?}: {failed}");
    // The failed import is undone, the user's row and the first import stay, the transaction takes statements.
    assert_eq!(script(count.clone()).await, [vec![Some("3".to_owned())]], "{grammar:?}");

    script(rollback.to_owned()).await;
    assert_eq!(
        script(count).await,
        [vec![Some("0".to_owned())]],
        "{grammar:?}: nothing was committed"
    );
    script(format!("drop table {name}")).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs PostgreSQL at $KEMABLE_POSTGRES_URL"]
async fn an_import_inside_the_users_transaction_on_postgres_never_ends_it() {
    let url = std::env::var("KEMABLE_POSTGRES_URL").expect("KEMABLE_POSTGRES_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver))));
    let driver = state.registry.get("postgres").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    let table = kemable_core::catalog::TableRef {
        schema: Some("public".into()),
        name: format!("kemable_import_block_{}", std::process::id()),
    };
    import_checks_inside_the_users_transaction(&state, &server, SqlGrammar::Postgres, table, "begin", "rollback").await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs SQL Server at $KEMABLE_MSSQL_URL"]
async fn an_import_inside_the_users_transaction_on_sql_server_never_ends_it() {
    let url = std::env::var("KEMABLE_MSSQL_URL").expect("KEMABLE_MSSQL_URL is set");
    let config = kemable_core::connection_url::parse(&url).expect("a valid URL");
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(MssqlDriver))));
    let driver = state.registry.get("mssql").cloned().unwrap();
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(driver, config, first, "test".into()));
    // A temporary table, so nothing is left in the login's database.
    let table = kemable_core::catalog::TableRef {
        schema: None,
        name: format!("#kemable_import_block_{}", std::process::id()),
    };
    // XACT_ABORT on would end the user's transaction at the failed INSERT.
    import_checks_inside_the_users_transaction(
        &state,
        &server,
        SqlGrammar::SqlServer,
        table,
        "SET XACT_ABORT ON; BEGIN TRANSACTION",
        "ROLLBACK TRANSACTION",
    )
    .await;
    server.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_of_a_multi_line_cell_keeps_its_crlf_line_ends() {
    use crate::commands::{CellEdit, EditRequest, RowUpdate, edit_statements};
    use kemable_core::catalog::TableRef;
    use kemable_core::sql::NewValue;
    use kemable_driver_sqlite::SqliteDriver;
    let state = Arc::new(AppState::new(DriverRegistry::new().with(Arc::new(SqliteDriver))));
    let (server, folder) = sqlite_server(&state, "crlf").await;
    let setup = "create table t (id integer primary key, note text);\n\
                 insert into t values (1, 'a' || char(13, 10) || 'b'), (2, 'c' || char(10) || 'd');";
    assert!(
        of_type(
            &run_script(&state, &server, setup, SqlGrammar::Sqlite).await,
            "statementFailed"
        )
        .is_empty()
    );
    let page = run_script(
        &state,
        &server,
        "select id, note from t order by id",
        SqlGrammar::Sqlite,
    )
    .await;
    let result = of_type(&page, "setStarted")[0]["result"].as_u64().unwrap();
    let edit = |row: u64, text: &str| RowUpdate {
        row,
        cells: vec![CellEdit {
            column: 1,
            value: NewValue::Text(text.to_owned()),
        }],
    };
    // What the text box gives back: LF, after a line was added.
    let request = EditRequest {
        result,
        table: TableRef {
            schema: None,
            name: "t".into(),
        },
        key: vec!["id".into()],
        updates: vec![edit(0, "a\nb\nc"), edit(1, "c\nd\ne")],
        deletes: Vec::new(),
        inserts: Vec::new(),
    };
    let statements = edit_statements(&state, SqlGrammar::Sqlite, &request).unwrap();
    assert!(statements[0].contains("'a\r\nb\r\nc'"), "{statements:?}");
    assert!(statements[1].contains("'c\nd\ne'"), "LF stays LF: {statements:?}");
    server.close().await;
    let _ = std::fs::remove_dir_all(folder);
}

/// Runs `script` on `server` with `row_limit`, and returns its events.
async fn run_with_limit(
    state: &Arc<AppState>,
    server: &Arc<OpenServer>,
    script: &str,
    grammar: SqlGrammar,
    row_limit: Option<u64>,
) -> Vec<Json> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let collected = Arc::clone(&events);
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            collected
                .lock()
                .unwrap()
                .push(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let statements = split(script, grammar)
        .iter()
        .map(|span| Statement {
            text: span.text(script).to_owned(),
            kind: span.kind,
        })
        .collect();
    let run = Run {
        id: state.add_run(CancellationToken::new()),
        server: Arc::clone(server),
        database: None,
        grammar: Some(grammar),
        statements,
        follow_created_database: true,
        row_limit,
        record: false,
        cancel: CancellationToken::new(),
        channel,
    };
    run::execute(Arc::clone(state), run).await;
    events.lock().unwrap().clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_with_no_row_limit_stops_at_the_memory_budget_and_says_how_much_it_holds() {
    let mut state = AppState::new(DriverRegistry::new().with(Arc::new(kemable_driver_sqlite::SqliteDriver)));
    assert!(state.result_bytes.is_some(), "the machine's memory is read");
    state.result_bytes = Some(1_000_000);
    let state = Arc::new(state);
    let (server, folder) = sqlite_server(&state, "memory-budget").await;
    let events = run_with_limit(
        &state,
        &server,
        "with recursive c(x) as (select 1 union all select x + 1 from c limit 1000000) select x, 'row ' || x from c",
        SqlGrammar::Sqlite,
        None,
    )
    .await;
    let finished = of_type(&events, "setFinished")[0];
    assert_eq!(finished["limited"], true);
    let held = finished["stoppedAtBytes"].as_u64().expect("it says how much it holds");
    assert!((1_000_000..1_100_000).contains(&held), "{held}");
    assert!(finished["total"].as_u64().unwrap() < 1_000_000);

    // A row cap reached first is the row cap's, not memory's.
    let capped = run_with_limit(
        &state,
        &server,
        "select 1 union all select 2",
        SqlGrammar::Sqlite,
        Some(1),
    )
    .await;
    let finished = of_type(&capped, "setFinished")[0];
    assert_eq!(finished["limited"], true);
    assert!(finished["stoppedAtBytes"].is_null());
    server.close().await;
    let _ = std::fs::remove_dir_all(folder);
}

// --- A lost link (docs/preview-audit.md, B10) ----------------------------------

/// A driver whose first session's link is gone: every call on it answers
/// `driver.lost`, as a session does after sleep or a server restart.
#[derive(Default)]
struct Flaky {
    opened: std::sync::atomic::AtomicUsize,
}

struct FlakySession {
    lost: bool,
}

#[async_trait::async_trait]
impl kemable_core::driver::Driver for Flaky {
    fn info(&self) -> &'static kemable_core::engine::EngineInfo {
        &kemable_driver_sqlite::INFO
    }

    async fn connect(
        &self,
        _config: &kemable_core::config::ConnectionConfig,
        _options: CallOptions,
    ) -> kemable_core::Result<Arc<dyn kemable_core::connection::Connection>> {
        let opened = self.opened.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Arc::new(FlakySession { lost: opened == 0 }))
    }
}

impl FlakySession {
    fn check(&self) -> kemable_core::Result<()> {
        if self.lost {
            Err(kemable_core::DriverError::new(kemable_core::ErrorCode::Lost, "gone"))
        } else {
            Ok(())
        }
    }
}

#[async_trait::async_trait]
impl kemable_core::connection::Connection for FlakySession {
    fn engine(&self) -> &'static kemable_core::engine::EngineInfo {
        &kemable_driver_sqlite::INFO
    }

    fn server_version(&self) -> Option<String> {
        None
    }

    async fn ping(&self, _options: CallOptions) -> kemable_core::Result<()> {
        self.check()
    }

    async fn list_schemas(
        &self,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::SchemaInfo>> {
        self.check()?;
        Ok(vec![kemable_core::catalog::SchemaInfo {
            name: "main".into(),
            is_default: true,
        }])
    }

    async fn list_objects(
        &self,
        _schema: Option<&str>,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::ObjectInfo>> {
        self.check().map(|()| Vec::new())
    }

    async fn fetch_columns(
        &self,
        _table: &kemable_core::catalog::TableRef,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::ColumnInfo>> {
        self.check().map(|()| Vec::new())
    }

    async fn execute(
        &self,
        _statement: &str,
        sink: Arc<dyn kemable_core::sink::ResultSink>,
        _options: CallOptions,
    ) -> kemable_core::Result<kemable_core::sink::ExecOutcome> {
        self.check()?;
        sink.command_done(None);
        Ok(kemable_core::sink::ExecOutcome::default())
    }

    async fn close(&self) -> kemable_core::Result<()> {
        Ok(())
    }
}

/// A server on `Flaky` whose first session is lost, and the driver to count its opens.
async fn flaky_server() -> (Arc<AppState>, Arc<OpenServer>, Arc<Flaky>) {
    use kemable_core::config::{ConnectionConfig, Target};
    use kemable_core::driver::Driver;
    let state = Arc::new(AppState::new(DriverRegistry::new()));
    let driver = Arc::new(Flaky::default());
    let config = ConnectionConfig {
        engine: "sqlite".into(),
        target: Target::File {
            path: ":memory:".into(),
            read_only: false,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(
        Arc::clone(&driver) as Arc<dyn kemable_core::driver::Driver>,
        config,
        first,
        "test".into(),
    ));
    (state, server, driver)
}

fn opened(driver: &Flaky) -> usize {
    driver.opened.load(std::sync::atomic::Ordering::SeqCst)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_read_on_a_lost_session_opens_another_and_asks_once_more() {
    let (_, server, driver) = flaky_server().await;
    let schemas = server
        .read(None, &CallOptions::default(), |session| async move {
            session.list_schemas(CallOptions::default()).await
        })
        .await
        .expect("the read goes through on a new session");
    assert_eq!(schemas[0].name, "main");
    assert_eq!(opened(&driver), 2, "one new session, not one per call");
    server
        .read(None, &CallOptions::default(), |session| async move {
            session.list_schemas(CallOptions::default()).await
        })
        .await
        .unwrap();
    assert_eq!(opened(&driver), 2, "the new session is kept");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_on_a_lost_session_is_not_sent_again_but_the_next_run_has_a_new_session() {
    let (state, server, driver) = flaky_server().await;
    let first = run_script(&state, &server, "insert into t values (1)", SqlGrammar::Sqlite).await;
    let failed = of_type(&first, "statementFailed");
    assert_eq!(failed[0]["error"]["code"], "driver.lost");
    assert_eq!(opened(&driver), 1, "a statement that may have run is never sent twice");

    let again = run_script(&state, &server, "insert into t values (1)", SqlGrammar::Sqlite).await;
    assert!(of_type(&again, "statementFailed").is_empty(), "{again:#?}");
    assert_eq!(opened(&driver), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_a_connection_stops_its_run_and_every_event_names_the_run() {
    let state = Arc::new(AppState::new(
        DriverRegistry::new().with(Arc::new(kemable_driver_sqlite::SqliteDriver)),
    ));
    let (server, folder) = sqlite_server(&state, "close-run").await;
    let (sender, mut events) = tokio::sync::mpsc::unbounded_channel();
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            let _ = sender.send(serde_json::from_str::<Json>(&json).unwrap());
        }
        Ok(())
    });
    let script = "with recursive c(x) as (select 1 union all select x + 1 from c) select count(*) from c";
    // As run_query starts one: its token is a child of the server's closing.
    let cancel = server.closing.child_token();
    let id = state.add_run(cancel.clone());
    let run = Run {
        id,
        server: Arc::clone(&server),
        database: None,
        grammar: Some(SqlGrammar::Sqlite),
        statements: vec![Statement {
            text: script.into(),
            kind: kemable_core::sql::StatementKind::Sql,
        }],
        follow_created_database: false,
        row_limit: Some(1_000),
        record: false,
        cancel,
        channel,
    };
    let running = tokio::spawn(run::execute(Arc::clone(&state), run));
    let started = events.recv().await.unwrap();
    assert_eq!(started["type"], "statementStarted");

    tokio::time::timeout(std::time::Duration::from_secs(10), server.close())
        .await
        .expect("the close does not wait for the run to end by itself");
    tokio::time::timeout(std::time::Duration::from_secs(10), running)
        .await
        .expect("the run stops with its connection")
        .unwrap();
    let mut seen = vec![started];
    while let Ok(event) = events.try_recv() {
        seen.push(event);
    }
    assert!(seen.iter().all(|event| event["run"] == id), "{seen:#?}");
    let finished = seen.last().unwrap();
    assert_eq!(finished["type"], "finished");
    assert_eq!(finished["cancelled"], true);
    let _ = std::fs::remove_dir_all(folder);
}

// --- Opening a session (docs/preview-audit.md, D8) ------------------------------

/// An engine with databases, for sessions kept by database.
static GATED: kemable_core::engine::EngineInfo = kemable_core::engine::EngineInfo {
    id: "gated",
    display_name: "Gated",
    data_model: kemable_core::engine::DataModel::Sql,
    targets: &[kemable_core::engine::TargetKind::Network],
    default_port: None,
    tls_port: None,
    sql_grammar: Some(SqlGrammar::Postgres),
    live_topics: &[],
    has_databases: true,
    tree_folders: kemable_core::engine::SQL_TREE_FOLDERS,
};

/// A driver whose connect to the database `slow` waits until `open` is told.
#[derive(Default)]
struct Gated {
    open: tokio::sync::Notify,
    connects: std::sync::atomic::AtomicUsize,
}

struct GatedSession {
    database: String,
}

#[async_trait::async_trait]
impl kemable_core::driver::Driver for Gated {
    fn info(&self) -> &'static kemable_core::engine::EngineInfo {
        &GATED
    }

    async fn connect(
        &self,
        config: &kemable_core::config::ConnectionConfig,
        _options: CallOptions,
    ) -> kemable_core::Result<Arc<dyn kemable_core::connection::Connection>> {
        self.connects.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let kemable_core::config::Target::Network { database, .. } = &config.target else {
            unreachable!("a network target");
        };
        let database = database.clone().unwrap_or_default();
        if database == "slow" {
            self.open.notified().await;
        }
        Ok(Arc::new(GatedSession { database }))
    }
}

#[async_trait::async_trait]
impl kemable_core::connection::Connection for GatedSession {
    fn engine(&self) -> &'static kemable_core::engine::EngineInfo {
        &GATED
    }

    fn server_version(&self) -> Option<String> {
        None
    }

    fn current_database(&self) -> Option<String> {
        Some(self.database.clone())
    }

    async fn ping(&self, _options: CallOptions) -> kemable_core::Result<()> {
        Ok(())
    }

    async fn list_schemas(
        &self,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::SchemaInfo>> {
        Ok(Vec::new())
    }

    async fn list_objects(
        &self,
        _schema: Option<&str>,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::ObjectInfo>> {
        Ok(Vec::new())
    }

    async fn fetch_columns(
        &self,
        _table: &kemable_core::catalog::TableRef,
        _options: CallOptions,
    ) -> kemable_core::Result<Vec<kemable_core::catalog::ColumnInfo>> {
        Ok(Vec::new())
    }

    async fn execute(
        &self,
        _statement: &str,
        _sink: Arc<dyn kemable_core::sink::ResultSink>,
        _options: CallOptions,
    ) -> kemable_core::Result<kemable_core::sink::ExecOutcome> {
        Ok(kemable_core::sink::ExecOutcome::default())
    }

    async fn close(&self) -> kemable_core::Result<()> {
        Ok(())
    }
}

async fn gated_server() -> (Arc<OpenServer>, Arc<Gated>) {
    use kemable_core::config::{ConnectionConfig, Secret, Target, TlsMode};
    use kemable_core::driver::Driver;
    let driver = Arc::new(Gated::default());
    let config = ConnectionConfig {
        engine: "gated".into(),
        target: Target::Network {
            host: "db".into(),
            port: None,
            user: None,
            password: Secret::default(),
            database: Some("home".into()),
            tls: TlsMode::Disable,
        },
        options: Default::default(),
        ssh: None,
        dial: None,
    };
    let first = driver.connect(&config, CallOptions::default()).await.unwrap();
    let server = Arc::new(OpenServer::new(
        Arc::clone(&driver) as Arc<dyn kemable_core::driver::Driver>,
        config,
        first,
        "test".into(),
    ));
    (server, driver)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_session_open_blocks_no_other_database_and_its_wait_ends_at_stop() {
    let (server, driver) = gated_server().await;
    let quick = std::time::Duration::from_secs(5);

    // A run's wait for the slow database ends at its Stop.
    let stopped = CallOptions::default();
    let stop = stopped.cancel.clone();
    let waiting = {
        let server = Arc::clone(&server);
        tokio::spawn(async move { server.session(Some("slow"), &stopped).await.map(drop) })
    };
    // The tree on another database is not held up by it.
    let other = tokio::time::timeout(quick, server.session(Some("other"), &CallOptions::default()))
        .await
        .expect("another database opens while one is slow")
        .unwrap();
    assert_eq!(other.current_database().as_deref(), Some("other"));
    tokio::time::timeout(quick, server.session(None, &CallOptions::default()))
        .await
        .expect("the home session is handed out at once")
        .unwrap();
    // A caller's own deadline ends its wait.
    let late = server
        .session(
            Some("slow"),
            &CallOptions::default().with_timeout(std::time::Duration::from_millis(50)),
        )
        .await
        .err()
        .unwrap();
    assert_eq!(late.code, kemable_core::ErrorCode::Timeout);
    stop.cancel();
    let stopped = tokio::time::timeout(quick, waiting)
        .await
        .expect("Stop ends the wait")
        .unwrap();
    assert_eq!(stopped.err().unwrap().code, kemable_core::ErrorCode::Cancelled);

    // The open went on: once it ends, the next call gets it, opened once.
    driver.open.notify_one();
    let slow = tokio::time::timeout(quick, server.session(Some("slow"), &CallOptions::default()))
        .await
        .expect("the open ended")
        .unwrap();
    assert_eq!(slow.current_database().as_deref(), Some("slow"));
    // The first session, "other" and "slow": one connect each.
    assert_eq!(driver.connects.load(std::sync::atomic::Ordering::SeqCst), 3);
    server.close().await;
}

// --- Idle sessions (docs/preview-audit.md, D12) ---------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn idle_sessions_close_but_not_home_nor_one_in_use_listened_in_or_edited() {
    let (server, driver) = gated_server().await;
    let open = |name: &'static str| {
        let server = Arc::clone(&server);
        async move { server.session(Some(name), &CallOptions::default()).await.unwrap() }
    };
    drop(open("idle").await);
    let running = open("running").await;
    drop(open("listened").await);
    drop(open("edited").await);
    let listening = server.start_listening(Some("listened"));
    server.keep_for_edits(vec!["edited".into()]);

    // Nothing is idle for ten minutes yet.
    assert_eq!(server.close_idle(crate::state::IDLE_AFTER).await, 0);
    assert_eq!(
        server.close_idle(std::time::Duration::ZERO).await,
        1,
        "only `idle` closes"
    );

    let connects = || driver.connects.load(std::sync::atomic::Ordering::SeqCst);
    let before = connects();
    for name in ["running", "listened", "edited"] {
        open(name).await;
    }
    server.session(None, &CallOptions::default()).await.unwrap();
    assert_eq!(connects(), before, "home and the kept sessions are still open");
    open("idle").await;
    assert_eq!(connects(), before + 1, "the closed one opens again when used");

    drop(running);
    server.stop_listening(&listening);
    server.keep_for_edits(Vec::new());
    assert_eq!(server.close_idle(std::time::Duration::ZERO).await, 4);
    server.close().await;
}

/// A CONNECT proxy that says yes to every link and keeps it open: what the
/// forward's probe needs. Hands back its address and the targets it was asked for.
async fn yes_proxy() -> (String, Arc<Mutex<Vec<String>>>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if client.read(&mut byte).await.unwrap_or(0) == 0 {
                    break;
                }
                head.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&head).into_owned();
            seen.lock()
                .unwrap()
                .push(head.split_whitespace().nth(1).unwrap_or_default().to_owned());
            let _ = client.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await;
        }
    });
    (address, asked)
}

fn network_config(host: &str) -> kemable_core::config::ConnectionConfig {
    kemable_core::config::ConnectionConfig {
        engine: "postgres".into(),
        target: kemable_core::config::Target::Network {
            host: host.into(),
            port: None,
            user: Some("postgres".into()),
            password: kemable_core::config::Secret::default(),
            database: None,
            tls: kemable_core::config::TlsMode::Prefer,
        },
        options: std::collections::BTreeMap::new(),
        ssh: None,
        dial: None,
    }
}

#[tokio::test]
async fn a_host_the_proxy_is_for_is_dialed_through_a_forward_and_others_go_straight() {
    let (proxy, asked) = yes_proxy().await;
    let mut state = AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver)));
    state.proxy = kemable_tunnel::proxy::ProxyRules::from_vars(|name| match name {
        "HTTPS_PROXY" => Some(format!("http://{proxy}")),
        "NO_PROXY" => Some(".corp.local".into()),
        _ => None,
    });

    let mut through = network_config("db.example.com");
    let route = crate::commands::tunnel_for(&state, &mut through).await.unwrap();
    let dial = through.dial.expect("the config dials the forward");
    assert!(dial.ip().is_loopback());
    assert!(matches!(route, Some(crate::state::Route::Proxy(_))));
    assert_eq!(route.unwrap().local(), dial);
    // The probe named the host and the driver's default port.
    assert_eq!(asked.lock().unwrap().as_slice(), ["db.example.com:5432"]);

    for straight in ["pg.corp.local", "localhost"] {
        let mut config = network_config(straight);
        assert!(
            crate::commands::tunnel_for(&state, &mut config)
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(config.dial, None, "{straight}");
    }
    // A file goes nowhere near a proxy.
    let mut file = network_config("x");
    file.target = kemable_core::config::Target::File {
        path: "x.db".into(),
        read_only: false,
    };
    assert!(crate::commands::tunnel_for(&state, &mut file).await.unwrap().is_none());
}

#[tokio::test]
async fn a_forward_opens_to_the_port_the_driver_dials_for_tls() {
    let (proxy, asked) = yes_proxy().await;
    let mut state = AppState::new(DriverRegistry::new().with(Arc::new(kemable_driver_rabbitmq::RabbitmqDriver)));
    state.proxy =
        kemable_tunnel::proxy::ProxyRules::from_vars(|name| (name == "HTTPS_PROXY").then(|| format!("http://{proxy}")));
    let mut config = network_config("broker.example.com");
    config.engine = "rabbitmq".into();
    let _secure = crate::commands::tunnel_for(&state, &mut config).await.unwrap();
    if let kemable_core::config::Target::Network { tls, .. } = &mut config.target {
        *tls = kemable_core::config::TlsMode::Disable;
    }
    let _plain = crate::commands::tunnel_for(&state, &mut config).await.unwrap();
    // amqps with no port listens on 5671, plain AMQP on 5672.
    assert_eq!(
        asked.lock().unwrap().as_slice(),
        ["broker.example.com:5671", "broker.example.com:5672"]
    );
}

#[tokio::test]
async fn a_proxy_that_cannot_be_reached_fails_the_connect_as_a_server_would() {
    let mut state = AppState::new(DriverRegistry::new().with(Arc::new(PostgresDriver)));
    state.proxy = kemable_tunnel::proxy::ProxyRules::from_vars(|name| {
        (name == "ALL_PROXY").then(|| "http://127.0.0.1:1".to_owned())
    });
    let mut config = network_config("db.example.com");
    let error = crate::commands::tunnel_for(&state, &mut config).await.unwrap_err();
    assert_eq!(error.code, kemable_core::ErrorCode::Connect);
    assert!(error.message.contains("127.0.0.1:1"), "{}", error.message);
    assert_eq!(config.dial, None);
}
