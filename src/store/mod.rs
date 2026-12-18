//! Единственный владелец SQLite-БД бота. Все таблицы, миграции схемы и
//! доступ к соединению живут здесь; наружу — типизированные методы
//! (settings/stats/events в соседних файлах модуля).

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

mod backups;
mod events;
mod groups;
mod rename;
mod settings;
mod stats;
mod users;

pub use backups::{BackupKind, BackupRow};
pub use events::{EventKind, EventRow};
pub use groups::{
    gen_invite_token, GroupError, GroupRow, InviteRow, InviteUse, ListScope, QuotaAssign,
    INVITE_TTL_SECS,
};
pub use settings::{BackupFailure, BackupSchedule, Period};
pub use stats::{PeriodTotals, Sample, TrafficSummary};
pub use users::{UserAdd, UserInviteUse, UserRow, UsersHold, USER_LIMIT_DEFAULT, USER_LIMIT_MAX};

/// SQL-батчи миграций: индекс в массиве + 1 == schema_version после применения.
/// Только добавлять в конец — существующие батчи менять нельзя (уже применены
/// на живых установках).
pub(crate) const MIGRATIONS: &[&str] = &[
    // v1: базовая схема. meta — IF NOT EXISTS: её создаёт migrate() ещё до
    // применения батчей (нужна, чтобы прочитать schema_version).
    r#"
    CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE clients(
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE,
        ip TEXT NOT NULL DEFAULT '',
        first_seen INTEGER NOT NULL,
        last_seen INTEGER NOT NULL,
        removed_at INTEGER
    );
    CREATE TABLE traffic_samples(
        client_id INTEGER NOT NULL REFERENCES clients(id),
        ts INTEGER NOT NULL,
        rx INTEGER NOT NULL,
        tx INTEGER NOT NULL,
        rx_delta INTEGER NOT NULL,
        tx_delta INTEGER NOT NULL,
        online INTEGER NOT NULL
    );
    CREATE INDEX idx_samples_client_ts ON traffic_samples(client_id, ts);
    CREATE INDEX idx_samples_ts ON traffic_samples(ts);
    CREATE TABLE traffic_hourly(
        client_id INTEGER NOT NULL REFERENCES clients(id),
        hour_ts INTEGER NOT NULL,
        rx_bytes INTEGER NOT NULL,
        tx_bytes INTEGER NOT NULL,
        online_minutes INTEGER NOT NULL,
        PRIMARY KEY(client_id, hour_ts)
    );
    CREATE TABLE traffic_daily(
        client_id INTEGER NOT NULL REFERENCES clients(id),
        day_ts INTEGER NOT NULL,
        rx_bytes INTEGER NOT NULL,
        tx_bytes INTEGER NOT NULL,
        online_minutes INTEGER NOT NULL,
        PRIMARY KEY(client_id, day_ts)
    );
    CREATE TABLE events(
        id INTEGER PRIMARY KEY,
        ts INTEGER NOT NULL,
        kind TEXT NOT NULL,
        client TEXT,
        actor INTEGER,
        details TEXT
    );
    CREATE INDEX idx_events_ts ON events(ts);
    CREATE INDEX idx_events_client ON events(client, ts);
    "#,
    // v2: группы и делегирование (issue #20). Принадлежность клиента к группе —
    // только в БД; manage_amneziawg.sh про группы не знает.
    r#"
    CREATE TABLE groups(
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE,
        max_clients INTEGER,
        created_at INTEGER NOT NULL
    );
    CREATE TABLE group_admins(
        group_id INTEGER NOT NULL REFERENCES groups(id),
        user_id INTEGER NOT NULL,
        added_at INTEGER NOT NULL,
        added_by INTEGER NOT NULL,
        PRIMARY KEY(group_id, user_id)
    );
    CREATE TABLE invites(
        token TEXT PRIMARY KEY,
        group_id INTEGER NOT NULL REFERENCES groups(id),
        created_by INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        expires_at INTEGER NOT NULL,
        used_by INTEGER,
        used_at INTEGER
    );
    ALTER TABLE clients ADD COLUMN group_id INTEGER REFERENCES groups(id);
    "#,
    // v3: метаданные бэкапов бота (#35, #53). Файлы лежат в
    // clients_dir/backups/awgram/, строки — кэш и носитель комментария/пина.
    r#"
    CREATE TABLE backups(
        name       TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        kind       TEXT NOT NULL,
        actor      INTEGER,
        comment    TEXT,
        pinned     INTEGER NOT NULL DEFAULT 0,
        size       INTEGER NOT NULL,
        sha256     TEXT,
        has_db     INTEGER NOT NULL,
        clients    INTEGER,
        groups     INTEGER
    );
    "#,
    // v4: самообслуживание (users): пользователи сами выпускают конфиги.
    // Владение конфигом — clients.owner_user_id; приглашения отдельные от групповых.
    r#"
    CREATE TABLE users(
        user_id     INTEGER PRIMARY KEY,
        name        TEXT NOT NULL DEFAULT '',
        username    TEXT,
        prefix      TEXT NOT NULL UNIQUE,
        max_configs INTEGER,
        expires_at  INTEGER,
        warn_stage  INTEGER NOT NULL DEFAULT 0,
        expired_done INTEGER NOT NULL DEFAULT 0,
        added_at    INTEGER NOT NULL,
        added_by    INTEGER NOT NULL
    );
    CREATE TABLE user_invites(
        token      TEXT PRIMARY KEY,
        created_by INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        expires_at INTEGER NOT NULL,
        used_by    INTEGER,
        used_at    INTEGER
    );
    ALTER TABLE clients ADD COLUMN owner_user_id INTEGER;
    "#,
];

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            // В проде каталог создаёт install.sh; здесь — на случай dev-запуска.
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        migrate(&conn)?;
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    /// БД в памяти — для тестов store и соседних модулей.
    pub fn open_in_memory() -> Store {
        let conn = Connection::open_in_memory().expect("in-memory sqlite");
        migrate(&conn).expect("миграции на пустой БД не могут падать");
        Store {
            conn: Mutex::new(conn),
        }
    }

    pub fn schema_version(&self) -> i64 {
        self.with_conn(|c| {
            c.query_row(
                "SELECT value FROM meta WHERE key = 'schema_version'",
                [],
                |r| r.get::<_, String>(0),
            )
        })
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
    }

    pub(crate) fn with_conn<T>(
        &self,
        f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> rusqlite::Result<T> {
        let conn = self.conn.lock().unwrap();
        f(&conn)
    }

    /// Число миграций == актуальная schema_version.
    pub fn current_schema() -> i64 {
        MIGRATIONS.len() as i64
    }

    /// Консистентный снимок живой БД в файл (SQLite backup API, работает при WAL).
    pub fn snapshot_to(&self, path: &Path) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        let mut dst = Connection::open(path)?;
        let b = rusqlite::backup::Backup::new(&conn, &mut dst)?;
        b.run_to_completion(256, std::time::Duration::from_millis(5), None)
    }

    /// Заменяет содержимое живой БД снимком и доводит схему до текущей.
    /// Копирование постранично внутри транзакции назначения: при ошибке
    /// копирования живая БД остаётся прежней (`RestoreFailure::hold` — None).
    /// `hold_if_users` — сразу после миграции, под тем же замком, выставить
    /// стоп сроков по восстановленной БД (`users::apply_restore_hold`); это
    /// делается и когда упала миграция — данные снимка тогда уже живые.
    pub fn restore_from(
        &self,
        path: &Path,
        hold_if_users: bool,
    ) -> Result<UsersHold, RestoreFailure> {
        let mut conn = self.conn.lock().unwrap();
        let not_live = |error| RestoreFailure { error, hold: None };
        let src = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(not_live)?;
        {
            let b = rusqlite::backup::Backup::new(&src, &mut conn).map_err(not_live)?;
            b.run_to_completion(256, std::time::Duration::from_millis(5), None)
                .map_err(not_live)?;
        }
        let migrated = migrate(&conn);
        let hold = if hold_if_users {
            Store::apply_restore_hold(&conn)
        } else {
            UsersHold::NotNeeded
        };
        match migrated {
            Ok(()) => Ok(hold),
            Err(error) => Err(RestoreFailure {
                error,
                hold: Some(hold),
            }),
        }
    }
}

/// Провал `Store::restore_from`.
#[derive(Debug)]
pub struct RestoreFailure {
    pub error: rusqlite::Error,
    /// None — живая БД прежняя (не скопировалось). Some — данные снимка уже
    /// живые (упала миграция), и стоп сроков для них выставлен так.
    pub hold: Option<UsersHold>,
}

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL)",
    )?;
    let current: i64 = conn
        .query_row(
            "SELECT value FROM meta WHERE key='schema_version'",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    for (i, batch) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i64;
        if version > current {
            conn.execute_batch(batch)?;
            conn.execute(
                "INSERT INTO meta(key,value) VALUES('schema_version',?1)
                 ON CONFLICT(key) DO UPDATE SET value=?1",
                [version.to_string()],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_creates_schema_and_version() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("sub/awgram.db")).unwrap();
        assert_eq!(store.schema_version(), 4);
    }

    #[test]
    fn reopen_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("awgram.db");
        drop(Store::open(&path).unwrap());
        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version(), 4);
    }

    #[test]
    fn in_memory_store_works() {
        let store = Store::open_in_memory();
        assert_eq!(store.schema_version(), 4);
    }

    #[test]
    fn snapshot_and_restore_roundtrip_with_migrate() {
        let dir = tempfile::tempdir().unwrap();
        let live = Store::open(&dir.path().join("live.db")).unwrap();
        live.set_psk_default(true);
        let snap = dir.path().join("snap.db");
        live.snapshot_to(&snap).unwrap();
        // снимок — самостоятельная БД с той же схемой
        let s2 = Store::open(&snap).unwrap();
        assert!(s2.psk_default());
        drop(s2);
        // меняем живую и откатываем из снимка
        live.set_psk_default(false);
        live.restore_from(&snap, false).unwrap();
        assert!(live.psk_default());
        assert_eq!(live.schema_version(), Store::current_schema());
    }

    #[test]
    fn restore_from_writes_hold_for_restored_db() {
        let dir = tempfile::tempdir().unwrap();
        let src = Store::open(&dir.path().join("src.db")).unwrap();
        let snap_users = dir.path().join("users.db");
        src.add_user(42, "Ann", None, 1, 10);
        assert!(src.set_users_expiry_hold(false));
        src.snapshot_to(&snap_users).unwrap();
        src.remove_user(42);
        assert!(src.set_users_expiry_hold(true));
        let snap_empty = dir.path().join("empty.db");
        src.snapshot_to(&snap_empty).unwrap();

        let live = Store::open(&dir.path().join("live.db")).unwrap();
        // пользователи есть, а в снимке стоп снят — после замены он включён
        assert_eq!(
            live.restore_from(&snap_users, true).unwrap(),
            UsersHold::Set
        );
        assert!(live.users_expiry_hold());
        // пользователей нет, а в снимке стоп стоит — снят
        assert_eq!(
            live.restore_from(&snap_empty, true).unwrap(),
            UsersHold::NotNeeded
        );
        assert!(!live.users_expiry_hold());
        // без hold_if_users — значение из снимка как есть
        live.restore_from(&snap_empty, false).unwrap();
        assert!(live.users_expiry_hold());
        // не скопировалось — живая БД прежняя, стоп не трогали
        let err = live
            .restore_from(&dir.path().join("missing.db"), true)
            .unwrap_err();
        assert!(err.hold.is_none());
        assert!(live.users_expiry_hold());
    }

    #[test]
    fn restore_from_older_schema_migrates() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("old.db");
        {
            let c = Connection::open(&old).unwrap();
            c.execute_batch(
                "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 INSERT INTO meta VALUES('schema_version','0');",
            )
            .unwrap();
        }
        let live = Store::open(&dir.path().join("live.db")).unwrap();
        live.restore_from(&old, false).unwrap();
        assert_eq!(live.schema_version(), Store::current_schema());
        // таблицы v1..v3 появились
        assert!(live.backup_row("x").is_none());
    }
}
