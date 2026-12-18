//! Пользователи самообслуживания: свои конфиги, лимиты, срок, приглашения.
//! Владение конфигом — clients.owner_user_id (бот-слой знает только БД;
//! сами клиенты создаёт/удаляет vpn-слой).

use rusqlite::OptionalExtension;

use crate::store::groups::{gen_invite_token, INVITE_TTL_SECS};
use crate::store::Store;

/// Верхняя граница лимита конфигов (и личного, и по умолчанию).
pub const USER_LIMIT_MAX: i64 = 50;
/// Лимит по умолчанию, пока владелец не менял настройку.
pub const USER_LIMIT_DEFAULT: i64 = 2;

const KEY_MAX_DEFAULT: &str = "user_max_configs_default";
const KEY_EXPIRY_HOLD: &str = "users_expiry_hold";

#[derive(Debug, Clone, PartialEq)]
pub struct UserRow {
    pub user_id: i64,
    pub name: String,
    pub username: Option<String>,
    pub prefix: String,
    pub max_configs: Option<i64>,
    pub expires_at: Option<i64>,
    pub warn_stage: i64,
    pub expired_done: bool,
    pub added_at: i64,
    pub added_by: i64,
}

/// Стоп сроков после восстановления БД (`Store::restore_from`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsersHold {
    /// Пользователей в восстановленной БД нет — стоп снят.
    NotNeeded,
    /// Пользователи есть — стоп включён.
    Set,
    /// Пользователи есть, а стоп не записался.
    Failed,
}

#[derive(Debug, PartialEq)]
pub enum UserAdd {
    Added(UserRow),
    /// Пользователь уже есть — вернулась существующая строка.
    Exists(UserRow),
    /// Ошибка БД или не нашлось свободного префикса за 50 попыток (залогировано).
    Failed,
}

#[derive(Debug, PartialEq)]
pub enum UserInviteUse {
    Joined(UserRow),
    /// Уже пользователь: токен не тратится.
    AlreadyUser(UserRow),
    /// Токен не найден / истёк / использован / отозван (или ошибка БД).
    Invalid,
}

const USER_COLS: &str = "user_id, name, username, prefix, max_configs, expires_at, \
                         warn_stage, expired_done, added_at, added_by";

fn map_user(r: &rusqlite::Row) -> rusqlite::Result<UserRow> {
    Ok(UserRow {
        user_id: r.get(0)?,
        name: r.get(1)?,
        username: r.get(2)?,
        prefix: r.get(3)?,
        max_configs: r.get(4)?,
        expires_at: r.get(5)?,
        warn_stage: r.get(6)?,
        expired_done: r.get::<_, i64>(7)? != 0,
        added_at: r.get(8)?,
        added_by: r.get(9)?,
    })
}

fn select_user(c: &rusqlite::Connection, user_id: i64) -> rusqlite::Result<Option<UserRow>> {
    c.query_row(
        &format!("SELECT {USER_COLS} FROM users WHERE user_id=?1"),
        [user_id],
        map_user,
    )
    .optional()
}

/// Случайный префикс `[a-z][a-z0-9]{2}`.
fn gen_prefix() -> String {
    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut s = String::with_capacity(3);
    s.push(LETTERS[rand::random_range(0..LETTERS.len())] as char);
    for _ in 0..2 {
        s.push(CHARS[rand::random_range(0..CHARS.len())] as char);
    }
    s
}

/// INSERT пользователя с подбором свободного префикса (до 50 попыток).
/// Вызывать под одним захватом соединения, user_id заведомо свободен.
fn insert_user(
    c: &rusqlite::Connection,
    user_id: i64,
    name: &str,
    username: Option<&str>,
    added_by: i64,
    now: i64,
) -> rusqlite::Result<()> {
    let mut last = None;
    for _ in 0..50 {
        match c.execute(
            "INSERT INTO users(user_id, name, username, prefix, added_at, added_by)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![user_id, name, username, gen_prefix(), now, added_by],
        ) {
            Ok(_) => return Ok(()),
            Err(rusqlite::Error::SqliteFailure(f, m))
                if f.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                last = Some(rusqlite::Error::SqliteFailure(f, m));
            }
            Err(e) => return Err(e),
        }
    }
    Err(last.expect("цикл выполнился хотя бы раз"))
}

impl Store {
    /// Добавляет пользователя с новым уникальным префиксом. Ошибка БД (в
    /// т.ч. исчерпание 50 попыток подбора префикса) → `UserAdd::Failed`.
    pub fn add_user(
        &self,
        user_id: i64,
        name: &str,
        username: Option<&str>,
        added_by: i64,
        now: i64,
    ) -> UserAdd {
        let res = self.with_conn(|c| {
            if let Some(u) = select_user(c, user_id)? {
                return Ok(UserAdd::Exists(u));
            }
            insert_user(c, user_id, name, username, added_by, now)?;
            let u = select_user(c, user_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
            Ok(UserAdd::Added(u))
        });
        match res {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(error = %e, user_id, "не удалось добавить пользователя");
                UserAdd::Failed
            }
        }
    }

    pub fn user(&self, user_id: i64) -> Option<UserRow> {
        self.with_conn(|c| select_user(c, user_id))
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, user_id, "не удалось прочитать пользователя");
                None
            })
    }

    /// По имени без учёта регистра, затем по user_id.
    pub fn list_users(&self) -> Vec<UserRow> {
        self.with_conn(|c| {
            let mut stmt = c.prepare(&format!(
                "SELECT {USER_COLS} FROM users ORDER BY name COLLATE NOCASE, user_id"
            ))?;
            let rows = stmt.query_map([], map_user)?;
            rows.collect()
        })
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "не удалось прочитать пользователей");
            Vec::new()
        })
    }

    /// Обновляет показываемые имя и @username (зовётся при обращении к боту).
    pub fn touch_user(&self, user_id: i64, name: &str, username: Option<&str>) {
        if let Err(e) = self.with_conn(|c| {
            c.execute(
                "UPDATE users SET name=?2, username=?3 WHERE user_id=?1",
                rusqlite::params![user_id, name, username],
            )
        }) {
            tracing::error!(error = %e, user_id, "не удалось обновить имя пользователя");
        }
    }

    /// false — пользователя нет (или ошибка БД).
    pub fn set_user_limit(&self, user_id: i64, max: Option<i64>) -> bool {
        self.exec_user(
            user_id,
            "UPDATE users SET max_configs=?2 WHERE user_id=?1",
            max,
            "не удалось сохранить лимит пользователя",
        )
    }

    /// Новый срок сбрасывает стадии предупреждений и признак «истечение
    /// обработано». false — пользователя нет (или ошибка БД).
    pub fn set_user_expiry(&self, user_id: i64, expires_at: Option<i64>) -> bool {
        self.exec_user(
            user_id,
            "UPDATE users SET expires_at=?2, warn_stage=0, expired_done=0 WHERE user_id=?1",
            expires_at,
            "не удалось сохранить срок пользователя",
        )
    }

    fn exec_user(&self, user_id: i64, sql: &str, v: Option<i64>, msg: &str) -> bool {
        match self.with_conn(|c| c.execute(sql, rusqlite::params![user_id, v])) {
            Ok(n) => n > 0,
            Err(e) => {
                tracing::error!(error = %e, user_id, "{msg}");
                false
            }
        }
    }

    /// Записывает стадию предупреждения, только если срок всё ещё
    /// `expires_at` и стадия ниже `stage`: владелец мог сменить срок (это
    /// сбрасывает стадии) между чтением и записью. true — строка изменена,
    /// и предупреждение можно отправлять; false — устарело или ошибка БД.
    pub fn set_user_warn_stage(&self, user_id: i64, stage: i64, expires_at: Option<i64>) -> bool {
        match self.with_conn(|c| {
            c.execute(
                "UPDATE users SET warn_stage=?2
                 WHERE user_id=?1 AND expires_at IS ?3 AND warn_stage < ?2",
                rusqlite::params![user_id, stage, expires_at],
            )
        }) {
            Ok(n) => n > 0,
            Err(e) => {
                tracing::error!(error = %e, user_id, "не удалось сохранить стадию предупреждения");
                false
            }
        }
    }

    /// Отмечает истечение объявленным — только если срок всё ещё
    /// `expires_at` и отметки ещё нет. true — строка изменена, и об истечении
    /// можно сообщать; false — срок сменили, уже отмечено или ошибка БД.
    pub fn set_user_expired_done(&self, user_id: i64, expires_at: Option<i64>) -> bool {
        match self.with_conn(|c| {
            c.execute(
                "UPDATE users SET expired_done=1
                 WHERE user_id=?1 AND expires_at IS ?2 AND expired_done=0",
                rusqlite::params![user_id, expires_at],
            )
        }) {
            Ok(n) => n > 0,
            Err(e) => {
                tracing::error!(error = %e, user_id, "не удалось отметить истечение пользователя");
                false
            }
        }
    }

    /// Удаляет пользователя; его клиенты остаются в clients без владельца
    /// (удаление самих VPN-клиентов — дело вызывающего). false — ошибка БД
    /// (залогирована), ничего не изменилось.
    pub fn remove_user(&self, user_id: i64) -> bool {
        match self.with_conn(|c| {
            let tx = c.unchecked_transaction()?;
            tx.execute(
                "UPDATE clients SET owner_user_id=NULL WHERE owner_user_id=?1",
                [user_id],
            )?;
            tx.execute("DELETE FROM users WHERE user_id=?1", [user_id])?;
            tx.commit()
        }) {
            Ok(()) => true,
            Err(e) => {
                tracing::error!(error = %e, user_id, "не удалось удалить пользователя");
                false
            }
        }
    }

    pub fn user_max_default(&self) -> i64 {
        self.get_json(KEY_MAX_DEFAULT).unwrap_or(USER_LIMIT_DEFAULT)
    }

    pub fn set_user_max_default(&self, v: i64) {
        self.set_json(KEY_MAX_DEFAULT, &v);
    }

    /// Действующий лимит: личный или значение по умолчанию.
    pub fn user_limit(&self, u: &UserRow) -> i64 {
        u.max_configs.unwrap_or_else(|| self.user_max_default())
    }

    /// Пауза истечения сроков (напр. после восстановления из бэкапа).
    pub fn users_expiry_hold(&self) -> bool {
        self.get_json(KEY_EXPIRY_HOLD).unwrap_or(false)
    }

    /// false — не записалось (ошибка БД, залогирована).
    pub fn set_users_expiry_hold(&self, on: bool) -> bool {
        self.try_set_json(KEY_EXPIRY_HOLD, &on)
    }

    /// Стоп сроков для только что восстановленной БД — на соединении, которое
    /// `Store::restore_from` держит под замком: между заменой БД и записью
    /// стопа никто не увидит значение из снимка. Есть пользователи — стоп
    /// включается, нет — снимается (без них он не нужен). Не читается таблица
    /// users (снимок без неё) — пользователей нет: задача сроков их тоже не
    /// увидит.
    pub(super) fn apply_restore_hold(c: &rusqlite::Connection) -> UsersHold {
        let has_users = c
            .query_row("SELECT EXISTS(SELECT 1 FROM users)", [], |r| {
                r.get::<_, i64>(0)
            })
            .map(|v| v > 0)
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "не удалось проверить пользователей восстановленной БД");
                false
            });
        let written = c.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=?2",
            rusqlite::params![KEY_EXPIRY_HOLD, if has_users { "true" } else { "false" }],
        );
        match (has_users, written) {
            (true, Ok(_)) => UsersHold::Set,
            (true, Err(e)) => {
                tracing::error!(error = %e, "БД восстановлена, а стоп сроков не записался");
                UsersHold::Failed
            }
            (false, Ok(_)) => UsersHold::NotNeeded,
            (false, Err(e)) => {
                tracing::warn!(error = %e, "не удалось снять стоп сроков в восстановленной БД");
                UsersHold::NotNeeded
            }
        }
    }

    // ---- владение конфигами ----

    /// Привязка клиента к пользователю (None — отвязка). Строки clients может
    /// ещё не быть — upsert, как assign_client_group; «оживляет» удалённого,
    /// и тогда это новый клиент с тем же именем: first_seen = now. Конфиг
    /// пользователя не бывает в группе — при назначении владельца group_id
    /// сбрасывается (иначе оживлённая строка унесла бы старую группу и
    /// стала видна её админу). false — ошибка БД (залогирована).
    pub fn set_client_owner(&self, name: &str, owner: Option<i64>, now: i64) -> bool {
        match self.with_conn(|c| {
            c.execute(
                "INSERT INTO clients(name, ip, first_seen, last_seen, owner_user_id)
                 VALUES(?1, '', ?2, ?2, ?3)
                 ON CONFLICT(name) DO UPDATE SET owner_user_id=?3,
                     group_id=CASE WHEN ?3 IS NOT NULL THEN NULL ELSE group_id END,
                     first_seen=CASE WHEN removed_at IS NULL THEN first_seen ELSE ?2 END,
                     removed_at=NULL",
                rusqlite::params![name, now, owner],
            )
        }) {
            Ok(_) => true,
            Err(e) => {
                tracing::error!(error = %e, client = name, "не удалось привязать клиента к пользователю");
                false
            }
        }
    }

    /// Владелец живого клиента.
    pub fn client_owner(&self, name: &str) -> Option<i64> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT owner_user_id FROM clients WHERE name=?1 AND removed_at IS NULL",
                [name],
                |r| r.get::<_, Option<i64>>(0),
            )
        })
        .ok()
        .flatten()
    }

    /// Есть ли живая строка клиента с таким именем (чей бы он ни был).
    pub fn client_live(&self, name: &str) -> bool {
        self.with_conn(|c| {
            c.query_row(
                "SELECT EXISTS(SELECT 1 FROM clients WHERE name=?1 AND removed_at IS NULL)",
                [name],
                |r| r.get::<_, i64>(0),
            )
        })
        .map(|v| v > 0)
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, client = name, "не удалось проверить имя клиента");
            false
        })
    }

    /// Когда живой клиент впервые появился в реестре.
    pub fn client_first_seen(&self, name: &str) -> Option<i64> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT first_seen FROM clients WHERE name=?1 AND removed_at IS NULL",
                [name],
                |r| r.get(0),
            )
            .optional()
        })
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, client = name, "не удалось прочитать дату клиента");
            None
        })
    }

    pub fn user_client_names(&self, user_id: i64) -> Vec<String> {
        self.with_conn(|c| {
            let mut stmt = c.prepare(
                "SELECT name FROM clients WHERE owner_user_id=?1 AND removed_at IS NULL
                 ORDER BY name",
            )?;
            let rows = stmt.query_map([user_id], |r| r.get(0))?;
            rows.collect()
        })
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, user_id, "не удалось прочитать конфиги пользователя");
            Vec::new()
        })
    }

    pub fn user_client_count(&self, user_id: i64) -> i64 {
        self.with_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM clients WHERE owner_user_id=?1 AND removed_at IS NULL",
                [user_id],
                |r| r.get(0),
            )
        })
        .unwrap_or(0)
    }

    pub fn mark_client_removed(&self, name: &str, now: i64) {
        if let Err(e) = self.with_conn(|c| {
            c.execute(
                "UPDATE clients SET removed_at=?2 WHERE name=?1 AND removed_at IS NULL",
                rusqlite::params![name, now],
            )
        }) {
            tracing::error!(error = %e, client = name, "не удалось пометить клиента удалённым");
        }
    }

    /// Имена всех живых клиентов, принадлежащих пользователям (для метки 👤).
    pub fn user_owned_names(&self) -> std::collections::HashSet<String> {
        self.with_conn(|c| {
            let mut stmt = c.prepare(
                "SELECT name FROM clients WHERE owner_user_id IS NOT NULL AND removed_at IS NULL",
            )?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.collect()
        })
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "не удалось прочитать конфиги пользователей");
            Default::default()
        })
    }

    pub fn has_user_clients(&self) -> bool {
        self.with_conn(|c| {
            c.query_row(
                "SELECT EXISTS(SELECT 1 FROM clients
                 WHERE owner_user_id IS NOT NULL AND removed_at IS NULL)",
                [],
                |r| r.get::<_, i64>(0),
            )
        })
        .map(|v| v > 0)
        .unwrap_or(false)
    }

    // ---- приглашения ----

    /// None — ошибка БД: ссылки нет.
    pub fn create_user_invite(&self, created_by: i64, now: i64) -> Option<String> {
        let token = gen_invite_token();
        match self.with_conn(|c| {
            c.execute(
                "INSERT INTO user_invites(token, created_by, created_at, expires_at)
                 VALUES(?1, ?2, ?3, ?4)",
                rusqlite::params![token, created_by, now, now + INVITE_TTL_SECS],
            )
        }) {
            Ok(_) => Some(token),
            Err(e) => {
                tracing::error!(error = %e, "не удалось создать приглашение пользователя");
                None
            }
        }
    }

    pub fn active_user_invites(&self, now: i64) -> i64 {
        self.with_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM user_invites WHERE used_by IS NULL AND expires_at > ?1",
                [now],
                |r| r.get(0),
            )
        })
        .unwrap_or(0)
    }

    /// Удаляет неиспользованные приглашения; возвращает сколько.
    pub fn revoke_user_invites(&self) -> usize {
        self.with_conn(|c| c.execute("DELETE FROM user_invites WHERE used_by IS NULL", []))
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, "не удалось отозвать приглашения пользователей");
                0
            })
    }

    /// Одна транзакция: токен жив → если пользователь уже есть, токен не
    /// тратится (AlreadyUser); иначе пользователь создаётся (added_by —
    /// автор приглашения) и токен помечается использованным.
    pub fn use_user_invite(
        &self,
        token: &str,
        user_id: i64,
        name: &str,
        username: Option<&str>,
        now: i64,
    ) -> UserInviteUse {
        let res = self.with_conn(|c| {
            let tx = c.unchecked_transaction()?;
            let created_by: Option<i64> = tx
                .query_row(
                    "SELECT created_by FROM user_invites
                     WHERE token=?1 AND used_by IS NULL AND expires_at > ?2",
                    rusqlite::params![token, now],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(created_by) = created_by else {
                return Ok(UserInviteUse::Invalid);
            };
            if let Some(u) = select_user(&tx, user_id)? {
                return Ok(UserInviteUse::AlreadyUser(u));
            }
            insert_user(&tx, user_id, name, username, created_by, now)?;
            tx.execute(
                "UPDATE user_invites SET used_by=?1, used_at=?2 WHERE token=?3",
                rusqlite::params![user_id, now, token],
            )?;
            let u = select_user(&tx, user_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
            tx.commit()?;
            Ok(UserInviteUse::Joined(u))
        });
        res.unwrap_or_else(|e| {
            tracing::error!(error = %e, "не удалось применить приглашение пользователя");
            UserInviteUse::Invalid
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::INVITE_TTL_SECS;

    #[test]
    fn add_user_generates_unique_prefix_and_reports_exists() {
        let s = Store::open_in_memory();
        let UserAdd::Added(a) = s.add_user(10, "Ivan", Some("ivan"), 1, 100) else {
            panic!()
        };
        let UserAdd::Added(b) = s.add_user(11, "Olga", None, 1, 100) else {
            panic!()
        };
        assert_ne!(a.prefix, b.prefix);
        assert!(
            a.prefix.len() == 3
                && a.prefix.as_bytes()[0].is_ascii_lowercase()
                && a.prefix
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        );
        assert!(
            matches!(s.add_user(10, "X", None, 1, 200), UserAdd::Exists(u) if u.name == "Ivan")
        );
    }

    #[test]
    fn limit_follows_default_until_personal_is_set() {
        let s = Store::open_in_memory();
        let UserAdd::Added(u) = s.add_user(10, "Ivan", None, 1, 100) else {
            panic!()
        };
        assert_eq!(s.user_limit(&u), 2);
        s.set_user_max_default(5);
        assert_eq!(s.user_limit(&s.user(10).unwrap()), 5);
        assert!(s.set_user_limit(10, Some(1)));
        assert_eq!(s.user_limit(&s.user(10).unwrap()), 1);
        assert!(s.set_user_limit(10, None));
        assert_eq!(s.user_limit(&s.user(10).unwrap()), 5);
        assert!(!s.set_user_limit(99, Some(1)));
    }

    #[test]
    fn ownership_counts_only_live_clients() {
        let s = Store::open_in_memory();
        assert!(!s.has_user_clients());
        s.set_client_owner("b", Some(10), 100);
        s.set_client_owner("a", Some(10), 100);
        assert!(s.has_user_clients());
        assert_eq!(s.user_client_count(10), 2);
        assert_eq!(s.user_client_names(10), vec!["a", "b"]);
        assert_eq!(s.client_owner("a"), Some(10));
        s.mark_client_removed("a", 200);
        assert_eq!(s.user_client_count(10), 1);
        assert_eq!(s.client_owner("a"), None);
        // повторная привязка оживляет
        s.set_client_owner("a", Some(10), 300);
        assert_eq!(s.client_owner("a"), Some(10));
        s.set_client_owner("a", None, 300);
        assert_eq!(s.client_owner("a"), None);
    }

    #[test]
    fn set_client_owner_revival_resets_first_seen() {
        let s = Store::open_in_memory();
        assert!(s.set_client_owner("a", Some(10), 100));
        // живая строка: дата появления не меняется
        assert!(s.set_client_owner("a", Some(11), 150));
        assert_eq!(s.client_first_seen("a"), Some(100));
        // удалённая и оживлённая — новый конфиг с тем же именем
        s.mark_client_removed("a", 200);
        assert!(s.set_client_owner("a", Some(10), 300));
        assert_eq!(s.client_first_seen("a"), Some(300));
        s.with_conn(|c| c.execute_batch("DROP TABLE clients"))
            .unwrap();
        assert!(!s.set_client_owner("b", Some(10), 400));
    }

    #[test]
    fn set_client_owner_drops_stale_group() {
        let s = Store::open_in_memory();
        let g = s.create_group("G", 100).unwrap();
        // владелец забрал конфиг у пользователя, перенёс в группу, удалил
        s.set_client_owner("k7q-phone", Some(10), 100);
        s.set_client_owner("k7q-phone", None, 110);
        s.assign_client_group("k7q-phone", Some(g), 120);
        s.mark_client_removed("k7q-phone", 130);
        // пользователь снова выпускает «phone» — группа не возвращается
        assert!(s.set_client_owner("k7q-phone", Some(10), 200));
        assert_eq!(s.client_group("k7q-phone"), None);
        assert_eq!(s.group_client_count(g), 0);
        // снятие владельца группу не трогает
        s.set_client_owner("x", None, 100);
        s.assign_client_group("x", Some(g), 100);
        assert!(s.set_client_owner("x", None, 300));
        assert_eq!(s.client_group("x"), Some(g));
    }

    #[test]
    fn client_live_and_first_seen() {
        let s = Store::open_in_memory();
        assert!(!s.client_live("a"));
        assert_eq!(s.client_first_seen("a"), None);
        // живая строка без владельца тоже занимает имя
        s.set_client_owner("a", None, 100);
        assert!(s.client_live("a"));
        assert_eq!(s.client_first_seen("a"), Some(100));
        s.mark_client_removed("a", 200);
        assert!(!s.client_live("a"));
        assert_eq!(s.client_first_seen("a"), None);
    }

    #[test]
    fn remove_user_detaches_clients() {
        let s = Store::open_in_memory();
        s.add_user(10, "Ivan", None, 1, 100);
        s.set_client_owner("b", Some(10), 100);
        assert!(s.remove_user(10));
        assert!(s.user(10).is_none());
        assert_eq!(s.client_owner("b"), None);
        let rows: i64 = s
            .with_conn(|c| {
                c.query_row("SELECT COUNT(*) FROM clients WHERE name='b'", [], |r| {
                    r.get(0)
                })
            })
            .unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn set_user_expiry_resets_stages() {
        let s = Store::open_in_memory();
        s.add_user(10, "Ivan", None, 1, 100);
        assert!(s.set_user_warn_stage(10, 2, None));
        assert!(s.set_user_expired_done(10, None));
        let u = s.user(10).unwrap();
        assert_eq!((u.warn_stage, u.expired_done), (2, true));
        assert!(s.set_user_expiry(10, Some(5000)));
        let u = s.user(10).unwrap();
        assert_eq!(
            (u.warn_stage, u.expired_done, u.expires_at),
            (0, false, Some(5000))
        );
        assert!(!s.set_user_expiry(99, None));
    }

    #[test]
    fn touch_and_list_order() {
        let s = Store::open_in_memory();
        s.add_user(12, "bob", None, 1, 100);
        s.add_user(11, "Alice", None, 1, 100);
        s.add_user(10, "alice", None, 1, 100);
        let ids: Vec<i64> = s.list_users().iter().map(|u| u.user_id).collect();
        assert_eq!(ids, vec![10, 11, 12]);
        s.touch_user(12, "Zed", Some("zed"));
        let u = s.user(12).unwrap();
        assert_eq!(
            (u.name.as_str(), u.username.as_deref()),
            ("Zed", Some("zed"))
        );
    }

    #[test]
    fn invite_is_single_use_and_expires() {
        let s = Store::open_in_memory();
        let t = s.create_user_invite(1, 1000).unwrap();
        assert_eq!(s.active_user_invites(1000), 1);
        assert!(matches!(
            s.use_user_invite(&t, 20, "Ivan", None, 1001),
            UserInviteUse::Joined(u) if u.user_id == 20 && u.added_by == 1
        ));
        assert!(matches!(
            s.use_user_invite(&t, 21, "Olga", None, 1002),
            UserInviteUse::Invalid
        ));
        assert!(s.user(21).is_none());
        let t2 = s.create_user_invite(1, 1000).unwrap();
        assert_eq!(s.active_user_invites(1000), 1);
        assert!(matches!(
            s.use_user_invite(&t2, 20, "Ivan", None, 1003),
            UserInviteUse::AlreadyUser(_)
        ));
        assert_eq!(s.active_user_invites(1003), 1);
        assert!(matches!(
            s.use_user_invite(&t2, 22, "X", None, 1000 + INVITE_TTL_SECS + 1),
            UserInviteUse::Invalid
        ));
        assert_eq!(s.revoke_user_invites(), 1);
        assert_eq!(s.active_user_invites(1003), 0);
    }

    #[test]
    fn add_user_failed_on_db_error_and_invite_stays_unspent() {
        let s = Store::open_in_memory();
        let t = s.create_user_invite(1, 1000).unwrap();
        s.with_conn(|c| c.execute_batch("DROP TABLE users"))
            .unwrap();
        assert_eq!(s.add_user(10, "Ivan", None, 1, 100), UserAdd::Failed);
        assert_eq!(
            s.use_user_invite(&t, 20, "Ivan", None, 1001),
            UserInviteUse::Invalid
        );
        assert_eq!(s.active_user_invites(1001), 1);
    }

    #[test]
    fn hold_flag_roundtrip() {
        let s = Store::open_in_memory();
        assert!(!s.users_expiry_hold());
        assert!(s.set_users_expiry_hold(true));
        assert!(s.users_expiry_hold());
        assert!(s.set_users_expiry_hold(false));
        assert!(!s.users_expiry_hold());
        // запись не прошла — false, значение прежнее
        s.with_conn(|c| {
            c.execute_batch(
                "CREATE TRIGGER no_settings BEFORE UPDATE ON settings
                 BEGIN SELECT RAISE(ABORT, 'нет записи'); END;",
            )
        })
        .unwrap();
        assert!(!s.set_users_expiry_hold(true));
        assert!(!s.users_expiry_hold());
    }

    #[test]
    fn stage_writes_are_conditional() {
        let s = Store::open_in_memory();
        s.add_user(10, "Ivan", None, 1, 100);
        assert!(s.set_user_expiry(10, Some(5000)));
        // срок уже другой — не пишем
        assert!(!s.set_user_warn_stage(10, 1, Some(4000)));
        assert_eq!(s.user(10).unwrap().warn_stage, 0);
        assert!(s.set_user_warn_stage(10, 1, Some(5000)));
        // повтор той же стадии и понижение — ничего не меняют
        assert!(!s.set_user_warn_stage(10, 1, Some(5000)));
        assert!(s.set_user_warn_stage(10, 2, Some(5000)));
        assert!(!s.set_user_warn_stage(10, 1, Some(5000)));
        assert_eq!(s.user(10).unwrap().warn_stage, 2);
        assert!(!s.set_user_warn_stage(99, 1, None));

        assert!(!s.set_user_expired_done(10, Some(4000)));
        assert!(!s.user(10).unwrap().expired_done);
        assert!(s.set_user_expired_done(10, Some(5000)));
        assert!(!s.set_user_expired_done(10, Some(5000)), "уже отмечено");
        assert!(s.user(10).unwrap().expired_done);
    }
}
