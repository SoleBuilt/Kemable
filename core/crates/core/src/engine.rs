use serde::Serialize;

use crate::catalog::ObjectKind;
use crate::config::TlsMode;
use crate::live::LiveTopicKind;
use crate::sql::SqlGrammar;

/// How an engine's data is shaped, which decides the tabs a UI opens for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DataModel {
    /// Schemas, tables and SQL: PostgreSQL, SQL Server, SQLite, D1, PGlite.
    Sql,
    /// Keys and typed values: Redis.
    KeyValue,
    /// Collections of documents: Firestore.
    Document,
    /// Queues, exchanges and messages: RabbitMQ.
    Queue,
}

/// How a connection reaches its engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TargetKind {
    File,
    Network,
    Http,
}

/// One folder of the object tree under a schema: the words the UI shows and
/// the kinds of object it holds. A folder with nothing in it is not shown;
/// the first folder starts open, the others closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeFolder {
    pub label: &'static str,
    pub kinds: &'static [ObjectKind],
}

/// The folders most SQL engines show: PostgreSQL, SQLite, D1.
pub const SQL_TREE_FOLDERS: &[TreeFolder] = &[
    TreeFolder {
        label: "Tables",
        kinds: &[ObjectKind::Table],
    },
    TreeFolder {
        label: "Views",
        kinds: &[ObjectKind::View, ObjectKind::MaterializedView],
    },
    TreeFolder {
        label: "Functions",
        kinds: &[ObjectKind::Function, ObjectKind::TableFunction, ObjectKind::Procedure],
    },
    TreeFolder {
        label: "Sequences",
        kinds: &[ObjectKind::Sequence],
    },
    TreeFolder {
        label: "Triggers",
        kinds: &[ObjectKind::Trigger],
    },
    TreeFolder {
        label: "Indexes",
        kinds: &[ObjectKind::Index],
    },
];

/// What a driver is, known before any connection exists.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    /// Stable id saved in connection files, such as `sqlite` or `postgres`.
    pub id: &'static str,
    pub display_name: &'static str,
    pub data_model: DataModel,
    pub targets: &'static [TargetKind],
    pub default_port: Option<u16>,
    /// The port a TLS link takes when none is given, for an engine whose TLS
    /// listens apart (AMQP's 5671); `None` when TLS shares `default_port`.
    pub tls_port: Option<u16>,
    /// The grammar scripts are split with; `None` for an engine without SQL.
    pub sql_grammar: Option<SqlGrammar>,
    /// The kinds of topic a Live tab can listen to on this engine
    /// (`Driver::listen`); empty for an engine that pushes nothing.
    pub live_topics: &'static [LiveTopicKind],
    /// Whether a server holds several databases a login can list and open.
    /// The UI then shows them at the top of the tree and runs in one of them.
    pub has_databases: bool,
    /// The folders a schema's objects fall in, as the engine's own tools
    /// show them (SSMS's for SQL Server); empty for an engine without a tree.
    pub tree_folders: &'static [TreeFolder],
}

impl EngineInfo {
    /// The port a network link goes to: the one given, else the engine's
    /// default for a link with or without TLS. A tunnel or a proxy forward
    /// opens to it, so it is the port the driver itself would dial.
    pub fn port(&self, given: Option<u16>, tls: TlsMode) -> Option<u16> {
        given.or(match tls {
            TlsMode::Disable => self.default_port,
            _ => self.tls_port.or(self.default_port),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static AMQP: EngineInfo = EngineInfo {
        id: "amqp",
        display_name: "AMQP",
        data_model: DataModel::Queue,
        targets: &[TargetKind::Network],
        default_port: Some(5672),
        tls_port: Some(5671),
        sql_grammar: None,
        live_topics: &[],
        has_databases: false,
        tree_folders: &[],
    };

    #[test]
    fn a_tls_link_takes_the_tls_port_unless_a_port_is_given() {
        assert_eq!(AMQP.port(None, TlsMode::Disable), Some(5672));
        assert_eq!(AMQP.port(None, TlsMode::Prefer), Some(5671));
        assert_eq!(AMQP.port(None, TlsMode::VerifyFull), Some(5671));
        assert_eq!(AMQP.port(Some(15672), TlsMode::VerifyFull), Some(15672));
    }

    #[test]
    fn an_engine_without_a_tls_port_keeps_its_default_for_tls() {
        let postgres = EngineInfo {
            default_port: Some(5432),
            tls_port: None,
            ..AMQP.clone()
        };
        assert_eq!(postgres.port(None, TlsMode::Require), Some(5432));
    }
}
