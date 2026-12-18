//! Срок доступа пользователей: фоновая задача раз в минуту предупреждает за
//! 3 дня и за 1 день, а по истечении удаляет живые конфиги пользователя.
//! Решение по одному пользователю — чистая `decide`; тик (`tick`) шлёт
//! сообщения через `Notifier`, чтобы тестироваться без Telegram. Пока стоит
//! стоп после восстановления БД (`users_expiry_hold`), задача не делает
//! ничего.

use std::future::Future;
use std::sync::Arc;

use teloxide::prelude::*;
use teloxide::types::ParseMode;

use crate::config::Config;
use crate::error::Error;
use crate::i18n::Lang;
use crate::store::{EventKind, Store, UserRow};
use crate::vpn::Vpn;

pub const WARN_3D_SECS: i64 = 3 * 86_400;
pub const WARN_1D_SECS: i64 = 86_400;
const TICK_SECS: u64 = 60;

#[derive(Debug, PartialEq)]
pub enum Step {
    Idle,
    /// Предупредить и записать новую `warn_stage` (1 — «3 дня», 2 — «1 день»).
    Warn(i64),
    /// Срок истёк, а живые конфиги есть — удалить.
    Sweep,
    /// Срок истёк, конфигов нет, об истечении ещё не объявлено.
    Announce,
}

/// Что делать с пользователем `u`, у которого `live` живых конфигов.
pub fn decide(u: &UserRow, live: i64, now: i64) -> Step {
    let Some(exp) = u.expires_at else {
        return Step::Idle;
    };
    if now >= exp {
        // `expired_done` — «объявлено», а не «больше не смотреть»: ожившие
        // конфиги истёкшего удаляются снова, но молча.
        return if live > 0 {
            Step::Sweep
        } else if !u.expired_done {
            Step::Announce
        } else {
            Step::Idle
        };
    }
    let left = exp - now;
    if left <= WARN_1D_SECS && u.warn_stage < 2 {
        Step::Warn(2)
    } else if left <= WARN_3D_SECS && u.warn_stage < 1 {
        Step::Warn(1)
    } else {
        Step::Idle
    }
}

/// Отправка сообщений — за трейтом, чтобы тик тестировался без Telegram.
/// Ошибки доставки реализация проглатывает сама.
pub trait Notifier {
    fn user(&self, uid: i64, text: String) -> impl Future<Output = ()> + Send;
    /// Каждому владельцу — текст на его языке.
    fn owners(&self, text_for: &(dyn Fn(Lang) -> String + Sync))
        -> impl Future<Output = ()> + Send;
}

/// Один проход по пользователям. Стадия пишется до отправки: сбой
/// доставки не должен превращаться в спам или вечный повтор.
pub async fn tick<N: Notifier>(vpn: &Vpn, store: &Arc<Store>, n: &N, now: i64) {
    for u in store.list_users() {
        // Стоп проверяем на каждом шаге: восстановление БД может случиться
        // посреди тика (пока шли сообщения или удаление у соседа).
        if store.users_expiry_hold() {
            return;
        }
        let uid = u.user_id;
        match decide(&u, store.user_client_count(uid), now) {
            Step::Idle => {}
            Step::Warn(stage) => warn(store, n, &u, stage, now).await,
            Step::Sweep | Step::Announce => {
                if let Some((u, removed)) = sweep(vpn, store, uid, now).await {
                    announce(store, n, &u, removed).await;
                }
            }
        }
    }
}

/// Предупреждение пользователю `u` (строка, прочитанная в начале тика) и
/// владельцам. Стадия пишется до отправки и условно: не записалась (ошибка
/// БД, срок сменили, стадию уже записал кто-то другой) — не отправляем,
/// иначе каждый тик слал бы то же самое или устаревшую дату.
async fn warn<N: Notifier>(store: &Store, n: &N, u: &UserRow, stage: i64, now: i64) {
    let Some(exp) = u.expires_at else { return };
    if !store.set_user_warn_stage(u.user_id, stage, u.expires_at) {
        return;
    }
    let label = crate::i18n::user_label(u);
    let lang = store.lang(u.user_id);
    let (support, renew) = crate::bot::users::support_and_renew(store, lang, u.expires_at);
    n.user(
        u.user_id,
        crate::i18n::user_expiry_warn_user(lang, exp, now, support.as_deref(), renew.as_deref()),
    )
    .await;
    n.owners(&|l| crate::i18n::user_expiry_warn_owner(l, &label, exp, now))
        .await;
}

/// Удаляет живые конфиги истёкшего под замком ростера. Строка пользователя
/// перечитывается уже под замком: срок могли продлить, а стоп — поставить,
/// пока ждали замок, и тогда удалять нельзя. `Some((u, удалено))` — пора
/// объявить истечение: живых не осталось, а объявления ещё не было.
async fn sweep(vpn: &Vpn, store: &Store, uid: i64, now: i64) -> Option<(UserRow, usize)> {
    let _roster = vpn.roster_lock().lock().await;
    if store.users_expiry_hold() {
        return None;
    }
    let u = store.user(uid)?;
    let names = store.user_client_names(uid);
    if !matches!(
        decide(&u, names.len() as i64, now),
        Step::Sweep | Step::Announce
    ) {
        return None;
    }
    let removed = remove_expired(store, uid, &names, now, |name| vpn.remove(name)).await;
    if u.expired_done || store.user_client_count(uid) > 0 {
        return None;
    }
    // Отметка не записалась — не объявляем: иначе на каждом тике повторялись
    // бы и сообщения, и событие.
    if !store.set_user_expired_done(uid, u.expires_at) {
        return None;
    }
    store.log_event(
        now,
        EventKind::UserExpired,
        None,
        None,
        Some(&format!("user={uid} configs={removed}")),
    );
    Some((u, removed))
}

/// Удаляет конфиги `names` истёкшего пользователя по одному. Перед каждым
/// удалением строка перечитывается и решение принимается заново: замок
/// ростера держат и смена срока, и восстановление ставит стоп — но если
/// что-то из этого всё же успело, оставшиеся конфиги не трогаем. Возвращает,
/// сколько удалено.
async fn remove_expired<'a, F, Fut>(
    store: &Store,
    uid: i64,
    names: &'a [String],
    now: i64,
    mut remove: F,
) -> usize
where
    F: FnMut(&'a str) -> Fut,
    Fut: Future<Output = Result<(), Error>>,
{
    let mut removed = 0;
    for name in names {
        if !still_sweep(store, uid, now) {
            tracing::info!(
                user = uid,
                "срок пользователя сменился посреди удаления — остальное не трогаем"
            );
            break;
        }
        match remove(name).await {
            // Уже нет на сервере — для учёта то же удаление.
            Ok(()) | Err(Error::ClientNotFound(_)) => {
                store.mark_client_removed(name, now);
                store.log_event(now, EventKind::ClientRemove, Some(name), None, None);
                removed += 1;
            }
            Err(e) => {
                // Повтор — на следующем тике.
                tracing::warn!(error = %e, client = %name, user = uid, "срок истёк, а конфиг не удалился");
            }
        }
    }
    removed
}

/// Можно ли всё ещё удалять конфиги пользователя: стопа нет, а по свежей
/// строке и числу живых конфигов решение — по-прежнему `Sweep`.
fn still_sweep(store: &Store, uid: i64, now: i64) -> bool {
    if store.users_expiry_hold() {
        return false;
    }
    let Some(u) = store.user(uid) else {
        return false;
    };
    decide(&u, store.user_client_count(uid), now) == Step::Sweep
}

/// Одно сообщение пользователю и одно владельцам об истечении.
async fn announce<N: Notifier>(store: &Store, n: &N, u: &UserRow, removed: usize) {
    let label = crate::i18n::user_label(u);
    let lang = store.lang(u.user_id);
    let (support, renew) = crate::bot::users::support_and_renew(store, lang, u.expires_at);
    n.user(
        u.user_id,
        crate::i18n::user_expired_user(lang, removed, support.as_deref(), renew.as_deref()),
    )
    .await;
    n.owners(&|l| crate::i18n::user_expired_owner(l, &label, removed))
        .await;
}

/// Боевой `Notifier`: сообщения через Telegram, владельцы — `cfg.admin_ids`.
struct BotNotifier {
    bot: Bot,
    cfg: Arc<Config>,
    store: Arc<Store>,
}

impl Notifier for BotNotifier {
    async fn user(&self, uid: i64, text: String) {
        if let Err(e) = self
            .bot
            .send_message(ChatId(uid), text)
            .parse_mode(ParseMode::Html)
            .await
        {
            tracing::warn!(error = %e, user = uid, "сообщение о сроке не доставлено пользователю");
        }
    }

    async fn owners(&self, text_for: &(dyn Fn(Lang) -> String + Sync)) {
        for uid in &self.cfg.admin_ids {
            let text = text_for(self.store.lang(*uid));
            if let Err(e) = self
                .bot
                .send_message(ChatId(*uid), text)
                .parse_mode(ParseMode::Html)
                .await
            {
                tracing::warn!(error = %e, owner = uid, "сообщение о сроке не доставлено владельцу");
            }
        }
    }
}

pub async fn run(bot: Bot, cfg: Arc<Config>, vpn: Arc<Vpn>, store: Arc<Store>) {
    let n = BotNotifier {
        bot,
        cfg,
        store: store.clone(),
    };
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(TICK_SECS));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        tick(&vpn, &store, &n, now).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const NOW: i64 = 1_000_000_000;
    const UID: i64 = 42;

    fn user(expires_at: Option<i64>, warn_stage: i64, expired_done: bool) -> UserRow {
        UserRow {
            user_id: UID,
            name: "Ann".into(),
            username: None,
            prefix: "k7q".into(),
            max_configs: None,
            expires_at,
            warn_stage,
            expired_done,
            added_at: 0,
            added_by: 1,
        }
    }

    #[test]
    fn decide_table() {
        let h = 3600;
        let d = 86_400;
        let at = |exp: i64, stage: i64, done: bool, live: i64| {
            decide(&user(Some(exp), stage, done), live, NOW)
        };
        assert_eq!(at(NOW + 4 * d, 0, false, 1), Step::Idle);
        assert_eq!(at(NOW + 3 * d, 0, false, 1), Step::Warn(1));
        assert_eq!(at(NOW + 2 * d, 1, false, 1), Step::Idle);
        assert_eq!(at(NOW + d, 1, false, 1), Step::Warn(2));
        // срок сразу короче суток — только последнее предупреждение
        assert_eq!(at(NOW + h, 0, false, 1), Step::Warn(2));
        assert_eq!(at(NOW + h, 2, false, 1), Step::Idle);
        assert_eq!(at(NOW - 1, 0, false, 2), Step::Sweep);
        assert_eq!(
            at(NOW, 2, false, 2),
            Step::Sweep,
            "срок ровно сейчас — истёк"
        );
        assert_eq!(at(NOW - 1, 2, false, 0), Step::Announce);
        assert_eq!(at(NOW - 1, 2, true, 0), Step::Idle);
        // ожившие конфиги после объявления — удаляются снова
        assert_eq!(at(NOW - 1, 2, true, 1), Step::Sweep);
        assert_eq!(decide(&user(None, 0, false), 3, NOW), Step::Idle);
    }

    /// Записывает отправленное; `fail` — доставка «не удалась»: попытка
    /// считается, но сообщение не доходит.
    #[derive(Default)]
    struct RecordingNotifier {
        fail: bool,
        attempts: Mutex<usize>,
        users: Mutex<Vec<(i64, String)>>,
        owners: Mutex<Vec<String>>,
    }

    impl RecordingNotifier {
        fn failing() -> Self {
            Self {
                fail: true,
                ..Self::default()
            }
        }
        fn users(&self) -> Vec<(i64, String)> {
            self.users.lock().unwrap().clone()
        }
        fn owners(&self) -> Vec<String> {
            self.owners.lock().unwrap().clone()
        }
        fn attempts(&self) -> usize {
            *self.attempts.lock().unwrap()
        }
    }

    impl Notifier for RecordingNotifier {
        async fn user(&self, uid: i64, text: String) {
            *self.attempts.lock().unwrap() += 1;
            if !self.fail {
                self.users.lock().unwrap().push((uid, text));
            }
        }
        async fn owners(&self, text_for: &(dyn Fn(Lang) -> String + Sync)) {
            *self.attempts.lock().unwrap() += 1;
            if !self.fail {
                self.owners.lock().unwrap().push(text_for(Lang::Ru));
            }
        }
    }

    /// Скрипт-заглушка: любой вызов оставляет метку `called`; `remove`
    /// оставляет `removed-<имя>` и отвечает успехом, имя `*-bad` — сбой
    /// скрипта, `*-gone` — `not_found`.
    fn vpn_stub() -> (tempfile::TempDir, Vpn) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().display();
        let script = dir.path().join("manage.sh");
        let body = format!(
            r#"#!/bin/sh
: > "{d}/called"
case "$1" in
  remove)
    : > "{d}/removed-$2"
    case "$2" in
      *-bad) echo boom >&2; exit 3 ;;
      *-gone) echo '{{"command":"remove","ok":false,"results":[{{"name":"'"$2"'","status":"not_found"}}]}}'; exit 1 ;;
    esac
    echo '{{"command":"remove","ok":true,"results":[{{"name":"'"$2"'","status":"removed"}}]}}'
    ;;
esac
"#
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let vpn = Vpn::test_with_script(script, dir.path().to_path_buf());
        (dir, vpn)
    }

    /// Пользователь Ann (UID) со сроком `expires_at` и конфигами `names`.
    fn store_with(expires_at: Option<i64>, names: &[&str]) -> Arc<Store> {
        let store = Arc::new(Store::open_in_memory());
        store.add_user(UID, "Ann <x>", None, 1, 10);
        assert!(store.set_user_expiry(UID, expires_at));
        for n in names {
            assert!(store.set_client_owner(n, Some(UID), 10));
        }
        store
    }

    fn user_expired_events(store: &Store) -> i64 {
        store
            .with_conn(|c| {
                c.query_row(
                    "SELECT COUNT(*) FROM events
                     WHERE kind='user_expired' AND actor IS NULL AND details LIKE 'user=42 %'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap()
    }

    #[tokio::test]
    #[serial_test::serial] // гонка ETXTBSY — как в тестах vpn
    async fn tick_warns_once() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW + 2 * 86_400), &["k7q-a"]);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        tick(&vpn, &store, &n, NOW + 60).await;
        let users = n.users();
        assert_eq!(users.len(), 1, "{users:?}");
        assert_eq!(users[0].0, UID);
        assert!(users[0].1.contains("2 дн."), "{}", users[0].1);
        let owners = n.owners();
        assert_eq!(owners.len(), 1, "{owners:?}");
        // имя экранировано, сказано, сколько осталось
        assert!(
            owners[0].contains("Ann &lt;x&gt;") && owners[0].contains("2 дн."),
            "{}",
            owners[0]
        );
        assert_eq!(store.user(UID).unwrap().warn_stage, 1);
        // за сутки — второе (последнее) предупреждение, тоже одно
        tick(&vpn, &store, &n, NOW + 86_400 + 60).await;
        tick(&vpn, &store, &n, NOW + 86_400 + 120).await;
        assert_eq!(n.users().len(), 2);
        assert_eq!(n.owners().len(), 2);
        assert!(n.users()[1].1.contains("ч."), "{}", n.users()[1].1);
        assert_eq!(store.user(UID).unwrap().warn_stage, 2);
        assert!(!dir_has(&d, "called"), "предупреждение не трогает скрипт");

        // отправка не удалась — стадия всё равно записана, повтора нет
        let store = store_with(Some(NOW + 2 * 86_400), &["k7q-a"]);
        let n = RecordingNotifier::failing();
        tick(&vpn, &store, &n, NOW).await;
        assert_eq!(n.attempts(), 2, "одно пользователю, одно владельцам");
        assert_eq!(store.user(UID).unwrap().warn_stage, 1);
        tick(&vpn, &store, &n, NOW + 60).await;
        assert_eq!(n.attempts(), 2, "второй тик молчит");
    }

    fn set_custom_texts(store: &Store) {
        use crate::texts::Slot;
        assert!(store.set_text(Slot::Support, Lang::Ru, "@help"));
        assert!(store.set_text(Slot::RenewNote, Lang::Ru, "Оплата до {date}"));
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_warn_includes_support_and_renew_note() {
        let (_d, vpn) = vpn_stub();
        let exp = NOW + 2 * 86_400;
        let store = store_with(Some(exp), &["k7q-a"]);
        set_custom_texts(&store);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        let t = &n.users()[0].1;
        assert!(t.contains("@help"), "{t}");
        assert!(
            t.ends_with(&format!("\n\nОплата до {}", crate::i18n::fmt_date(exp))),
            "{t}"
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_expiry_includes_support_and_renew_note() {
        let (_d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a"]);
        set_custom_texts(&store);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        let t = &n.users()[0].1;
        assert!(t.contains("@help"), "{t}");
        assert!(
            t.ends_with(&format!("\n\nОплата до {}", crate::i18n::fmt_date(NOW - 1))),
            "{t}"
        );
    }

    fn dir_has(d: &tempfile::TempDir, name: &str) -> bool {
        d.path().join(name).exists()
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_sweeps_and_announces_once() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a", "k7q-b-gone"]);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        assert!(dir_has(&d, "removed-k7q-a") && dir_has(&d, "removed-k7q-b-gone"));
        assert_eq!(store.user_client_count(UID), 0, "not_found — тоже удалён");
        let u = store.user(UID).unwrap();
        assert!(u.expired_done);
        assert_eq!(user_expired_events(&store), 1);
        assert_eq!(n.users().len(), 1);
        assert_eq!(n.owners().len(), 1);
        assert!(n.owners()[0].contains("Ann &lt;x&gt;"), "{}", n.owners()[0]);
        assert_eq!(store.client_events("k7q-a", 5)[0].kind, "client_remove");
        // второй тик — тишина
        std::fs::remove_file(d.path().join("called")).unwrap();
        tick(&vpn, &store, &n, NOW + 60).await;
        assert!(!dir_has(&d, "called"));
        assert_eq!(n.users().len(), 1);
        assert_eq!(n.owners().len(), 1);
        assert_eq!(user_expired_events(&store), 1);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_retries_failed_removal_without_announcing() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a", "k7q-b-bad"]);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        assert_eq!(store.user_client_names(UID), vec!["k7q-b-bad".to_string()]);
        assert!(!store.user(UID).unwrap().expired_done);
        assert_eq!(n.attempts(), 0, "пока не удалено всё — сообщений нет");
        assert_eq!(user_expired_events(&store), 0);
        // следующий тик пробует снова
        std::fs::remove_file(d.path().join("removed-k7q-b-bad")).unwrap();
        tick(&vpn, &store, &n, NOW + 60).await;
        assert!(dir_has(&d, "removed-k7q-b-bad"));
        assert_eq!(n.attempts(), 0);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_does_nothing_on_hold() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a"]);
        store.set_users_expiry_hold(true);
        // ещё и пользователь в зоне предупреждения
        store.add_user(7, "Bob", None, 1, 10);
        assert!(store.set_user_expiry(7, Some(NOW + 3600)));
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        assert!(!dir_has(&d, "called"), "скрипт не вызван");
        assert_eq!(n.attempts(), 0);
        assert_eq!(store.user_client_count(UID), 1);
        assert!(!store.user(UID).unwrap().expired_done);
        assert_eq!(store.user(7).unwrap().warn_stage, 0);
        assert_eq!(user_expired_events(&store), 0);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_ignores_users_without_deadline_and_unexpired() {
        let (d, vpn) = vpn_stub();
        let store = store_with(None, &["k7q-a"]);
        store.add_user(7, "Bob", None, 1, 10);
        assert!(store.set_user_expiry(7, Some(NOW + 10 * 86_400)));
        assert!(store.set_client_owner("bob-a", Some(7), 10));
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        assert!(!dir_has(&d, "called"));
        assert_eq!(n.attempts(), 0);
        assert_eq!(store.user_client_count(UID), 1);
        assert_eq!(store.user_client_count(7), 1);
        assert_eq!(store.user(7).unwrap().warn_stage, 0);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn revived_config_is_swept_silently() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a"]);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        assert!(store.user(UID).unwrap().expired_done);
        assert_eq!(n.attempts(), 2);
        // конфиг ожил (владелец пересоздал, восстановление инсталлера)
        std::fs::remove_file(d.path().join("removed-k7q-a")).unwrap();
        assert!(store.set_client_owner("k7q-a", Some(UID), NOW + 30));
        tick(&vpn, &store, &n, NOW + 60).await;
        assert!(dir_has(&d, "removed-k7q-a"));
        assert_eq!(store.user_client_count(UID), 0);
        assert_eq!(n.attempts(), 2, "повторно не уведомляем");
        assert_eq!(user_expired_events(&store), 1);
    }

    /// Любое UPDATE users падает — как сбой записи в БД.
    fn break_user_writes(store: &Store) {
        store
            .with_conn(|c| {
                c.execute_batch(
                    "CREATE TRIGGER no_user_updates BEFORE UPDATE ON users
                     BEGIN SELECT RAISE(ABORT, 'нет записи'); END;",
                )
            })
            .unwrap();
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_sends_nothing_when_stage_write_fails() {
        let (_d, vpn) = vpn_stub();
        let store = store_with(Some(NOW + 2 * 86_400), &[]);
        break_user_writes(&store);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        tick(&vpn, &store, &n, NOW + 60).await;
        assert_eq!(n.attempts(), 0, "не записали стадию — не шлём");
        assert_eq!(store.user(UID).unwrap().warn_stage, 0);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn tick_does_not_announce_when_expired_done_write_fails() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a"]);
        break_user_writes(&store);
        let n = RecordingNotifier::default();
        tick(&vpn, &store, &n, NOW).await;
        tick(&vpn, &store, &n, NOW + 60).await;
        // конфиг удалён (это clients), но объявления нет — ни сообщений, ни события
        assert!(dir_has(&d, "removed-k7q-a"));
        assert_eq!(store.user_client_count(UID), 0);
        assert!(!store.user(UID).unwrap().expired_done);
        assert_eq!(n.attempts(), 0);
        assert_eq!(user_expired_events(&store), 0);
    }

    #[tokio::test]
    async fn warn_skips_when_deadline_changed_after_read() {
        let store = store_with(Some(NOW + 2 * 86_400), &[]);
        let stale = store.user(UID).unwrap();
        // владелец продлил срок между чтением в начале тика и записью стадии
        assert!(store.set_user_expiry(UID, Some(NOW + 30 * 86_400)));
        let n = RecordingNotifier::default();
        warn(&store, &n, &stale, 1, NOW).await;
        assert_eq!(n.attempts(), 0);
        assert_eq!(store.user(UID).unwrap().warn_stage, 0);
    }

    #[tokio::test]
    async fn remove_expired_stops_when_deadline_changes_midway() {
        let names = ["k7q-a", "k7q-b", "k7q-c"].map(String::from);
        let store = store_with(Some(NOW - 1), &["k7q-a", "k7q-b", "k7q-c"]);
        let calls = Mutex::new(Vec::new());
        // после первого удаления владелец продлил срок
        let removed = remove_expired(&store, UID, &names, NOW, |name| {
            calls.lock().unwrap().push(name.to_string());
            assert!(store.set_user_expiry(UID, Some(NOW + 30 * 86_400)));
            async { Ok(()) }
        })
        .await;
        assert_eq!(removed, 1);
        assert_eq!(*calls.lock().unwrap(), vec!["k7q-a".to_string()]);
        assert_eq!(store.user_client_names(UID), vec!["k7q-b", "k7q-c"]);

        // то же со стопом после восстановления
        let store = store_with(Some(NOW - 1), &["k7q-a", "k7q-b"]);
        let removed = remove_expired(&store, UID, &names[..2], NOW, |_| {
            store.set_users_expiry_hold(true);
            async { Ok(()) }
        })
        .await;
        assert_eq!(removed, 1);
        assert_eq!(store.user_client_count(UID), 1);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn sweep_skips_user_extended_before_lock() {
        let (d, vpn) = vpn_stub();
        let store = store_with(Some(NOW - 1), &["k7q-a"]);
        // тик решил «Sweep», а пока ждал замок — срок продлили
        assert_eq!(decide(&store.user(UID).unwrap(), 1, NOW), Step::Sweep);
        assert!(store.set_user_expiry(UID, Some(NOW + 10 * 86_400)));
        assert!(sweep(&vpn, &store, UID, NOW).await.is_none());
        assert!(!dir_has(&d, "called"), "скрипт не вызван");
        assert_eq!(store.user_client_count(UID), 1);
        assert!(!store.user(UID).unwrap().expired_done);
    }
}
