//! Редактор своих текстов владельца: список слотов, карточка слота, ввод
//! с предпросмотром, сброс и параметры объявления. Проверка и подстановки —
//! в `crate::texts`; диспатч кнопок и сообщений — в `handlers`.

use std::collections::BTreeSet;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use teloxide::prelude::*;
use teloxide::types::{
    InlineKeyboardButton, InlineKeyboardMarkup, InputFile, MessageEntity, MessageId, ParseMode,
};
use teloxide::utils::render::Renderer;

use crate::bot::handlers::{
    download_bytes, edit_or_send, finish_below, now_epoch, progress, Action,
};
use crate::bot::users::user_is_expired;
use crate::bot::State;
use crate::i18n::{self, html_escape, lang_code, parse_lang, Lang};
use crate::store::{EventKind, Store};
use crate::texts::{self, Audience, Import, ImportError, LangMode, Slot, TextError, Vars};

/// Сколько видимых символов текста показывает карточка на язык.
const CARD_EXCERPT: usize = 200;
/// Сколько проблем файла перечисляется в отказе (остальные — «и ещё N»).
const IMPORT_ERRORS_SHOWN: usize = 10;
/// Сколько символов значения простого слота показывает строка списка.
const SUMMARY_VALUE: usize = 40;
/// Примерная дата в предпросмотре — через столько дней от сейчас.
const PREVIEW_DAYS: i64 = 30;

fn cb(text: &str, data: &str) -> InlineKeyboardButton {
    InlineKeyboardButton::callback(text.to_string(), data.to_string())
}

fn other(l: Lang) -> Lang {
    match l {
        Lang::Ru => Lang::En,
        Lang::En => Lang::Ru,
    }
}

/// Языки, которые редактор показывает в режиме `mode`.
fn langs(mode: LangMode) -> Vec<Lang> {
    match mode.forced() {
        Some(l) => vec![l],
        None => vec![Lang::Ru, Lang::En],
    }
}

/// `href` из рендера Telegram идёт без экранирования: `&` в адресе экранируем,
/// иначе проверка отвергла бы обычную ссылку с параметрами.
fn escape_hrefs(html: &str) -> String {
    const OPEN: &str = "<a href=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find(OPEN) {
        out.push_str(&rest[..i + OPEN.len()]);
        rest = &rest[i + OPEN.len()..];
        let end = rest.find("\">").unwrap_or(rest.len());
        out.push_str(&rest[..end].replace('&', "&amp;"));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Оформленное сообщение → HTML слота (или причина отказа).
pub fn message_to_html(
    slot: Slot,
    text: &str,
    entities: &[MessageEntity],
) -> Result<String, TextError> {
    let html = Renderer::new(text, entities).as_html();
    texts::normalize(slot, &escape_hrefs(&html))
}

/// Сообщение об отказе: что не так с текстом.
pub fn error_text(lang: Lang, e: &TextError) -> String {
    i18n::text_rejected(lang, &i18n::text_error_reason(lang, e))
}

/// Что делать с сообщением владельца в ожидании текста.
#[derive(Debug, PartialEq, Eq)]
pub enum Input<'a> {
    /// Текста нет (фото, стикер, файл) — спросить снова, диалог не меняется.
    Reask,
    /// Команда — выход из диалога.
    Leave,
    Text(&'a str),
}

pub fn classify_input(text: Option<&str>) -> Input<'_> {
    match text {
        None => Input::Reask,
        Some(t) if t.starts_with('/') => Input::Leave,
        Some(t) => Input::Text(t),
    }
}

/// Срок объявления из ввода («3d») — момент окончания, или `None`.
pub fn motd_expiry_from(input: &str, now: i64) -> Option<i64> {
    crate::vpn::validate::expiry_to_secs(input.trim())
        .ok()
        .map(|secs| now.saturating_add(secs))
}

/// Видимый текст сохранённого HTML: без тегов, сущности раскрыты.
/// Сохранённое прошло проверку, поэтому каждый `<` начинает тег.
fn plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    texts::unescape(&out)
}

/// Отрывок для показа: короткий текст — как есть, с оформлением; длинный —
/// первые `max` видимых символов простым экранированным текстом (так обрезка
/// не попадает внутрь тега или сущности).
fn excerpt(html: &str, max: usize) -> String {
    let plain = plain_text(html);
    if plain.chars().count() <= max {
        return html.to_string();
    }
    let cut: String = plain.chars().take(max).collect();
    format!("{}…", html_escape(&cut))
}

/// Подстановки слота строкой: `{name} {service}`.
fn tokens(slot: Slot) -> String {
    slot.vars()
        .iter()
        .map(|v| v.token())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Строка списка слотов.
pub fn slot_summary(store: &Store, slot: Slot, mode: LangMode, lang: Lang, now: i64) -> String {
    let ru = store.text(slot, Lang::Ru);
    let en = store.text(slot, Lang::En);
    let title = i18n::slot_title(lang, slot);
    let state = if slot.plain() {
        let want = mode.forced().unwrap_or(lang);
        match texts::pick(want, ru.as_deref(), en.as_deref()) {
            Some((v, _)) => {
                let v = texts::unescape(v);
                let mut short: String = v.chars().take(SUMMARY_VALUE).collect();
                if v.chars().count() > SUMMARY_VALUE {
                    short.push('…');
                }
                html_escape(&short)
            }
            None => i18n::text_unset(lang),
        }
    } else {
        let langs = match mode.forced() {
            // Один язык: задан ли текст для людей, как на карточке. Задан
            // только скрытый — люди видят его, строка так и говорит.
            Some(l) => texts::pick(l, ru.as_deref(), en.as_deref()).map(|(_, shown)| {
                if shown == l {
                    lang_code(l).to_string()
                } else {
                    format!(
                        "{}: {}",
                        lang_code(l),
                        i18n::text_lang_unset(lang, Some(shown))
                    )
                }
            }),
            None => {
                let set: Vec<&str> = [(Lang::Ru, &ru), (Lang::En, &en)]
                    .into_iter()
                    .filter(|(_, t)| t.is_some())
                    .map(|(l, _)| lang_code(l))
                    .collect();
                (!set.is_empty()).then(|| set.join(", "))
            }
        };
        if let Some(langs) = langs {
            let mut parts = vec![langs];
            if slot == Slot::Motd {
                let meta = store.motd_meta();
                if meta.expires_at.is_some() {
                    parts.push(i18n::motd_expiry_label(lang, meta.expires_at, now));
                }
                parts.push(format!(
                    "👥 {}",
                    i18n::motd_audience_label(lang, meta.audience)
                ));
            }
            parts.join(" · ")
        } else {
            i18n::text_unset(lang)
        }
    };
    format!("{title} — {state}")
}

/// Текст карточки слота.
pub fn slot_card(store: &Store, slot: Slot, mode: LangMode, lang: Lang, now: i64) -> String {
    let mut head = vec![
        format!("<b>{}</b>", i18n::slot_title(lang, slot)),
        i18n::slot_about(lang, slot),
        i18n::text_limit(lang, slot.limit()),
    ];
    if !slot.vars().is_empty() {
        head.push(i18n::text_placeholders(lang, &tokens(slot)));
    }
    if slot == Slot::Motd {
        let meta = store.motd_meta();
        head.push(i18n::motd_card_meta(
            lang,
            meta.audience,
            &i18n::motd_expiry_label(lang, meta.expires_at, now),
        ));
    }
    let forced = mode.forced().is_some();
    let rows: Vec<String> = langs(mode)
        .into_iter()
        .map(|l| {
            let code = lang_code(l);
            match (store.text(slot, l), store.text(slot, other(l))) {
                (Some(t), _) => format!("{code}: {}", excerpt(&t, CARD_EXCERPT)),
                // Один язык, а задан только скрытый: люди видят его — покажем.
                (None, Some(o)) if forced => format!(
                    "{code}: {}\n{}",
                    i18n::text_lang_unset(lang, Some(other(l))),
                    excerpt(&o, CARD_EXCERPT)
                ),
                (None, Some(_)) => {
                    format!("{code}: {}", i18n::text_lang_unset(lang, Some(other(l))))
                }
                (None, None) => format!("{code}: {}", i18n::text_lang_unset(lang, None)),
            }
        })
        .collect();
    format!("{}\n\n{}", head.join("\n"), rows.join("\n"))
}

/// Предпросмотр: текст так, как его увидит получатель, с примерными значениями
/// (имя владельца, лимит по умолчанию, дата через 30 дней).
pub fn preview_text(
    store: &Store,
    slot: Slot,
    html: &str,
    lang: Lang,
    owner_name: &str,
    default_limit: i64,
    now: i64,
) -> String {
    // Название и поддержка — как у получателя с этим языком (как в `texts::render`).
    let (service, support) = texts::service_and_support(store, lang);
    let date = i18n::fmt_date(now + PREVIEW_DAYS * 86_400);
    let vars = Vars {
        service: &service,
        support: &support,
        name: Some(owner_name),
        limit: Some(default_limit),
        date: Some(&date),
    };
    texts::fill(slot, html, &vars)
}

/// Сообщение предпросмотра: подпись на языке владельца и сам текст.
fn preview_message(lang: Lang, l: Lang, body: &str) -> String {
    format!("{}\n\n{body}", i18n::text_preview_header(lang, l))
}

/// Клавиатура списка слотов.
pub fn list_menu(lang: Lang) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Slot::ALL
        .chunks(2)
        .map(|pair| {
            pair.iter()
                .map(|s| cb(&i18n::slot_title(lang, *s), &format!("tx:s:{}", s.key())))
                .collect()
        })
        .collect();
    rows.push(vec![
        cb(&i18n::btn_texts_export(lang), "tx:out"),
        cb(&i18n::btn_texts_import(lang), "tx:in"),
    ]);
    rows.push(vec![cb(&i18n::btn_text_back(lang), "settings")]);
    InlineKeyboardMarkup::new(rows)
}

/// Ряды параметров объявления на его карточке; «📣 Разослать сейчас» —
/// только когда объявление задано и не истекло.
fn motd_rows(store: &Store, lang: Lang, now: i64) -> Vec<Vec<InlineKeyboardButton>> {
    let meta = store.motd_meta();
    let mut expiry = vec![cb(&i18n::btn_motd_expiry(lang), "tx:exp")];
    if meta.expires_at.is_some() {
        expiry.push(cb(&i18n::btn_motd_expiry_clear(lang), "tx:expclr"));
    }
    let mut rows = vec![
        vec![cb(&i18n::btn_motd_audience(lang, meta.audience), "tx:aud")],
        expiry,
    ];
    if motd_live(store, now) {
        rows.push(vec![cb(&i18n::btn_motd_broadcast(lang), "tx:bc")]);
    }
    rows
}

/// Клавиатура карточки слота.
pub fn card_menu(
    store: &Store,
    slot: Slot,
    mode: LangMode,
    lang: Lang,
    now: i64,
) -> InlineKeyboardMarkup {
    let key = slot.key();
    let ru = store.text(slot, Lang::Ru);
    let en = store.text(slot, Lang::En);
    let shown = langs(mode);
    let mut rows = vec![shown
        .iter()
        .map(|l| {
            cb(
                &i18n::btn_text_edit(lang, *l),
                &format!("tx:e:{key}:{}", lang_code(*l)),
            )
        })
        .collect::<Vec<_>>()];
    // Предпросмотр — где есть что показать (с правилом пустого языка).
    let previews: Vec<_> = shown
        .iter()
        .filter(|l| texts::pick(**l, ru.as_deref(), en.as_deref()).is_some())
        .map(|l| {
            cb(
                &i18n::btn_text_preview(lang, *l),
                &format!("tx:p:{key}:{}", lang_code(*l)),
            )
        })
        .collect();
    if !previews.is_empty() {
        rows.push(previews);
    }
    if slot == Slot::Motd {
        rows.extend(motd_rows(store, lang, now));
    }
    let mut last = Vec::new();
    let resettable = ru.is_some()
        || en.is_some()
        || (slot == Slot::Motd && store.motd_meta() != texts::MotdMeta::default());
    if resettable {
        last.push(cb(&i18n::btn_text_reset(lang), &format!("tx:ar:{key}")));
    }
    last.push(cb(&i18n::btn_text_back(lang), "tx"));
    rows.push(last);
    InlineKeyboardMarkup::new(rows)
}

fn cancel_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_text_cancel(lang), "tx:cancel")]])
}

fn confirm_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb(&i18n::btn_text_save(lang), "tx:save"),
            cb(&i18n::btn_text_redo(lang), "tx:redo"),
        ],
        vec![cb(&i18n::btn_text_cancel(lang), "tx:cancel")],
    ])
}

/// Разбор `tx:…` после префикса; неизвестное — `None`.
pub fn parse_tx(rest: &str) -> Option<Action> {
    match rest {
        "save" => return Some(Action::TextSave),
        "redo" => return Some(Action::TextRedo),
        "cancel" => return Some(Action::TextCancel),
        "aud" => return Some(Action::MotdAudience),
        "exp" => return Some(Action::MotdAskExpiry),
        "expclr" => return Some(Action::MotdClearExpiry),
        "bc" => return Some(Action::MotdAskBroadcast),
        "bcgo" => return Some(Action::MotdBroadcast),
        "out" => return Some(Action::TextsExport),
        "in" => return Some(Action::TextsAskImport),
        "inok" => return Some(Action::TextsImportApply),
        _ => {}
    }
    let (kind, arg) = rest.split_once(':')?;
    let slot_lang = |arg: &str| {
        let (k, l) = arg.split_once(':')?;
        Some((Slot::from_key(k)?, parse_lang(l)?))
    };
    match kind {
        "s" => Slot::from_key(arg).map(Action::TextSlot),
        "ar" => Slot::from_key(arg).map(Action::TextAskReset),
        "r" => Slot::from_key(arg).map(Action::TextReset),
        "e" => slot_lang(arg).map(|(s, l)| Action::TextEdit(s, l)),
        "p" => slot_lang(arg).map(|(s, l)| Action::TextPreview(s, l)),
        _ => None,
    }
}

// --- экраны (Telegram) ---

pub async fn show_list(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, store: &Store) {
    show_list_with(bot, chat, msg_id, lang, store, None).await;
}

/// Строка-уведомление над экраном (если есть).
fn with_notice(notice: Option<String>, text: String) -> String {
    match notice {
        Some(n) => format!("{n}\n\n{text}"),
        None => text,
    }
}

/// Текст экрана списка слотов.
fn list_text(store: &Store, lang: Lang) -> String {
    let mode = store.lang_mode();
    let now = now_epoch();
    let lines: Vec<String> = Slot::ALL
        .into_iter()
        .map(|s| slot_summary(store, s, mode, lang, now))
        .collect();
    format!("{}\n\n{}", i18n::texts_title(lang, mode), lines.join("\n"))
}

/// Список слотов; `notice` — строка над ним (например, «предпросмотр устарел»).
async fn show_list_with(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    notice: Option<String>,
) {
    let text = with_notice(notice, list_text(store, lang));
    edit_or_send(bot, chat, msg_id, text, list_menu(lang)).await;
}

pub async fn show_card(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    slot: Slot,
) {
    show_card_with(bot, chat, msg_id, lang, store, slot, None).await;
}

/// Карточка слота; `notice` — строка над ней (например, о неудачной записи).
async fn show_card_with(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    slot: Slot,
    notice: Option<String>,
) {
    let mode = store.lang_mode();
    let now = now_epoch();
    let text = with_notice(notice, slot_card(store, slot, mode, lang, now));
    edit_or_send(
        bot,
        chat,
        msg_id,
        text,
        card_menu(store, slot, mode, lang, now),
    )
    .await;
}

/// Карточка после изменения: при неудачной записи — с предупреждением сверху.
async fn show_card_after(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    slot: Slot,
    ok: bool,
) {
    let notice = (!ok).then(|| i18n::text_change_failed(lang));
    show_card_with(bot, chat, msg_id, lang, store, slot, notice).await;
}

/// Язык `l` скрыт режимом одного языка (кнопка устарела).
fn hidden(store: &Store, l: Lang) -> bool {
    store.lang_mode().forced().is_some_and(|f| f != l)
}

fn prompt_text(lang: Lang, slot: Slot, l: Lang) -> String {
    i18n::text_prompt(
        lang,
        &i18n::slot_title(lang, slot),
        l,
        slot.limit(),
        &tokens(slot),
        slot.plain(),
    )
}

/// «✏️ ru»: просим текст. Скрытый режимом язык — просто карточка заново.
pub async fn ask_text(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    slot: Slot,
    l: Lang,
) -> State {
    if hidden(store, l) {
        show_card(bot, chat, msg_id, lang, store, slot).await;
        return State::Idle;
    }
    edit_or_send(
        bot,
        chat,
        msg_id,
        prompt_text(lang, slot, l),
        cancel_menu(lang),
    )
    .await;
    State::AwaitingText {
        slot,
        lang: l,
        prompt: msg_id,
    }
}

/// Сообщение владельца в ожидании текста: проверка и предпросмотр.
/// Возвращает следующее состояние диалога.
#[allow(clippy::too_many_arguments)]
pub async fn text_input(
    bot: &Bot,
    msg: &Message,
    lang: Lang,
    store: &Store,
    slot: Slot,
    l: Lang,
    prompt: MessageId,
    owner_name: &str,
) -> State {
    let chat = msg.chat.id;
    let waiting = State::AwaitingText {
        slot,
        lang: l,
        prompt,
    };
    let ask_again = |notice: String| {
        let text = format!("{notice}\n\n{}", prompt_text(lang, slot, l));
        async move { edit_or_send(bot, chat, prompt, text, cancel_menu(lang)).await }
    };
    let text = match classify_input(msg.text()) {
        Input::Text(t) => t,
        Input::Leave => return State::Idle,
        Input::Reask => {
            ask_again(i18n::text_need_text(lang)).await;
            return waiting;
        }
    };
    let html = match message_to_html(slot, text, msg.entities().unwrap_or(&[])) {
        Ok(h) => h,
        Err(e) => {
            ask_again(error_text(lang, &e)).await;
            return waiting;
        }
    };
    let preview = preview_text(
        store,
        slot,
        &html,
        l,
        owner_name,
        store.user_max_default(),
        now_epoch(),
    );
    let sent = bot
        .send_message(chat, preview_message(lang, l, &preview))
        .parse_mode(ParseMode::Html)
        .reply_markup(confirm_menu(lang))
        .await;
    match sent {
        Ok(sent) => {
            // Живая клавиатура теперь у предпросмотра — у вопроса её снимаем.
            let _ = bot
                .edit_message_reply_markup(chat, prompt)
                .reply_markup(InlineKeyboardMarkup::default())
                .await;
            State::ConfirmText {
                slot,
                lang: l,
                html,
                preview: sent.id,
            }
        }
        Err(e) => {
            tracing::debug!(error = %e, "предпросмотр текста не принят Telegram");
            ask_again(i18n::text_preview_failed(lang)).await;
            waiting
        }
    }
}

/// Решение по кнопке предпросмотра («Сохранить» / «Заново»).
#[derive(Debug, PartialEq, Eq)]
pub enum Confirm {
    /// Кнопка нажата на текущем предпросмотре: его текст.
    Commit {
        slot: Slot,
        lang: Lang,
        html: String,
    },
    /// Диалог закрыт (перезапуск, другое сообщение) или нажат старый
    /// предпросмотр — ничего не сохраняем.
    Stale,
}

/// Чей предпросмотр нажат: текущего (`ConfirmText` с тем же сообщением) или устаревшего.
pub fn confirm_of(state: State, pressed: MessageId) -> Confirm {
    match state {
        State::ConfirmText {
            slot,
            lang,
            html,
            preview,
        } if preview == pressed => Confirm::Commit { slot, lang, html },
        _ => Confirm::Stale,
    }
}

/// «✅ Сохранить»: пишет текст из предпросмотра и возвращает к карточке.
pub async fn save(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
    state: State,
) {
    let Confirm::Commit {
        slot,
        lang: l,
        html,
    } = confirm_of(state, msg_id)
    else {
        let notice = Some(i18n::text_preview_stale(lang));
        show_list_with(bot, chat, msg_id, lang, store, notice).await;
        return;
    };
    if !store.set_text(slot, l, &html) {
        let notice = Some(i18n::text_save_failed(lang));
        show_card_with(bot, chat, msg_id, lang, store, slot, notice).await;
        return;
    }
    store.log_event(
        now_epoch(),
        EventKind::TextSet,
        None,
        Some(uid),
        Some(&format!("{}:{}", slot.key(), lang_code(l))),
    );
    show_card(bot, chat, msg_id, lang, store, slot).await;
}

/// «✏️ Заново»: предпросмотр снова становится вопросом.
pub async fn redo(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    state: State,
) -> State {
    let Confirm::Commit { slot, lang: l, .. } = confirm_of(state, msg_id) else {
        let notice = Some(i18n::text_preview_stale(lang));
        show_list_with(bot, chat, msg_id, lang, store, notice).await;
        return State::Idle;
    };
    ask_text(bot, chat, msg_id, lang, store, slot, l).await
}

/// «Отмена» ввода или предпросмотра: карточка слота (или список, если
/// диалог уже закрыт).
pub async fn cancel(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    state: State,
) {
    match state {
        State::AwaitingText { slot, .. } | State::ConfirmText { slot, .. } => {
            show_card(bot, chat, msg_id, lang, store, slot).await
        }
        State::AwaitingMotdExpiry { .. } => {
            show_card(bot, chat, msg_id, lang, store, Slot::Motd).await
        }
        _ => show_list(bot, chat, msg_id, lang, store).await,
    }
}

/// «👁 Предпросмотр»: сохранённый текст отдельным сообщением.
#[allow(clippy::too_many_arguments)]
pub async fn preview(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    slot: Slot,
    l: Lang,
    owner_name: &str,
) {
    let ru = store.text(slot, Lang::Ru);
    let en = store.text(slot, Lang::En);
    let html = match texts::pick(l, ru.as_deref(), en.as_deref()) {
        Some((h, _)) if !hidden(store, l) => h,
        // Скрытый язык или пусто — кнопка устарела: карточка заново.
        _ => {
            show_card(bot, chat, msg_id, lang, store, slot).await;
            return;
        }
    };
    let text = preview_text(
        store,
        slot,
        html,
        l,
        owner_name,
        store.user_max_default(),
        now_epoch(),
    );
    if let Err(e) = bot
        .send_message(chat, preview_message(lang, l, &text))
        .parse_mode(ParseMode::Html)
        .await
    {
        tracing::debug!(error = %e, "предпросмотр текста не принят Telegram");
        let _ = bot
            .send_message(chat, i18n::text_preview_failed(lang))
            .await;
    }
}

pub async fn ask_reset(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, slot: Slot) {
    let key = slot.key();
    let kb = InlineKeyboardMarkup::new(vec![vec![
        cb(&i18n::btn_text_reset_yes(lang), &format!("tx:r:{key}")),
        cb(&i18n::btn_text_back(lang), &format!("tx:s:{key}")),
    ]]);
    let text = i18n::confirm_text_reset(lang, &i18n::slot_title(lang, slot), slot == Slot::Motd);
    edit_or_send(bot, chat, msg_id, text, kb).await;
}

/// Сброс слота на обоих языках (у объявления — и его параметров).
pub async fn reset(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
    slot: Slot,
) {
    let ok = store.clear_text(slot);
    if ok {
        store.log_event(
            now_epoch(),
            EventKind::TextClear,
            None,
            Some(uid),
            Some(slot.key()),
        );
    }
    show_card_after(bot, chat, msg_id, lang, store, slot, ok).await;
}

/// «👥 Аудитория»: следующая по кругу.
pub async fn cycle_audience(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, store: &Store) {
    let mut meta = store.motd_meta();
    meta.audience = meta.audience.next();
    let ok = store.set_motd_meta(&meta);
    show_card_after(bot, chat, msg_id, lang, store, Slot::Motd, ok).await;
}

/// «⏱ Срок»: просим срок объявления.
pub async fn ask_motd_expiry(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang) -> State {
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::ask_motd_expiry(lang),
        cancel_menu(lang),
    )
    .await;
    State::AwaitingMotdExpiry { prompt: msg_id }
}

/// Ответ на вопрос о сроке объявления. Неверный ввод — спрашиваем снова.
pub async fn motd_expiry_input(
    bot: &Bot,
    chat: ChatId,
    prompt: MessageId,
    lang: Lang,
    store: &Store,
    text: Option<&str>,
) -> State {
    match text.and_then(|t| motd_expiry_from(t, now_epoch())) {
        Some(at) => {
            let mut meta = store.motd_meta();
            meta.expires_at = Some(at);
            let ok = store.set_motd_meta(&meta);
            show_card_after(bot, chat, prompt, lang, store, Slot::Motd, ok).await;
            State::Idle
        }
        None => {
            let text = format!(
                "{}\n\n{}",
                i18n::bad_expiry(lang),
                i18n::ask_motd_expiry(lang)
            );
            edit_or_send(bot, chat, prompt, text, cancel_menu(lang)).await;
            State::AwaitingMotdExpiry { prompt }
        }
    }
}

/// «✖️ Снять срок»: объявление снова бессрочное.
pub async fn clear_motd_expiry(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
) {
    let mut meta = store.motd_meta();
    meta.expires_at = None;
    let ok = store.set_motd_meta(&meta);
    show_card_after(bot, chat, msg_id, lang, store, Slot::Motd, ok).await;
}

// --- рассылка объявления ---

/// Пауза между сообщениями рассылки: держит бота ниже лимитов Telegram.
const BROADCAST_PAUSE: Duration = Duration::from_millis(50);

/// Дольше этого рассылка не ждёт по флуд-контролю Telegram.
const RETRY_AFTER_CAP: Duration = Duration::from_secs(30);

/// Сколько ждать перед единственным повтором отправки: только при 429
/// `RetryAfter` (не дольше `RETRY_AFTER_CAP`); прочие ошибки не повторяются.
pub fn retry_delay(e: &teloxide::RequestError) -> Option<Duration> {
    match e {
        teloxide::RequestError::RetryAfter(s) => Some(s.duration().min(RETRY_AFTER_CAP)),
        _ => None,
    }
}

/// Объявление задано хотя бы на одном языке и не истекло.
pub fn motd_live(store: &Store, now: i64) -> bool {
    let set =
        store.text(Slot::Motd, Lang::Ru).is_some() || store.text(Slot::Motd, Lang::En).is_some();
    set && !store.motd_meta().expires_at.is_some_and(|t| t <= now)
}

/// Получатели рассылки: по аудитории, без владельцев, без истёкших пользователей, без повторов.
pub fn broadcast_recipients(
    store: &Store,
    admin_ids: &[i64],
    audience: Audience,
    now: i64,
) -> Vec<i64> {
    let mut out = BTreeSet::new();
    if matches!(audience, Audience::All | Audience::Users) {
        out.extend(
            store
                .list_users()
                .iter()
                .filter(|u| !user_is_expired(u, now))
                .map(|u| u.user_id),
        );
    }
    if matches!(audience, Audience::All | Audience::Admins) {
        out.extend(store.all_group_admin_ids());
    }
    out.retain(|uid| !admin_ids.contains(uid));
    out.into_iter().collect()
}

/// Текст для получателя или None, если объявление не задано/истекло.
/// Аудитория проверяется так же, как на экранах: получатель, которому
/// настройка аудитории его не показала бы, текста не получает.
pub fn broadcast_text(store: &Store, uid: i64, now: i64) -> Option<String> {
    let is_user = store.user(uid).is_some_and(|u| !user_is_expired(&u, now));
    let is_admin = !store.admin_group_ids(uid).is_empty();
    texts::active_motd(store, store.lang(uid), is_user, is_admin, now).map(|t| i18n::motd_block(&t))
}

/// Итог рассылки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BroadcastReport {
    pub sent: usize,
    pub failed: usize,
}

/// Последовательная отправка с паузой `pause` между сообщениями. Неудача у
/// одного получателя идёт в `failed` и рассылку не прерывает.
pub async fn run_broadcast<F, Fut>(
    recipients: Vec<i64>,
    pause: Duration,
    send: F,
) -> BroadcastReport
where
    F: Fn(i64) -> Fut,
    Fut: Future<Output = bool>,
{
    let mut report = BroadcastReport { sent: 0, failed: 0 };
    for (i, uid) in recipients.into_iter().enumerate() {
        if i > 0 {
            tokio::time::sleep(pause).await;
        }
        if send(uid).await {
            report.sent += 1;
        } else {
            report.failed += 1;
        }
    }
    report
}

/// Одна рассылка на процесс. Флаг поднимает `try_acquire`, снимает `Drop`
/// тикета — тикет живёт в фоновой задаче до её конца, в том числе при панике.
#[derive(Default)]
pub struct BroadcastGuard {
    busy: AtomicBool,
}

/// Право на рассылку; пока жив — другие `try_acquire` получают `None`.
pub struct BroadcastTicket {
    busy: &'static AtomicBool,
}

impl BroadcastGuard {
    pub const fn new() -> BroadcastGuard {
        BroadcastGuard {
            busy: AtomicBool::new(false),
        }
    }

    /// Тикет, если рассылка сейчас не идёт; иначе `None`.
    pub fn try_acquire(&'static self) -> Option<BroadcastTicket> {
        self.busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| BroadcastTicket { busy: &self.busy })
    }
}

impl Drop for BroadcastTicket {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::Release);
    }
}

/// Рассылка объявления — на весь процесс.
static BROADCAST: BroadcastGuard = BroadcastGuard::new();

/// Клавиатура подтверждения: получателей нет — только «Назад».
fn broadcast_confirm_menu(lang: Lang, n: usize) -> InlineKeyboardMarkup {
    let back = cb(&i18n::btn_text_back(lang), "tx:s:motd");
    let row = if n == 0 {
        vec![back]
    } else {
        vec![cb(&i18n::btn_motd_broadcast_yes(lang), "tx:bcgo"), back]
    };
    InlineKeyboardMarkup::new(vec![row])
}

/// «📣 Разослать сейчас»: подтверждение с числом получателей. Объявление
/// сняли или оно истекло (кнопка устарела) — карточка с пояснением.
pub async fn ask_broadcast(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    admin_ids: &[i64],
) {
    let now = now_epoch();
    if !motd_live(store, now) {
        let notice = Some(i18n::motd_broadcast_unavailable(lang));
        show_card_with(bot, chat, msg_id, lang, store, Slot::Motd, notice).await;
        return;
    }
    let n = broadcast_recipients(store, admin_ids, store.motd_meta().audience, now).len();
    let text = if n == 0 {
        i18n::motd_broadcast_nobody(lang)
    } else {
        i18n::confirm_motd_broadcast(lang, n)
    };
    edit_or_send(bot, chat, msg_id, text, broadcast_confirm_menu(lang, n)).await;
}

/// «📣 Да, разослать»: проверка, захват флага и фоновая рассылка. Обработчик
/// сразу возвращается; отчёт задача шлёт инициатору отдельным сообщением.
pub async fn broadcast(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Arc<Store>,
    uid: i64,
    admin_ids: &[i64],
) {
    let now = now_epoch();
    if !motd_live(store, now) {
        let notice = Some(i18n::motd_broadcast_unavailable(lang));
        show_card_with(bot, chat, msg_id, lang, store, Slot::Motd, notice).await;
        return;
    }
    let Some(ticket) = BROADCAST.try_acquire() else {
        let notice = Some(i18n::motd_broadcast_busy(lang));
        show_card_with(bot, chat, msg_id, lang, store, Slot::Motd, notice).await;
        return;
    };
    let recipients = broadcast_recipients(store, admin_ids, store.motd_meta().audience, now);
    let n = recipients.len();
    let notice = Some(i18n::motd_broadcast_started(lang, n));
    show_card_with(bot, chat, msg_id, lang, store, Slot::Motd, notice).await;
    let bot = bot.clone();
    let store = Arc::clone(store);
    tokio::spawn(async move {
        let report = {
            // Тикет живёт до конца отправки: флаг снимается и после паники.
            let _ticket = ticket;
            run_broadcast(recipients, BROADCAST_PAUSE, |to| {
                let bot = bot.clone();
                let store = Arc::clone(&store);
                async move {
                    // Текст — в момент отправки: объявление могли снять или
                    // поменять аудиторию посреди рассылки. Замок БД не
                    // держится через отправку — `broadcast_text` его отпускает.
                    let send = || async {
                        let text = broadcast_text(&store, to, now_epoch())?;
                        Some(
                            bot.send_message(ChatId(to), text)
                                .parse_mode(ParseMode::Html)
                                .await,
                        )
                    };
                    let Some(mut res) = send().await else {
                        return false;
                    };
                    // Флуд-контроль: ждём, сколько просит Telegram, и пробуем
                    // ещё раз (текст — заново, его могли снять за время ожидания).
                    if let Some(wait) = res.as_ref().err().and_then(retry_delay) {
                        tokio::time::sleep(wait).await;
                        let Some(again) = send().await else {
                            return false;
                        };
                        res = again;
                    }
                    match res {
                        Ok(_) => true,
                        Err(e) => {
                            tracing::debug!(error = %e, "объявление не доставлено");
                            false
                        }
                    }
                }
            })
            .await
        };
        // Отчёт — на языке инициатора на момент окончания.
        let lang = store.lang(uid);
        let text = i18n::motd_broadcast_report(lang, report.sent, report.failed);
        if let Err(e) = bot.send_message(chat, text).await {
            tracing::warn!(error = %e, "отчёт о рассылке не доставлен");
        }
        store.log_event(
            now_epoch(),
            EventKind::TextBroadcast,
            None,
            Some(uid),
            Some(&format!("sent={} failed={}", report.sent, report.failed)),
        );
    });
}

// --- выгрузка и загрузка файлом ---

/// Клавиатура сводки загрузки.
fn import_confirm_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![
        cb(&i18n::btn_texts_import_apply(lang), "tx:inok"),
        cb(&i18n::btn_text_cancel(lang), "tx:cancel"),
    ]])
}

/// Перечень проблем файла для отказа: первые `IMPORT_ERRORS_SHOWN`, дальше «и ещё N».
pub fn import_errors_text(lang: Lang, errors: &[ImportError]) -> String {
    let mut lines = vec![i18n::texts_import_refused(lang)];
    lines.extend(
        errors
            .iter()
            .take(IMPORT_ERRORS_SHOWN)
            .map(|e| format!("• {}", i18n::import_error_line(lang, e))),
    );
    if errors.len() > IMPORT_ERRORS_SHOWN {
        lines.push(i18n::texts_import_more(
            lang,
            errors.len() - IMPORT_ERRORS_SHOWN,
        ));
    }
    lines.join("\n")
}

/// Файл для «Применить»: только из текущей сводки (`ConfirmTextsImport` с тем
/// же сообщением). Диалог закрыт или нажата старая сводка — `None`.
pub fn import_confirm_of(state: State, pressed: MessageId) -> Option<Import> {
    match state {
        State::ConfirmTextsImport { import, summary } if summary == pressed => Some(import),
        _ => None,
    }
}

/// «📤 Выгрузить»: файл со всеми текстами, список — под ним.
pub async fn export(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, store: &Store) {
    let file =
        InputFile::memory(texts::export_toml(store).into_bytes()).file_name(texts::EXPORT_FILE);
    match bot.send_document(chat, file).await {
        Ok(_) => finish_below(bot, chat, msg_id, list_text(store, lang), list_menu(lang)).await,
        Err(e) => {
            tracing::warn!(error = %e, "файл текстов не отправлен");
            let notice = Some(i18n::texts_export_failed(lang));
            show_list_with(bot, chat, msg_id, lang, store, notice).await;
        }
    }
}

/// «📥 Загрузить»: просим файл.
pub async fn ask_import(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang) -> State {
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::texts_import_prompt(lang),
        cancel_menu(lang),
    )
    .await;
    State::AwaitingTextsFile { prompt: msg_id }
}

/// Сообщение владельца в ожидании файла: размер, скачивание, разбор, сводка.
/// Имя присланного файла ни для чего не используется — файл читается в память.
pub async fn import_file(
    bot: &Bot,
    msg: &Message,
    lang: Lang,
    store: &Store,
    prompt: MessageId,
) -> State {
    let chat = msg.chat.id;
    let ask_again = |notice: String| {
        let text = format!("{notice}\n\n{}", i18n::texts_import_prompt(lang));
        async move { edit_or_send(bot, chat, prompt, text, cancel_menu(lang)).await }
    };
    let Some(doc) = msg.document() else {
        ask_again(i18n::texts_import_need_file(lang)).await;
        return State::AwaitingTextsFile { prompt };
    };
    // Размер — до скачивания: большой файл не тянем.
    if doc.file.size as usize > texts::IMPORT_MAX_BYTES {
        let notice = Some(import_errors_text(lang, &[ImportError::TooBig]));
        show_list_with(bot, chat, prompt, lang, store, notice).await;
        return State::Idle;
    }
    let pid = progress(bot, chat, prompt, i18n::upload_processing(lang)).await;
    let bytes = match download_bytes(bot, &doc.file.id).await {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!(error = %e, "файл текстов не скачан");
            let text = format!(
                "{}\n\n{}",
                i18n::texts_import_download_failed(lang),
                i18n::texts_import_prompt(lang)
            );
            edit_or_send(bot, chat, pid, text, cancel_menu(lang)).await;
            return State::AwaitingTextsFile { prompt: pid };
        }
    };
    match texts::parse_toml(&bytes) {
        Err(errors) => {
            let notice = Some(import_errors_text(lang, &errors));
            show_list_with(bot, chat, pid, lang, store, notice).await;
            State::Idle
        }
        Ok(import) => {
            let diff = texts::import_diff(store, &import);
            edit_or_send(
                bot,
                chat,
                pid,
                i18n::texts_import_summary(lang, &diff),
                import_confirm_menu(lang),
            )
            .await;
            State::ConfirmTextsImport {
                import,
                summary: pid,
            }
        }
    }
}

/// «✅ Применить»: файл из текущей сводки — одной транзакцией; устаревшая
/// сводка ничего не применяет.
pub async fn apply_import(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    store: &Store,
    uid: i64,
    state: State,
) {
    let Some(import) = import_confirm_of(state, msg_id) else {
        let notice = Some(i18n::texts_import_stale(lang));
        show_list_with(bot, chat, msg_id, lang, store, notice).await;
        return;
    };
    // Итог считается на момент применения: тексты могли поменяться после сводки.
    let diff = texts::import_diff(store, &import);
    let notice = if store.apply_texts_import(&import) {
        store.log_event(
            now_epoch(),
            EventKind::TextsImport,
            None,
            Some(uid),
            Some(&format!(
                "changed={} cleared={} same={}",
                diff.changed, diff.cleared, diff.same
            )),
        );
        i18n::texts_import_done(lang, &diff)
    } else {
        i18n::texts_import_failed(lang)
    };
    show_list_with(bot, chat, msg_id, lang, store, Some(notice)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::fmt_date;
    use crate::texts::{Audience, MotdMeta};

    fn store() -> Store {
        Store::open_in_memory()
    }

    #[test]
    fn message_to_html_renders_entities() {
        let e = [MessageEntity::bold(3, 4)];
        assert_eq!(
            message_to_html(Slot::Help, "Hi bold", &e).as_deref(),
            Ok("Hi <b>bold</b>")
        );
    }

    #[test]
    fn message_to_html_escapes_text_and_link_ampersand() {
        let url = reqwest::Url::parse("https://x.io/?a=1&b=2").unwrap();
        let e = [MessageEntity::text_link(url, 6, 4)];
        assert_eq!(
            message_to_html(Slot::Help, "a < b link", &e).as_deref(),
            Ok("a &lt; b <a href=\"https://x.io/?a=1&amp;b=2\">link</a>")
        );
    }

    #[test]
    fn message_to_html_accepts_pre_language_expandable_quote_and_spoiler() {
        use teloxide::types::MessageEntityKind;
        // Формы, которые выдаёт рендер teloxide: проверка их принимает.
        let text = "fn x\nquote\nhidden";
        let e = [
            MessageEntity::pre(Some("rust".into()), 0, 4),
            MessageEntity::new(MessageEntityKind::ExpandableBlockquote, 5, 5),
            MessageEntity::spoiler(11, 6),
        ];
        assert_eq!(
            message_to_html(Slot::Help, text, &e).as_deref(),
            Ok("<pre><code class=\"language-rust\">fn x</code></pre>\n\
                <blockquote expandable>quote</blockquote>\n\
                <tg-spoiler>hidden</tg-spoiler>")
        );
    }

    #[test]
    fn message_to_html_plain_slot_drops_formatting() {
        let e = [MessageEntity::bold(0, 4)];
        assert_eq!(
            message_to_html(Slot::ServiceName, "Nord VPN", &e).as_deref(),
            Ok("Nord VPN")
        );
    }

    #[test]
    fn message_to_html_reports_too_long() {
        assert_eq!(
            message_to_html(Slot::Motd, &"x".repeat(601), &[]),
            Err(TextError::TooLong {
                len: 601,
                limit: 600
            })
        );
    }

    #[test]
    fn error_text_names_reason() {
        let t = error_text(Lang::Ru, &TextError::TooLong { len: 9, limit: 5 });
        assert!(t.contains('9') && t.contains('5'), "{t}");
    }

    #[test]
    fn text_input_rejects_non_text() {
        // Нет текста — спрашиваем снова, диалог остаётся.
        assert_eq!(classify_input(None), Input::Reask);
        assert_eq!(classify_input(Some("/start")), Input::Leave);
        assert_eq!(classify_input(Some("hi")), Input::Text("hi"));
    }

    #[test]
    fn slot_card_marks_fallback_language() {
        let s = store();
        s.set_text(Slot::Welcome, Lang::Ru, "Привет");
        let both = slot_card(&s, Slot::Welcome, LangMode::Both, Lang::Ru, 0);
        assert!(both.contains("ru: Привет"), "{both}");
        assert!(both.contains("en: не задан (показывается ru)"), "{both}");
        // Режим «только en», задан только ru: видят ru — карточка так и говорит.
        let en = slot_card(&s, Slot::Welcome, LangMode::En, Lang::Ru, 0);
        assert!(en.contains("en: не задан (показывается ru)"), "{en}");
        assert!(en.contains("Привет"), "{en}");
        assert!(!en.contains("\nru:"), "{en}");
        // Ничего не задано.
        let none = slot_card(&s, Slot::Help, LangMode::Both, Lang::Ru, 0);
        assert!(none.contains("ru: не задан\n"), "{none}");
        assert!(none.ends_with("en: не задан"), "{none}");
    }

    #[test]
    fn slot_card_truncates_long_text_safely() {
        let s = store();
        let long = format!("<b>{}</b> &amp;", "я".repeat(300));
        s.set_text(Slot::Help, Lang::Ru, &long);
        let c = slot_card(&s, Slot::Help, LangMode::Both, Lang::Ru, 0);
        assert!(c.contains(&format!("{}…", "я".repeat(200))), "{c}");
        assert!(!c.contains(&"я".repeat(201)));
        assert!(!c.contains("<b>я"), "обрезанный текст — без тегов");
        // Короткий текст показывается с оформлением.
        s.set_text(Slot::Help, Lang::En, "<b>hi</b> &amp; bye");
        let c = slot_card(&s, Slot::Help, LangMode::Both, Lang::Ru, 0);
        assert!(c.contains("en: <b>hi</b> &amp; bye"), "{c}");
    }

    #[test]
    fn slot_card_motd_shows_meta() {
        let s = store();
        s.set_motd_meta(&MotdMeta {
            audience: Audience::Users,
            expires_at: Some(1_000),
        });
        let c = slot_card(&s, Slot::Motd, LangMode::Both, Lang::Ru, 0);
        assert!(c.contains("Аудитория: пользователи"), "{c}");
        assert!(c.contains(&format!("до {}", fmt_date(1_000))), "{c}");
        let c = slot_card(&s, Slot::Motd, LangMode::Both, Lang::Ru, 1_000);
        assert!(c.contains("истекло"), "{c}");
        // Лимит и подстановки слота — на карточке.
        let w = slot_card(&s, Slot::Welcome, LangMode::Both, Lang::Ru, 0);
        assert!(w.contains("1000") && w.contains("{name}"), "{w}");
    }

    #[test]
    fn slot_summary_states() {
        let s = store();
        let line = |slot| slot_summary(&s, slot, LangMode::Both, Lang::Ru, 100);
        assert!(
            line(Slot::Welcome).ends_with("не задано"),
            "{}",
            line(Slot::Welcome)
        );
        s.set_text(Slot::Welcome, Lang::Ru, "x");
        assert!(
            line(Slot::Welcome).ends_with("— ru"),
            "{}",
            line(Slot::Welcome)
        );
        s.set_text(Slot::Welcome, Lang::En, "x");
        assert!(
            line(Slot::Welcome).ends_with("— ru, en"),
            "{}",
            line(Slot::Welcome)
        );
        // Название — само значение (экранированное).
        s.set_text(Slot::ServiceName, Lang::Ru, "A&amp;B");
        assert!(line(Slot::ServiceName).ends_with("— A&amp;B"));
        // Объявление: языки, срок, аудитория.
        s.set_text(Slot::Motd, Lang::Ru, "m");
        s.set_motd_meta(&MotdMeta {
            audience: Audience::Admins,
            expires_at: Some(200),
        });
        let m = line(Slot::Motd);
        assert!(m.contains("— ru"), "{m}");
        assert!(m.contains(&format!("до {}", fmt_date(200))), "{m}");
        assert!(m.contains("групповые админы"), "{m}");
        let expired = slot_summary(&s, Slot::Motd, LangMode::Both, Lang::Ru, 200);
        assert!(expired.contains("истекло"), "{expired}");
    }

    #[test]
    fn slot_summary_single_language_mode() {
        let s = store();
        let line = |mode| slot_summary(&s, Slot::Welcome, mode, Lang::Ru, 100);
        assert!(
            line(LangMode::En).ends_with("— не задано"),
            "{}",
            line(LangMode::En)
        );
        // Задан только скрытый язык: люди видят его — строка так и говорит.
        s.set_text(Slot::Welcome, Lang::Ru, "x");
        assert!(
            line(LangMode::Ru).ends_with("— ru"),
            "{}",
            line(LangMode::Ru)
        );
        assert!(
            line(LangMode::En).ends_with("— en: не задан (показывается ru)"),
            "{}",
            line(LangMode::En)
        );
        s.set_text(Slot::Welcome, Lang::En, "x");
        assert!(
            line(LangMode::En).ends_with("— en"),
            "{}",
            line(LangMode::En)
        );
        assert!(line(LangMode::Both).ends_with("— ru, en"));
        // У объявления — та же строка языка и его параметры.
        s.set_text(Slot::Motd, Lang::En, "m");
        let m = slot_summary(&s, Slot::Motd, LangMode::Ru, Lang::Ru, 100);
        assert!(m.contains("— ru: не задан (показывается en) · 👥"), "{m}");
    }

    #[test]
    fn preview_fills_sample_values() {
        let s = store();
        let now = 1_700_000_000;
        let p = preview_text(
            &s,
            Slot::Welcome,
            "{name} {limit} {date} {service}",
            Lang::Ru,
            "Ann<",
            3,
            now,
        );
        let date = fmt_date(now + 30 * 86_400);
        assert!(p.ends_with(&format!("Ann&lt; 3 {date} AmneziaWG")), "{p}");
    }

    #[test]
    fn preview_equals_render_with_nested_service_in_support() {
        let s = store();
        s.set_text(Slot::ServiceName, Lang::Ru, "Nord");
        s.set_text(Slot::Support, Lang::Ru, "{service} help: @x");
        let html = "{name} {limit} {date} {service} {support}";
        s.set_text(Slot::Welcome, Lang::Ru, html);
        let now = 1_700_000_000;
        let p = preview_text(&s, Slot::Welcome, html, Lang::Ru, "Ann", 3, now);
        let date = fmt_date(now + 30 * 86_400);
        let real = texts::render(
            &s,
            Slot::Welcome,
            Lang::Ru,
            Some("Ann"),
            Some(3),
            Some(&date),
        );
        assert_eq!(real.as_deref(), Some(p.as_str()));
        assert!(p.ends_with("Nord Nord help: @x"), "{p}");
    }

    #[test]
    fn confirm_decision_checks_state_and_preview() {
        let st = || State::ConfirmText {
            slot: Slot::Help,
            lang: Lang::En,
            html: "x".into(),
            preview: MessageId(5),
        };
        assert_eq!(
            confirm_of(st(), MessageId(5)),
            Confirm::Commit {
                slot: Slot::Help,
                lang: Lang::En,
                html: "x".into()
            }
        );
        assert_eq!(confirm_of(st(), MessageId(6)), Confirm::Stale);
        assert_eq!(confirm_of(State::Idle, MessageId(5)), Confirm::Stale);
        let waiting = State::AwaitingText {
            slot: Slot::Help,
            lang: Lang::En,
            prompt: MessageId(5),
        };
        assert_eq!(confirm_of(waiting, MessageId(5)), Confirm::Stale);
    }

    #[test]
    fn import_confirm_checks_state_and_message() {
        let imp = || texts::Import {
            items: vec![],
            audience: Some(Audience::Users),
        };
        let st = || State::ConfirmTextsImport {
            import: imp(),
            summary: MessageId(5),
        };
        assert_eq!(import_confirm_of(st(), MessageId(5)), Some(imp()));
        // Старая сводка, закрытый диалог или ожидание файла — ничего не применяем.
        assert_eq!(import_confirm_of(st(), MessageId(6)), None);
        assert_eq!(import_confirm_of(State::Idle, MessageId(5)), None);
        let waiting = State::AwaitingTextsFile {
            prompt: MessageId(5),
        };
        assert_eq!(import_confirm_of(waiting, MessageId(5)), None);
    }

    #[test]
    fn import_errors_text_is_capped_and_escaped() {
        let errs: Vec<_> = (0..25)
            .map(|i| texts::ImportError::UnknownSlot(format!("s{i}<")))
            .collect();
        let t = import_errors_text(Lang::Ru, &errs);
        assert!(t.contains("s0&lt;") && t.contains("s9&lt;"), "{t}");
        assert!(!t.contains("s10&lt;"), "{t}");
        assert!(t.contains("15"), "{t}");
        // Длинные значения из файла обрезаются: сообщение влезает в Telegram.
        let huge = "x".repeat(5000);
        let mut errs = vec![
            texts::ImportError::Syntax(huge.clone()),
            texts::ImportError::UnknownKey {
                slot: "help".into(),
                key: huge.clone(),
            },
            texts::ImportError::Audience(huge.clone()),
            texts::ImportError::UnknownSlot(huge.clone()),
        ];
        errs.extend((0..10).map(|_| texts::ImportError::Text {
            slot: Slot::Help,
            lang: Lang::En,
            err: TextError::BadLink(huge.clone()),
        }));
        for l in [Lang::Ru, Lang::En] {
            let t = import_errors_text(l, &errs);
            assert!(t.chars().count() < 4000, "{}", t.chars().count());
        }
        let one = import_errors_text(Lang::En, &[texts::ImportError::Version]);
        assert!(!one.contains("more"), "{one}");
    }

    #[test]
    fn list_menu_has_file_buttons() {
        let data: Vec<String> = list_menu(Lang::Ru)
            .inline_keyboard
            .iter()
            .flatten()
            .filter_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                _ => None,
            })
            .collect();
        assert!(data.contains(&"tx:out".to_string()), "{data:?}");
        assert!(data.contains(&"tx:in".to_string()), "{data:?}");
        let confirm: Vec<String> = import_confirm_menu(Lang::En)
            .inline_keyboard
            .iter()
            .flatten()
            .filter_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            confirm,
            vec!["tx:inok".to_string(), "tx:cancel".to_string()]
        );
    }

    #[test]
    fn motd_expiry_input() {
        assert_eq!(motd_expiry_from("3d", 10), Some(10 + 259_200));
        assert_eq!(motd_expiry_from(" 12h ", 0), Some(43_200));
        assert_eq!(motd_expiry_from("abc", 10), None);
    }

    #[test]
    fn card_menu_follows_mode_and_motd() {
        let s = store();
        let data = |kb: teloxide::types::InlineKeyboardMarkup| -> Vec<String> {
            kb.inline_keyboard
                .iter()
                .flatten()
                .filter_map(|b| match &b.kind {
                    teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                    _ => None,
                })
                .collect()
        };
        let both = data(card_menu(&s, Slot::ConfigNote, LangMode::Both, Lang::Ru, 0));
        assert!(both.contains(&"tx:e:config_note:ru".to_string()));
        assert!(both.contains(&"tx:e:config_note:en".to_string()));
        assert!(both.contains(&"tx".to_string()));
        // Нечего показывать и сбрасывать — кнопок предпросмотра и сброса нет.
        assert!(!both
            .iter()
            .any(|d| d.starts_with("tx:p:") || d.starts_with("tx:ar:")));
        s.set_text(Slot::ConfigNote, Lang::Ru, "x");
        let en = data(card_menu(&s, Slot::ConfigNote, LangMode::En, Lang::Ru, 0));
        assert!(en.contains(&"tx:e:config_note:en".to_string()));
        assert!(!en.contains(&"tx:e:config_note:ru".to_string()));
        assert!(
            en.contains(&"tx:p:config_note:en".to_string()),
            "показывается ru"
        );
        assert!(!en.contains(&"tx:p:config_note:ru".to_string()));
        assert!(en.contains(&"tx:ar:config_note".to_string()));
        // Объявление: аудитория, срок; «снять срок» — только когда он есть.
        let m = data(card_menu(&s, Slot::Motd, LangMode::Both, Lang::Ru, 0));
        assert!(m.contains(&"tx:aud".to_string()) && m.contains(&"tx:exp".to_string()));
        assert!(!m.contains(&"tx:expclr".to_string()));
        // Объявление не задано — разослать нечего.
        assert!(!m.contains(&"tx:bc".to_string()));
        s.set_text(Slot::Motd, Lang::En, "m");
        let m = data(card_menu(&s, Slot::Motd, LangMode::Both, Lang::Ru, 0));
        assert!(m.contains(&"tx:bc".to_string()));
        s.set_motd_meta(&MotdMeta {
            audience: Audience::All,
            expires_at: Some(5),
        });
        let m = data(card_menu(&s, Slot::Motd, LangMode::Both, Lang::Ru, 0));
        assert!(m.contains(&"tx:expclr".to_string()));
        assert!(m.contains(&"tx:bc".to_string()));
        // Истекло — кнопки рассылки нет.
        let m = data(card_menu(&s, Slot::Motd, LangMode::Both, Lang::Ru, 5));
        assert!(!m.contains(&"tx:bc".to_string()));
        // Каждая кнопка списка, карточек и подтверждения рассылки укладывается
        // в 64 байта и разбирается.
        let mut all = data(list_menu(Lang::Ru));
        for slot in Slot::ALL {
            all.extend(data(card_menu(&s, slot, LangMode::Both, Lang::Ru, 0)));
        }
        all.extend(data(broadcast_confirm_menu(Lang::Ru, 3)));
        all.extend(data(broadcast_confirm_menu(Lang::Ru, 0)));
        for d in all {
            assert!(d.len() <= 64, "{d}");
            if d != "settings" {
                assert!(
                    d == "tx" || parse_tx(d.strip_prefix("tx:").unwrap()).is_some(),
                    "{d}"
                );
            }
        }
    }

    /// Пользователь `uid`; `expires_at` — конец доступа (`None` — бессрочно).
    fn add_user(s: &Store, uid: i64, expires_at: Option<i64>) {
        s.add_user(uid, &format!("u{uid}"), None, 9, 0);
        s.set_user_expiry(uid, expires_at);
    }

    #[test]
    fn recipients_by_audience() {
        let s = store();
        let now = 1_000;
        add_user(&s, 1, None);
        add_user(&s, 2, Some(now));
        add_user(&s, 3, Some(now + 1));
        add_user(&s, 9, None);
        let g = s.create_group("g", 0).unwrap();
        s.add_group_admin(g, 3, 9, 0);
        s.add_group_admin(g, 4, 9, 0);
        let owners = [9];
        let r = |a| broadcast_recipients(&s, &owners, a, now);
        assert_eq!(r(Audience::All), vec![1, 3, 4]);
        assert_eq!(r(Audience::Users), vec![1, 3]);
        assert_eq!(r(Audience::Admins), vec![3, 4]);
        // Групповой админ с истёкшим доступом пользователя остаётся админом.
        add_user(&s, 5, Some(now - 1));
        s.add_group_admin(g, 5, 9, 0);
        // Админ нескольких групп получает одно сообщение.
        let g2 = s.create_group("g2", 0).unwrap();
        s.add_group_admin(g2, 4, 9, 0);
        assert_eq!(r(Audience::All), vec![1, 3, 4, 5]);
        assert_eq!(r(Audience::Users), vec![1, 3]);
        assert_eq!(r(Audience::Admins), vec![3, 4, 5]);
    }

    #[test]
    fn broadcast_text_per_language_with_fallback() {
        let s = store();
        add_user(&s, 7, None);
        s.set_lang(7, Lang::En);
        s.set_text(Slot::Motd, Lang::Ru, "Привет");
        assert_eq!(broadcast_text(&s, 7, 0).as_deref(), Some("📢 Привет"));
        // Ни пользователь, ни админ — объявление ему не адресовано.
        assert_eq!(broadcast_text(&s, 8, 0), None);
    }

    #[test]
    fn broadcast_text_none_when_motd_empty_after_fill() {
        let s = store();
        add_user(&s, 7, None);
        // Объявление — только поддержка, а она не задана: слать нечего.
        s.set_text(Slot::Motd, Lang::Ru, "<b>{support}</b>");
        assert_eq!(broadcast_text(&s, 7, 0), None);
        s.set_text(Slot::Support, Lang::Ru, "@x");
        assert_eq!(broadcast_text(&s, 7, 0).as_deref(), Some("📢 <b>@x</b>"));
    }

    #[test]
    fn broadcast_text_follows_audience() {
        let s = store();
        let now = 1_000;
        s.set_text(Slot::Motd, Lang::Ru, "м");
        add_user(&s, 1, None);
        add_user(&s, 5, Some(now));
        let g = s.create_group("g", 0).unwrap();
        s.add_group_admin(g, 5, 9, 0);
        let set = |audience| {
            s.set_motd_meta(&MotdMeta {
                audience,
                expires_at: None,
            })
        };
        set(Audience::Admins);
        assert_eq!(broadcast_text(&s, 1, now), None);
        assert!(broadcast_text(&s, 5, now).is_some());
        // Истёкший пользователь-админ для аудитории «пользователи» не считается.
        set(Audience::Users);
        assert!(broadcast_text(&s, 1, now).is_some());
        assert_eq!(broadcast_text(&s, 5, now), None);
    }

    #[test]
    fn broadcast_skips_expired_motd() {
        let s = store();
        add_user(&s, 1, None);
        s.set_text(Slot::Motd, Lang::Ru, "м");
        s.set_motd_meta(&MotdMeta {
            audience: Audience::All,
            expires_at: Some(100),
        });
        assert!(broadcast_text(&s, 1, 99).is_some());
        assert_eq!(broadcast_text(&s, 1, 100), None);
        assert!(!motd_live(&s, 100));
        assert!(motd_live(&s, 99));
    }

    #[tokio::test(start_paused = true)]
    async fn run_broadcast_counts_and_continues() {
        use std::sync::Mutex;
        use std::time::Duration;
        let calls = Mutex::new(Vec::new());
        let start = tokio::time::Instant::now();
        let report = run_broadcast(vec![1, 2, 3, 4, 5], Duration::from_millis(50), |uid| {
            calls.lock().unwrap().push(uid);
            async move { uid % 2 != 0 }
        })
        .await;
        assert_eq!(report, BroadcastReport { sent: 3, failed: 2 });
        assert_eq!(*calls.lock().unwrap(), vec![1, 2, 3, 4, 5]);
        // Пауза между сообщениями: четыре промежутка по 50 мс.
        assert!(start.elapsed() >= Duration::from_millis(200));
    }

    #[test]
    fn retry_delay_only_for_flood_control() {
        use teloxide::types::Seconds;
        use teloxide::{ApiError, RequestError};
        let after = |s| RequestError::RetryAfter(Seconds::from_seconds(s));
        assert_eq!(retry_delay(&after(3)), Some(Duration::from_secs(3)));
        assert_eq!(retry_delay(&after(30)), Some(Duration::from_secs(30)));
        // Дольше 30 с не ждём.
        assert_eq!(retry_delay(&after(600)), Some(Duration::from_secs(30)));
        assert_eq!(retry_delay(&RequestError::Api(ApiError::BotBlocked)), None);
        assert_eq!(
            retry_delay(&RequestError::Io(std::sync::Arc::new(
                std::io::Error::other("x")
            ))),
            None
        );
    }

    #[test]
    fn broadcast_guard_is_exclusive_and_released() {
        static G: BroadcastGuard = BroadcastGuard::new();
        let first = G.try_acquire();
        assert!(first.is_some());
        assert!(G.try_acquire().is_none());
        drop(first);
        assert!(G.try_acquire().is_some());
    }
}
