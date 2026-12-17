//! Переименование клиента в базе бота: строка `clients` меняет имя на месте,
//! поэтому `traffic_*` (по `client_id`) и группа (`clients.group_id`)
//! переходят сами, а журнал `events` (по имени) переносится явным UPDATE.

use crate::store::{EventKind, Store};

impl Store {
    /// Переименовать `old` в `new` одной транзакцией.
    ///
    /// - Удалённый тёзка (`new` с `removed_at` не NULL) отодвигается в
    ///   `new#<id>` вместе со своими событиями: имя с `#` не проходит
    ///   `validate_name`, с живым клиентом не столкнётся.
    /// - Живой тёзка → `Err(SqliteFailure(ConstraintViolation))`, ничего не
    ///   меняется. Нет строки `old` → `Err(QueryReturnedNoRows)`, тоже без
    ///   изменений.
    /// - Строка получает `removed_at = NULL`, пишется событие `rename`
    ///   (`client = new`, `details = old`).
    pub fn rename_client(
        &self,
        old: &str,
        new: &str,
        now: i64,
        actor: i64,
    ) -> Result<(), rusqlite::Error> {
        self.with_conn(|c| {
            let tx = c.unchecked_transaction()?;
            // Нет строки old — QueryReturnedNoRows.
            tx.query_row("SELECT id FROM clients WHERE name=?1", [old], |r| {
                r.get::<_, i64>(0)
            })?;
            let namesake: Option<(i64, Option<i64>)> = match tx.query_row(
                "SELECT id, removed_at FROM clients WHERE name=?1",
                [new],
                |r| Ok((r.get(0)?, r.get(1)?)),
            ) {
                Ok(v) => Some(v),
                Err(rusqlite::Error::QueryReturnedNoRows) => None,
                Err(e) => return Err(e),
            };
            if let Some((id, removed_at)) = namesake {
                if removed_at.is_none() {
                    return Err(rusqlite::Error::SqliteFailure(
                        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
                        Some(format!("client {new} already exists")),
                    ));
                }
                let archived = format!("{new}#{id}");
                tx.execute(
                    "UPDATE clients SET name=?1 WHERE id=?2",
                    rusqlite::params![archived, id],
                )?;
                tx.execute(
                    "UPDATE events SET client=?1 WHERE client=?2",
                    rusqlite::params![archived, new],
                )?;
            }
            tx.execute(
                "UPDATE clients SET name=?1, removed_at=NULL WHERE name=?2",
                rusqlite::params![new, old],
            )?;
            tx.execute(
                "UPDATE events SET client=?1 WHERE client=?2",
                rusqlite::params![new, old],
            )?;
            tx.execute(
                "INSERT INTO events(ts, kind, client, actor, details) VALUES(?1,?2,?3,?4,?5)",
                rusqlite::params![now, EventKind::Rename.as_str(), new, actor, old],
            )?;
            tx.commit()
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::store::stats::Sample;
    use crate::store::{EventKind, Store};

    fn seed_daily(store: &Store, name: &str) {
        store
            .with_conn(|c| {
                c.execute(
                    "INSERT INTO clients(name, ip, first_seen, last_seen) VALUES(?1, '', 0, 0)
                     ON CONFLICT(name) DO NOTHING",
                    [name],
                )?;
                let id: i64 =
                    c.query_row("SELECT id FROM clients WHERE name=?1", [name], |r| r.get(0))?;
                c.execute(
                    "INSERT INTO traffic_daily(client_id, day_ts, rx_bytes, tx_bytes, online_minutes)
                     VALUES(?1, ?2, 10, 20, 1)",
                    rusqlite::params![id, 99 * 86400],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn client_names(store: &Store) -> Vec<String> {
        store
            .with_conn(|c| {
                let mut s = c.prepare("SELECT name FROM clients ORDER BY id")?;
                let rows = s.query_map([], |r| r.get(0))?;
                rows.collect()
            })
            .unwrap()
    }

    const NOW: i64 = 100 * 86400 + 3600;

    #[test]
    fn rename_keeps_traffic_group_and_history() {
        let store = Store::open_in_memory();
        seed_daily(&store, "alice");
        let g = store.create_group("fam", 0).unwrap();
        store.assign_client_group("alice", Some(g), 1);
        store.log_event(5, EventKind::ClientAdd, Some("alice"), Some(1), None);
        let before = store.traffic_summary(Some("alice"), NOW);
        assert_eq!(before.total.rx, 10);

        store.rename_client("alice", "bob", NOW, 42).unwrap();

        assert_eq!(store.traffic_summary(Some("bob"), NOW), before);
        assert_eq!(store.client_group("bob"), Some(g));
        assert_eq!(store.client_group("alice"), None);
        let ev = store.client_events("bob", 10);
        assert!(ev.iter().any(|e| e.kind == "client_add"));
        let r = ev.iter().find(|e| e.kind == "rename").unwrap();
        assert_eq!(r.details.as_deref(), Some("alice"));
        assert_eq!(r.actor, Some(42));
        assert!(store.client_events("alice", 10).is_empty());
    }

    #[test]
    fn rename_moves_away_removed_namesake() {
        let store = Store::open_in_memory();
        let g_old = store.create_group("old", 0).unwrap();
        let g_live = store.create_group("live", 0).unwrap();
        seed_daily(&store, "bob");
        store.assign_client_group("bob", Some(g_old), 1);
        store.log_event(5, EventKind::ClientAdd, Some("bob"), Some(1), None);
        store.log_event(6, EventKind::ClientRemove, Some("bob"), Some(1), None);
        store
            .with_conn(|c| c.execute("UPDATE clients SET removed_at=7 WHERE name='bob'", []))
            .unwrap();
        let bob_id: i64 = store
            .with_conn(|c| c.query_row("SELECT id FROM clients WHERE name='bob'", [], |r| r.get(0)))
            .unwrap();
        store.assign_client_group("alice", Some(g_live), 1);

        store.rename_client("alice", "bob", NOW, 42).unwrap();

        let archived = format!("bob#{bob_id}");
        assert!(client_names(&store).contains(&archived));
        assert_eq!(store.client_group(&archived), Some(g_old));
        let ev = store.client_events(&archived, 10);
        assert_eq!(ev.len(), 2);
        assert_eq!(store.traffic_summary(Some(&archived), NOW).total.rx, 10);
        assert_eq!(store.client_group("bob"), Some(g_live));
        let new_ev = store.client_events("bob", 10);
        assert!(new_ev.iter().all(|e| e.kind == "rename"));
        assert_eq!(store.traffic_summary(Some("bob"), NOW).total.rx, 0);
    }

    #[test]
    fn rename_refuses_live_namesake() {
        let store = Store::open_in_memory();
        store.assign_client_group("alice", None, 1);
        store.assign_client_group("bob", None, 1);
        store.log_event(5, EventKind::ClientAdd, Some("alice"), Some(1), None);
        assert!(store.rename_client("alice", "bob", NOW, 42).is_err());
        assert_eq!(client_names(&store), vec!["alice", "bob"]);
        let ev = store.client_events("alice", 10);
        assert_eq!(ev.len(), 1);
        assert!(store.client_events("bob", 10).is_empty());
        // Нет исходной строки — тоже ошибка без изменений.
        assert!(store.rename_client("ghost", "zed", NOW, 42).is_err());
        assert_eq!(client_names(&store), vec!["alice", "bob"]);
    }

    #[test]
    fn ingest_after_rename_does_not_resurrect_old() {
        let store = Store::open_in_memory();
        store.assign_client_group("alice", None, 1);
        store.rename_client("alice", "bob", NOW, 42).unwrap();
        store.ingest(
            NOW + 10,
            &[Sample {
                name: "bob".into(),
                ip: "10.0.0.2".into(),
                rx: 1,
                tx: 1,
                last_handshake: None,
            }],
        );
        assert_eq!(client_names(&store), vec!["bob"]);
        let removed: Option<i64> = store
            .with_conn(|c| {
                c.query_row("SELECT removed_at FROM clients WHERE name='bob'", [], |r| {
                    r.get(0)
                })
            })
            .unwrap();
        assert_eq!(removed, None);
    }
}
