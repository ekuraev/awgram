//! Экран пользователя самообслуживания «🔑 Мои конфиги»: выпуск, перевыпуск
//! и удаление своих конфигов в пределах лимита. Ядро (`*_locked`) — без
//! `Bot`, под замком ростера; диспатч кнопок — в `handlers`.

use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardMarkup, KeyboardRemove, MessageId, ParseMode, UsersShared};

use crate::bot::handlers::{edit_or_send, help_available, now_epoch, progress, service_name};
use crate::bot::{menu, render};
use crate::error::Error;
use crate::i18n::{self, Lang};
use crate::store::{EventKind, Store, UserAdd, UserInviteUse, UserRow};
use crate::texts::{self, Slot};
use crate::vpn::model::AddResult;
use crate::vpn::validate::{extend_deadline, user_config_name, USER_LABEL_MAX};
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

/// Можно ли передать существующий конфиг `name` пользователю `uid`: клиент
/// жив и ничей (ни в группе, ни у пользователя), пользователь есть и его срок
/// не истёк. Лимит не проверяется — владелец передаёт осознанно.
pub fn can_assign(store: &Store, name: &str, uid: i64, now: i64) -> bool {
    store.client_live(name)
        && store.client_group(name).is_none()
        && store.client_owner(name).is_none()
        && store.user(uid).is_some_and(|u| !user_is_expired(&u, now))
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

/// Чистая сборка текста «Моих конфигов»: строка названия сервиса (если задано)
/// сверху, затем заголовок, срок доступа и, при исчерпанном лимите, пометка.
/// `motd` — готовое объявление, абзацем под заголовком.
/// Новые блоки экрана добавляются сюда.
#[allow(clippy::too_many_arguments)]
fn my_screen_text(
    lang: Lang,
    service: Option<&str>,
    used: i64,
    limit: i64,
    expires_at: Option<i64>,
    full: bool,
    support: Option<&str>,
    motd: Option<&str>,
) -> String {
    let mut lines = Vec::new();
    if let Some(s) = service {
        lines.push(i18n::service_line(s));
    }
    lines.push(i18n::my_configs_title(lang, used, limit));
    if let Some(m) = motd {
        lines.push(String::new());
        lines.push(i18n::motd_block(m));
        lines.push(String::new());
    }
    lines.push(i18n::my_access_line(lang, expires_at));
    if full {
        lines.push(String::new());
        lines.push(i18n::my_limit_reached(lang, support));
    }
    lines.join("\n")
}

/// Текст и клавиатура «Моих конфигов». Истёкшему (и потерявшему строку в
/// users) — только сообщение об истечении. Групповому админу — «Назад» в его
/// меню; пользователю этот экран домашний, возвращаться некуда.
fn my_screen(lang: Lang, store: &Store, uid: i64, now: i64) -> (String, InlineKeyboardMarkup) {
    let ga = !store.admin_group_ids(uid).is_empty();
    let user = store.user(uid);
    let (support, renew) =
        texts::support_and_renew(store, lang, user.as_ref().and_then(|u| u.expires_at));
    // Без строки в users продлевать нечего: приписки о продлении нет.
    let renew = renew.filter(|_| user.is_some());
    let expired = || {
        (
            i18n::my_expired(lang, support.as_deref(), renew.as_deref()),
            menu::my_expired_menu(lang, ga),
        )
    };
    let Some(u) = user else {
        return expired();
    };
    let names = store.user_client_names(uid);
    let used = names.len() as i64;
    let limit = store.user_limit(&u);
    let gate = issue_gate(&u, limit, used, now);
    if gate == IssueGate::Expired {
        return expired();
    }
    let service = service_name(store, lang);
    let motd = texts::active_motd(store, lang, true, ga, now);
    let text = my_screen_text(
        lang,
        service.as_deref(),
        used,
        limit,
        u.expires_at,
        gate == IssueGate::Full,
        support.as_deref(),
        motd.as_deref(),
    );
    // «Помощь» админу — в его главном меню, не здесь.
    let help = !ga && help_available(store, lang);
    (
        text,
        menu::my_configs_menu(
            lang,
            &names,
            gate == IssueGate::Ok,
            ga,
            store.lang_mode(),
            help,
        ),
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

/// Файлы конфига — теми способами, что включены в настройках доставки,
/// следом инструкция к конфигу (если задана). Ошибка — уже готовый текст
/// для итоговой строки.
async fn send_files(
    bot: &Bot,
    chat: ChatId,
    lang: Lang,
    store: &Store,
    res: &AddResult,
) -> Result<(), String> {
    let (conf, qr, link) = (
        store.deliver_conf(),
        store.deliver_qr(),
        store.deliver_link(),
    );
    render::send_client_files_filtered(bot, chat, lang, res, conf, qr, link)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "не удалось отправить файлы конфига пользователя");
            i18n::error_text(lang, &e)
        })?;
    // Инструкция — только если что-то действительно ушло.
    if render::delivers_anything(res, conf, qr, link) {
        render::send_config_note_logged(bot, chat, store, lang).await;
    }
    Ok(())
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

// ---- раздел «👥 Пользователи» у владельца ----

/// Пользователей на странице списка.
pub const USERS_PER_PAGE: usize = 8;

/// Верхняя граница личного лимита (и лимита по умолчанию) — как в `store`.
const LIMIT_MAX: i64 = crate::store::USER_LIMIT_MAX;

/// Лимит из текста: целое 0–50, пробелы по краям не мешают.
pub fn parse_limit(raw: &str) -> Option<i64> {
    raw.trim()
        .parse::<i64>()
        .ok()
        .filter(|n| (0..=LIMIT_MAX).contains(n))
}

/// Что делать со сроком доступа пользователя.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpiryChange {
    /// Прибавить секунд к текущему сроку (или к «сейчас», если он прошёл).
    Add(i64),
    /// Снять срок.
    Clear,
}

/// Новый срок по текущему — чистая часть `change_expiry`.
pub fn apply_expiry(current: Option<i64>, change: ExpiryChange, now: i64) -> Option<i64> {
    match change {
        ExpiryChange::Add(secs) => Some(extend_deadline(current, secs, now)),
        ExpiryChange::Clear => None,
    }
}

/// Текст и клавиатура списка пользователей (страница `page`, итог `note`
/// сверху) — без `Bot`, для тестов.
fn users_screen(
    lang: Lang,
    store: &Store,
    page: usize,
    note: Option<String>,
    now: i64,
) -> (String, InlineKeyboardMarkup) {
    let users = store.list_users();
    let pages = users.len().div_ceil(USERS_PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let rows: Vec<_> = users
        .iter()
        .skip(page * USERS_PER_PAGE)
        .take(USERS_PER_PAGE)
        .map(|u| {
            (
                u.clone(),
                store.user_client_count(u.user_id),
                store.user_limit(u),
            )
        })
        .collect();
    let title = if users.is_empty() {
        i18n::users_empty(lang)
    } else {
        i18n::users_title(lang, users.len())
    };
    let hold = store.users_expiry_hold();
    let title = if hold {
        format!("{}\n\n{title}", i18n::users_hold_banner(lang))
    } else {
        title
    };
    let text = match note {
        Some(n) => format!("{n}\n\n{title}"),
        None => title,
    };
    let kb = menu::users_menu(
        lang,
        &rows,
        page,
        pages,
        store.active_user_invites(now) > 0,
        hold,
    );
    (text, kb)
}

async fn render_users(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    page: usize,
    note: Option<String>,
) {
    let (text, kb) = users_screen(lang, store, page, note, now_epoch());
    edit_or_send(bot, chat, msg_id, text, kb).await;
}

pub async fn show_users(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    page: usize,
) {
    render_users(bot, chat, msg_id, lang, store, page, None).await;
}

/// «▶️ Возобновить сроки»: снимает стоп после восстановления БД — со
/// следующего тика задача сроков снова предупреждает и удаляет.
pub async fn resume_expiry(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, store: &Store) {
    // Не записалось — список без итога: баннер и кнопка остаются на месте.
    let note = store
        .set_users_expiry_hold(false)
        .then(|| i18n::users_expiry_resumed(lang));
    render_users(bot, chat, msg_id, lang, store, 0, note).await;
}

/// Текст и клавиатура карточки пользователя; `note` — итог только что
/// выполненного действия. Пользователя нет (удалён, пока шёл диалог) —
/// список с пометкой.
fn user_card_screen(
    lang: Lang,
    store: &Store,
    uid: i64,
    note: Option<String>,
    now: i64,
) -> (String, InlineKeyboardMarkup) {
    let Some(u) = store.user(uid) else {
        return users_screen(lang, store, 0, Some(i18n::user_not_found(lang)), now);
    };
    let card = i18n::user_card(
        lang,
        &u,
        store.user_client_count(uid),
        store.user_limit(&u),
        now,
    );
    let text = match note {
        Some(n) => format!("{n}\n\n{card}"),
        None => card,
    };
    (text, menu::user_card_menu(lang, uid))
}

pub async fn show_user_card(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
    note: Option<String>,
) {
    let (text, kb) = user_card_screen(lang, store, uid, note, now_epoch());
    edit_or_send(bot, chat, msg_id, text, kb).await;
}

pub async fn show_user_configs(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
) {
    let Some(u) = store.user(uid) else {
        show_user_card(bot, chat, msg_id, lang, store, uid, None).await;
        return;
    };
    let names = store.user_client_names(uid);
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::user_configs_title(lang, &i18n::user_label(&u), names.len()),
        menu::user_configs_menu(lang, uid, &names),
    )
    .await;
}

pub async fn show_user_expiry_menu(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
) {
    let Some(u) = store.user(uid) else {
        show_user_card(bot, chat, msg_id, lang, store, uid, None).await;
        return;
    };
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::user_expiry_title(lang, u.expires_at),
        menu::user_expiry_menu(lang, uid),
    )
    .await;
}

/// Сохраняет личный лимит (`None` — по умолчанию) и показывает карточку.
/// Значение вне 0–50 хранилище не проверяет — это забота вызывающего.
#[allow(clippy::too_many_arguments)]
pub async fn set_limit(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    actor: i64,
    uid: i64,
    limit: Option<i64>,
) {
    if limit.is_some_and(|n| !(0..=LIMIT_MAX).contains(&n)) || !store.set_user_limit(uid, limit) {
        show_user_card(bot, chat, msg_id, lang, store, uid, None).await;
        return;
    }
    store.log_event(
        now_epoch(),
        EventKind::UserLimit,
        None,
        Some(actor),
        Some(&format!(
            "user={uid} max={}",
            limit.map_or_else(|| "default".to_string(), |n| n.to_string())
        )),
    );
    let note = i18n::user_limit_set(lang, limit);
    show_user_card(bot, chat, msg_id, lang, store, uid, Some(note)).await;
}

/// Чтение, расчёт и запись нового срока — под замком ростера: им же
/// пользуется сборщик сроков, и смена срока не вклинится посреди удаления
/// конфигов истёкшего. `None` — пользователя нет или запись не удалась;
/// иначе — новый срок (уже записанный и залогированный).
pub(super) async fn set_expiry_locked(
    vpn: &Vpn,
    store: &Store,
    actor: i64,
    uid: i64,
    change: ExpiryChange,
    now: i64,
) -> Option<Option<i64>> {
    let _roster = vpn.roster_lock().lock().await;
    let u = store.user(uid)?;
    let new = apply_expiry(u.expires_at, change, now);
    if !store.set_user_expiry(uid, new) {
        return None;
    }
    store.log_event(
        now,
        EventKind::UserExpiry,
        None,
        Some(actor),
        Some(&format!(
            "user={uid} until={}",
            new.map_or_else(|| "none".to_string(), |t| t.to_string())
        )),
    );
    Some(new)
}

/// Меняет срок доступа и показывает карточку (уже без замка). Продление
/// отсчитывается от текущей даты окончания, если она в будущем, иначе от
/// «сейчас».
#[allow(clippy::too_many_arguments)]
pub async fn change_expiry(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    vpn: &Vpn,
    store: &Store,
    actor: i64,
    uid: i64,
    change: ExpiryChange,
) {
    let note = set_expiry_locked(vpn, store, actor, uid, change, now_epoch())
        .await
        .map(|new| i18n::user_expiry_set(lang, new));
    show_user_card(bot, chat, msg_id, lang, store, uid, note).await;
}

/// Почему пользователь не удалён.
#[derive(Debug, PartialEq)]
pub(super) enum UserDeleteFail {
    /// Столько конфигов не удалилось — пользователь оставлен.
    ConfigsLeft(usize),
    /// Не удалилась строка пользователя (ошибка БД, залогирована).
    Db,
}

/// Удаление пользователя владельцем под замком ростера (выпуск пользователем
/// тоже под ним — между удалением конфигов и строки ничего не проскочит).
/// `with_configs` — сначала снести все живые конфиги; если хоть один не
/// удалился, пользователя не трогаем и возвращаем, сколько осталось.
pub(super) async fn remove_user_locked(
    vpn: &Vpn,
    store: &Store,
    actor: i64,
    uid: i64,
    with_configs: bool,
) -> Result<(), UserDeleteFail> {
    let _roster = vpn.roster_lock().lock().await;
    if with_configs {
        let mut failed = 0usize;
        for name in store.user_client_names(uid) {
            match vpn.remove(&name).await {
                // Уже нет на сервере — место освобождается так же.
                Ok(()) | Err(Error::ClientNotFound(_)) => {
                    store.mark_client_removed(&name, now_epoch());
                    store.log_event(
                        now_epoch(),
                        EventKind::ClientRemove,
                        Some(&name),
                        Some(actor),
                        Some("user_delete"),
                    );
                }
                Err(e) => {
                    failed += 1;
                    tracing::error!(error = %e, client = %name, "remove при удалении пользователя провалился");
                }
            }
        }
        if failed > 0 {
            return Err(UserDeleteFail::ConfigsLeft(failed));
        }
    }
    if !store.remove_user(uid) {
        return Err(UserDeleteFail::Db);
    }
    store.log_event(
        now_epoch(),
        EventKind::UserRemove,
        None,
        Some(actor),
        Some(&format!(
            "user={uid} configs={}",
            if with_configs { "removed" } else { "kept" }
        )),
    );
    Ok(())
}

/// Кнопки «Оставить конфиги»/«Удалить вместе с конфигами»: удаляет
/// пользователя, пишет ему «доступ отозван» (ошибка отправки не важна) и
/// возвращает владельца в список.
#[allow(clippy::too_many_arguments)]
pub async fn delete_user(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    store: &Store,
    lang: Lang,
    actor: i64,
    uid: i64,
    with_configs: bool,
) {
    let Some(u) = store.user(uid) else {
        show_user_card(bot, chat, msg_id, lang, store, uid, None).await;
        return;
    };
    let label = i18n::user_label(&u);
    let pid = if with_configs {
        progress(bot, chat, msg_id, i18n::user_delete_running(lang)).await
    } else {
        msg_id
    };
    match remove_user_locked(vpn, store, actor, uid, with_configs).await {
        Ok(()) => {
            let _ = bot
                .send_message(ChatId(uid), i18n::user_access_revoked(store.lang(uid)))
                .await;
            let note = i18n::user_deleted(lang, &label, with_configs);
            render_users(bot, chat, pid, lang, store, 0, Some(note)).await;
        }
        Err(fail) => {
            let text = match fail {
                UserDeleteFail::ConfigsLeft(left) => i18n::user_delete_partial(lang, &label, left),
                // Пользователю «доступ отозван» не пишем — он не удалён.
                UserDeleteFail::Db => i18n::user_delete_failed(lang, &label),
            };
            edit_or_send(bot, chat, pid, text, menu::user_card_menu(lang, uid)).await;
        }
    }
}

// ---- добавление: выбор из Telegram и ссылка-приглашение ----

/// `request_id` кнопки выбора людей: `users_shared` с другим id — не ответ
/// на наш запрос.
pub const USER_PICK_REQUEST_ID: i32 = 1;

/// Итог разбора выбранных в Telegram людей — чистая функция для тестов.
#[derive(Debug, Default)]
pub struct PickOutcome {
    pub added: Vec<UserRow>,
    pub existed: Vec<UserRow>,
    pub owners: Vec<i64>,
    /// Не записались (ошибка БД) — имена для итога.
    pub failed: Vec<String>,
}

/// Владельцы пропускаются, уже существующие не трогаются, остальные
/// создаются с лимитом по умолчанию и без срока (событие `UserAdd` на
/// каждого) и ждут приветствия (`welcome_pending`).
pub fn apply_picked(
    store: &Store,
    admin_ids: &[i64],
    picked: &[(i64, String, Option<String>)],
    by: i64,
    now: i64,
) -> PickOutcome {
    let mut out = PickOutcome::default();
    for (id, name, username) in picked {
        if admin_ids.contains(id) {
            out.owners.push(*id);
            continue;
        }
        match store.add_user(*id, name, username.as_deref(), by, now) {
            UserAdd::Added(u) => {
                store.log_event(
                    now,
                    EventKind::UserAdd,
                    None,
                    Some(by),
                    Some(&format!("user={id} via=pick")),
                );
                store.set_welcome_pending(*id, true);
                out.added.push(u);
            }
            UserAdd::Exists(u) => out.existed.push(u),
            UserAdd::Failed => out.failed.push(if name.trim().is_empty() {
                format!("ID {id}")
            } else {
                name.clone()
            }),
        }
    }
    out
}

/// `users_shared` принимается только от владельца, который сейчас выбирает
/// людей, и только в ответ на нашу кнопку — иначе это путь в обход прав.
pub fn accept_shared(owner: bool, awaiting_pick: bool, request_id: i32) -> bool {
    owner && awaiting_pick && request_id == USER_PICK_REQUEST_ID
}

/// Владелец нажал нашу кнопку, но выбор уже закрыт (ушёл кнопкой или
/// ссылкой): данные не обрабатываются, только «сессия устарела» и снятие
/// оставшейся клавиатуры.
pub fn shared_is_stale(owner: bool, awaiting_pick: bool, request_id: i32) -> bool {
    owner && !awaiting_pick && request_id == USER_PICK_REQUEST_ID
}

/// Строки итога выбора для владельца. `not_started` — кому не удалось
/// написать; `bot` — имя бота для ссылки (нет — подсказка без ссылки).
pub fn pick_summary(
    lang: Lang,
    out: &PickOutcome,
    not_started: &[String],
    bot: Option<&str>,
) -> String {
    let labels = |rows: &[UserRow]| rows.iter().map(i18n::user_label).collect::<Vec<_>>();
    let mut lines = Vec::new();
    if !out.added.is_empty() {
        lines.push(i18n::pick_added(lang, &labels(&out.added)));
    }
    if !out.existed.is_empty() {
        lines.push(i18n::pick_existed(lang, &labels(&out.existed)));
    }
    if !out.owners.is_empty() {
        lines.push(i18n::pick_owners_skipped(lang, out.owners.len()));
    }
    if !out.failed.is_empty() {
        lines.push(i18n::pick_failed(lang, &out.failed));
    }
    for name in not_started {
        lines.push(i18n::user_not_started(lang, name, bot));
    }
    lines.join("\n")
}

/// «➕ Добавить»: reply-клавиатуру правкой не повесить — уходит новым
/// сообщением, его id становится `prompt` диалога. `None` — не отправилось.
pub async fn start_pick(bot: &Bot, chat: ChatId, lang: Lang) -> Option<MessageId> {
    bot.send_message(chat, i18n::user_pick_prompt(lang))
        .reply_markup(menu::user_pick_keyboard(lang))
        .await
        .map(|m| m.id)
        .inspect_err(|e| tracing::error!(error = %e, "не удалось показать выбор людей"))
        .ok()
}

/// Снимает reply-клавиатуру коротким сообщением `text`. Его не правят:
/// сообщения с не-inline разметкой Bot API править не даёт.
async fn close_pick(bot: &Bot, chat: ChatId, text: &str) {
    if let Err(e) = bot
        .send_message(chat, text)
        .reply_markup(KeyboardRemove::new())
        .await
    {
        tracing::error!(error = %e, "не удалось убрать клавиатуру выбора");
    }
}

/// Экран новым сообщением (под только что снятой клавиатурой).
async fn send_screen(bot: &Bot, chat: ChatId, (text, kb): (String, InlineKeyboardMarkup)) {
    if let Err(e) = bot
        .send_message(chat, render::pad_width(&text))
        .reply_markup(kb)
        .parse_mode(ParseMode::Html)
        .await
    {
        tracing::error!(error = %e, "не удалось показать экран пользователей");
    }
}

/// «Отмена» (или любой текст) во время выбора: клавиатура прочь, список.
pub async fn cancel_pick(bot: &Bot, chat: ChatId, lang: Lang, store: &Store) {
    close_pick(bot, chat, &i18n::user_pick_cancelled(lang)).await;
    send_screen(bot, chat, users_screen(lang, store, 0, None, now_epoch())).await;
}

/// Люди выбраны: добавить, поприветствовать новичков (кто ещё не открывал
/// бота — подсказка владельцу со ссылкой), убрать клавиатуру и показать
/// итог над карточкой (один добавленный) или списком.
pub async fn finish_pick(
    bot: &Bot,
    chat: ChatId,
    lang: Lang,
    store: &Store,
    admin_ids: &[i64],
    actor: i64,
    shared: &UsersShared,
) {
    let picked: Vec<(i64, String, Option<String>)> = shared
        .users
        .iter()
        .map(|u| {
            let name = [u.first_name.as_deref(), u.last_name.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            (u.user_id.0 as i64, name, u.username.clone())
        })
        .collect();
    let out = apply_picked(store, admin_ids, &picked, actor, now_epoch());

    let mut not_started = Vec::new();
    for u in &out.added {
        let to = ChatId(u.user_id);
        let first_name = shared
            .users
            .iter()
            .find(|s| s.user_id.0 as i64 == u.user_id)
            .and_then(|s| s.first_name.as_deref());
        let reached = if store.has_lang(u.user_id) {
            let sent = send_welcome_if_pending(bot, store, to, u.user_id, first_name).await;
            if sent {
                show_my_configs(bot, to, None, store.lang(u.user_id), store, u.user_id).await;
            }
            sent
        } else {
            // Языка ещё нет: сначала выбор, приветствие уйдёт после него
            // (`Action::Lang`). Удачная отправка заодно показывает, что бот
            // человеку уже открыт.
            bot.send_message(to, i18n::choose_language(store.lang_mode()))
                .reply_markup(menu::language_select())
                .await
                .inspect_err(|e| tracing::info!(error = %e, user_id = u.user_id, "новичку не написать — бот ещё не открыт"))
                .is_ok()
        };
        if !reached {
            not_started.push(i18n::user_label(u));
        }
    }
    let bot_name = if not_started.is_empty() {
        None
    } else {
        bot.get_me().await.ok().and_then(|m| m.username.clone())
    };
    let summary = pick_summary(lang, &out, &not_started, bot_name.as_deref());
    let note = (!summary.is_empty()).then_some(summary);

    close_pick(bot, chat, &i18n::user_pick_done(lang)).await;
    let now = now_epoch();
    let screen = match out.added.as_slice() {
        [one] => user_card_screen(lang, store, one.user_id, note, now),
        _ => users_screen(lang, store, 0, note, now),
    };
    send_screen(bot, chat, screen).await;
}

/// «🔗 Ссылка-приглашение»: новая одноразовая ссылка — прямо в сообщении
/// раздела, оттуда её копируют.
pub async fn create_invite(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    actor: i64,
) {
    let username = bot.get_me().await.ok().and_then(|m| m.username.clone());
    let link = match username {
        Some(u) => store.create_user_invite(actor, now_epoch()).map(|t| (u, t)),
        None => None,
    };
    let Some((username, token)) = link else {
        // Без имени бота или без записи в БД ссылки нет — честная ошибка
        // вместо «успеха» с мёртвым токеном.
        let err = Error::Telegram("invite".into());
        render_users(
            bot,
            chat,
            msg_id,
            lang,
            store,
            0,
            Some(i18n::error_text(lang, &err)),
        )
        .await;
        return;
    };
    store.log_event(
        now_epoch(),
        EventKind::UserInviteCreate,
        None,
        Some(actor),
        None,
    );
    let url = format!("https://t.me/{username}?start=usr_{token}");
    let hours = crate::store::INVITE_TTL_SECS / 3600;
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::user_invite_text(lang, &url, hours),
        menu::user_invite_menu(lang),
    )
    .await;
}

pub async fn revoke_invites(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    actor: i64,
) {
    let n = store.revoke_user_invites();
    store.log_event(
        now_epoch(),
        EventKind::UserInviteRevoke,
        None,
        Some(actor),
        Some(&format!("count={n}")),
    );
    let note = i18n::user_invites_revoked(lang, n);
    render_users(bot, chat, msg_id, lang, store, 0, Some(note)).await;
}

/// Домашний экран пользователя после входа по ссылке; без выбранного
/// языка — сначала выбор языка (после него `Action::Lang` пришлёт
/// ждущее приветствие и «Мои конфиги»).
async fn user_home(bot: &Bot, chat: ChatId, store: &Store, uid: i64, tg_name: Option<&str>) {
    if !store.has_lang(uid) {
        let _ = bot
            .send_message(chat, i18n::choose_language(store.lang_mode()))
            .reply_markup(menu::language_select())
            .await;
        return;
    }
    send_welcome_if_pending(bot, store, chat, uid, tg_name).await;
    show_my_configs(bot, chat, None, store.lang(uid), store, uid).await;
}

/// Текст приветствия: свой слот с подстановками или системный user_welcome.
pub fn welcome_text(
    store: &Store,
    lang: Lang,
    tg_name: Option<&str>,
    user: &UserRow,
    default_limit: i64,
) -> String {
    let name = tg_name
        .map(str::to_string)
        .unwrap_or_else(|| i18n::user_label(user));
    let limit = user.max_configs.unwrap_or(default_limit);
    let date = user
        .expires_at
        .map_or_else(|| i18n::no_end_date(lang), i18n::fmt_date);
    texts::render(
        store,
        Slot::Welcome,
        lang,
        Some(&name),
        Some(limit),
        Some(&date),
    )
    .unwrap_or_else(|| i18n::user_welcome(lang))
}

/// Итог отправки приветствия: не дошло — признак ожидания возвращается
/// (его уже сняли при чтении). Возвращает `sent`.
fn settle_welcome(store: &Store, uid: i64, sent: bool) -> bool {
    if !sent {
        store.set_welcome_pending(uid, true);
    }
    sent
}

/// Шлёт приветствие отдельным сообщением и снимает признак ожидания.
/// true — приветствие ждало и дошло.
pub async fn send_welcome_if_pending(
    bot: &Bot,
    store: &Store,
    chat: ChatId,
    uid: i64,
    tg_name: Option<&str>,
) -> bool {
    if !store.take_welcome_pending(uid) {
        return false;
    }
    // Строки в users уже нет — приветствовать некого, признак просто снят.
    let Some(user) = store.user(uid) else {
        return false;
    };
    let lang = store.lang(uid);
    let text = welcome_text(store, lang, tg_name, &user, store.user_max_default());
    let sent = bot
        .send_message(chat, text)
        .parse_mode(ParseMode::Html)
        .await
        .inspect_err(|e| tracing::info!(error = %e, user_id = uid, "приветствие не отправлено — ждёт дальше"))
        .is_ok();
    settle_welcome(store, uid, sent)
}

/// Применяет приглашение: события и, для нового пользователя, признак
/// ожидания приветствия. Без Telegram.
pub fn accept_invite(
    store: &Store,
    token: &str,
    uid: i64,
    name: &str,
    username: Option<&str>,
    now: i64,
) -> UserInviteUse {
    let res = store.use_user_invite(token, uid, name, username, now);
    if let UserInviteUse::Joined(_) = &res {
        store.log_event(
            now,
            EventKind::UserInviteUse,
            None,
            Some(uid),
            Some(&format!("user={uid}")),
        );
        store.log_event(
            now,
            EventKind::UserAdd,
            None,
            Some(uid),
            Some(&format!("user={uid} via=invite")),
        );
        store.set_welcome_pending(uid, true);
    }
    res
}

/// `/start usr_<token>` — до роль-гейта. Владельцу ссылка не нужна (токен не
/// тратится); остальные становятся пользователями, владельцы получают
/// уведомление с кнопкой карточки.
#[allow(clippy::too_many_arguments)]
pub async fn join_by_invite(
    bot: &Bot,
    chat: ChatId,
    store: &Store,
    admin_ids: &[i64],
    uid: i64,
    name: &str,
    username: Option<&str>,
    tg_name: Option<&str>,
    token: &str,
) {
    let lang = store.lang(uid);
    if admin_ids.contains(&uid) {
        // Владелец мог уйти сюда посреди выбора людей — заодно снять
        // оставшуюся reply-клавиатуру.
        let _ = bot
            .send_message(chat, i18n::user_invite_owner(lang))
            .reply_markup(KeyboardRemove::new())
            .await;
        return;
    }
    match accept_invite(store, token, uid, name, username, now_epoch()) {
        UserInviteUse::Joined(u) => {
            user_home(bot, chat, store, uid, tg_name).await;
            let label = i18n::user_label(&u);
            for owner in admin_ids {
                let olang = store.lang(*owner);
                let _ = bot
                    .send_message(ChatId(*owner), i18n::owner_user_joined(olang, &label))
                    .reply_markup(menu::user_joined_menu(olang, uid))
                    .parse_mode(ParseMode::Html)
                    .await;
            }
        }
        UserInviteUse::AlreadyUser(_) => user_home(bot, chat, store, uid, tg_name).await,
        UserInviteUse::Invalid => {
            let _ = bot.send_message(chat, i18n::invite_invalid(lang)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn my_screen_shows_motd_under_title() {
        use crate::texts::{Audience, MotdMeta, Slot};
        let store = Store::open_in_memory();
        store.add_user(5, "Ann", None, 1, 10);
        assert!(store.set_text(Slot::Motd, Lang::Ru, "Работы"));
        let (text, _) = my_screen(Lang::Ru, &store, 5, 200);
        let title = i18n::my_configs_title(Lang::Ru, 0, store.user_limit(&store.user(5).unwrap()));
        assert!(text.contains(&format!("{title}\n\n📢 Работы")), "{text}");
        // аудитория «админы», а зритель — не админ
        store.set_motd_meta(&MotdMeta {
            audience: Audience::Admins,
            expires_at: None,
        });
        let (text, _) = my_screen(Lang::Ru, &store, 5, 200);
        assert!(!text.contains("📢"), "{text}");
    }
    #[test]
    fn group_admin_with_user_row_sees_motd_for_matching_audience() {
        use crate::texts::{Audience, MotdMeta, Slot};
        let store = Store::open_in_memory();
        store.add_user(5, "Ann", None, 1, 10);
        let g = store.create_group("a", 0).unwrap();
        store.add_group_admin(g, 5, 1, 0);
        assert!(store.set_text(Slot::Motd, Lang::Ru, "Работы"));
        for audience in [Audience::All, Audience::Users, Audience::Admins] {
            store.set_motd_meta(&MotdMeta {
                audience,
                expires_at: None,
            });
            let (text, _) = my_screen(Lang::Ru, &store, 5, 200);
            assert!(text.contains("📢 Работы"), "{audience:?}: {text}");
        }
    }
    #[test]
    fn expired_motd_not_shown() {
        use crate::texts::{Audience, MotdMeta, Slot};
        let store = Store::open_in_memory();
        store.add_user(5, "Ann", None, 1, 10);
        assert!(store.set_text(Slot::Motd, Lang::Ru, "Работы"));
        store.set_motd_meta(&MotdMeta {
            audience: Audience::All,
            expires_at: Some(200),
        });
        let (text, _) = my_screen(Lang::Ru, &store, 5, 200);
        assert!(!text.contains("📢"), "{text}");
        let (text, _) = my_screen(Lang::Ru, &store, 5, 199);
        assert!(text.contains("📢 Работы"), "{text}");
    }
    #[test]
    fn my_screen_hides_help_for_group_admin() {
        use crate::texts::Slot;
        let store = Store::open_in_memory();
        store.add_user(5, "Ann", None, 1, 10);
        let g = store.create_group("a", 0).unwrap();
        store.add_group_admin(g, 5, 1, 0);
        assert!(store.set_text(Slot::Support, Lang::Ru, "@h"));
        let (_, kb) = my_screen(Lang::Ru, &store, 5, 200);
        assert!(!format!("{kb:?}").contains("\"help\""));
        store.add_user(6, "Bob", None, 1, 10);
        let (_, kb) = my_screen(Lang::Ru, &store, 6, 200);
        assert!(format!("{kb:?}").contains("\"help\""));
    }
    #[test]
    fn my_screen_text_uses_support_in_limit_line() {
        let t = my_screen_text(Lang::Ru, None, 3, 3, Some(100), true, Some("@help"), None);
        assert!(t.contains("@help") && !t.contains("администратор"), "{t}");
        let t = my_screen_text(Lang::Ru, None, 3, 3, Some(100), true, None, None);
        assert!(t.contains("администратор"), "{t}");
    }
    #[test]
    fn my_screen_expired_has_support_and_renew_with_date() {
        use crate::texts::Slot;
        let store = Store::open_in_memory();
        store.add_user(5, "Ann", None, 1, 10);
        assert!(store.set_user_expiry(5, Some(100)));
        assert!(store.set_text(Slot::Support, Lang::Ru, "@help"));
        assert!(store.set_text(Slot::RenewNote, Lang::Ru, "До {date}"));
        let (text, _) = my_screen(Lang::Ru, &store, 5, 200);
        assert!(text.contains("@help"), "{text}");
        assert!(
            text.ends_with(&format!("\n\nДо {}", i18n::fmt_date(100))),
            "{text}"
        );
        // без строки в users продлевать нечего — приписки нет, поддержка есть
        let (text, _) = my_screen(Lang::Ru, &store, 6, 200);
        assert_eq!(text, i18n::my_expired(Lang::Ru, Some("@help"), None));
    }
    #[test]
    fn my_screen_text_has_service_line_only_when_set() {
        let plain = my_screen_text(Lang::Ru, None, 1, 3, Some(100), false, None, None);
        assert!(
            plain.starts_with("🔑"),
            "без названия первая строка — заголовок: {plain}"
        );
        let named = my_screen_text(Lang::Ru, Some("Nord"), 1, 3, Some(100), false, None, None);
        let mut it = named.lines();
        assert_eq!(it.next(), Some("<b>Nord</b>"));
        assert!(it.next().unwrap().starts_with("🔑"));
        assert!(!plain.contains("Nord"));
        assert_eq!(named.lines().skip(1).collect::<Vec<_>>().join("\n"), plain);
        let full = my_screen_text(Lang::Ru, None, 3, 3, Some(100), true, None, None);
        assert!(full.contains(&i18n::my_limit_reached(Lang::Ru, None)));
    }

    #[test]
    fn service_name_reads_stored_text() {
        let store = Store::open_in_memory();
        assert_eq!(crate::bot::handlers::service_name(&store, Lang::Ru), None);
        assert!(store.set_text(crate::texts::Slot::ServiceName, Lang::Ru, "⚡ Nord"));
        assert_eq!(
            crate::bot::handlers::service_name(&store, Lang::Ru).as_deref(),
            Some("⚡ Nord")
        );
    }
    #[test]
    fn assign_guard() {
        let store = Store::open_in_memory();
        store.add_user(10, "Ann", None, 1, 5);
        store.add_user(11, "Old", None, 1, 5);
        store.set_user_expiry(11, Some(50));
        store.assign_client_group("free", None, 1);
        let g = store.create_group("fam", 1).expect("группа");
        store.assign_client_group("grp", Some(g), 1);
        store.assign_client_group("taken", None, 1);
        store.set_client_owner("taken", Some(10), 1);
        store.assign_client_group("gone", None, 1);
        store.mark_client_removed("gone", 2);
        assert!(can_assign(&store, "free", 10, 100));
        assert!(!can_assign(&store, "grp", 10, 100), "в группе");
        assert!(!can_assign(&store, "taken", 10, 100), "уже чей-то");
        assert!(!can_assign(&store, "gone", 10, 100), "удалён");
        assert!(!can_assign(&store, "free", 11, 100), "срок истёк");
        assert!(!can_assign(&store, "free", 99, 100), "нет пользователя");
        assert!(!can_assign(&store, "nope", 10, 100), "нет клиента");
    }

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
      *-bad) exit 3 ;;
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

    #[test]
    fn apply_picked_sorts_people() {
        let store = Store::open_in_memory();
        store.add_user(10, "Old", None, 1, 5);
        let picked = vec![
            (1, "Owner".to_string(), None),
            (10, "Old".to_string(), None),
            (11, "Ann Lee".to_string(), Some("ann".to_string())),
            (12, "Ben".to_string(), None),
        ];
        let out = apply_picked(&store, &[1], &picked, 1, 100);
        assert_eq!(out.owners, vec![1]);
        assert_eq!(
            out.existed.iter().map(|u| u.user_id).collect::<Vec<_>>(),
            vec![10]
        );
        assert_eq!(
            out.added.iter().map(|u| u.user_id).collect::<Vec<_>>(),
            vec![11, 12]
        );
        assert!(out.failed.is_empty());
        let ann = store.user(11).unwrap();
        assert_eq!(ann.name, "Ann Lee");
        assert_eq!(ann.username.as_deref(), Some("ann"));
        assert_eq!(ann.added_by, 1);
        for u in &out.added {
            assert_eq!(u.max_configs, None, "лимит по умолчанию");
            assert_eq!(u.expires_at, None, "без срока");
        }
        assert!(store.user(1).is_none(), "владелец не стал пользователем");
        let user_adds = || {
            store
                .with_conn(|c| {
                    c.query_row(
                        "SELECT COUNT(*) FROM events WHERE kind='user_add' AND actor=1
                         AND details LIKE '%via=pick'",
                        [],
                        |r| r.get::<_, i64>(0),
                    )
                })
                .unwrap()
        };
        assert_eq!(user_adds(), 2, "событие на каждого добавленного");
        let again = apply_picked(&store, &[1], &picked, 1, 200);
        assert!(again.added.is_empty());
        assert_eq!(again.existed.len(), 3);
        assert_eq!(user_adds(), 2);
    }

    #[test]
    fn welcome_text_default_when_slot_unset() {
        let s = Store::open_in_memory();
        assert_eq!(
            welcome_text(&s, Lang::Ru, Some("Bob"), &user(None), 2),
            i18n::user_welcome(Lang::Ru)
        );
    }

    #[test]
    fn welcome_text_default_when_slot_empty_after_fill() {
        // Приветствие — только поддержка, а она не задана: пустое сообщение
        // Telegram не примет, поэтому — системное приветствие.
        let s = Store::open_in_memory();
        assert!(s.set_text(Slot::Welcome, Lang::Ru, "<b>{support}</b>"));
        assert_eq!(
            welcome_text(&s, Lang::Ru, Some("Bob"), &user(None), 2),
            i18n::user_welcome(Lang::Ru)
        );
    }

    #[test]
    fn welcome_text_fills_placeholders() {
        let s = Store::open_in_memory();
        assert!(s.set_text(
            Slot::Welcome,
            Lang::Ru,
            "Привет, {name}! Лимит {limit}, до {date}. {service}"
        ));
        assert_eq!(
            welcome_text(&s, Lang::Ru, Some("<Bob>"), &user(None), 2),
            "Привет, &lt;Bob&gt;! Лимит 2, до бессрочно. AmneziaWG"
        );
        // свой лимит и срок пользователя важнее значений по умолчанию
        let mut u = user(Some(100));
        u.max_configs = Some(5);
        assert_eq!(
            welcome_text(&s, Lang::Ru, Some("Bob"), &u, 2),
            format!(
                "Привет, Bob! Лимит 5, до {}. AmneziaWG",
                i18n::fmt_date(100)
            )
        );
    }

    #[test]
    fn welcome_text_uses_label_without_tg_name() {
        let s = Store::open_in_memory();
        assert!(s.set_text(Slot::Welcome, Lang::Ru, "Привет, {name}!"));
        let u = user(None);
        assert_eq!(
            welcome_text(&s, Lang::Ru, None, &u, 2),
            format!("Привет, {}!", i18n::user_label(&u))
        );
        let mut nameless = user(None);
        nameless.name = String::new();
        assert_eq!(
            welcome_text(&s, Lang::Ru, None, &nameless, 2),
            "Привет, ID 42!"
        );
    }

    #[test]
    fn invite_sets_welcome_pending_once() {
        let s = Store::open_in_memory();
        let t = s.create_user_invite(1, 100).expect("ссылка");
        assert!(matches!(
            accept_invite(&s, &t, 42, "Ann", None, 100),
            UserInviteUse::Joined(_)
        ));
        assert!(s.take_welcome_pending(42), "новичок ждёт приветствия");
        // повторный вход уже существующего пользователя признак не ставит
        let t2 = s.create_user_invite(1, 100).expect("ссылка");
        assert!(matches!(
            accept_invite(&s, &t2, 42, "Ann", None, 100),
            UserInviteUse::AlreadyUser(_)
        ));
        assert!(!s.take_welcome_pending(42));
        // негодная ссылка — тоже нет
        assert!(matches!(
            accept_invite(&s, "nope", 43, "Ben", None, 100),
            UserInviteUse::Invalid
        ));
        assert!(!s.take_welcome_pending(43));
    }

    #[test]
    fn pick_sets_welcome_pending_only_for_added() {
        let s = Store::open_in_memory();
        s.add_user(10, "Old", None, 1, 5);
        let picked = vec![
            (1, "Owner".to_string(), None),
            (10, "Old".to_string(), None),
            (11, "Ann".to_string(), None),
        ];
        apply_picked(&s, &[1], &picked, 1, 100);
        assert!(s.take_welcome_pending(11));
        assert!(!s.take_welcome_pending(10), "уже был пользователем");
        assert!(!s.take_welcome_pending(1), "владелец");
    }

    #[test]
    fn failed_welcome_send_keeps_pending() {
        let s = Store::open_in_memory();
        assert!(s.set_welcome_pending(42, true));
        assert!(s.take_welcome_pending(42));
        assert!(!settle_welcome(&s, 42, false));
        assert!(s.take_welcome_pending(42), "не дошло — ждёт дальше");
        assert!(settle_welcome(&s, 42, true));
        assert!(!s.take_welcome_pending(42), "дошло — признак снят");
    }

    #[test]
    fn shared_users_accepted_only_from_owner_awaiting_pick() {
        let id = USER_PICK_REQUEST_ID;
        assert!(accept_shared(true, true, id));
        assert!(!accept_shared(false, true, id), "не владелец");
        assert!(!accept_shared(true, false, id), "не ждём выбора");
        assert!(!accept_shared(true, true, id + 1), "чужой request_id");
        // владелец, выбор уже закрыт: не обрабатывается, но клавиатуру снять
        assert!(!accept_shared(true, false, id));
        assert!(shared_is_stale(true, false, id));
        // всем прочим — тишина
        assert!(!shared_is_stale(true, true, id), "это обычный приём");
        assert!(!shared_is_stale(false, false, id), "не владелец");
        assert!(!shared_is_stale(false, true, id), "не владелец");
        assert!(!shared_is_stale(true, false, id + 1), "чужой request_id");
    }

    #[test]
    fn pick_summary_lists_every_group() {
        let store = Store::open_in_memory();
        store.add_user(10, "Old", None, 1, 5);
        let picked = vec![
            (1, "Owner".to_string(), None),
            (10, "Old".to_string(), None),
            (11, "A<b".to_string(), None),
        ];
        let mut out = apply_picked(&store, &[1], &picked, 1, 100);
        out.failed.push("Bad".into());
        let text = pick_summary(Lang::Ru, &out, &["A<b".to_string()], Some("mybot"));
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 5, "{text}");
        assert!(lines[0].contains("Добавлены") && lines[0].contains("A&lt;b"));
        assert!(lines[1].contains("Уже были") && lines[1].contains("Old"));
        assert!(lines[2].contains("Владельцы пропущены: 1"));
        assert!(lines[3].contains("Не удалось добавить") && lines[3].contains("Bad"));
        assert!(lines[4].contains("https://t.me/mybot"));
        // имя бота неизвестно — подсказка без битой ссылки
        let bare = pick_summary(Lang::Ru, &out, &["A<b".to_string()], None);
        assert!(!bare.contains("t.me"), "{bare}");
        // пустые группы строк не дают
        assert_eq!(
            pick_summary(Lang::Ru, &PickOutcome::default(), &[], None),
            ""
        );
    }

    #[test]
    fn user_card_screen_falls_back_to_list() {
        let store = Store::open_in_memory();
        store.add_user(10, "Ann", None, 1, 5);
        let (text, kb) = user_card_screen(Lang::Ru, &store, 10, Some("итог".into()), 100);
        assert!(
            text.starts_with("итог\n\n") && text.contains("Ann"),
            "{text}"
        );
        assert_eq!(kb, menu::user_card_menu(Lang::Ru, 10));
        let (text, _) = user_card_screen(Lang::Ru, &store, 99, None, 100);
        assert!(text.contains(&i18n::user_not_found(Lang::Ru)), "{text}");
    }

    #[test]
    fn users_menu_shows_revoke_only_with_active_invites() {
        let store = Store::open_in_memory();
        let has_revoke = |s: &Store, now: i64| {
            let (_, kb) = users_screen(Lang::Ru, s, 0, None, now);
            kb.inline_keyboard
                .iter()
                .flatten()
                .any(|b| b.text == i18n::btn_user_invites_revoke(Lang::Ru))
        };
        assert!(!has_revoke(&store, 100));
        assert!(store.create_user_invite(1, 100).is_some());
        assert!(has_revoke(&store, 100));
        // истёкшая ссылка кнопку не держит
        assert!(!has_revoke(&store, 100 + crate::store::INVITE_TTL_SECS));
        assert_eq!(store.revoke_user_invites(), 1);
        assert!(!has_revoke(&store, 100));
    }

    #[test]
    fn users_screen_shows_hold_banner_and_resume() {
        let store = Store::open_in_memory();
        store.add_user(10, "Ann", None, 1, 5);
        let resume = |kb: &InlineKeyboardMarkup| {
            kb.inline_keyboard
                .iter()
                .flatten()
                .any(|b| b.text == i18n::btn_users_resume(Lang::Ru))
        };
        let (text, kb) = users_screen(Lang::Ru, &store, 0, None, 100);
        assert!(!text.contains("приостановлены") && !resume(&kb), "{text}");
        store.set_users_expiry_hold(true);
        let (text, kb) = users_screen(Lang::Ru, &store, 0, Some("итог".into()), 100);
        assert!(text.starts_with("итог\n\n"), "{text}");
        assert!(text.contains(&i18n::users_hold_banner(Lang::Ru)), "{text}");
        assert!(resume(&kb));
    }

    #[test]
    fn parse_limit_input() {
        for (raw, want) in [
            ("0", Some(0)),
            ("50", Some(50)),
            (" 7 ", Some(7)),
            ("51", None),
            ("-1", None),
            ("2.5", None),
            ("", None),
            ("abc", None),
        ] {
            assert_eq!(parse_limit(raw), want, "{raw:?}");
        }
    }

    #[test]
    fn apply_expiry_extends_from_future_deadline_or_now() {
        let now = 1_000;
        let day = 86_400;
        assert_eq!(
            apply_expiry(Some(now + day), ExpiryChange::Add(day), now),
            Some(now + 2 * day)
        );
        assert_eq!(
            apply_expiry(Some(now - 5), ExpiryChange::Add(day), now),
            Some(now + day)
        );
        assert_eq!(
            apply_expiry(None, ExpiryChange::Add(day), now),
            Some(now + day)
        );
        assert_eq!(
            apply_expiry(Some(now + day), ExpiryChange::Clear, now),
            None
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn expiry_change_waits_for_roster_lock() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(3);
        assert!(store.set_user_expiry(42, Some(100)));
        let day = 86_400;
        {
            // сборщик сроков держит замок — смена срока ждёт
            let _roster = vpn.roster_lock().lock().await;
            let pending = tokio::time::timeout(
                std::time::Duration::from_millis(50),
                set_expiry_locked(&vpn, &store, 1, 42, ExpiryChange::Add(day), 1_000),
            )
            .await;
            assert!(pending.is_err(), "без замка срок не меняется");
            assert_eq!(store.user(42).unwrap().expires_at, Some(100));
        }
        assert_eq!(
            set_expiry_locked(&vpn, &store, 1, 42, ExpiryChange::Add(day), 1_000).await,
            Some(Some(1_000 + day))
        );
        assert_eq!(
            set_expiry_locked(&vpn, &store, 1, 42, ExpiryChange::Clear, 1_000).await,
            Some(None)
        );
        assert_eq!(store.user(42).unwrap().expires_at, None);
        assert_eq!(
            set_expiry_locked(&vpn, &store, 1, 99, ExpiryChange::Clear, 1_000).await,
            None,
            "нет пользователя"
        );
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn remove_user_with_configs_removes_all_and_logs() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(3);
        store.set_client_owner("k7q-a", Some(42), 10);
        store.set_client_owner("k7q-gone", Some(42), 10);
        remove_user_locked(&vpn, &store, 1, 42, true).await.unwrap();
        assert!(ran(&d, "removed-k7q-a"));
        assert!(store.user(42).is_none());
        assert_eq!(store.user_client_count(42), 0);
        assert!(store
            .client_events("k7q-a", 5)
            .iter()
            .any(|e| e.kind == "client_remove"));
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn remove_user_keeping_configs_unlinks_them() {
        let (d, vpn) = vpn_stub();
        let store = store_with_user(3);
        store.set_client_owner("k7q-a", Some(42), 10);
        remove_user_locked(&vpn, &store, 1, 42, false)
            .await
            .unwrap();
        assert!(!ran(&d, "removed-k7q-a"), "конфиг не тронут");
        assert!(store.user(42).is_none());
        assert_eq!(store.client_owner("k7q-a"), None);
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn failed_user_row_removal_is_reported() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(3);
        store
            .with_conn(|c| {
                c.execute_batch(
                    "CREATE TRIGGER no_user_delete BEFORE DELETE ON users
                     BEGIN SELECT RAISE(ABORT, 'нет записи'); END;",
                )
            })
            .unwrap();
        assert_eq!(
            remove_user_locked(&vpn, &store, 1, 42, false).await,
            Err(UserDeleteFail::Db)
        );
        assert!(store.user(42).is_some());
        let logged: i64 = store
            .with_conn(|c| {
                c.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='user_remove'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(logged, 0, "событие удаления не пишется");
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn failed_config_removal_keeps_the_user() {
        let (_d, vpn) = vpn_stub();
        let store = store_with_user(3);
        store.set_client_owner("k7q-ok", Some(42), 10);
        store.set_client_owner("k7q-bad", Some(42), 10);
        assert_eq!(
            remove_user_locked(&vpn, &store, 1, 42, true).await,
            Err(UserDeleteFail::ConfigsLeft(1))
        );
        assert!(store.user(42).is_some(), "пользователь остался");
        assert_eq!(store.user_client_names(42), vec!["k7q-bad".to_string()]);
    }
}
