//! Экран пользователя самообслуживания «🔑 Мои конфиги»: выпуск, перевыпуск
//! и удаление своих конфигов в пределах лимита. Ядро (`*_locked`) — без
//! `Bot`, под замком ростера; диспатч кнопок — в `handlers`.

use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardMarkup, MessageId, ParseMode};

use crate::bot::handlers::{edit_or_send, now_epoch, progress};
use crate::bot::{menu, render};
use crate::error::Error;
use crate::i18n::{self, Lang};
use crate::store::{EventKind, Store, UserRow};
use crate::vpn::model::AddResult;
use crate::vpn::validate::{user_config_name, USER_LABEL_MAX};
use crate::vpn::Vpn;

/// Можно ли сейчас выпустить ещё один конфиг.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueGate {
    Ok,
    Expired,
    Full,
}

#[derive(Debug)]
pub enum IssueError {
    Full,
    Expired,
    NameTaken,
    Script(crate::error::Error),
}

/// Срок доступа истёк (`expires_at <= now`); без срока — никогда.
pub fn user_is_expired(u: &UserRow, now: i64) -> bool {
    u.expires_at.is_some_and(|e| e <= now)
}

/// Чистое решение «можно ли выпускать» — для тестов и для экрана. Истёкший
/// срок важнее лимита: свободное место ему уже не поможет.
pub fn issue_gate(u: &UserRow, limit: i64, used: i64, now: i64) -> IssueGate {
    if user_is_expired(u, now) {
        IssueGate::Expired
    } else if used >= limit {
        IssueGate::Full
    } else {
        IssueGate::Ok
    }
}

/// Выпуск конфига `name` пользователю `uid`. Проверка лимита и занятие места
/// — под замком ростера: два одновременных выпуска не проскочат лимит, а тик
/// сборщика не увидит реестр посреди операции. Строки пользователя нет
/// (удалён, пока шёл диалог) — как истёкший доступ.
pub(super) async fn issue_locked(
    vpn: &Vpn,
    store: &Store,
    uid: i64,
    name: &str,
) -> Result<AddResult, IssueError> {
    let _roster = vpn.roster_lock().lock().await;
    let u = store.user(uid).ok_or(IssueError::Expired)?;
    let now = now_epoch();
    match issue_gate(&u, store.user_limit(&u), store.user_client_count(uid), now) {
        IssueGate::Ok => {}
        IssueGate::Expired => return Err(IssueError::Expired),
        IssueGate::Full => return Err(IssueError::Full),
    }
    if store.client_live(name) {
        return Err(IssueError::NameTaken);
    }
    match vpn.add_client(name, None, store.psk_default(), None).await {
        Ok(out) => {
            if !store.set_client_owner(name, Some(uid), now_epoch()) {
                // Без записи владения конфиг не занял бы место в лимите и не
                // был бы виден пользователю — откатываем создание.
                if let Err(e) = vpn.remove(name).await {
                    tracing::error!(error = %e, client = name, "не удалось откатить конфиг без владельца");
                }
                return Err(IssueError::Script(Error::Io(std::io::Error::other(
                    "не удалось записать владельца конфига",
                ))));
            }
            store.log_event(
                now_epoch(),
                EventKind::ClientAdd,
                Some(name),
                Some(uid),
                None,
            );
            Ok(out.res)
        }
        Err(Error::ClientExists(_)) => Err(IssueError::NameTaken),
        Err(e) => Err(IssueError::Script(e)),
    }
}

/// Перевыпуск своего конфига: ключи и IP те же, файлы новые. Истёкшему —
/// нельзя. Владение перепроверяется под замком: конфиг могли отвязать, пока
/// пользователь подтверждал.
pub(super) async fn regen_locked(
    vpn: &Vpn,
    store: &Store,
    uid: i64,
    name: &str,
) -> Result<AddResult, IssueError> {
    let _roster = vpn.roster_lock().lock().await;
    let u = store.user(uid).ok_or(IssueError::Expired)?;
    if user_is_expired(&u, now_epoch()) {
        return Err(IssueError::Expired);
    }
    if store.client_owner(name) != Some(uid) {
        return Err(IssueError::Script(Error::ClientNotFound(name.to_string())));
    }
    let res = vpn.regen_client(name).await.map_err(IssueError::Script)?;
    store.log_event(now_epoch(), EventKind::Regen, Some(name), Some(uid), None);
    Ok(res)
}

/// Удаление своего конфига (истёкшему тоже можно). `removed_at` ставится
/// сразу, не дожидаясь сборщика, — место освобождается немедленно.
pub(super) async fn delete_locked(
    vpn: &Vpn,
    store: &Store,
    uid: i64,
    name: &str,
) -> Result<(), IssueError> {
    let _roster = vpn.roster_lock().lock().await;
    if store.client_owner(name) != Some(uid) {
        return Err(IssueError::Script(Error::ClientNotFound(name.to_string())));
    }
    match vpn.remove(name).await {
        // Уже нет на сервере — для пользователя это то же удаление: место
        // освобождается сразу, не дожидаясь сборщика.
        Ok(()) | Err(Error::ClientNotFound(_)) => {}
        Err(e) => return Err(IssueError::Script(e)),
    }
    store.mark_client_removed(name, now_epoch());
    store.log_event(
        now_epoch(),
        EventKind::ClientRemove,
        Some(name),
        Some(uid),
        None,
    );
    Ok(())
}

// ---- экраны ----

/// Текст и клавиатура «Моих конфигов». Истёкшему (и потерявшему строку в
/// users) — только сообщение об истечении. Групповому админу — «Назад» в его
/// меню; пользователю этот экран домашний, возвращаться некуда.
fn my_screen(lang: Lang, store: &Store, uid: i64, now: i64) -> (String, InlineKeyboardMarkup) {
    let ga = !store.admin_group_ids(uid).is_empty();
    let expired = || (i18n::my_expired(lang), menu::my_expired_menu(lang, ga));
    let Some(u) = store.user(uid) else {
        return expired();
    };
    let names = store.user_client_names(uid);
    let used = names.len() as i64;
    let limit = store.user_limit(&u);
    let gate = issue_gate(&u, limit, used, now);
    if gate == IssueGate::Expired {
        return expired();
    }
    let mut lines = vec![
        i18n::my_configs_title(lang, used, limit),
        i18n::my_access_line(lang, u.expires_at),
    ];
    if gate == IssueGate::Full {
        lines.push(String::new());
        lines.push(i18n::my_limit_reached(lang));
    }
    (
        lines.join("\n"),
        menu::my_configs_menu(lang, &names, gate == IssueGate::Ok, ga),
    )
}

/// Рисует «Мои конфиги» с необязательной строкой итога сверху: правкой
/// `msg_id` или, без него, новым сообщением (под только что присланными
/// файлами).
async fn render_my(
    bot: &Bot,
    chat: ChatId,
    msg_id: Option<MessageId>,
    lang: Lang,
    store: &Store,
    uid: i64,
    note: Option<String>,
) {
    let (text, kb) = my_screen(lang, store, uid, now_epoch());
    let text = match note {
        Some(n) => format!("{n}\n\n{text}"),
        None => text,
    };
    match msg_id {
        Some(id) => edit_or_send(bot, chat, id, text, kb).await,
        None => {
            let _ = bot
                .send_message(chat, render::pad_width(&text))
                .reply_markup(kb)
                .parse_mode(ParseMode::Html)
                .await;
        }
    }
}

pub async fn show_my_configs(
    bot: &Bot,
    chat: ChatId,
    msg_id: Option<MessageId>,
    lang: Lang,
    store: &Store,
    uid: i64,
) {
    render_my(bot, chat, msg_id, lang, store, uid, None).await;
}

/// Кнопка «Выпустить»: при открытом выпуске спрашивает метку (true — ждать
/// ввода), иначе перерисовывает экран с причиной.
pub async fn ask_label(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
) -> bool {
    let open = store.user(uid).is_some_and(|u| {
        let limit = store.user_limit(&u);
        issue_gate(&u, limit, store.user_client_count(uid), now_epoch()) == IssueGate::Ok
    });
    if open {
        edit_or_send(
            bot,
            chat,
            msg_id,
            i18n::my_ask_label(lang, USER_LABEL_MAX),
            menu::my_back_menu(lang),
        )
        .await;
    } else {
        show_my_configs(bot, chat, Some(msg_id), lang, store, uid).await;
    }
    open
}

/// Выпуск по введённой метке. `Some(prompt)` — метка не подошла или занята:
/// диалог ждёт другую, вопрос теперь в сообщении `prompt`. `None` — диалог
/// окончен (выпущено, отказ лимита/срока или ошибка — всё на экране).
#[allow(clippy::too_many_arguments)]
pub async fn issue_config(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    store: &Store,
    lang: Lang,
    uid: i64,
    label: &str,
) -> Option<MessageId> {
    let Some(u) = store.user(uid) else {
        show_my_configs(bot, chat, Some(msg_id), lang, store, uid).await;
        return None;
    };
    let Ok(name) = user_config_name(&u.prefix, label) else {
        edit_or_send(
            bot,
            chat,
            msg_id,
            i18n::my_bad_label(lang, USER_LABEL_MAX),
            menu::my_back_menu(lang),
        )
        .await;
        return Some(msg_id);
    };
    let pid = progress(bot, chat, msg_id, i18n::creating(lang)).await;
    match issue_locked(vpn, store, uid, &name).await {
        Ok(res) => {
            // Замок уже отпущен: отправка файлов в Telegram его не держит.
            let mut note = i18n::my_issued(lang, &name);
            if let Err(e) = send_files(bot, chat, lang, store, &res).await {
                note = format!("{note}\n{e}");
            }
            let _ = bot.delete_message(chat, pid).await;
            render_my(bot, chat, None, lang, store, uid, Some(note)).await;
            None
        }
        Err(IssueError::NameTaken) => {
            edit_or_send(
                bot,
                chat,
                pid,
                i18n::my_label_taken(lang),
                menu::my_back_menu(lang),
            )
            .await;
            Some(pid)
        }
        Err(IssueError::Full | IssueError::Expired) => {
            show_my_configs(bot, chat, Some(pid), lang, store, uid).await;
            None
        }
        Err(IssueError::Script(e)) => {
            tracing::error!(error = %e, client = %name, "выпуск конфига пользователя провалился");
            render_my(
                bot,
                chat,
                Some(pid),
                lang,
                store,
                uid,
                Some(i18n::error_text(lang, &e)),
            )
            .await;
            None
        }
    }
}

/// Файлы конфига — теми способами, что включены в настройках доставки.
/// Ошибка — уже готовый текст для итоговой строки.
async fn send_files(
    bot: &Bot,
    chat: ChatId,
    lang: Lang,
    store: &Store,
    res: &AddResult,
) -> Result<(), String> {
    render::send_client_files_filtered(
        bot,
        chat,
        lang,
        res,
        store.deliver_conf(),
        store.deliver_qr(),
        store.deliver_link(),
    )
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "не удалось отправить файлы конфига пользователя");
        i18n::error_text(lang, &e)
    })
}

/// Карточка своего конфига: дата создания из реестра, последнее подключение
/// — из `list` скрипта (его сбой просто убирает строку).
pub async fn show_my_card(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    store: &Store,
    lang: Lang,
    name: &str,
) {
    let now = now_epoch();
    let last = match vpn.list_enriched().await {
        Ok(clients) => clients
            .iter()
            .find(|c| c.name == name)
            .map(|c| crate::vpn::model::format_handshake(lang, now, c.last_handshake.unwrap_or(0))),
        Err(e) => {
            tracing::warn!(error = %e, "карточка конфига пользователя: list недоступен");
            None
        }
    };
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::my_card(lang, name, store.client_first_seen(name), last.as_deref()),
        menu::my_config_card_menu(lang, name),
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
pub async fn regen_own(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    store: &Store,
    lang: Lang,
    uid: i64,
    name: &str,
) {
    let pid = progress(bot, chat, msg_id, i18n::regen_running(lang)).await;
    match regen_locked(vpn, store, uid, name).await {
        Ok(res) => {
            let mut note = i18n::my_regenerated(lang, name);
            if let Err(e) = send_files(bot, chat, lang, store, &res).await {
                note = format!("{note}\n{e}");
            }
            let _ = bot.delete_message(chat, pid).await;
            render_my(bot, chat, None, lang, store, uid, Some(note)).await;
        }
        Err(e) => {
            let note = script_note(lang, name, "перевыпуск", e);
            render_my(bot, chat, Some(pid), lang, store, uid, note).await;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn delete_own(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    store: &Store,
    lang: Lang,
    uid: i64,
    name: &str,
) {
    let note = match delete_locked(vpn, store, uid, name).await {
        Ok(()) => Some(i18n::my_deleted(lang, name)),
        Err(e) => script_note(lang, name, "удаление", e),
    };
    render_my(bot, chat, Some(msg_id), lang, store, uid, note).await;
}

/// Строка итога для отказа: сбой скрипта — его текст (и запись в лог), отказ
/// по сроку/лимиту экран объяснит сам.
fn script_note(lang: Lang, name: &str, op: &str, e: IssueError) -> Option<String> {
    match e {
        IssueError::Script(e) => {
            tracing::error!(error = %e, client = name, "{op} конфига пользователя провалился");
            Some(i18n::error_text(lang, &e))
        }
        IssueError::Full | IssueError::Expired | IssueError::NameTaken => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn user(expires_at: Option<i64>) -> UserRow {
        UserRow {
            user_id: 42,
            name: "Ann".into(),
            username: None,
            prefix: "k7q".into(),
            max_configs: None,
            expires_at,
            warn_stage: 0,
            expired_done: false,
            added_at: 0,
            added_by: 1,
        }
    }

    #[test]
    fn issue_gate_rules() {
        let now = 1000;
        let u = user(None);
        assert_eq!(issue_gate(&u, 2, 1, now), IssueGate::Ok);
        assert_eq!(issue_gate(&u, 2, 2, now), IssueGate::Full);
        // лимит понизили ниже уже выпущенного
        assert_eq!(issue_gate(&u, 2, 3, now), IssueGate::Full);
        assert_eq!(issue_gate(&u, 0, 0, now), IssueGate::Full);
        assert_eq!(
            issue_gate(&user(Some(now - 1)), 2, 0, now),
            IssueGate::Expired
        );
        assert_eq!(issue_gate(&user(Some(now)), 2, 0, now), IssueGate::Expired);
        assert_eq!(issue_gate(&user(Some(now + 1)), 2, 0, now), IssueGate::Ok);
        assert!(user_is_expired(&user(Some(now)), now));
        assert!(!user_is_expired(&user(Some(now + 1)), now));
        assert!(!user_is_expired(&user(None), now));
    }

    /// Скрипт-заглушка: `add` создаёт файлы и отвечает успехом через 0.2 с;
    /// `remove` и `regen` оставляют файл-метку `removed-<имя>`/`regen-<имя>`
    /// и отвечают успехом (`remove` имени `*-gone` — `not_found`).
    fn vpn_stub() -> (tempfile::TempDir, Vpn) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().display();
        let script = dir.path().join("manage.sh");
        let body = format!(
            r#"#!/bin/sh
case "$1" in
  add)
    sleep 0.2
    : > "{d}/$2.conf"
    echo '{{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{{"name":"'"$2"'","status":"created","conf":"{d}/'"$2"'.conf","qr":null,"vpnuri":null}}]}}'
    ;;
  remove)
    : > "{d}/removed-$2"
    case "$2" in
      *-gone) echo '{{"command":"remove","ok":false,"results":[{{"name":"'"$2"'","status":"not_found"}}]}}'; exit 1 ;;
    esac
    echo '{{"command":"remove","ok":true,"results":[{{"name":"'"$2"'","status":"removed"}}]}}'
    ;;
  regen)
    : > "{d}/regen-$2"
    echo '{{"command":"regen","ok":true,"regenerated":1,"failed":0,"results":[{{"name":"'"$2"'","status":"regenerated","conf":"{d}/'"$2"'.conf","qr":null,"vpnuri":null}}]}}'
    ;;
esac
"#
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let vpn = Vpn::test_with_script(script, dir.path().to_path_buf());
        (dir, vpn)
    }

    fn store_with_user(limit: i64) -> Arc<Store> {
        let store = Arc::new(Store::open_in_memory());
        store.add_user(42, "Ann", None, 1, 10);
        assert!(store.set_user_limit(42, Some(limit)));
        store
    }

    #[test]
    fn my_screen_follows_gate() {
        let store = store_with_user(1);
        let data = |kb: &InlineKeyboardMarkup| -> Vec<String> {
            kb.inline_keyboard
                .iter()
                .flatten()
                .filter_map(|b| match &b.kind {
                    teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                    _ => None,
                })
                .collect()
        };
        let (text, kb) = my_screen(Lang::Ru, &store, 42, 100);
        assert!(text.contains("0 из 1") && !text.contains("Лимит"), "{text}");
        assert!(data(&kb).contains(&"my:new".to_string()));
        store.set_client_owner("k7q-phone", Some(42), 10);
        let (text, kb) = my_screen(Lang::Ru, &store, 42, 100);
        assert!(
            text.contains("1 из 1") && text.contains("Лимит исчерпан"),
            "{text}"
        );
        assert!(!data(&kb).contains(&"my:new".to_string()));
        assert!(data(&kb).contains(&"my:c:k7q-phone".to_string()));
        assert!(store.set_user_expiry(42, Some(100)));
        let (text, kb) = my_screen(Lang::Ru, &store, 42, 100);
        assert!(text.contains("истёк") && !text.contains("из"), "{text}");
        assert!(data(&kb).is_empty(), "истёкшему — без кнопок");
        // групповой админ: «Назад» в его меню есть и на экране истечения
        let gid = store.create_group("g", 0).unwrap();
        store.add_group_admin(gid, 42, 1, 0);
        let (_, kb) = my_screen(Lang::Ru, &store, 42, 100);
        assert_eq!(data(&kb), vec!["menu"]);
    }

    #[tokio::test]
    #[serial_test::serial] // гонка ETXTBSY — как в тестах vpn
    async fn concurrent_issue_respects_limit() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(1);
        let (a, b) = tokio::join!(
            issue_locked(&vpn, &store, 42, "k7q-phone"),
            issue_locked(&vpn, &store, 42, "k7q-laptop"),
        );
        let oks = [&a, &b].iter().filter(|r| r.is_ok()).count();
        assert_eq!(oks, 1, "ровно один выпуск: {a:?} / {b:?}");
        assert!(
            matches!(a, Err(IssueError::Full)) || matches!(b, Err(IssueError::Full)),
            "второй упирается в лимит: {a:?} / {b:?}"
        );
        assert_eq!(store.user_client_count(42), 1);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn issue_refuses_taken_name_and_expired_user() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(5);
        // имя занято живым чужим клиентом — скрипт не вызывается
        store.set_client_owner("k7q-phone", None, 10);
        assert!(matches!(
            issue_locked(&vpn, &store, 42, "k7q-phone").await,
            Err(IssueError::NameTaken)
        ));
        assert_eq!(store.user_client_count(42), 0);
        assert!(store.set_user_expiry(42, Some(1)));
        assert!(matches!(
            issue_locked(&vpn, &store, 42, "k7q-tab").await,
            Err(IssueError::Expired)
        ));
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn issue_marks_owner_and_logs_event() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(2);
        let res = issue_locked(&vpn, &store, 42, "k7q-phone").await.unwrap();
        assert_eq!(res.name, "k7q-phone");
        assert_eq!(store.client_owner("k7q-phone"), Some(42));
        let ev = store.client_events("k7q-phone", 5);
        assert!(
            ev.iter()
                .any(|e| e.kind == "client_add" && e.actor == Some(42)),
            "нет события client_add от 42"
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn delete_frees_slot_immediately() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(1);
        issue_locked(&vpn, &store, 42, "k7q-phone").await.unwrap();
        assert_eq!(store.user_client_count(42), 1);
        delete_locked(&vpn, &store, 42, "k7q-phone").await.unwrap();
        // без тика сборщика
        assert_eq!(store.user_client_count(42), 0);
        assert_eq!(store.client_owner("k7q-phone"), None);
        // место снова свободно
        assert!(issue_locked(&vpn, &store, 42, "k7q-laptop").await.is_ok());
    }

    fn ran(dir: &tempfile::TempDir, marker: &str) -> bool {
        dir.path().join(marker).exists()
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn delete_of_already_gone_config_still_frees_slot() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(1);
        store.set_client_owner("k7q-gone", Some(42), 10);
        delete_locked(&vpn, &store, 42, "k7q-gone").await.unwrap();
        assert_eq!(store.user_client_count(42), 0);
        let ev = store.client_events("k7q-gone", 5);
        assert!(
            ev.iter()
                .any(|e| e.kind == "client_remove" && e.actor == Some(42)),
            "нет события client_remove"
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn expired_user_cannot_regen_but_can_delete() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(2);
        store.set_client_owner("k7q-phone", Some(42), 10);
        assert!(store.set_user_expiry(42, Some(1)));
        assert!(matches!(
            regen_locked(&vpn, &store, 42, "k7q-phone").await,
            Err(IssueError::Expired)
        ));
        assert!(!ran(&d, "regen-k7q-phone"), "скрипт не вызывается");
        delete_locked(&vpn, &store, 42, "k7q-phone").await.unwrap();
        assert!(ran(&d, "removed-k7q-phone"));
        assert_eq!(store.user_client_count(42), 0);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn regen_own_config_logs_event() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(2);
        store.set_client_owner("k7q-phone", Some(42), 10);
        let res = regen_locked(&vpn, &store, 42, "k7q-phone").await.unwrap();
        assert_eq!(res.name, "k7q-phone");
        assert!(ran(&d, "regen-k7q-phone"));
        let ev = store.client_events("k7q-phone", 5);
        assert!(
            ev.iter().any(|e| e.kind == "regen" && e.actor == Some(42)),
            "нет события regen"
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn foreign_config_refused_under_lock() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(2);
        store.add_user(43, "Ben", None, 1, 10);
        store.set_client_owner("bob", Some(43), 10);
        assert!(matches!(
            regen_locked(&vpn, &store, 42, "bob").await,
            Err(IssueError::Script(Error::ClientNotFound(_)))
        ));
        assert!(matches!(
            delete_locked(&vpn, &store, 42, "bob").await,
            Err(IssueError::Script(Error::ClientNotFound(_)))
        ));
        assert!(!ran(&d, "regen-bob") && !ran(&d, "removed-bob"));
        assert_eq!(store.client_owner("bob"), Some(43));
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn failed_owner_write_rolls_back_client() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(2);
        store
            .with_conn(|c| {
                c.execute_batch(
                    "CREATE TRIGGER no_clients BEFORE INSERT ON clients
                     BEGIN SELECT RAISE(ABORT, 'нет записи'); END;",
                )
            })
            .unwrap();
        assert!(matches!(
            issue_locked(&vpn, &store, 42, "k7q-phone").await,
            Err(IssueError::Script(_))
        ));
        assert!(ran(&d, "removed-k7q-phone"), "созданный клиент откатан");
    }
}
