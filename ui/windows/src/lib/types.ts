// Mirrors of the Rust types the commands send (ui/windows/src-tauri/src/commands.rs).
// Field names are camelCase on both sides through serde's rename_all.

export type ValueKind =
  | "null"
  | "bool"
  | "int"
  | "uInt"
  | "float"
  | "float32"
  | "decimal"
  | "text"
  | "json"
  | "bytes"
  | "uuid"
  | "date"
  | "time"
  | "timestamp"
  | "timestampTz"
  | "other";

export type DataModel = "sql" | "keyValue" | "document" | "queue";
export type TargetKind = "file" | "network" | "http";
export type SqlGrammar = "postgres" | "sqlServer" | "sqlite";
export type TlsMode = "disable" | "prefer" | "require" | "verifyFull";

export interface EngineInfo {
  id: string;
  displayName: string;
  dataModel: DataModel;
  targets: TargetKind[];
  defaultPort: number | null;
  /** The port a TLS link takes when none is given, when it is not `defaultPort`. */
  tlsPort: number | null;
  sqlGrammar: SqlGrammar | null;
  /** The kinds of topic a Live tab can listen to; empty for an engine that pushes nothing. */
  liveTopics: LiveTopicKind[];
  /** The server holds databases the tree lists and a run picks between. */
  hasDatabases: boolean;
  /** The folders a schema's objects fall in, as the engine's own tools show them; the driver decides. */
  treeFolders: TreeFolder[];
}

/** A channel by its name, or every channel a glob matches (docs/decisions/0020-live-tab.md). */
export type LiveTopicKind = "channel" | "pattern" | "table" | "broadcast" | "binding" | "queue" | "path";

/** What a Live tab reports while it listens; event counts come at most every 50 ms. */
export type LiveEvent =
  | { type: "listening"; result: number; columns: ColumnMeta[] }
  | { type: "events"; total: number; shown: number }
  | { type: "notice"; text: string }
  | { type: "finished"; total: number; shown: number; limited: boolean; error: CoreError | null };

/** One folder of the object tree: its words and the kinds of object it holds. */
export interface TreeFolder {
  label: string;
  kinds: ObjectKind[];
}

export type Target =
  | { kind: "file"; path: string; readOnly?: boolean }
  | {
      kind: "network";
      host: string;
      port?: number | null;
      user?: string | null;
      password?: string;
      database?: string | null;
      tls?: TlsMode;
    }
  | { kind: "http"; endpoint: string; token?: string };

export interface ConnectionConfig {
  engine: string;
  target: Target;
  options?: Record<string, string>;
  /** Reach the host through this SSH server (docs/decisions/0024-ssh-tunnels.md). */
  ssh?: SshTunnel | null;
}

/** An SSH server a connection goes through; the database's host is as that server sees it. */
export interface SshTunnel {
  host: string;
  /** 22 when null. */
  port: number | null;
  user: string;
  /** The password or the passphrase is blank when it is kept in Windows Credential Manager. */
  auth: { kind: "password"; password: string } | { kind: "key"; path: string; passphrase: string };
}

export interface OpenedConnection {
  id: number;
  engine: EngineInfo;
  serverVersion: string | null;
  /** The saved connection it was opened from, if any. */
  savedId: string | null;
  /** The database the connection opened on, for an engine with databases. */
  database: string | null;
  title: string;
  /** A Supabase project's URL: its Live tab can listen to Realtime too. */
  realtimeUrl: string | null;
  /** What names it across launches, as its history entries keep it. */
  key: string;
}

/** Rows from the first, in the order the grid shows them. */
export interface RowSpan {
  firstRow: number;
  rowCount: number;
}

/** What Test in the connect form learned; nothing stays open after it. */
export interface TestedConnection {
  serverVersion: string | null;
  /** How many databases the login may see, for an engine with databases. */
  databases: number | null;
}

export interface DatabaseInfo {
  name: string;
  isCurrent: boolean;
}

export interface ByteRange {
  start: number;
  end: number;
}

export interface RunStarted {
  run: number;
  /** The UTF-8 byte ranges of the statements the run sends. */
  ranges: ByteRange[];
  /** How many statements the whole text holds. */
  scriptStatements: number;
}

export interface SchemaInfo {
  name: string;
  isDefault: boolean;
}

export type ObjectKind =
  | "table"
  | "view"
  | "materializedView"
  | "tableFunction"
  | "index"
  | "trigger"
  | "function"
  | "procedure"
  | "sequence"
  | "collection"
  | "key"
  | "queue"
  | "exchange"
  | "other";

export interface ObjectInfo {
  schema: string | null;
  name: string;
  kind: ObjectKind;
}

export interface ColumnMeta {
  name: string;
  typeName: string;
  kind: ValueKind;
}

/** A failed command. `code` is stable; the UI words it (lib/errors.ts). */
export interface CoreError {
  code: string;
  message: string;
  engineCode?: string;
  position?: { byteOffset: number };
}

/** A run's event with the run it belongs to, so a page drops what an older run still sends. */
export type RunMessage = RunEvent & { run: number };

export type RunEvent =
  | { type: "statementStarted"; index: number; text: string }
  | {
      type: "setStarted";
      result: number;
      statement: number;
      columns: ColumnMeta[];
      /** The statement inside a SQL Server batch that made the set, as UTF-8 byte offsets into the statement's text. */
      part: ByteRange | null;
    }
  /** The sets of `statement` did not match how its batch was read: drop their parts. */
  | { type: "partsDropped"; statement: number }
  | { type: "rows"; result: number; total: number }
  /** `stoppedAtBytes`: the set stopped at the memory budget (about a quarter of the machine's memory), holding about that many bytes. */
  | { type: "setFinished"; result: number; total: number; limited: boolean; stoppedAtBytes: number | null }
  | { type: "commandDone"; statement: number; rowsAffected: number | null; changesSchema: boolean }
  | { type: "notice"; statement: number; text: string }
  | { type: "databaseChanged"; statement: number; database: string }
  | { type: "statementFailed"; statement: number; error: CoreError }
  | { type: "finished"; elapsedMs: number; cancelled: boolean; failed: boolean };

/** A connection in the library. Its config never carries the secret. */
export interface SavedConnection {
  /** Empty for one not saved yet. */
  id: string;
  name: string;
  config: ConnectionConfig;
  /** The password is kept in Windows Credential Manager. */
  savePassword: boolean;
  /** Milliseconds since the Unix epoch. */
  lastUsed: number | null;
  /** The credential profile it signs in with; its user is copied into the config. */
  profileId: string | null;
  /** A `--conn-*` token's name ("red", "teal"), drawn as a dot beside its name; null is grey. */
  color: string | null;
}

/** One index of a table, for Show Structure's Indexes tab. */
export interface IndexInfo {
  name: string;
  /** Key columns in order; " DESC" after a descending one; an expression's text. */
  columns: string[];
  included: string[];
  unique: boolean;
  primary: boolean;
  /** The engine's name for its kind: btree, CLUSTERED, NONCLUSTERED COLUMNSTORE, gin. */
  method: string;
  filter: string | null;
}

// --- Export, Import, Generate Rows (docs/decisions/0018-export-import-generate.md) ---

/** What a job (export, import, generate) reports. */
export type JobEvent =
  | { type: "progress"; rows: number }
  | { type: "finished"; rows: number; path: string | null }
  | { type: "cancelled" }
  | { type: "failed"; error: CoreError };

export type ExportFormat = "csv" | "json" | "insert";

export interface ExportOptions {
  format: ExportFormat;
  /** CSV's separator: ",", ";" or a tab. */
  delimiter: string;
  header: boolean;
  /** A UTF-8 byte order mark first, for Excel. */
  bom: boolean;
}

export type ValueShape = "integer" | "decimal" | "boolean" | "date" | "timestamp" | "text";

export interface CsvPreview {
  delimiter: string;
  header: string[];
  rows: string[][];
  shapes: ValueShape[];
  /** The type a new table's column takes for each field, in the connection's engine. */
  types: string[];
  /** Records after the header. */
  records: number;
}

export interface CsvOptions {
  delimiter: string;
  header: boolean;
  emptyIsNull: boolean;
}

export interface NewColumn {
  name: string;
  typeName: string;
}

export type ImportTarget = { kind: "existing"; table: TableRef } | { kind: "new"; table: TableRef; columns: NewColumn[] };

export interface ImportPlan {
  /** For each field, the column it goes to; null for a field left out. */
  mapping: (string | null)[];
  create: string | null;
  firstInsert: string | null;
  records: number;
}

export interface GeneratePlan {
  columns: string[];
  key: string | null;
  keyStart: number;
  preview: string;
}

/** A maintenance task on a table, as its engine names it (docs/decisions/0017-tree-actions.md). */
export type Maintenance =
  | "vacuum"
  | "vacuumFull"
  | "analyze"
  | "vacuumAnalyze"
  | "reindex"
  | "vacuumDatabase"
  | "updateStatistics"
  | "rebuild"
  | "reorganize"
  | "checkTable";

/** What the tree's menu asks to do with one object; the core writes its statements. */
export type ObjectAction =
  | { kind: "rename"; name: string }
  | { kind: "truncate" }
  | { kind: "drop"; cascade: boolean }
  | { kind: "maintain"; task: Maintenance }
  | { kind: "comment"; text: string };

/** The one table a query result comes from (docs/decisions/0011-filtering-a-result.md). */
export interface ResultSource {
  /** The database it is in: the run's, or a SQL Server three-part name's. */
  database: string | null;
  table: TableRef;
  /** The statement's WHERE as the table tab's filters, when they can hold it. */
  filters: Filter[];
  matchAny: boolean;
  /** The statement had a WHERE the filters could not hold: the table opens whole. */
  whereLeft: boolean;
}

/** How a script file's bytes are written (docs/decisions/0016-sql-files.md). */
export type TextEncoding = "utf8" | "utf8Bom" | "utf16Le" | "utf16Be";
export type LineEnding = "crlf" | "lf";

/** A script file's text with `
` line endings, and how a save writes it back. */
/** A folder of `.sql` files linked into the sidebar: what is below it, folders first. */
export interface SqlFolder {
  entries: SqlFolderEntry[];
  /** Listing stopped at 5,000 files. */
  truncated: boolean;
}

export interface SqlFolderEntry {
  /** The path below the folder linked, parts joined by `/`. */
  relative: string;
  path: string;
  folder: boolean;
  /** 0 for what sits in the folder linked. */
  depth: number;
}

/** When a file was last written (nanoseconds, as text) and its length: compared, never read as a time. */
export interface FileStamp {
  modified: string;
  size: number;
}

export interface TextFile {
  text: string;
  encoding: TextEncoding;
  lineEnding: LineEnding;
}

/** A user and a password kept under a name, for many connections to sign in with. */
export interface CredentialProfile {
  /** Empty for one not saved yet. */
  id: string;
  name: string;
  user: string;
}

/** How `sort_result` sorted (docs/decisions/0005-sorting-a-result.md). */
export type SortOutcome =
  | {
      /** Run `sql` for the sorted result; `statement` is the one it was written from. */
      kind: "rerun";
      sql: string;
      statement: string;
      database: string | null;
      rowLimit: number | null;
    }
  | { kind: "sorted"; limited: boolean };

export type HistoryOutcome = "succeeded" | "failed" | "cancelled";

/** One statement run from the editor. */
export interface HistoryEntry {
  id: number;
  ranAt: number;
  connection: string;
  /** What names the connection across launches; null for an entry from before it was kept. */
  connectionKey: string | null;
  engine: string;
  database: string | null;
  statement: string;
  durationMs: number;
  rows: number | null;
  outcome: HistoryOutcome;
  error: string | null;
}

/** Named SQL; `connectionId` null shows it for every connection. */
export interface SavedQuery {
  id: string;
  name: string;
  sql: string;
  connectionId: string | null;
  updatedAt: number;
}

export interface TableRef {
  schema: string | null;
  name: string;
}

/** A table's column as the catalog describes it. */
export interface ColumnInfo {
  ordinal: number;
  name: string;
  typeName: string;
  nullable: boolean;
  default: string | null;
  /** Position in the primary key, from 1. */
  primaryKey: number | null;
}

export type FilterOp =
  | "equals"
  | "notEquals"
  | "contains"
  | "notContains"
  | "startsWith"
  | "endsWith"
  | "greater"
  | "greaterOrEqual"
  | "less"
  | "lessOrEqual"
  | "in"
  | "between"
  | "isNull"
  | "isNotNull"
  | "raw";

/** One condition of a table tab; `raw` takes `value` as SQL and ignores `column`. */
export interface Filter {
  column: string;
  op: FilterOp;
  value: string;
  /** The upper end of `between`. */
  second: string;
}

/** One page of a table (docs/decisions/0006-table-browsing.md). */
export interface BrowseQuery {
  table: TableRef;
  filters: Filter[];
  matchAny: boolean;
  sort: { column: string; descending: boolean }[];
  /** The primary key's columns, which break ties. */
  key: string[];
  offset: number;
  limit: number;
}

export interface BrowseStatements {
  page: string;
  count: string;
}

export type CompletionKind = "schema" | "table" | "view" | "column" | "alias";

/** A name the editor offers (docs/decisions/0007-autocomplete.md). */
export interface CompletionItem {
  label: string;
  /** What replaces the word typed, quoted when the name needs it. */
  apply: string;
  kind: CompletionKind;
  detail: string;
  boost: number;
}

export interface CompletionReply {
  /** The UTF-8 byte offset where the word the items replace starts. */
  from: number;
  items: CompletionItem[];
}

/** What a Redis key holds (docs/decisions/0008-key-value-engines.md). */
export type KeyKind = "string" | "list" | "set" | "sortedSet" | "hash" | "stream" | "other";

export interface KeyInfo {
  name: string;
  kind: KeyKind;
  /** Milliseconds before it expires; null when it does not. */
  ttlMs: number | null;
}

export interface KeyScan {
  pattern: string;
  /** Where the last step stopped; null to start. */
  cursor: string | null;
  /** How many keys the server looks at in a step: a hint. */
  count: number;
  kind: KeyKind | null;
}

export interface KeyPage {
  keys: KeyInfo[];
  /** Null once the scan has seen every key. */
  cursor: string | null;
}

export interface KeyDetail {
  kind: KeyKind;
  ttlMs: number | null;
  /** Elements in a collection, bytes in a string. */
  length: number;
}

/** A key read into a result set. */
export interface KeyRead {
  result: number | null;
  columns: ColumnMeta[];
  detail: KeyDetail;
  totalRows: number;
  limited: boolean;
  /** The set stopped at the memory budget holding about this many bytes. */
  stoppedAtBytes: number | null;
  notices: string[];
}

/** What a cell becomes when edits are saved (docs/decisions/0010-editing-rows.md). */
export type NewValue = { kind: "null" } | { kind: "default" } | { kind: "text"; text: string };

export interface CellEdit {
  column: number;
  value: NewValue;
}

/** A table tab's pending edits; rows are rows of `result`, the page it shows. */
export interface EditRequest {
  result: number;
  table: TableRef;
  key: string[];
  updates: { row: number; cells: CellEdit[] }[];
  deletes: number[];
  inserts: CellEdit[][];
}

/** A condition on a query result's rows (docs/decisions/0011-filtering-a-result.md): the table tab's, without `raw`. */
export type ResultFilterOp = Exclude<FilterOp, "raw">;

/** One condition on a query result. `column` is the column's index: two columns can share a name. */
export interface ResultFilter {
  column: number;
  op: ResultFilterOp;
  value: string;
  /** The upper end of `between`. */
  second: string;
}

/** What a result shows under its filter. */
export interface ResultCounts {
  /** The rows the filter keeps; every row held when no filter is on. */
  shownRows: number;
  /** The rows the result holds. */
  totalRows: number;
  filtered: boolean;
  /** The result stopped at its row limit: the filter covers only the rows loaded. */
  limited: boolean;
}

/** A result's filter as a WHERE clause to copy, never run. */
export interface ResultWhere {
  /** `WHERE ...` without a trailing `;`; empty when no condition could be written. */
  sql: string;
  /** Indexes into the filters of the conditions left out: their column's name is empty or shared. */
  leftOut: number[];
}

/** A newer version than this one, as its release announces it (docs/decisions/0028-updates.md). */
export interface UpdateInfo {
  version: string;
  currentVersion: string;
  /** What changed, as the release's notes say it: Markdown, shown as text. */
  notes: string;
  /** When it was published (RFC 3339), when the release says. */
  date: string | null;
  /** A critical fix: the app is not used until it is installed. */
  critical: boolean;
}

/** How much of an update's installer has arrived. */
export interface UpdateProgress {
  downloaded: number;
  total: number | null;
}
