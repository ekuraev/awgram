use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

pub fn parse_lang(code: &str) -> Option<Lang> {
    match code {
        "ru" => Some(Lang::Ru),
        "en" => Some(Lang::En),
        _ => None,
    }
}

pub fn lang_code(l: Lang) -> &'static str {
    match l {
        Lang::Ru => "ru",
        Lang::En => "en",
    }
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

use crate::error::Error;
use crate::texts::LangMode;
use crate::vpn::validate::RouteMode;

// --- экран выбора языка (без lang: показывает оба варианта) ---
pub fn choose_language(mode: LangMode) -> String {
    match mode {
        LangMode::Both => "🌐 Выберите язык / Choose language:",
        LangMode::Ru => "🌐 Выберите язык:",
        LangMode::En => "🌐 Choose language:",
    }
    .to_string()
}

// --- меню ---
/// `service` — уже экранированное своё название сервиса (или `None` — по умолчанию).
pub fn menu_title(lang: Lang, service: Option<&str>) -> String {
    match service {
        Some(s) => service_line(s),
        None => match lang {
            Lang::Ru => "🔐 <b>AmneziaWG</b>",
            Lang::En => "🔐 <b>AmneziaWG</b>",
        }
        .to_string(),
    }
}
/// Своё название сервиса жирным (значение уже экранировано).
pub fn service_line(service: &str) -> String {
    format!("<b>{service}</b>")
}
pub fn btn_clients(lang: Lang) -> String {
    match lang {
        Lang::Ru => "👥 Клиенты",
        Lang::En => "👥 Clients",
    }
    .to_string()
}
pub fn btn_add(lang: Lang) -> String {
    match lang {
        Lang::Ru => "➕ Добавить",
        Lang::En => "➕ Add",
    }
    .to_string()
}
pub fn btn_refresh(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 Обновить",
        Lang::En => "🔄 Refresh",
    }
    .to_string()
}
pub fn btn_stats(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📊 Статистика",
        Lang::En => "📊 Stats",
    }
    .to_string()
}
pub fn btn_backup(lang: Lang) -> String {
    match lang {
        Lang::Ru => "💾 Бэкап",
        Lang::En => "💾 Backup",
    }
    .to_string()
}
pub fn btn_check(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🩺 Проверка",
        Lang::En => "🩺 Check",
    }
    .to_string()
}
pub fn btn_settings(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚙️ Настройки",
        Lang::En => "⚙️ Settings",
    }
    .to_string()
}
pub fn btn_back(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⬅️ В меню",
        Lang::En => "⬅️ Menu",
    }
    .to_string()
}

pub fn access_denied(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⛔ Доступ запрещён.",
        Lang::En => "⛔ Access denied.",
    }
    .to_string()
}

/// Уведомление для не-приватных чатов (группы/супергруппы/каналы). Бот
/// доставляет секреты (конфиги, QR, ссылки импорта, бэкапы, диагностику check)
/// в чат, откуда пришёл апдейт — авторизация же идёт по user_id, поэтому в
/// группе секреты могут утечь всем участникам. Строка билингвальна, т.к. язык
/// пользователя на этом этапе может быть ещё не определён (не-админ/новый чат).
pub fn private_only(mode: LangMode) -> String {
    match mode {
        LangMode::Both => {
            "🔒 Бот работает только в личном чате. / Bot works only in a private chat."
        }
        LangMode::Ru => "🔒 Бот работает только в личном чате.",
        LangMode::En => "🔒 Bot works only in a private chat.",
    }
    .to_string()
}

// --- add-диалог ---
pub fn ask_client_name(lang: Lang, slug_on: bool) -> String {
    match (lang, slug_on) {
        (Lang::Ru, true) => {
            "Введите имя клиента.\n• пробелы будут автоматически заменены на «-»\n• ID-префикс: вкл — к имени добавится уникальный префикс (например k3x9f-name)"
        }
        (Lang::Ru, false) => {
            "Введите имя клиента.\n• пробелы будут автоматически заменены на «-»\n• ID-префикс: выкл"
        }
        (Lang::En, true) => {
            "Enter client name.\n• spaces are replaced with \"-\" automatically\n• ID prefix: on — a unique prefix will be added (e.g. k3x9f-name)"
        }
        (Lang::En, false) => {
            "Enter client name.\n• spaces are replaced with \"-\" automatically\n• ID prefix: off"
        }
    }
    .to_string()
}
pub fn bad_name(lang: Lang, slug_on: bool) -> String {
    let max = if slug_on { "1–26" } else { "1–32" };
    match lang {
        Lang::Ru => {
            format!("⚠️ Некорректное имя (латиница/цифры/пробел/-/_, {max}). Введите ещё раз:")
        }
        Lang::En => format!("⚠️ Invalid name (a-z0-9 space -_, {max}). Try again:"),
    }
}
pub fn ask_expiry(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Выберите срок действия:",
        Lang::En => "Choose expiry:",
    }
    .to_string()
}
pub fn ask_custom_expiry(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Введите срок (например 10d, 12h, 3w):",
        Lang::En => "Enter duration (e.g. 10d, 12h, 3w):",
    }
    .to_string()
}
pub fn bad_expiry(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Формат срока: Nh/Nd/Nw, число от 1 до 9999 без ведущего нуля (например 10d).",
        Lang::En => "⚠️ Duration format: Nh/Nd/Nw, a number from 1 to 9999 without a leading zero (e.g. 10d).",
    }
    .to_string()
}
pub fn psk_step(lang: Lang, default_on: bool) -> String {
    let d = if default_on {
        "вкл/on"
    } else {
        "выкл/off"
    };
    match lang {
        Lang::Ru => format!("PresharedKey (по умолчанию: {d}). Создать клиента:"),
        Lang::En => format!("PresharedKey (default: {d}). Create client:"),
    }
}
pub fn btn_create_with_psk(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔐 С PSK",
        Lang::En => "🔐 With PSK",
    }
    .to_string()
}
pub fn btn_create_no_psk(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔓 Без PSK",
        Lang::En => "🔓 No PSK",
    }
    .to_string()
}
pub fn creating(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Создаю клиента…",
        Lang::En => "⏳ Creating client…",
    }
    .to_string()
}
pub fn import_link(lang: Lang, uri: &str) -> String {
    let u = html_escape(uri);
    match lang {
        Lang::Ru => format!("🔗 Ссылка для импорта:\n<code>{u}</code>"),
        Lang::En => format!("🔗 Import link:\n<code>{u}</code>"),
    }
}

// --- массовая генерация ---
pub fn btn_bulk(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📦 Пакет",
        Lang::En => "📦 Bulk",
    }
    .to_string()
}
pub fn ask_bulk_prefix(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Введите префикс для имён (напр. «user» → user-01 … user-10):",
        Lang::En => "Enter a name prefix (e.g. \"user\" → user-01 … user-10):",
    }
    .to_string()
}
/// `max_len` — фактический предел длины префикса (зависит от настройки
/// ID-префикса, см. `validate::max_bulk_prefix_len`).
pub fn bad_bulk_prefix(lang: Lang, max_len: usize) -> String {
    match lang {
        Lang::Ru => {
            format!("⚠️ Префикс: латиница/цифры/-/_, 1–{max_len} символов. Попробуйте ещё раз:")
        }
        Lang::En => format!("⚠️ Prefix: a-z0-9 -_, 1–{max_len} chars. Try again:"),
    }
}
pub fn ask_bulk_count(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Выберите количество (максимум 10 — лимит альбома Telegram):",
        Lang::En => "Choose quantity (max 10 — Telegram album limit):",
    }
    .to_string()
}
pub fn bulk_creating(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Создаю клиентов…",
        Lang::En => "⏳ Creating clients…",
    }
    .to_string()
}
/// Итог массовой генерации: «Создано N» (+ «, пропущено: b (существует)…» если есть).
pub fn bulk_result_summary(lang: Lang, res: &crate::vpn::model::BulkResult) -> String {
    use crate::vpn::model::SkipReason;
    let created = res.created.len();
    if res.skipped.is_empty() {
        return match lang {
            Lang::Ru => format!("✅ Создано клиентов: {created}."),
            Lang::En => format!("✅ Created {created} clients."),
        };
    }
    let skip_lines: Vec<String> = res
        .skipped
        .iter()
        .map(|s| {
            let reason = match (lang, s.reason) {
                (Lang::Ru, SkipReason::Exists) => "существует",
                (Lang::En, SkipReason::Exists) => "exists",
                (Lang::Ru, SkipReason::InvalidName) => "невалидное имя",
                (Lang::En, SkipReason::InvalidName) => "invalid name",
                (Lang::Ru, SkipReason::Error) => "ошибка",
                (Lang::En, SkipReason::Error) => "error",
            };
            format!("• {} ({})", html_escape(&s.name), reason)
        })
        .collect();
    match lang {
        Lang::Ru => format!(
            "✅ Создано: {created}.\n⚠️ Пропущено:\n{}",
            skip_lines.join("\n")
        ),
        Lang::En => format!(
            "✅ Created: {created}.\n⚠️ Skipped:\n{}",
            skip_lines.join("\n")
        ),
    }
}

// --- capacity-ошибки ---
pub fn capacity_insufficient(lang: Lang, free: u32, needed: u32) -> String {
    match lang {
        Lang::Ru => {
            format!("⚠️ Свободно адресов: {free}, запрошено {needed}. Уменьшите количество.")
        }
        Lang::En => {
            format!("⚠️ Only {free} addresses free, {needed} requested. Reduce the quantity.")
        }
    }
}
pub fn capacity_exhausted(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Свободные адреса исчерпаны. Удалите неиспользуемых клиентов.",
        Lang::En => "⚠️ No free addresses left. Remove unused clients.",
    }
    .to_string()
}
pub fn capacity_unavailable(lang: Lang) -> String {
    match lang {
        Lang::Ru => {
            "⚠️ Не удалось получить информацию об интерфейсе. Проверьте сервер («🩺 Проверка»)."
        }
        Lang::En => "⚠️ Could not get interface info. Check the server (\"🩺 Check\").",
    }
    .to_string()
}

// --- тумблеры выдачи (экран настроек) ---
pub fn btn_conf_toggle(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "📄 Конфиг: вкл ✅",
        (Lang::Ru, false) => "📄 Конфиг: выкл ⬜",
        (Lang::En, true) => "📄 Config: on ✅",
        (Lang::En, false) => "📄 Config: off ⬜",
    }
    .to_string()
}
pub fn btn_qr_toggle(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "🖼 QR: вкл ✅",
        (Lang::Ru, false) => "🖼 QR: выкл ⬜",
        (Lang::En, true) => "🖼 QR: on ✅",
        (Lang::En, false) => "🖼 QR: off ⬜",
    }
    .to_string()
}
pub fn btn_link_toggle(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "🔗 Ссылка: вкл ✅",
        (Lang::Ru, false) => "🔗 Ссылка: выкл ⬜",
        (Lang::En, true) => "🔗 Link: on ✅",
        (Lang::En, false) => "🔗 Link: off ⬜",
    }
    .to_string()
}

// --- карточка клиента: отдельные артефакты ---
pub fn btn_card_qr(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🖼 QR",
        Lang::En => "🖼 QR",
    }
    .to_string()
}
pub fn btn_card_link(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔗 Ссылка",
        Lang::En => "🔗 Link",
    }
    .to_string()
}
pub fn btn_card_all(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📦 Всё",
        Lang::En => "📦 All",
    }
    .to_string()
}
pub fn qr_not_generated(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ QR не сгенерирован (возможно, qrencode не установлен на сервере).",
        Lang::En => "⚠️ QR was not generated (qrencode may be missing on the server).",
    }
    .to_string()
}
pub fn link_unavailable(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Ссылка для импорта недоступна.",
        Lang::En => "⚠️ Import link is unavailable.",
    }
    .to_string()
}

// --- карточка/статистика (динамика экранируется) ---
#[allow(clippy::too_many_arguments)]
pub fn client_card(
    lang: Lang,
    name: &str,
    mark: &str,
    status: &str,
    ip: &str,
    rx: &str,
    tx: &str,
    handshake: &str,
    expires: &str,
) -> String {
    let (name, status, ip) = (html_escape(name), html_escape(status), html_escape(ip));
    let ip_line = if ip.is_empty() {
        String::new()
    } else {
        match lang {
            Lang::Ru => format!("🌐 IP: {ip}\n"),
            Lang::En => format!("🌐 IP: {ip}\n"),
        }
    };
    match lang {
        Lang::Ru => format!("👤 <b>{name}</b>\n{mark} Статус: {status}\n{ip_line}📊 Трафик:  ↓ {rx} · ↑ {tx}\n⏱ Рукопожатие: {handshake}\n📅 Действует: {expires}"),
        Lang::En => format!("👤 <b>{name}</b>\n{mark} Status: {status}\n{ip_line}📊 Traffic:  ↓ {rx} · ↑ {tx}\n⏱ Handshake: {handshake}\n📅 Expires: {expires}"),
    }
}

/// Блок трафика по периодам в карточке клиента: дополняет `client_card`
/// объёмами за сегодня/7/30 дней/всё время и онлайн-временем за 7 дней.
/// Объёмы и длительность уже отформатированы вызывающим кодом
/// (`human_bytes`/`format_minutes`).
pub fn client_card_traffic(
    lang: Lang,
    today: &str,
    d7: &str,
    d30: &str,
    total: &str,
    online7: &str,
) -> String {
    match lang {
        Lang::Ru => format!(
            "📈 Сегодня: {today} · 7 дн: {d7} (онлайн {online7}) · 30 дн: {d30} · Всего: {total}"
        ),
        Lang::En => format!(
            "📈 Today: {today} · 7 d: {d7} (online {online7}) · 30 d: {d30} · Total: {total}"
        ),
    }
}

/// Экран «История»: заголовок с именем клиента (экранируется) + готовый
/// многострочный блок событий, собранный вызывающим кодом.
pub fn history_screen(lang: Lang, name: &str, lines: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("📜 <b>История {name}</b>\n{lines}"),
        Lang::En => format!("📜 <b>History {name}</b>\n{lines}"),
    }
}

/// Экран «История» без событий — дружелюбная плашка вместо пустого списка.
pub fn history_empty(lang: Lang, name: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("📜 <b>История {name}</b>\nпока нет событий."),
        Lang::En => format!("📜 <b>History {name}</b>\nno events yet."),
    }
}

/// Плейсхолдер для блока «топ клиентов» на экране статистики, когда данных
/// за период ещё нет (пустой список).
pub fn top_empty(lang: Lang) -> String {
    match lang {
        Lang::Ru => "пока нет данных".to_string(),
        Lang::En => "no data yet".to_string(),
    }
}

/// Подпись события журнала для экрана «История». `kind` — строка из БД
/// (см. `EventRow`): online/offline пишет `ingest`, остальные — `log_event`.
/// Неизвестный вид события — возвращаем `kind` как есть (не должно случаться
/// в норме, но не роняем рендер на будущих/чужих значениях).
pub fn event_label(lang: Lang, kind: &str) -> String {
    match (lang, kind) {
        (Lang::Ru, "online") => "🟢 подключился",
        (Lang::En, "online") => "🟢 connected",
        (Lang::Ru, "offline") => "⚪ отключился",
        (Lang::En, "offline") => "⚪ disconnected",
        (Lang::Ru, "client_add") => "➕ создан",
        (Lang::En, "client_add") => "➕ created",
        (Lang::Ru, "client_remove") => "🗑 удалён",
        (Lang::En, "client_remove") => "🗑 removed",
        (Lang::Ru, "regen") | (Lang::Ru, "regen_all") => "♻️ перевыпуск",
        (Lang::En, "regen") | (Lang::En, "regen_all") => "♻️ regenerated",
        (Lang::Ru, "modify") => "✏️ изменён",
        (Lang::En, "modify") => "✏️ modified",
        (Lang::Ru, "rename") => "✏️ переименован",
        (Lang::En, "rename") => "✏️ renamed",
        (Lang::Ru, "expiry") => "⏳ срок изменён",
        (Lang::En, "expiry") => "⏳ expiry changed",
        (Lang::Ru, "user_assign") => "👤 передан пользователю",
        (Lang::En, "user_assign") => "👤 handed to a user",
        (Lang::Ru, "user_unassign") => "↩️ забран у пользователя",
        (Lang::En, "user_unassign") => "↩️ taken back from a user",
        (Lang::Ru, "text_set") => "📝 текст изменён",
        (Lang::En, "text_set") => "📝 text changed",
        (Lang::Ru, "text_clear") => "🧹 текст сброшен",
        (Lang::En, "text_clear") => "🧹 text reset",
        (Lang::Ru, "texts_import") => "📥 тексты импортированы",
        (Lang::En, "texts_import") => "📥 texts imported",
        (Lang::Ru, "text_broadcast") => "📣 рассылка текста",
        (Lang::En, "text_broadcast") => "📣 text broadcast",
        (Lang::Ru, "lang_mode") => "🌐 режим языков",
        (Lang::En, "lang_mode") => "🌐 language mode",
        _ => return kind.to_string(),
    }
    .to_string()
}
/// Расширенный экран статистики: периоды трафика (сегодня/7/30 дней/всё
/// время), тренд недели, среднее в день и топ клиентов. Все объёмы уже
/// отформатированы вызывающим кодом через `human_bytes`; `top_lines` —
/// готовый многострочный блок (или плашка «нет данных»).
#[allow(clippy::too_many_arguments)]
pub fn stats_screen(
    lang: Lang,
    total: usize,
    online: usize,
    today: &str,
    d7: &str,
    d30: &str,
    all_time: &str,
    avg_day: &str,
    trend: &str,
    top_lines: &str,
) -> String {
    match lang {
        Lang::Ru => format!(
            "📊 <b>Статистика сервера</b>\n👥 Клиентов: {total} · Онлайн: {online}\n\n📈 Трафик (↓+↑):\n• Сегодня: {today}\n• 7 дн: {d7} {trend}\n• 30 дн: {d30}\n• Всего: {all_time}\n• В среднем/день (7 дн): {avg_day}\n\n🏆 Топ за 7 дн:\n{top_lines}"
        ),
        Lang::En => format!(
            "📊 <b>Server stats</b>\n👥 Clients: {total} · Online: {online}\n\n📈 Traffic (↓+↑):\n• Today: {today}\n• 7 d: {d7} {trend}\n• 30 d: {d30}\n• All time: {all_time}\n• Avg/day (7 d): {avg_day}\n\n🏆 Top for 7 d:\n{top_lines}"
        ),
    }
}
pub fn clients_empty(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Пока нет клиентов.",
        Lang::En => "No clients yet.",
    }
    .to_string()
}
/// Клиенты на сервере есть, но текущий фильтр/групповой скоуп ничего не
/// пропустил — текст обязан отличаться от clients_empty, чтобы не врать
/// «клиентов нет» при непустом сервере (#20).
pub fn clients_empty_filtered(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Под текущий фильтр не попал ни один клиент.",
        Lang::En => "No clients match the current filter.",
    }
    .to_string()
}
pub fn clients_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "👥 <b>Клиенты</b>:",
        Lang::En => "👥 <b>Clients</b>:",
    }
    .to_string()
}

/// Заголовок списка клиентов с индикатором активного фильтра.
/// `All` (или когда показаны все) → без пометки (как `clients_title`).
/// Иначе → «👥 Клиенты — 🟢 онлайн (3 из 10)».
/// Заголовок списка клиентов. `scope_label` — имя группового скоупа
/// владельца («family», «Без группы»), `None` — все группы. Скоуп показывается
/// всегда, когда задан: липкий фильтр по группе иначе невидим, и список из
/// одного клиента выглядит как «все клиенты сервера». Статус-фильтр
/// показывается, только если он реально что-то отсёк.
pub fn clients_title_filtered(
    lang: Lang,
    filter: crate::vpn::model::ClientFilter,
    scope_label: Option<&str>,
    shown: usize,
    total: usize,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(scope) = scope_label {
        parts.push(format!("🗂 {}", html_escape(scope)));
    }
    if !matches!(filter, crate::vpn::model::ClientFilter::All) && shown != total {
        let mark = filter.mark();
        let label = match (lang, filter) {
            (Lang::Ru, crate::vpn::model::ClientFilter::Online) => "онлайн",
            (Lang::En, crate::vpn::model::ClientFilter::Online) => "online",
            (Lang::Ru, crate::vpn::model::ClientFilter::Offline) => "оффлайн",
            (Lang::En, crate::vpn::model::ClientFilter::Offline) => "offline",
            (Lang::Ru, crate::vpn::model::ClientFilter::Never) => "никогда",
            (Lang::En, crate::vpn::model::ClientFilter::Never) => "never",
            _ => "",
        };
        parts.push(format!("{mark} {label}"));
    }
    if parts.is_empty() {
        return clients_title(lang);
    }
    let parts = parts.join(" · ");
    match lang {
        Lang::Ru => format!("👥 <b>Клиенты</b> — {parts} ({shown} из {total})"),
        Lang::En => format!("👥 <b>Clients</b> — {parts} ({shown} of {total})"),
    }
}
pub fn not_found(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Клиент не найден.",
        Lang::En => "Client not found.",
    }
    .to_string()
}
pub fn backup_not_found(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Бэкап не найден.",
        Lang::En => "Backup not found.",
    }
    .to_string()
}
pub fn confirm_delete(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("Точно удалить <b>{n}</b>?"),
        Lang::En => format!("Delete <b>{n}</b>?"),
    }
}
pub fn deleted(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("🗑 Клиент {n} удалён."),
        Lang::En => format!("🗑 Client {n} removed."),
    }
}
pub fn done(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Готово.",
        Lang::En => "Done.",
    }
    .to_string()
}
pub fn btn_regen(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 Перевыпустить",
        Lang::En => "🔄 Reissue",
    }
    .to_string()
}
pub fn regen_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Перевыпускаю…",
        Lang::En => "⏳ Reissuing…",
    }
    .to_string()
}
pub fn btn_regen_all(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 Перевыпустить всех",
        Lang::En => "🔄 Reissue all",
    }
    .to_string()
}
pub fn confirm_regen_all(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 <b>Перевыпустить конфиги всех клиентов?</b>\nФайлы и QR будут перегенерированы, ключи и IP сохранятся — существующие подключения продолжат работать.\n\n🔀 <b>+ сброс маршрутов</b>: дополнительно заменит индивидуальные AllowedIPs клиентов глобальным режимом маршрутизации сервера (нужно после смены режима).",
        Lang::En => "🔄 <b>Reissue configs for all clients?</b>\nFiles and QR codes will be regenerated; keys and IPs are preserved — existing connections keep working.\n\n🔀 <b>+ reset routes</b>: additionally replaces per-client AllowedIPs with the server's global routing mode (needed after a mode change).",
    }.to_string()
}
pub fn btn_regen_all_go(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Перевыпустить",
        Lang::En => "✅ Reissue",
    }
    .to_string()
}
pub fn btn_regen_all_routes(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔀 + сброс маршрутов",
        Lang::En => "🔀 + reset routes",
    }
    .to_string()
}
pub fn regen_all_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Перевыпускаю всех…",
        Lang::En => "⏳ Reissuing all…",
    }
    .to_string()
}
pub fn regen_all_done(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Все конфиги перевыпущены.",
        Lang::En => "✅ All client configs reissued.",
    }
    .to_string()
}
pub fn regen_all_partial(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Завершено, но с ошибками у части клиентов — проверьте логи сервера.",
        Lang::En => "⚠️ Completed, but with errors for some clients — check the server logs.",
    }
    .to_string()
}
pub fn client_exists(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("⚠️ Клиент <b>{n}</b> уже существует. Пересоздать? Старый конфиг будет заменён (новые ключи, новый IP)."),
        Lang::En => format!("⚠️ Client <b>{n}</b> already exists. Recreate? The old config will be replaced (new keys, new IP)."),
    }
}

// --- настройки ---
pub fn settings_title(
    lang: Lang,
    psk_default: bool,
    name_slug: bool,
    deliver_conf: bool,
    deliver_qr: bool,
    deliver_link: bool,
) -> String {
    let onoff = |b: bool| match (lang, b) {
        (Lang::Ru, true) => "вкл",
        (Lang::Ru, false) => "выкл",
        (Lang::En, true) => "on",
        (Lang::En, false) => "off",
    };
    match lang {
        Lang::Ru => format!(
            "⚙️ <b>Настройки</b>\nЯзык: русский\nPSK по умолчанию: {}\nID-префикс имён: {}\n📄 Выдача конфига: {}\n🖼 Выдача QR: {}\n🔗 Выдача ссылки: {}",
            onoff(psk_default),
            onoff(name_slug),
            onoff(deliver_conf),
            onoff(deliver_qr),
            onoff(deliver_link)
        ),
        Lang::En => format!(
            "⚙️ <b>Settings</b>\nLanguage: English\nDefault PSK: {}\nName ID prefix: {}\n📄 Deliver config: {}\n🖼 Deliver QR: {}\n🔗 Deliver link: {}",
            onoff(psk_default),
            onoff(name_slug),
            onoff(deliver_conf),
            onoff(deliver_qr),
            onoff(deliver_link)
        ),
    }
}
pub fn btn_lang_ru(lang: Lang) -> String {
    let _ = lang;
    "🇷🇺 Русский".to_string()
}
pub fn btn_lang_en(lang: Lang) -> String {
    let _ = lang;
    "🇬🇧 English".to_string()
}
/// Кнопка переключателя языков: показывает текущий режим, нажатие — следующий.
pub fn btn_lang_mode(lang: Lang, mode: LangMode) -> String {
    match (lang, mode) {
        (Lang::Ru, LangMode::Both) => "🌐 Языки: оба",
        (Lang::Ru, LangMode::Ru) => "🌐 Языки: только ru",
        (Lang::Ru, LangMode::En) => "🌐 Языки: только en",
        (Lang::En, LangMode::Both) => "🌐 Languages: both",
        (Lang::En, LangMode::Ru) => "🌐 Languages: ru only",
        (Lang::En, LangMode::En) => "🌐 Languages: en only",
    }
    .to_string()
}
pub fn btn_psk_toggle(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "PSK: вкл ✅",
        (Lang::Ru, false) => "PSK: выкл ⬜",
        (Lang::En, true) => "PSK: on ✅",
        (Lang::En, false) => "PSK: off ⬜",
    }
    .to_string()
}
pub fn btn_slug_toggle(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "ID-префикс: вкл ✅",
        (Lang::Ru, false) => "ID-префикс: выкл ⬜",
        (Lang::En, true) => "ID prefix: on ✅",
        (Lang::En, false) => "ID prefix: off ⬜",
    }
    .to_string()
}

// --- backup / restore ---
pub fn btn_backup_new(lang: Lang) -> String {
    match lang {
        Lang::Ru => "➕ Создать бэкап",
        Lang::En => "➕ Create backup",
    }
    .to_string()
}
pub fn btn_backup_list(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📃 Список бэкапов",
        Lang::En => "📃 List backups",
    }
    .to_string()
}
pub fn backup_menu_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "💾 <b>Бэкап</b>",
        Lang::En => "💾 <b>Backup</b>",
    }
    .to_string()
}
pub fn backup_creating(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Создаю бэкап…",
        Lang::En => "⏳ Creating backup…",
    }
    .to_string()
}
pub fn backup_verifying(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Проверяю контрольную сумму…",
        Lang::En => "⏳ Verifying checksum…",
    }
    .to_string()
}
pub fn backup_done(lang: Lang, filename: &str) -> String {
    let f = html_escape(filename);
    match lang {
        Lang::Ru => format!("✅ Бэкап создан:\n<code>{f}</code>"),
        Lang::En => format!("✅ Backup created:\n<code>{f}</code>"),
    }
}
pub fn backups_empty(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Бэкапов пока нет.",
        Lang::En => "No backups yet.",
    }
    .to_string()
}
pub fn backups_list_title(lang: Lang, kept: usize, keep: u32, pinned: usize) -> String {
    match lang {
        Lang::Ru => format!("📃 <b>Бэкапы</b>: хранится {kept} из {keep}, закреплено {pinned}"),
        Lang::En => format!("📃 <b>Backups</b>: keeping {kept} of {keep}, pinned {pinned}"),
    }
}
pub fn btn_download(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📥 Скачать",
        Lang::En => "📥 Download",
    }
    .to_string()
}
pub fn btn_restore(lang: Lang) -> String {
    match lang {
        Lang::Ru => "♻️ Восстановить",
        Lang::En => "♻️ Restore",
    }
    .to_string()
}
/// Экран подтверждения восстановления: предупреждает о замене конфигурации,
/// напоминает про pre-restore снапшот инсталлера и (если у бэкапа есть БД)
/// про выбор — восстанавливать её или нет.
pub fn confirm_restore(lang: Lang, name: &str, has_db: bool) -> String {
    let n = html_escape(name);
    let db_note = if has_db {
        match lang {
            Lang::Ru => "\nМожно выбрать, восстанавливать ли также БД бота.",
            Lang::En => "\nYou can choose whether to also restore the bot DB.",
        }
    } else {
        ""
    };
    match lang {
        Lang::Ru => format!(
            "♻️ Восстановить из <code>{n}</code>? Текущая конфигурация AmneziaWG будет заменена. Инсталлер сохранит pre-restore снапшот перед восстановлением.{db_note}"
        ),
        Lang::En => format!(
            "♻️ Restore from <code>{n}</code>? The current AmneziaWG configuration will be replaced. The installer will save a pre-restore snapshot before restoring.{db_note}"
        ),
    }
}
pub fn btn_confirm(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Да",
        Lang::En => "✅ Yes",
    }
    .to_string()
}
pub fn restoring(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Восстанавливаю…",
        Lang::En => "⏳ Restoring…",
    }
    .to_string()
}
pub fn restore_done(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Восстановление завершено.",
        Lang::En => "✅ Restore complete.",
    }
    .to_string()
}
pub fn btn_backup_sched(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚙️ Авто-бэкап",
        Lang::En => "⚙️ Auto-backup",
    }
    .to_string()
}

// --- бэкапы по ключу (#35, #53): карточки, список, расписание ---
pub fn btn_backup_upload(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📤 Загрузить файл",
        Lang::En => "📤 Upload file",
    }
    .to_string()
}
pub fn btn_pin(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📌 Закрепить",
        Lang::En => "📌 Pin",
    }
    .to_string()
}
pub fn btn_unpin(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📌 Открепить",
        Lang::En => "📌 Unpin",
    }
    .to_string()
}
pub fn btn_comment(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Комментарий",
        Lang::En => "✏️ Comment",
    }
    .to_string()
}
pub fn btn_verify(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 Проверить целостность",
        Lang::En => "🔄 Verify integrity",
    }
    .to_string()
}
pub fn btn_delete_backup(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Удалить",
        Lang::En => "🗑 Delete",
    }
    .to_string()
}
pub fn btn_download_bundle(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📥 Скачать бандл",
        Lang::En => "📥 Download bundle",
    }
    .to_string()
}
pub fn btn_download_awg(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📥 Скачать архив AWG",
        Lang::En => "📥 Download AWG archive",
    }
    .to_string()
}
pub fn btn_skip_comment(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏭ Без комментария",
        Lang::En => "⏭ No comment",
    }
    .to_string()
}
pub fn btn_clear_comment(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🧹 Очистить",
        Lang::En => "🧹 Clear",
    }
    .to_string()
}
pub fn btn_restore_with_db(lang: Lang) -> String {
    match lang {
        Lang::Ru => "♻️ Восстановить AWG и БД бота",
        Lang::En => "♻️ Restore AWG and bot DB",
    }
    .to_string()
}
pub fn btn_restore_awg_only(lang: Lang) -> String {
    match lang {
        Lang::Ru => "♻️ Только AWG",
        Lang::En => "♻️ AWG only",
    }
    .to_string()
}
pub fn btn_to_backups(lang: Lang) -> String {
    match lang {
        Lang::Ru => "◀️ К списку",
        Lang::En => "◀️ To list",
    }
    .to_string()
}
pub fn ask_backup_comment(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Комментарий к бэкапу (до 200 символов)? Например: «Перед обновлением».",
        Lang::En => "✏️ Comment for this backup (up to 200 chars)? E.g. \"Before upgrade\".",
    }
    .to_string()
}
pub fn comment_too_long(lang: Lang, max: usize) -> String {
    match lang {
        Lang::Ru => format!("⚠️ Слишком длинно, максимум {max} символов."),
        Lang::En => format!("⚠️ Too long, {max} characters max."),
    }
}
pub fn installer_snapshots_label(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🧷 Снапшоты инсталлера",
        Lang::En => "🧷 Installer snapshots",
    }
    .to_string()
}
pub fn backup_deleted(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Бэкап удалён.",
        Lang::En => "🗑 Backup deleted.",
    }
    .to_string()
}
pub fn verify_result(lang: Lang, ok: bool) -> String {
    match (lang, ok) {
        (Lang::Ru, true) => "✅ Контрольная сумма совпадает.",
        (Lang::Ru, false) => "⚠️ Контрольная сумма НЕ совпадает — файл повреждён.",
        (Lang::En, true) => "✅ Checksum matches.",
        (Lang::En, false) => "⚠️ Checksum does NOT match — the file is corrupted.",
    }
    .to_string()
}
pub fn comment_saved(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Комментарий сохранён.",
        Lang::En => "✏️ Comment saved.",
    }
    .to_string()
}
/// Отказ удалить закреплённый бэкап: закрепление и есть защита от удаления,
/// так что подсказываем снять его, а не повторяем статус «закреплён».
pub fn unpin_first(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📌 Бэкап закреплён: сначала снимите закрепление.",
        Lang::En => "📌 This backup is pinned: unpin it first.",
    }
    .to_string()
}
pub fn pinned_toggled(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "📌 Закреплён: не участвует в ротации.",
        (Lang::Ru, false) => "📌 Откреплён.",
        (Lang::En, true) => "📌 Pinned: excluded from rotation.",
        (Lang::En, false) => "📌 Unpinned.",
    }
    .to_string()
}
/// «✅ Восстановлено: AmneziaWG{ и БД бота}.» — «и БД бота» добавляется,
/// только если восстанавливалась и она (`db`).
pub fn restore_done_detail(lang: Lang, awg: bool, db: bool) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if awg {
        parts.push("AmneziaWG");
    }
    if db {
        parts.push(match lang {
            Lang::Ru => "БД бота",
            Lang::En => "bot DB",
        });
    }
    let joined = match lang {
        Lang::Ru => parts.join(" и "),
        Lang::En => parts.join(" and "),
    };
    match lang {
        Lang::Ru => format!("✅ Восстановлено: {joined}."),
        Lang::En => format!("✅ Restored: {joined}."),
    }
}
/// Приписка к результату восстановления, когда AWG вернулся, а БД бота — нет.
/// Повторять восстановление целиком не нужно и вредно, поэтому говорим прямо,
/// что именно не получилось и в каком состоянии всё осталось.
pub fn restore_db_failed(lang: Lang) -> String {
    match lang {
        Lang::Ru => {
            "⚠️ AmneziaWG восстановлен, но БД бота восстановить не удалось — проверьте группы и настройки."
        }
        Lang::En => {
            "⚠️ AmneziaWG has been restored, but the bot DB could not be — check groups and settings."
        }
    }
    .to_string()
}
pub fn ask_backup_upload(lang: Lang) -> String {
    match lang {
        Lang::Ru => {
            "📤 Пришлите файл бэкапа <code>.tar.gz</code> (бандл awgram или архив инсталлера), до 20 МБ."
        }
        Lang::En => {
            "📤 Send a <code>.tar.gz</code> backup (awgram bundle or installer archive), up to 20 MB."
        }
    }
    .to_string()
}
/// Индикатор прогресса после того, как файл прошёл `upload_precheck` и
/// скачивается/проверяется — отличается от `backup_creating` (тот про
/// упаковку нового бэкапа, этот про приём чужого файла).
pub fn upload_processing(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Проверяю файл…",
        Lang::En => "⏳ Checking the file…",
    }
    .to_string()
}
pub fn upload_not_a_file(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Нужен файл .tar.gz. Пришлите документом или нажмите «Назад».",
        Lang::En => "⚠️ A .tar.gz file is required. Send it as a document or press \"Back\".",
    }
    .to_string()
}
pub fn upload_rejected(lang: Lang, reason: &str) -> String {
    match lang {
        Lang::Ru => format!("❌ Файл отклонён.\n{reason}"),
        Lang::En => format!("❌ File rejected.\n{reason}"),
    }
}
pub fn upload_accepted(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Бэкап загружен:\n<code>{n}</code>"),
        Lang::En => format!("✅ Backup uploaded:\n<code>{n}</code>"),
    }
}

/// `%d.%m %H:%M` в локальной таймзоне — короткий формат для строк списков
/// (в отличие от `fmt_ts`, который выводит ещё и год).
fn local_dt_short(epoch: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(epoch, 0)
        .single()
        .map(|d| d.format("%d.%m %H:%M").to_string())
        .unwrap_or_else(|| epoch.to_string())
}

/// Текст кнопки бандла в списке бэкапов: дата · размер · пин/БД ·
/// комментарий (усечённый). Держим в пределах лимита кнопки Telegram (64
/// символа), поэтому комментарий обрезается заранее.
pub fn backup_list_row(lang: Lang, r: &crate::store::BackupRow) -> String {
    let _ = lang;
    let dt = local_dt_short(r.created_at);
    let size = crate::vpn::model::human_bytes(r.size);
    let mut marks = String::new();
    if r.pinned {
        marks.push('📌');
    }
    if r.has_db {
        marks.push('💾');
    }
    let comment = r.comment.as_deref().map(|c| {
        let mut it = c.chars();
        let head: String = it.by_ref().take(24).collect();
        if it.next().is_some() {
            format!("{head}…")
        } else {
            head
        }
    });
    let mut out = format!("{dt} · {size}");
    if !marks.is_empty() {
        out.push_str(&format!(" · {marks}"));
    }
    if let Some(c) = comment.filter(|c| !c.is_empty()) {
        out.push_str(&format!(" · {c}"));
    }
    out
}

/// Текст кнопки снапшота инсталлера в списке бэкапов.
pub fn snapshot_row(lang: Lang, bf: &crate::vpn::BackupFile) -> String {
    let _ = lang;
    let dt = local_dt_short(bf.mtime);
    let size = crate::vpn::model::human_bytes(bf.size);
    format!("🧷 {dt} · {size}")
}

/// Карточка бандла бота (HTML). Версия awgram недоступна в `BackupRow` —
/// сознательно не показывается, чтобы не врать. `verify` — результат
/// последней проверки контрольной суммы (`None`, если ещё не проверялась).
pub fn backup_card(lang: Lang, r: &crate::store::BackupRow, verify: Option<bool>) -> String {
    use crate::store::BackupKind;
    let name = html_escape(&r.name);
    let created = fmt_ts(lang, r.created_at);
    let kind = match (lang, r.kind) {
        (Lang::Ru, BackupKind::Auto) => "авто",
        (Lang::Ru, BackupKind::Manual) => "ручной",
        (Lang::Ru, BackupKind::Upload) => "загружен",
        (Lang::En, BackupKind::Auto) => "auto",
        (Lang::En, BackupKind::Manual) => "manual",
        (Lang::En, BackupKind::Upload) => "uploaded",
    };
    let actor = r.actor.map(|a| format!(" (uid {a})")).unwrap_or_default();
    let size = crate::vpn::model::human_bytes(r.size);
    let comment = r
        .comment
        .as_deref()
        .filter(|c| !c.is_empty())
        .map(html_escape)
        .unwrap_or_else(|| "—".to_string());
    let clients = r
        .clients
        .map(|c| c.to_string())
        .unwrap_or_else(|| "—".to_string());
    let groups = r
        .groups
        .map(|g| g.to_string())
        .unwrap_or_else(|| "—".to_string());
    let has_db = match (lang, r.has_db) {
        (Lang::Ru, true) => "есть",
        (Lang::Ru, false) => "нет",
        (Lang::En, true) => "yes",
        (Lang::En, false) => "no",
    };
    let verify_line = match (lang, verify) {
        (Lang::Ru, Some(true)) => "✅ совпадает",
        (Lang::Ru, Some(false)) => "⚠️ не совпадает",
        (Lang::Ru, None) => "— не проверялась",
        (Lang::En, Some(true)) => "✅ matches",
        (Lang::En, Some(false)) => "⚠️ does not match",
        (Lang::En, None) => "— not verified",
    };
    match lang {
        Lang::Ru => format!(
            "<code>{name}</code>\nСоздан: {created}\nВид: {kind}{actor}\nРазмер: {size}\nКомментарий: {comment}\nСостав: {clients} клиентов, {groups} групп, БД бота: {has_db}\nЦелостность: {verify_line}"
        ),
        Lang::En => format!(
            "<code>{name}</code>\nCreated: {created}\nKind: {kind}{actor}\nSize: {size}\nComment: {comment}\nContents: {clients} clients, {groups} groups, bot DB: {has_db}\nIntegrity: {verify_line}"
        ),
    }
}

/// Карточка pre-restore снапшота инсталлера: у него нет комментария и пина.
pub fn installer_card_text(lang: Lang, bf: &crate::vpn::BackupFile) -> String {
    let name = html_escape(&bf.name);
    let dt = fmt_ts(lang, bf.mtime);
    let size = crate::vpn::model::human_bytes(bf.size);
    match lang {
        Lang::Ru => format!(
            "<code>{name}</code>\nСоздан: {dt}\nРазмер: {size}\nСнапшот инсталлера (pre-restore); без комментария и пина."
        ),
        Lang::En => format!(
            "<code>{name}</code>\nCreated: {dt}\nSize: {size}\nInstaller snapshot (pre-restore); no comment or pin."
        ),
    }
}

pub fn confirm_backup_delete(lang: Lang, name: &str, comment: Option<&str>) -> String {
    let n = html_escape(name);
    let extra = comment
        .filter(|c| !c.is_empty())
        .map(|c| {
            let c = html_escape(c);
            match lang {
                Lang::Ru => format!("\nКомментарий: {c}"),
                Lang::En => format!("\nComment: {c}"),
            }
        })
        .unwrap_or_default();
    match lang {
        Lang::Ru => format!("🗑 Удалить <code>{n}</code>?{extra}"),
        Lang::En => format!("🗑 Delete <code>{n}</code>?{extra}"),
    }
}

/// Заголовок экрана автобэкапа: период, ближайший запуск (или «Выключен»),
/// и при затяжном сбое — отдельная строка с числом попыток.
pub fn backup_sched_title(
    lang: Lang,
    s: &crate::store::BackupSchedule,
    next: Option<String>,
    failure: Option<(u32, String)>,
) -> String {
    let off = matches!(s.period, crate::store::Period::Off);
    let mut out = match lang {
        Lang::Ru => "⚙️ <b>Авто-бэкап</b>\n".to_string(),
        Lang::En => "⚙️ <b>Auto-backup</b>\n".to_string(),
    };
    match (lang, off, next) {
        (Lang::Ru, true, _) | (Lang::Ru, false, None) => out.push_str("Выключен"),
        (Lang::En, true, _) | (Lang::En, false, None) => out.push_str("Disabled"),
        (Lang::Ru, false, Some(n)) => out.push_str(&format!("Следующий запуск: {n}")),
        (Lang::En, false, Some(n)) => out.push_str(&format!("Next run: {n}")),
    }
    if let Some((attempts, since)) = failure {
        match lang {
            Lang::Ru => out.push_str(&format!("\n⚠️ Сбой с {since}, попытка №{attempts}")),
            Lang::En => out.push_str(&format!("\n⚠️ Failing since {since}, attempt #{attempts}")),
        }
    }
    out
}
pub fn btn_sched_period(lang: Lang, p: crate::store::Period) -> String {
    use crate::store::Period;
    let label = match (lang, p) {
        (Lang::Ru, Period::Off) => "Выкл",
        (Lang::Ru, Period::Daily) => "Ежедневно",
        (Lang::Ru, Period::Weekly) => "Еженедельно",
        (Lang::Ru, Period::Monthly) => "Ежемесячно",
        (Lang::En, Period::Off) => "Off",
        (Lang::En, Period::Daily) => "Daily",
        (Lang::En, Period::Weekly) => "Weekly",
        (Lang::En, Period::Monthly) => "Monthly",
    };
    match lang {
        Lang::Ru => format!("Период: {label}"),
        Lang::En => format!("Period: {label}"),
    }
}
pub fn btn_sched_time(lang: Lang, h: u8, m: u8) -> String {
    match lang {
        Lang::Ru => format!("Время: {h:02}:{m:02}"),
        Lang::En => format!("Time: {h:02}:{m:02}"),
    }
}
pub fn btn_sched_keep(lang: Lang, keep: u32) -> String {
    match lang {
        Lang::Ru => format!("Хранить: {keep}"),
        Lang::En => format!("Keep: {keep}"),
    }
}
pub fn btn_sched_notify(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "Отчёт об успехе: вкл ✅",
        (Lang::Ru, false) => "Отчёт об успехе: выкл ⬜",
        (Lang::En, true) => "Success report: on ✅",
        (Lang::En, false) => "Success report: off ⬜",
    }
    .to_string()
}
pub fn btn_sched_db(lang: Lang, on: bool) -> String {
    match (lang, on) {
        (Lang::Ru, true) => "БД бота в бэкапе: вкл ✅",
        (Lang::Ru, false) => "БД бота в бэкапе: выкл ⬜",
        (Lang::En, true) => "Bot DB in backup: on ✅",
        (Lang::En, false) => "Bot DB in backup: off ⬜",
    }
    .to_string()
}

/// Тексты ошибок формата бэкапа (`backup::format::FormatError`) —
/// используются `error_text` для `Error::BackupInvalid`, а также
/// напрямую при отказе загрузки (`bk:upload`).
pub fn format_error(lang: Lang, e: &crate::backup::format::FormatError) -> String {
    use crate::backup::format::FormatError;
    match (lang, e) {
        // Лимит зависит от того, где сработала проверка: перенос через
        // Telegram — 20 МБ, разбор локального архива — 512 МиБ. Поэтому
        // называем не потолок, а размер самого файла.
        (Lang::Ru, FormatError::TooLarge(n)) => {
            let h = crate::vpn::model::human_bytes(*n);
            format!("файл больше допустимого размера ({h})")
        }
        (Lang::En, FormatError::TooLarge(n)) => {
            let h = crate::vpn::model::human_bytes(*n);
            format!("file is larger than the allowed size ({h})")
        }
        (Lang::Ru, FormatError::BadEntry(_)) => {
            "в архиве недопустимые записи (ссылки, абсолютные пути или ..)".to_string()
        }
        (Lang::En, FormatError::BadEntry(_)) => {
            "the archive has disallowed entries (links, absolute paths or ..)".to_string()
        }
        (Lang::Ru, FormatError::NotInstallerArchive) => {
            "это не архив инсталлера: нет server/*.conf".to_string()
        }
        (Lang::En, FormatError::NotInstallerArchive) => {
            "not an installer archive: no server/*.conf".to_string()
        }
        (Lang::Ru, FormatError::NotBundle(_)) => "это не бандл awgram".to_string(),
        (Lang::En, FormatError::NotBundle(_)) => "not an awgram bundle".to_string(),
        (Lang::Ru, FormatError::DbInvalid(_)) => "снимок БД повреждён".to_string(),
        (Lang::En, FormatError::DbInvalid(_)) => "the DB snapshot is corrupted".to_string(),
        (Lang::Ru, FormatError::DbTooNew { found, current }) => {
            format!("БД в бэкапе новее текущей ({found} > {current}) — обновите awgram")
        }
        (Lang::En, FormatError::DbTooNew { found, current }) => {
            format!("the backup's DB is newer than current ({found} > {current}) — update awgram")
        }
        (Lang::Ru, FormatError::Io(_)) | (Lang::Ru, FormatError::Json(_)) => {
            "файл не читается как tar.gz".to_string()
        }
        (Lang::En, FormatError::Io(_)) | (Lang::En, FormatError::Json(_)) => {
            "the file can't be read as tar.gz".to_string()
        }
    }
}

// --- backup: уведомления планировщика ---
/// Локальное время (`chrono::Local`) в формате `дд.мм.гггг чч:мм`.
pub fn fmt_ts(_lang: Lang, epoch: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(epoch, 0)
        .single()
        .map(|d| d.format("%d.%m.%Y %H:%M").to_string())
        .unwrap_or_else(|| epoch.to_string())
}

#[allow(clippy::too_many_arguments)]
pub fn backup_auto_ok(
    lang: Lang,
    name: &str,
    size_h: &str,
    secs: u64,
    kept: usize,
    keep: u32,
    pinned: usize,
    free_h: Option<&str>,
) -> String {
    let n = html_escape(name);
    let free = match (lang, free_h) {
        (_, None) => String::new(),
        (Lang::Ru, Some(f)) => format!("\n💽 Свободно на диске: {f}"),
        (Lang::En, Some(f)) => format!("\n💽 Free disk space: {f}"),
    };
    match lang {
        Lang::Ru => format!(
            "✅ <b>Автобэкап создан</b>\n<code>{n}</code>\n📁 Размер: {size_h}\n⏱ Время: {secs} с{free}\n\nХранится {kept} из {keep}, закреплено {pinned}."
        ),
        Lang::En => format!(
            "✅ <b>Scheduled backup created</b>\n<code>{n}</code>\n📁 Size: {size_h}\n⏱ Took: {secs} s{free}\n\nKeeping {kept} of {keep}, pinned {pinned}."
        ),
    }
}

pub fn backup_auto_failed(
    lang: Lang,
    err_text: &str,
    attempt: u32,
    since_fmt: &str,
    free_h: Option<&str>,
) -> String {
    let free = match (lang, free_h) {
        (_, None) => String::new(),
        (Lang::Ru, Some(f)) => format!("\n💽 Свободно на диске: {f}"),
        (Lang::En, Some(f)) => format!("\n💽 Free disk space: {f}"),
    };
    match lang {
        Lang::Ru => format!(
            "⚠️ <b>Сбой автобэкапа</b>\n{err_text}\n\nПопытка №{attempt}, сбои с {since_fmt}.{free}\nПовторные попытки с нарастающим интервалом (до суток); напоминание не чаще раза в 6 часов, пока бэкап не пройдёт."
        ),
        Lang::En => format!(
            "⚠️ <b>Scheduled backup failed</b>\n{err_text}\n\nAttempt #{attempt}, failing since {since_fmt}.{free}\nRetrying with increasing intervals (up to a day); reminder at most every 6 hours until a backup succeeds."
        ),
    }
}

pub fn backup_recovered(lang: Lang, attempts: u32, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "✅ <b>Автобэкап снова работает</b> после {attempts} неудачных попыток.\n<code>{n}</code>"
        ),
        Lang::En => format!(
            "✅ <b>Scheduled backups are back</b> after {attempts} failed attempts.\n<code>{n}</code>"
        ),
    }
}

// --- check ---
pub fn check_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Проверяю сервер…",
        Lang::En => "⏳ Checking server…",
    }
    .to_string()
}
pub fn btn_diagnose(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔬 Диагностика",
        Lang::En => "🔬 Diagnostics",
    }
    .to_string()
}
pub fn diagnose_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Диагностирую…",
        Lang::En => "⏳ Running diagnostics…",
    }
    .to_string()
}
pub fn diagnose_result(lang: Lang, body: &str) -> String {
    let b = html_escape(body);
    match lang {
        Lang::Ru => format!("🔬 <b>Диагностика</b>\n<pre>{b}</pre>"),
        Lang::En => format!("🔬 <b>Diagnostics</b>\n<pre>{b}</pre>"),
    }
}

// --- статус клиента (по вычисленной ботом метке) ---
/// Подпись статуса по вычисленной боту метке (см. `model::status_mark_at`).
pub fn status_label_mark(lang: Lang, mark: &str) -> String {
    match (lang, mark) {
        (Lang::Ru, "🟢") => "Онлайн".into(),
        (Lang::Ru, "🟡") => "Не подключался".into(),
        (Lang::Ru, _) => "Оффлайн".into(),
        (Lang::En, "🟢") => "Online".into(),
        (Lang::En, "🟡") => "Never connected".into(),
        (Lang::En, _) => "Offline".into(),
    }
}

/// Текст отказа инсталлера (`Error::Refused`): что произошло и что делать.
fn refusal_text(lang: Lang, r: &crate::error::Refusal) -> String {
    use crate::error::Refusal as R;
    let (ru, en) = match r {
        R::NameTaken => (
            "⚠️ Имя занято: клиент или файлы с таким именем уже есть.",
            "⚠️ The name is taken: a client or files with this name already exist.",
        ),
        R::BothFolders => (
            "⚠️ Файлы клиента лежат в двух папках — оставьте одну копию и повторите.",
            "⚠️ The client's files are in both folders — keep a single copy and try again.",
        ),
        R::NoExpiry => (
            "⚠️ У клиента нет срока действия — продлевать нечего.",
            "⚠️ The client has no expiry — there is nothing to extend.",
        ),
        R::ExpiryUnreadable => (
            "⚠️ Срок клиента не читается — задайте его заново.",
            "⚠️ The client's expiry is unreadable — set it again.",
        ),
        R::CronMissing => (
            "⚠️ Срок записан, но задание cron не установлено — клиент не отключится сам. Повторите установку инсталлера.",
            "⚠️ The expiry is saved, but the cron job is not installed — the client will not be disabled automatically. Rerun the installer.",
        ),
        R::ConfigBusy => (
            "⏳ Конфигурация занята другой операцией. Повторите через минуту.",
            "⏳ The configuration is busy with another operation. Try again in a minute.",
        ),
        R::PortBusy => (
            "⚠️ Порт занят другой службой. Выберите другой.",
            "⚠️ The port is used by another service. Pick another one.",
        ),
        R::PortInvalid => (
            "⚠️ Недопустимый порт.",
            "⚠️ Invalid port.",
        ),
        R::RolledBack => (
            "⚠️ Изменение не удалось и откачено: сервер в прежнем состоянии.",
            "⚠️ The change failed and was rolled back: the server is in its previous state.",
        ),
        R::RollbackIncomplete => (
            "❗ Изменение не удалось, откат неполный — проверьте сервер вручную.",
            "❗ The change failed and the rollback is incomplete — check the server manually.",
        ),
        R::ExitNotOnInterface => (
            "⚠️ Этого адреса нет на интерфейсах сервера.",
            "⚠️ This address is not on any of the server's interfaces.",
        ),
        R::ExitEqualsEntry => (
            "⚠️ Адрес выхода совпадает с адресом входа — укажите другой.",
            "⚠️ The exit address equals the entry address — pick another one.",
        ),
        R::ExitWithIpv6 => (
            "⚠️ Адрес выхода не поддерживается вместе с IPv6-туннелем.",
            "⚠️ An exit address is not supported together with the IPv6 tunnel.",
        ),
        R::ExitInvalid => (
            "⚠️ Недопустимый адрес выхода.",
            "⚠️ Invalid exit address.",
        ),
        R::BlockRuNotDownloaded => (
            "⚠️ Список российских сетей не скачался. Проверьте доступ сервера в интернет.",
            "⚠️ The list of Russian networks was not downloaded. Check the server's internet access.",
        ),
        R::BlockRuOff => (
            "⚠️ Запрет российских адресов выключен.",
            "⚠️ Blocking Russian addresses is off.",
        ),
        R::BlockRuBusy => (
            "⏳ Запрет российских адресов сейчас меняется другой операцией. Повторите позже.",
            "⏳ Blocking Russian addresses is being changed by another operation. Try later.",
        ),
        R::BlockRuIncomplete => (
            "❗ Запрет российских адресов снят не до конца — проверьте сервер вручную.",
            "❗ Blocking Russian addresses was removed incompletely — check the server manually.",
        ),
    };
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
    .to_string()
}

// --- ошибки (локализованные, без утечки stderr) ---
pub fn error_text(lang: Lang, err: &Error) -> String {
    match (lang, err) {
        (Lang::Ru, Error::Timeout) => "⏳ Превышено время ожидания. Попробуйте позже.",
        (Lang::En, Error::Timeout) => "⏳ Operation timed out. Try later.",
        (Lang::Ru, Error::ScriptFailed { .. }) => "❌ Операция не удалась. Попробуйте ещё раз.",
        (Lang::En, Error::ScriptFailed { .. }) => "❌ Operation failed. Try again.",
        (Lang::Ru, Error::Parse(_)) => "❌ Не удалось разобрать ответ сервера.",
        (Lang::En, Error::Parse(_)) => "❌ Failed to parse server response.",
        (Lang::Ru, Error::ClientExists(_)) => {
            "⚠️ Клиент с таким именем уже существует — создание пропущено."
        }
        (Lang::En, Error::ClientExists(_)) => {
            "⚠️ A client with this name already exists — creation was skipped."
        }
        (Lang::Ru, Error::ClientNotFound(_)) => "⚠️ Клиент не найден.",
        (Lang::En, Error::ClientNotFound(_)) => "⚠️ Client not found.",
        (Lang::Ru, Error::RestoreRolledBack) => {
            "⚠️ Восстановление провалилось. Конфиг откачен к предыдущему состоянию."
        }
        (Lang::En, Error::RestoreRolledBack) => "⚠️ Restore failed. Configuration was rolled back.",
        (Lang::Ru, Error::RestoreRollbackIncomplete) => {
            "⚠️ Восстановление провалилось, и откат неполный: часть файлов не вернулась. Проверьте сервер — недостающие файлы лежат в снимке в backups/, причина в manage_amneziawg.log."
        }
        (Lang::En, Error::RestoreRollbackIncomplete) => {
            "⚠️ Restore failed and the rollback is incomplete: some files were not put back. Check the server — the missing files are in the snapshot under backups/, the reason is in manage_amneziawg.log."
        }
        (_, Error::BackupInvalid(e)) => return format!("⚠️ {}", format_error(lang, e)),
        (Lang::Ru, Error::BackupUnreadable(_)) => {
            "❌ Архив бэкапа недоступен для чтения. В hardened-режиме нужны права, которые выставляет awgram-setup, и инсталлер не ниже v6.3.13: обновите инсталлер и повторите sudo awgram-setup install --mode hardened. Подробности — в docs/operations.md."
        }
        (Lang::En, Error::BackupUnreadable(_)) => {
            "❌ The backup archive isn't readable. In hardened mode the bot needs the access granted by awgram-setup and installer v6.3.13 or newer: update the installer and rerun sudo awgram-setup install --mode hardened. Details are in docs/operations.en.md."
        }
        (_, Error::BackupNotFound) => return backup_not_found(lang),
        (lang, Error::Refused(r)) => return refusal_text(lang, r),
        (Lang::Ru, Error::BackupNoSpace { need, free }) => {
            return format!(
                "❌ Недостаточно места на диске: нужно {}, свободно {}. Удалите старые бэкапы или уменьшите «Хранить».",
                crate::vpn::model::human_bytes(*need),
                crate::vpn::model::human_bytes(*free)
            )
        }
        (Lang::En, Error::BackupNoSpace { need, free }) => {
            return format!(
                "❌ Not enough disk space: need {}, free {}. Delete old backups or lower \"Keep\".",
                crate::vpn::model::human_bytes(*need),
                crate::vpn::model::human_bytes(*free)
            )
        }
        (Lang::Ru, _) => "❌ Ошибка выполнения операции.",
        (Lang::En, _) => "❌ Operation error.",
    }
    .to_string()
}

// --- modify ---
pub fn btn_modify(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚙️ Изменить",
        Lang::En => "⚙️ Modify",
    }
    .to_string()
}
pub fn btn_history(lang: Lang) -> String {
    match lang {
        Lang::Ru => "📜 История",
        Lang::En => "📜 History",
    }
    .to_string()
}
/// Кнопка «Назад» экрана «История» — возвращает к карточке клиента (не к
/// главному меню, в отличие от `btn_back`), поэтому текст короче.
pub fn btn_history_back(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⬅️ Назад",
        Lang::En => "⬅️ Back",
    }
    .to_string()
}

// --- срок существующего клиента ---
pub fn btn_expiry_edit(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Срок",
        Lang::En => "⏳ Expiry",
    }
    .to_string()
}
/// Кнопка «продлить на N»; `days` — уже локализованная подпись («30д»).
pub fn btn_expiry_extend(lang: Lang, days: &str) -> String {
    match lang {
        Lang::Ru => format!("+{days}"),
        Lang::En => format!("+{days}"),
    }
}
pub fn btn_expiry_clear(lang: Lang) -> String {
    match lang {
        Lang::Ru => "♾ Без срока",
        Lang::En => "♾ No expiry",
    }
    .to_string()
}
/// Экран правки срока: имя, текущий срок (`current` — как на карточке) и
/// пояснение к двум рядам пресетов.
pub fn expiry_edit_screen(lang: Lang, name: &str, current: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "⏳ Срок клиента <b>{n}</b>: {current}\n\n«+» — продлить от текущего срока, без «+» — отсчитать от сегодня."
        ),
        Lang::En => format!(
            "⏳ Expiry of client <b>{n}</b>: {current}\n\n\"+\" extends the current expiry, without it the count starts today."
        ),
    }
}
pub fn expiry_updating(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Меняю срок клиента…",
        Lang::En => "⏳ Changing the client's expiry…",
    }
    .to_string()
}
/// Итог правки срока; `current` — новый срок в формате карточки.
pub fn expiry_updated(lang: Lang, name: &str, current: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Срок клиента <b>{n}</b>: {current}"),
        Lang::En => format!("✅ Expiry of client <b>{n}</b>: {current}"),
    }
}

// --- переименование клиента ---
pub fn btn_rename(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Переименовать",
        Lang::En => "✏️ Rename",
    }
    .to_string()
}
/// Запрос нового имени: текущее имя и та же подсказка, что при создании
/// (правила нормализации и слаг одинаковы).
pub fn ask_rename(lang: Lang, name: &str, slug_on: bool) -> String {
    let n = html_escape(name);
    let head = match lang {
        Lang::Ru => format!("✏️ Переименование клиента <b>{n}</b>."),
        Lang::En => format!("✏️ Renaming client <b>{n}</b>."),
    };
    format!("{head}\n\n{}", ask_client_name(lang, slug_on))
}
pub fn rename_unchanged(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Имя не изменилось.",
        Lang::En => "⚠️ The name is unchanged.",
    }
    .to_string()
}
pub fn renaming(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Переименовываю клиента…",
        Lang::En => "⏳ Renaming client…",
    }
    .to_string()
}
pub fn renamed(lang: Lang, old: &str, new: &str) -> String {
    let (o, n) = (html_escape(old), html_escape(new));
    match lang {
        Lang::Ru => format!("✅ Переименован: <b>{o}</b> → <b>{n}</b>"),
        Lang::En => format!("✅ Renamed: <b>{o}</b> → <b>{n}</b>"),
    }
}
/// Сервер переименовал клиента, а база бота — нет: история и трафик могли
/// остаться под старым именем.
pub fn rename_history_not_moved(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ История и трафик клиента могли не перенестись к новому имени — подробности в журнале бота.",
        Lang::En => "⚠️ The client's history and traffic may not have moved to the new name — see the bot log for details.",
    }
    .to_string()
}
/// Предупреждение о длинном имени: `name` — одно имя или список через запятую
/// (итог массовой генерации).
pub fn android_name_warning(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    let max = crate::vpn::validate::ANDROID_NAME_MAX;
    match lang {
        Lang::Ru => format!(
            "⚠️ Имя длиннее {max} символов: {n}. Приложение AmneziaWG на Android не импортирует такой файл."
        ),
        Lang::En => format!(
            "⚠️ Name longer than {max} characters: {n}. The AmneziaWG app on Android won't import such a file."
        ),
    }
}
pub fn modify_param_label(lang: Lang, p: crate::vpn::validate::ModifyParam) -> String {
    use crate::vpn::validate::ModifyParam;
    match (lang, p) {
        (Lang::Ru, ModifyParam::Keepalive) => "⏱ Keepalive",
        (Lang::En, ModifyParam::Keepalive) => "⏱ Keepalive",
        (Lang::Ru, ModifyParam::Dns) => "🌐 DNS",
        (Lang::En, ModifyParam::Dns) => "🌐 DNS",
        (Lang::Ru, ModifyParam::AllowedIps) => "🔗 AllowedIPs",
        (Lang::En, ModifyParam::AllowedIps) => "🔗 AllowedIPs",
        (Lang::Ru, ModifyParam::Endpoint) => "📡 Endpoint",
        (Lang::En, ModifyParam::Endpoint) => "📡 Endpoint",
    }
    .to_string()
}
pub fn ask_modify_param(lang: Lang, p: crate::vpn::validate::ModifyParam) -> String {
    use crate::vpn::validate::ModifyParam;
    let hint = match (lang, p) {
        (Lang::Ru, ModifyParam::Keepalive) => "Введите Keepalive в секундах (0–65535, 0 = выкл):",
        (Lang::En, ModifyParam::Keepalive) => "Enter Keepalive in seconds (0–65535, 0 = off):",
        (Lang::Ru, ModifyParam::Dns) => "Введите DNS (через запятую, до 4 адресов):",
        (Lang::En, ModifyParam::Dns) => "Enter DNS (comma-separated, up to 4):",
        (Lang::Ru, ModifyParam::AllowedIps) => "Введите AllowedIPs (CIDR через запятую):",
        (Lang::En, ModifyParam::AllowedIps) => "Enter AllowedIPs (comma-separated CIDR):",
        (Lang::Ru, ModifyParam::Endpoint) => "Введите Endpoint (host:port):",
        (Lang::En, ModifyParam::Endpoint) => "Enter Endpoint (host:port):",
    };
    hint.to_string()
}
pub fn modify_done(lang: Lang, p: crate::vpn::validate::ModifyParam, value: &str) -> String {
    let label = modify_param_label(lang, p);
    let v = html_escape(value);
    match lang {
        Lang::Ru => format!("✅ {label} изменён на <code>{v}</code>"),
        Lang::En => format!("✅ {label} changed to <code>{v}</code>"),
    }
}
pub fn modify_param_select_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚙️ Выберите параметр:",
        Lang::En => "⚙️ Choose parameter:",
    }
    .to_string()
}

// --- экран маршрутов (AllowedIPs) ---

/// Что даст текущий набор тумблеров: готовый список маршрутов или, в режиме
/// исключений, перечень сетей, которые пойдут мимо туннеля. Полный список
/// «всё, кроме» — два десятка CIDR, в заголовке он читался бы хуже сводки.
#[derive(Debug, Clone, Copy)]
pub enum RoutePending<'a> {
    Routes(&'a str),
    AllExcept(&'a str),
}

/// Заголовок экрана выбора AllowedIPs. `current` — значение, уже прописанное
/// в конфиге клиента (при редактировании), `pending` — что даст текущий набор
/// тумблеров. Пустой набор объясняем прямо в заголовке, чтобы «Применить» не
/// выглядела сломанной; в режиме исключений подсказка своя — тумблеры там
/// значат обратное.
pub fn routes_title(
    lang: Lang,
    name: &str,
    current: Option<&str>,
    pending: Option<RoutePending<'_>>,
    mode: RouteMode,
) -> String {
    let n = html_escape(name);
    let mut out = match (lang, mode) {
        (Lang::Ru, RouteMode::Include) => {
            format!("🔗 <b>AllowedIPs</b> · {n}\nКуда клиент направляет трафик.")
        }
        (Lang::En, RouteMode::Include) => {
            format!("🔗 <b>AllowedIPs</b> · {n}\nWhere the client routes traffic.")
        }
        (Lang::Ru, RouteMode::Exclude) => format!(
            "🔗 <b>AllowedIPs</b> · {n}\nВесь трафик в VPN, отмеченные сети — исключаются (остаются доступны напрямую)."
        ),
        (Lang::En, RouteMode::Exclude) => format!(
            "🔗 <b>AllowedIPs</b> · {n}\nAll traffic via VPN; the marked networks are excluded (stay reachable directly)."
        ),
    };
    if let Some(cur) = current {
        let c = html_escape(&truncate_routes(cur));
        out.push_str(&match lang {
            Lang::Ru => format!("\n\nСейчас: <code>{c}</code>"),
            Lang::En => format!("\n\nNow: <code>{c}</code>"),
        });
    }
    match pending {
        Some(RoutePending::Routes(v)) => {
            let v = html_escape(v);
            out.push_str(&match lang {
                Lang::Ru => format!("\nБудет: <code>{v}</code>"),
                Lang::En => format!("\nWill be: <code>{v}</code>"),
            });
        }
        Some(RoutePending::AllExcept(v)) => {
            let v = html_escape(v);
            out.push_str(&match lang {
                Lang::Ru => format!("\nБудет: всё, кроме <code>{v}</code>"),
                Lang::En => format!("\nWill be: all except <code>{v}</code>"),
            });
        }
        None => out.push_str(match (lang, mode) {
            (Lang::Ru, RouteMode::Include) => {
                "\n\nНичего не выбрано — отметьте сети или оставьте режим сервера."
            }
            (Lang::En, RouteMode::Include) => {
                "\n\nNothing selected — pick networks or keep the server mode."
            }
            (Lang::Ru, RouteMode::Exclude) => {
                "\n\nНичего не выбрано — отметьте сети, которые нужно исключить."
            }
            (Lang::En, RouteMode::Exclude) => {
                "\n\nNothing selected — pick the networks to exclude."
            }
        }),
    }
    out
}

/// Режим сервера «Amnezia List» — это сотня CIDR в одной строке. Показываем
/// её началом: заголовок экрана обязан оставаться в пределах лимита
/// Telegram-сообщения, а точное значение всё равно не редактируется вручную.
fn truncate_routes(v: &str) -> String {
    const LIMIT: usize = 200;
    if v.chars().count() <= LIMIT {
        return v.to_string();
    }
    let head: String = v.chars().take(LIMIT).collect();
    format!("{head}…")
}

/// Переключатель режима экрана; подпись называет ТЕКУЩИЙ режим.
pub fn btn_route_mode(lang: Lang, mode: RouteMode) -> String {
    match (lang, mode) {
        (Lang::Ru, RouteMode::Include) => "🔁 Режим: направлять в VPN",
        (Lang::En, RouteMode::Include) => "🔁 Mode: route via VPN",
        (Lang::Ru, RouteMode::Exclude) => "🔁 Режим: исключать из VPN",
        (Lang::En, RouteMode::Exclude) => "🔁 Mode: exclude from VPN",
    }
    .to_string()
}
pub fn btn_route_all(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🌐 Весь трафик",
        Lang::En => "🌐 All traffic",
    }
    .to_string()
}
pub fn btn_route_local(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🏠 Все локальные",
        Lang::En => "🏠 All local",
    }
    .to_string()
}
pub fn btn_route_vpn(lang: Lang, subnet: &str) -> String {
    match lang {
        Lang::Ru => format!("🔒 Сеть VPN {subnet}"),
        Lang::En => format!("🔒 VPN net {subnet}"),
    }
}
pub fn btn_route_custom(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Свой",
        Lang::En => "✏️ Custom",
    }
    .to_string()
}
/// Пропуск шага при создании: клиент получает глобальный режим маршрутизации
/// сервера — ровно то, что делал бот до появления экрана.
pub fn btn_route_skip(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏭ Как на сервере",
        Lang::En => "⏭ Server default",
    }
    .to_string()
}
pub fn btn_route_apply(lang: Lang) -> String {
    match lang {
        Lang::Ru => "▶️ Применить",
        Lang::En => "▶️ Apply",
    }
    .to_string()
}

/// Инсталлер на этом сервере не принимает AllowedIPs при создании, а ставить
/// их пачке по одному через `modify` — это вызов скрипта на каждого клиента.
/// Поэтому клиенты созданы с маршрутами сервера, и об этом надо сказать.
pub fn routes_not_supported(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Маршруты не применены: инсталлер на сервере не принимает AllowedIPs при создании. Обновите его или задайте маршруты через «Изменить».",
        Lang::En => "⚠️ Routes not applied: the installer on this server does not accept AllowedIPs at creation. Update it, or set the routes via “Modify”.",
    }
    .to_string()
}

/// Клиент создан, но индивидуальные маршруты применить не удалось: `add` их не
/// принимает, они ставятся отдельным `modify` — и именно он упал. Клиент рабочий,
/// но с маршрутами сервера, поэтому это предупреждение, а не ошибка.
pub fn routes_apply_failed(lang: Lang) -> String {
    match lang {
        Lang::Ru => {
            "⚠️ Клиент создан, но AllowedIPs остались серверными — задайте их через «Изменить»."
        }
        Lang::En => {
            "⚠️ Client created, but AllowedIPs stayed at server defaults — set them via “Modify”."
        }
    }
    .to_string()
}

/// Маршруты, которые реально записаны в `.conf` нового клиента. Значение
/// приходит из ответа `add` (инсталлер v5.32.0+) — на dual-stack сервере оно
/// шире переданного: скрипт дописывает IPv6-часть, и пользователю стоит это
/// увидеть. На пути `add` + `modify` показывается отправленное значение.
pub fn routes_applied_line(lang: Lang, value: &str) -> String {
    let v = html_escape(value);
    match lang {
        Lang::Ru => format!("🛣 Маршруты: <code>{v}</code>"),
        Lang::En => format!("🛣 Routes: <code>{v}</code>"),
    }
}

// --- restart / repair ---
pub fn btn_restart(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔁 Перезапуск",
        Lang::En => "🔁 Restart",
    }
    .to_string()
}
pub fn btn_repair(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🛠 Починка модуля",
        Lang::En => "🛠 Repair module",
    }
    .to_string()
}
pub fn confirm_restart(lang: Lang) -> String {
    match lang {
        Lang::Ru => {
            "🔁 <b>Перезапустить сервис?</b>\nВсе VPN-подключения будут разорваны на 1–2 секунды."
        }
        Lang::En => "🔁 <b>Restart service?</b>\nAll VPN connections will drop for 1–2 seconds.",
    }
    .to_string()
}
pub fn btn_restart_go(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Перезапустить",
        Lang::En => "✅ Restart",
    }
    .to_string()
}
pub fn restart_done(lang: Lang, active: bool) -> String {
    match (lang, active) {
        (Lang::Ru, true) => "✅ Сервис перезапущен и активен.",
        (Lang::Ru, false) => "⚠️ Сервис перезапущен, но НЕ активен — проверьте логи.",
        (Lang::En, true) => "✅ Service restarted and active.",
        (Lang::En, false) => "⚠️ Service restarted but NOT active — check logs.",
    }
    .to_string()
}
pub fn repair_result(lang: Lang, rc: i32) -> String {
    match (lang, rc) {
        (Lang::Ru, 0) => "✅ Модуль и сервис OK.".to_string(),
        (Lang::En, 0) => "✅ Module and service OK.".to_string(),
        (Lang::Ru, 1) => "❌ Модуль не поднялся. См. логи сервера.".to_string(),
        (Lang::En, 1) => "❌ Module failed to load. See server logs.".to_string(),
        (Lang::Ru, 2) => "⚠️ Модуль OK, но сервис не запустился.".to_string(),
        (Lang::En, 2) => "⚠️ Module OK, but service didn't start.".to_string(),
        (Lang::Ru, _) => "❌ Неизвестный результат repair.".to_string(),
        (Lang::En, _) => "❌ Unknown repair result.".to_string(),
    }
}

// --- check card (структурированный отчёт) ---
fn bool_mark(ok: bool) -> &'static str {
    if ok {
        "✅"
    } else {
        "❌"
    }
}
fn warn_mark(present: bool) -> &'static str {
    if present {
        "✅"
    } else {
        "⚠️"
    }
}
/// Строка поколения AmneziaWG из `check --json` (инсталлер v5.36.0+):
/// `protocol` — «2.0»/«3.1», `null` с `protocol_error` — маркер не прочитан.
/// На инсталлере без поля строки нет: поколение неизвестно, а не сломано.
fn generation_line(lang: Lang, r: &crate::vpn::wire::CheckReport) -> Option<String> {
    match (r.protocol.as_deref(), r.protocol_error.as_deref()) {
        (Some(p), _) => Some(match lang {
            Lang::Ru => format!("🔐 Поколение AmneziaWG: {}", html_escape(p)),
            Lang::En => format!("🔐 AmneziaWG generation: {}", html_escape(p)),
        }),
        (None, Some(_)) => Some(match lang {
            Lang::Ru => "⚠️ Поколение AmneziaWG: маркер не прочитан".to_string(),
            Lang::En => "⚠️ AmneziaWG generation: marker not readable".to_string(),
        }),
        (None, None) => None,
    }
}

/// Строка про запрет выхода на российские адреса (block-ru). `None` — нечего
/// показывать (выключен и остатков нет). Общая для проверки и экрана «Сеть».
pub fn block_ru_line(lang: Lang, s: &crate::vpn::wire::BlockRuState) -> Option<String> {
    let ru = lang == Lang::Ru;
    if s.enabled {
        return Some(match s.in_force {
            Some(true) => {
                let n = s.networks.map(|n| n.to_string());
                match (ru, n) {
                    (true, Some(n)) => format!("🇷🇺 Запрет РФ: действует, {n} сетей"),
                    (true, None) => "🇷🇺 Запрет РФ: действует".to_string(),
                    (false, Some(n)) => format!("🇷🇺 Russia block: active, {n} networks"),
                    (false, None) => "🇷🇺 Russia block: active".to_string(),
                }
            }
            Some(false) => if ru {
                "⚠️ Запрет РФ включён, но не работает"
            } else {
                "⚠️ Russia block is enabled but not working"
            }
            .to_string(),
            None => if ru {
                "⚠️ Запрет РФ: не удалось проверить"
            } else {
                "⚠️ Russia block: could not verify"
            }
            .to_string(),
        });
    }
    match s.leftover {
        Some(false) => None,
        Some(true) => Some(
            if ru {
                "⚠️ Остатки выключенного запрета РФ"
            } else {
                "⚠️ Leftovers of the disabled Russia block"
            }
            .to_string(),
        ),
        // Апстрим: v6.8.0 отдаёт `leftover:null` только вместе с непустым
        // `unverified`; v6.7.0 шлёт bool, а у более старых `leftover` нет
        // вовсе — это «остатков нет», а не «не удалось проверить».
        None if s.unverified.is_some() => Some(
            if ru {
                "⚠️ Запрет РФ: не удалось проверить остатки"
            } else {
                "⚠️ Russia block: could not check for leftovers"
            }
            .to_string(),
        ),
        None => None,
    }
}

/// Строки входа/выхода: показываем только непустые значения.
fn endpoint_exit_lines(lang: Lang, r: &crate::vpn::wire::CheckReport) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(e) = r.endpoint.as_deref().filter(|e| !e.is_empty()) {
        out.push(match lang {
            Lang::Ru => format!("🌍 Вход: {}", html_escape(e)),
            Lang::En => format!("🌍 Entry: {}", html_escape(e)),
        });
    }
    if let Some(e) = r.exit_ip.as_deref().filter(|e| !e.is_empty()) {
        out.push(match lang {
            Lang::Ru => format!("🚪 Выход: {}", html_escape(e)),
            Lang::En => format!("🚪 Exit: {}", html_escape(e)),
        });
    }
    out
}

pub fn check_card(lang: Lang, r: &crate::vpn::wire::CheckReport) -> String {
    let header = if r.ok { "✅" } else { "❌" };
    let mut lines = Vec::new();
    match lang {
        Lang::Ru => {
            lines.push(format!("{header} <b>Проверка сервера</b>"));
            lines.push(format!(
                "{} Сервис: {}",
                bool_mark(r.service.active),
                if r.service.active {
                    "активен"
                } else {
                    "НЕ активен"
                }
            ));
            let iface = if r.interface.present {
                let mtu = r
                    .interface
                    .mtu
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "n/a".to_string());
                let addrs = r.interface.addresses.join(", ");
                format!(
                    "{} Интерфейс {}: MTU {}, {}",
                    bool_mark(true),
                    html_escape(&r.interface.name),
                    mtu,
                    html_escape(&addrs)
                )
            } else {
                "❌ Интерфейс отсутствует".to_string()
            };
            lines.push(iface);
            lines.push(format!(
                "{} Порт {}/{}: {}",
                bool_mark(r.port.listening),
                r.port.number,
                r.port.proto,
                if r.port.listening {
                    "прослушивается"
                } else {
                    "НЕ прослушивается"
                }
            ));
            lines.push(format!(
                "{} Модуль amneziawg: {}",
                warn_mark(r.module.loaded),
                if r.module.loaded {
                    "загружен"
                } else {
                    "не загружен (норма для userspace)"
                }
            ));
            lines.extend(generation_line(lang, r));
            lines.push(format!("👥 Клиентов: {}", r.clients.total));
            if !r.clients.in_both_folders.is_empty() {
                lines.push(format!(
                    "⚠️ Файлы клиентов в двух папках: {} — перевыпуск, правка и бэкап откажут, пока не останется одна копия",
                    html_escape(&r.clients.in_both_folders.join(", "))
                ));
            }
            let fw = if !r.firewall.ufw_active {
                "⚠️ UFW: не активен".to_string()
            } else if !r.firewall.port_allowed {
                "⚠️ UFW: активен, порт НЕ разрешён".to_string()
            } else {
                "✅ UFW: активен, порт разрешён".to_string()
            };
            lines.push(fw);
        }
        Lang::En => {
            lines.push(format!("{header} <b>Server check</b>"));
            lines.push(format!(
                "{} Service: {}",
                bool_mark(r.service.active),
                if r.service.active {
                    "active"
                } else {
                    "NOT active"
                }
            ));
            let iface = if r.interface.present {
                let mtu = r
                    .interface
                    .mtu
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "n/a".to_string());
                let addrs = r.interface.addresses.join(", ");
                format!(
                    "{} Interface {}: MTU {}, {}",
                    bool_mark(true),
                    html_escape(&r.interface.name),
                    mtu,
                    html_escape(&addrs)
                )
            } else {
                "❌ Interface missing".to_string()
            };
            lines.push(iface);
            lines.push(format!(
                "{} Port {}/{}: {}",
                bool_mark(r.port.listening),
                r.port.number,
                r.port.proto,
                if r.port.listening {
                    "listening"
                } else {
                    "NOT listening"
                }
            ));
            lines.push(format!(
                "{} amneziawg module: {}",
                warn_mark(r.module.loaded),
                if r.module.loaded {
                    "loaded"
                } else {
                    "not loaded (ok for userspace)"
                }
            ));
            lines.extend(generation_line(lang, r));
            lines.push(format!("👥 Clients: {}", r.clients.total));
            if !r.clients.in_both_folders.is_empty() {
                lines.push(format!(
                    "⚠️ Client files in both folders: {} — regen, edits and backup will fail until only one copy is left",
                    html_escape(&r.clients.in_both_folders.join(", "))
                ));
            }
            let fw = if !r.firewall.ufw_active {
                "⚠️ UFW: inactive".to_string()
            } else if !r.firewall.port_allowed {
                "⚠️ UFW: active, port NOT allowed".to_string()
            } else {
                "✅ UFW: active, port allowed".to_string()
            };
            lines.push(fw);
        }
    }
    lines.extend(endpoint_exit_lines(lang, r));
    lines.extend(r.block_ru.as_ref().and_then(|b| block_ru_line(lang, b)));
    lines.join("\n")
}

pub fn btn_diag_none(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Без оператора",
        Lang::En => "No carrier",
    }
    .to_string()
}
pub fn diagnose_pick_carrier(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔬 <b>Диагностика</b>\nВыберите профиль оператора связи:",
        Lang::En => "🔬 <b>Diagnostics</b>\nPick a carrier profile:",
    }
    .to_string()
}

// --- группы (#20) ---
pub fn btn_groups(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗂 Группы",
        Lang::En => "🗂 Groups",
    }
    .to_string()
}
pub fn groups_title(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("🗂 <b>Группы</b> ({count}):"),
        Lang::En => format!("🗂 <b>Groups</b> ({count}):"),
    }
}
pub fn groups_empty(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Групп пока нет.",
        Lang::En => "No groups yet.",
    }
    .to_string()
}
pub fn btn_group_create(lang: Lang) -> String {
    match lang {
        Lang::Ru => "➕ Создать группу",
        Lang::En => "➕ New group",
    }
    .to_string()
}
pub fn ask_group_name(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Введите имя группы:",
        Lang::En => "Enter group name:",
    }
    .to_string()
}
pub fn bad_group_name(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Некорректное имя группы (1–32 символа). Введите ещё раз:",
        Lang::En => "⚠️ Invalid group name (1–32 chars). Try again:",
    }
    .to_string()
}
pub fn group_delete_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Удаляю клиентов группы…",
        Lang::En => "🗑 Removing group clients…",
    }
    .to_string()
}
pub fn group_name_taken(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("⚠️ Группа <b>{n}</b> уже существует. Введите другое имя:"),
        Lang::En => format!("⚠️ Group <b>{n}</b> already exists. Enter a different name:"),
    }
}
pub fn group_created(lang: Lang, name: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Группа <b>{name}</b> создана."),
        Lang::En => format!("✅ Group <b>{name}</b> created."),
    }
}
pub fn group_renamed(lang: Lang, name: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Группа переименована в <b>{name}</b>."),
        Lang::En => format!("✅ Group renamed to <b>{name}</b>."),
    }
}
/// HTML-карточка группы: имя жирным, число клиентов, лимит (число или
/// «безлимит»/«unlimited» при `None`) и число админов.
pub fn group_card(
    lang: Lang,
    name: &str,
    clients: i64,
    quota: Option<i64>,
    admins: usize,
) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => {
            let limit = match quota {
                Some(q) => q.to_string(),
                None => "безлимит".to_string(),
            };
            format!(
                "🗂 <b>{name}</b>\n👥 Клиенты: {clients}\n🔢 Лимит: {limit}\n👮 Админы: {admins}"
            )
        }
        Lang::En => {
            let limit = match quota {
                Some(q) => q.to_string(),
                None => "unlimited".to_string(),
            };
            format!(
                "🗂 <b>{name}</b>\n👥 Clients: {clients}\n🔢 Quota: {limit}\n👮 Admins: {admins}"
            )
        }
    }
}
pub fn btn_group_clients(lang: Lang) -> String {
    match lang {
        Lang::Ru => "👥 Клиенты группы",
        Lang::En => "👥 Group clients",
    }
    .to_string()
}
pub fn btn_group_rename(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✏️ Переименовать",
        Lang::En => "✏️ Rename",
    }
    .to_string()
}
pub fn btn_group_quota(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔢 Лимит",
        Lang::En => "🔢 Quota",
    }
    .to_string()
}
pub fn ask_group_quota(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Введите лимит клиентов в группе (0 — безлимит):",
        Lang::En => "Enter the client limit for the group (0 — unlimited):",
    }
    .to_string()
}
pub fn bad_group_quota(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Некорректное значение. Введите целое число ≥ 0:",
        Lang::En => "⚠️ Invalid value. Enter an integer ≥ 0:",
    }
    .to_string()
}
pub fn group_quota_set(lang: Lang, quota: Option<i64>) -> String {
    match (lang, quota) {
        (Lang::Ru, Some(q)) => format!("✅ Лимит группы: {q}."),
        (Lang::Ru, None) => "✅ Лимит группы снят (безлимит).".to_string(),
        (Lang::En, Some(q)) => format!("✅ Group limit: {q}."),
        (Lang::En, None) => "✅ Group limit removed (unlimited).".to_string(),
    }
}
pub fn btn_group_admins(lang: Lang) -> String {
    match lang {
        Lang::Ru => "👮 Админы",
        Lang::En => "👮 Admins",
    }
    .to_string()
}
pub fn group_admins_title(lang: Lang, group: &str) -> String {
    let group = html_escape(group);
    match lang {
        Lang::Ru => format!("👮 <b>Админы группы {group}</b>:"),
        Lang::En => format!("👮 <b>Admins of group {group}</b>:"),
    }
}
pub fn group_admins_empty(lang: Lang) -> String {
    match lang {
        Lang::Ru => "В группе пока нет админов.",
        Lang::En => "No admins in this group yet.",
    }
    .to_string()
}
pub fn btn_group_invite(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔗 Пригласить админа",
        Lang::En => "🔗 Invite admin",
    }
    .to_string()
}
/// Текст с одноразовой ссылкой-приглашением и сроком её действия в часах.
pub fn invite_link_text(lang: Lang, url: &str, hours: i64) -> String {
    match lang {
        Lang::Ru => format!(
            "🔗 Одноразовая ссылка-приглашение (действует {hours} ч):\n<code>{url}</code>\nПерешлите её будущему админу группы."
        ),
        Lang::En => format!(
            "🔗 One-time invite link (valid for {hours} h):\n<code>{url}</code>\nForward it to the future group admin."
        ),
    }
}
pub fn btn_invite_revoke(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚫 Отозвать ссылку",
        Lang::En => "🚫 Revoke link",
    }
    .to_string()
}
pub fn invite_revoked(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚫 Ссылка отозвана.",
        Lang::En => "🚫 Link revoked.",
    }
    .to_string()
}
pub fn btn_admin_by_id(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🆔 Ввести user ID",
        Lang::En => "🆔 Enter user ID",
    }
    .to_string()
}
pub fn ask_admin_id(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Введите user ID нового админа:",
        Lang::En => "Enter the new admin's user ID:",
    }
    .to_string()
}
pub fn bad_admin_id(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Некорректный ID. Введите число:",
        Lang::En => "⚠️ Invalid ID. Enter a number:",
    }
    .to_string()
}
pub fn admin_added(lang: Lang, uid: i64, group: &str) -> String {
    let group = html_escape(group);
    match lang {
        Lang::Ru => format!("✅ Пользователь {uid} добавлен админом группы <b>{group}</b>."),
        Lang::En => format!("✅ User {uid} added as admin of group <b>{group}</b>."),
    }
}
pub fn admin_already(lang: Lang, uid: i64) -> String {
    match lang {
        Lang::Ru => format!("⚠️ Пользователь {uid} уже админ этой группы."),
        Lang::En => format!("⚠️ User {uid} is already an admin of this group."),
    }
}
pub fn admin_removed(lang: Lang, uid: i64) -> String {
    match lang {
        Lang::Ru => format!("🗑 Админ {uid} удалён из группы."),
        Lang::En => format!("🗑 Admin {uid} removed from the group."),
    }
}
/// Приветствие для нового группового админа, присоединившегося по ссылке.
pub fn joined_group(lang: Lang, group: &str) -> String {
    let group = html_escape(group);
    match lang {
        Lang::Ru => format!("🎉 Добро пожаловать! Вы стали админом группы <b>{group}</b>."),
        Lang::En => format!("🎉 Welcome! You are now an admin of group <b>{group}</b>."),
    }
}
pub fn invite_invalid(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Ссылка недействительна или истекла.",
        Lang::En => "⚠️ Link is invalid or expired.",
    }
    .to_string()
}
/// Уведомление владельцу о том, что новый пользователь присоединился как
/// админ группы по ссылке-приглашению.
pub fn owner_notified_join(lang: Lang, uid: i64, group: &str) -> String {
    let group = html_escape(group);
    match lang {
        Lang::Ru => format!("ℹ️ Пользователь {uid} присоединился как админ группы <b>{group}</b>."),
        Lang::En => format!("ℹ️ User {uid} joined as admin of group <b>{group}</b>."),
    }
}
pub fn btn_group_delete(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Удалить группу",
        Lang::En => "🗑 Delete group",
    }
    .to_string()
}
/// Экран выбора: что сделать с клиентами группы перед её удалением.
pub fn group_delete_choice(lang: Lang, name: &str, clients: i64) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "🗑 Удалить группу <b>{name}</b>?\nВ ней {clients} клиент(ов). Выберите, что сделать с клиентами:"
        ),
        Lang::En => format!(
            "🗑 Delete group <b>{name}</b>?\nIt has {clients} client(s). Choose what to do with them:"
        ),
    }
}
pub fn btn_delete_detach(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔓 Отвязать клиентов",
        Lang::En => "🔓 Detach clients",
    }
    .to_string()
}
pub fn btn_delete_with_clients(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Удалить с клиентами",
        Lang::En => "🗑 Delete with clients",
    }
    .to_string()
}
/// Второе (усиленное) подтверждение перед необратимым удалением группы
/// вместе со всеми её клиентами.
pub fn confirm_delete_group_clients(lang: Lang, name: &str, clients: i64) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "⚠️ Точно удалить группу <b>{name}</b> вместе со всеми {clients} клиентами? Это необратимо."
        ),
        Lang::En => format!(
            "⚠️ Really delete group <b>{name}</b> along with all {clients} clients? This cannot be undone."
        ),
    }
}
pub fn group_deleted(lang: Lang, name: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Группа <b>{name}</b> удалена."),
        Lang::En => format!("✅ Group <b>{name}</b> deleted."),
    }
}
pub fn btn_group_regen(lang: Lang) -> String {
    match lang {
        Lang::Ru => "♻️ Перевыпустить всех",
        Lang::En => "♻️ Reissue all",
    }
    .to_string()
}
pub fn confirm_group_regen(lang: Lang, name: &str, clients: i64) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "♻️ <b>Перевыпустить конфиги всех клиентов группы {name}?</b>\nВсего клиентов: {clients}. Файлы и QR будут перегенерированы, ключи и IP сохранятся."
        ),
        Lang::En => format!(
            "♻️ <b>Reissue configs for all clients in group {name}?</b>\nTotal clients: {clients}. Files and QR codes will be regenerated; keys and IPs are preserved."
        ),
    }
}
pub fn group_regen_done(lang: Lang, ok: usize, failed: usize) -> String {
    match lang {
        Lang::Ru if failed == 0 => {
            format!("✅ Перевыпущено клиентов: {ok}.\nКонфиги — в карточках клиентов.")
        }
        Lang::Ru => format!(
            "⚠️ Перевыпущено: {ok}, ошибок: {failed}. Проверьте логи сервера.\nКонфиги — в карточках клиентов."
        ),
        Lang::En if failed == 0 => {
            format!("✅ Reissued {ok} clients.\nConfigs are in the client cards.")
        }
        Lang::En => format!(
            "⚠️ Reissued: {ok}, failed: {failed}. Check the server logs.\nConfigs are in the client cards."
        ),
    }
}
pub fn select_group_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Выберите группу:",
        Lang::En => "Choose a group:",
    }
    .to_string()
}
pub fn btn_switch_group(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔀 Сменить группу",
        Lang::En => "🔀 Switch group",
    }
    .to_string()
}
/// Заголовок главного меню для группового админа (аналог `menu_title` с
/// указанием текущей группы).
pub fn ga_menu_title(lang: Lang, group: &str, service: Option<&str>) -> String {
    let group = html_escape(group);
    format!("{} · 🗂 {group}", menu_title(lang, service))
}
pub fn quota_reached(lang: Lang, quota: i64) -> String {
    match lang {
        Lang::Ru => format!("⚠️ Достигнут лимит группы ({quota})."),
        Lang::En => format!("⚠️ Group limit reached ({quota})."),
    }
}
pub fn btn_client_move(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗂 Группа",
        Lang::En => "🗂 Group",
    }
    .to_string()
}
pub fn move_client_title(lang: Lang, name: &str) -> String {
    let name = html_escape(name);
    match lang {
        Lang::Ru => format!("🗂 Перенести <b>{name}</b> в группу:"),
        Lang::En => format!("🗂 Move <b>{name}</b> to group:"),
    }
}
pub fn no_group_label(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Без группы",
        Lang::En => "No group",
    }
    .to_string()
}
/// Заголовок экрана выбора группового фильтра списка клиентов (владелец).
pub fn scope_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Показывать клиентов:",
        Lang::En => "Show clients:",
    }
    .to_string()
}
/// Кнопка «🗂» в ряду фильтров списка клиентов — открывает `scope_title`
/// (только владельцу, см. `menu::clients_list`). Несёт имя текущего скоупа,
/// чтобы липкий фильтр по группе был виден прямо в списке.
pub fn btn_scope(lang: Lang, scope_label: Option<&str>) -> String {
    let _ = lang;
    match scope_label {
        Some(name) => format!("🗂 {name}"),
        None => "🗂".to_string(),
    }
}
pub fn btn_scope_all(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Все группы",
        Lang::En => "All groups",
    }
    .to_string()
}
pub fn client_moved(lang: Lang, name: &str, group: Option<&str>) -> String {
    let name = html_escape(name);
    match (lang, group) {
        (Lang::Ru, Some(g)) => {
            format!(
                "✅ Клиент <b>{name}</b> перенесён в группу <b>{}</b>.",
                html_escape(g)
            )
        }
        (Lang::Ru, None) => format!("✅ Клиент <b>{name}</b> откреплён от группы."),
        (Lang::En, Some(g)) => {
            format!(
                "✅ Client <b>{name}</b> moved to group <b>{}</b>.",
                html_escape(g)
            )
        }
        (Lang::En, None) => format!("✅ Client <b>{name}</b> detached from its group."),
    }
}
/// Рекомендация включить ID-префикс имён — показывается после первого
/// добавления группового админа, т.к. клиентов теперь создают несколько
/// человек и возможны совпадения имён между группами.
pub fn slug_recommend(lang: Lang) -> String {
    match lang {
        Lang::Ru => "💡 Теперь клиентов создают несколько людей. Рекомендуем включить префиксы имён (Настройки → Префиксы), чтобы избежать совпадений имён между группами.".to_string(),
        Lang::En => "💡 Multiple people can now create clients. We recommend enabling name prefixes (Settings → Prefixes) to avoid name collisions between groups.".to_string(),
    }
}
pub fn btn_slug_enable(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Включить префиксы",
        Lang::En => "✅ Enable prefixes",
    }
    .to_string()
}
/// Строка «Группа: X» для карточки клиента (`client_card`). Начинается с
/// перевода строки: карточка кончается строкой трафика без `\n`, строка
/// группы конкатенируется к ней напрямую.
pub fn group_label_line(lang: Lang, group: &str) -> String {
    let group = html_escape(group);
    match lang {
        Lang::Ru => format!("\n🗂 Группа: {group}"),
        Lang::En => format!("\n🗂 Group: {group}"),
    }
}

// --- раздел «🌐 Сеть» ---
pub fn btn_network(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🌐 Сеть",
        Lang::En => "🌐 Network",
    }
    .to_string()
}
pub fn btn_net_back(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⬅️ К разделу «Сеть»",
        Lang::En => "⬅️ Back to Network",
    }
    .to_string()
}
pub fn btn_net_yes(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Да",
        Lang::En => "✅ Yes",
    }
    .to_string()
}
pub fn btn_net_block_ru_on(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🇷🇺 Включить запрет РФ",
        Lang::En => "🇷🇺 Enable Russia block",
    }
    .to_string()
}
pub fn btn_net_block_ru_off(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🇷🇺 Выключить запрет РФ",
        Lang::En => "🇷🇺 Disable Russia block",
    }
    .to_string()
}
pub fn btn_net_block_ru_update(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔄 Обновить список сетей РФ",
        Lang::En => "🔄 Update the Russian networks list",
    }
    .to_string()
}
pub fn btn_net_port(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔌 Сменить порт",
        Lang::En => "🔌 Change port",
    }
    .to_string()
}
pub fn btn_net_exit(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚪 Адрес выхода",
        Lang::En => "🚪 Exit address",
    }
    .to_string()
}
pub fn btn_net_exit_off(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚪 Выключить адрес выхода",
        Lang::En => "🚪 Disable exit address",
    }
    .to_string()
}

/// Заголовок экрана «Сеть».
pub fn net_title(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🌐 <b>Сеть</b>",
        Lang::En => "🌐 <b>Network</b>",
    }
    .to_string()
}
pub fn net_loading(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Читаю настройки сети…",
        Lang::En => "⏳ Reading network settings…",
    }
    .to_string()
}
pub fn net_port_line(lang: Lang, port: u32) -> String {
    match lang {
        Lang::Ru => format!("🔌 Порт: {port}/udp"),
        Lang::En => format!("🔌 Port: {port}/udp"),
    }
}
pub fn net_exit_on_line(lang: Lang, ip: &str) -> String {
    let ip = html_escape(ip);
    match lang {
        Lang::Ru => format!("🚪 Адрес выхода: {ip}"),
        Lang::En => format!("🚪 Exit address: {ip}"),
    }
}
pub fn net_exit_off_line(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚪 Адрес выхода: по умолчанию (основной адрес сервера)",
        Lang::En => "🚪 Exit address: default (the server's main address)",
    }
    .to_string()
}
/// Инсталлер до v6.5.0 не сообщает адрес выхода в `check --json`.
pub fn net_exit_unknown_line(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚪 Адрес выхода: неизвестен (инсталлер старше v6.5.0)",
        Lang::En => "🚪 Exit address: unknown (installer older than v6.5.0)",
    }
    .to_string()
}
/// block-ru выключен и остатков нет (`block_ru_line` вернул `None`).
pub fn net_block_ru_off_line(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🇷🇺 Запрет РФ: выключен",
        Lang::En => "🇷🇺 Russia block: off",
    }
    .to_string()
}
pub fn net_block_ru_unreadable_line(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Запрет РФ: состояние не прочиталось",
        Lang::En => "⚠️ Russia block: state could not be read",
    }
    .to_string()
}

pub fn ask_port(lang: Lang, current: u32) -> String {
    match lang {
        Lang::Ru => format!(
            "🔌 Текущий порт: <b>{current}</b>/udp.\nВведите новый номер порта: от 1 до 65535, без ведущего нуля. Против блокировок по DPI часто советуют 443."
        ),
        Lang::En => format!(
            "🔌 Current port: <b>{current}</b>/udp.\nEnter the new port number: 1 to 65535, no leading zero. Against DPI blocking 443 is often recommended."
        ),
    }
}
pub fn bad_port(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Нужно число от 1 до 65535 без ведущего нуля.",
        Lang::En => "⚠️ A number from 1 to 65535 without a leading zero is required.",
    }
    .to_string()
}
pub fn same_port(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Сервер уже работает на этом порту — введите другой.",
        Lang::En => "⚠️ The server already uses this port — enter another one.",
    }
    .to_string()
}
pub fn ask_exit_ip(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🚪 Введите IPv4-адрес выхода (без маски). Он должен быть на интерфейсе сервера — например, дополнительный адрес от провайдера.",
        Lang::En => "🚪 Enter the IPv4 exit address (no mask). It must be on a server interface — for example, an additional address from the provider.",
    }
    .to_string()
}
pub fn bad_exit_ip(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⚠️ Нужен IPv4-адрес без маски, например 198.51.100.2.",
        Lang::En => "⚠️ An IPv4 address without a mask is required, e.g. 198.51.100.2.",
    }
    .to_string()
}

/// Подтверждение block-ru: что закроется (или откроется) для клиентов.
pub fn confirm_block_ru(lang: Lang, op: crate::vpn::BlockRuOp) -> String {
    use crate::vpn::BlockRuOp;
    match (lang, op) {
        (Lang::Ru, BlockRuOp::On) => "🇷🇺 <b>Включить запрет РФ?</b>\nКлиенты VPN не смогут открывать сайты и сервисы на российских IPv4-адресах: банки, госуслуги, маркетплейсы, российские хостинги.\nЕсли на сервере нет ipset, бот поставит пакеты — это может занять до 15 минут.",
        (Lang::En, BlockRuOp::On) => "🇷🇺 <b>Enable the Russia block?</b>\nVPN clients will not reach sites and services on Russian IPv4 addresses: banks, government services, marketplaces, Russian hosting.\nIf the server has no ipset, packages will be installed — this may take up to 15 minutes.",
        (Lang::Ru, BlockRuOp::Off) => "🇷🇺 <b>Выключить запрет РФ?</b>\nКлиентам VPN снова откроются российские адреса.",
        (Lang::En, BlockRuOp::Off) => "🇷🇺 <b>Disable the Russia block?</b>\nRussian addresses become reachable for VPN clients again.",
        (Lang::Ru, BlockRuOp::Update) => "🔄 <b>Обновить список сетей РФ?</b>",
        (Lang::En, BlockRuOp::Update) => "🔄 <b>Update the Russian networks list?</b>",
    }
    .to_string()
}
/// Подтверждение смены порта: перевыпуск всех и файрвол провайдера.
pub fn confirm_port(lang: Lang, old: u32, new: u32) -> String {
    match lang {
        Lang::Ru => format!(
            "🔌 <b>Сменить порт {old} → {new}/udp?</b>\n⚠️ Все клиенты будут перевыпущены — каждому нужно заново импортировать конфиг.\nЕсли у провайдера сервера свой файрвол, откройте там новый UDP-порт {new}."
        ),
        Lang::En => format!(
            "🔌 <b>Change the port {old} → {new}/udp?</b>\n⚠️ Every client will be regenerated — each one has to import the config again.\nIf the server provider has its own firewall, open the new UDP port {new} there."
        ),
    }
}
/// Подтверждение адреса выхода; `None` — выключить.
pub fn confirm_exit_ip(lang: Lang, ip: Option<&str>) -> String {
    let restart = match lang {
        Lang::Ru => "Сервис перезапустится, клиенты отключатся на несколько секунд.",
        Lang::En => "The service will restart, clients will drop for a few seconds.",
    };
    match (lang, ip) {
        (Lang::Ru, Some(ip)) => format!(
            "🚪 <b>Задать адрес выхода {}?</b>\n{restart}",
            html_escape(ip)
        ),
        (Lang::En, Some(ip)) => format!(
            "🚪 <b>Set the exit address {}?</b>\n{restart}",
            html_escape(ip)
        ),
        (Lang::Ru, None) => format!(
            "🚪 <b>Выключить адрес выхода?</b>\nКлиенты будут выходить через основной адрес сервера. {restart}"
        ),
        (Lang::En, None) => format!(
            "🚪 <b>Disable the exit address?</b>\nClients will go out through the server's main address. {restart}"
        ),
    }
}

/// Длинная операция ушла в фон; итог придёт правкой этого же сообщения.
pub fn long_op_running(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Выполняется, пришлю итог сюда. Это может занять до 20 минут.",
        Lang::En => "⏳ Running, the result will appear here. This may take up to 20 minutes.",
    }
    .to_string()
}
pub fn long_op_busy(lang: Lang) -> String {
    match lang {
        Lang::Ru => "⏳ Уже выполняется другая операция с сетью — дождитесь её итога.",
        Lang::En => "⏳ Another network operation is already running — wait for its result.",
    }
    .to_string()
}

/// Итог `block-ru on|off|update`: состояние как в проверке, «изменено/без
/// изменений» и после включения — где задать свои сети.
pub fn block_ru_result(
    lang: Lang,
    op: crate::vpn::BlockRuOp,
    out: &crate::vpn::wire::BlockRuOut,
    extra_path: &str,
) -> String {
    let mut lines =
        vec![block_ru_line(lang, &out.state).unwrap_or_else(|| net_block_ru_off_line(lang))];
    match (lang, out.changed) {
        (Lang::Ru, Some(true)) => lines.push("✅ Изменено.".to_string()),
        (Lang::En, Some(true)) => lines.push("✅ Changed.".to_string()),
        (Lang::Ru, Some(false)) => lines.push("Без изменений.".to_string()),
        (Lang::En, Some(false)) => lines.push("No changes.".to_string()),
        (_, None) => {}
    }
    if op == crate::vpn::BlockRuOp::On {
        let p = html_escape(extra_path);
        lines.push(match lang {
            Lang::Ru => format!("\n💡 Свои сети для запрета можно добавить в <code>{p}</code>."),
            Lang::En => format!("\n💡 Your own networks to block go into <code>{p}</code>."),
        });
    }
    lines.join("\n")
}
/// Итог `port`. Частичный успех (`changed` и `failed > 0`) — сколько
/// перевыпущено и сколько нет; кнопку «Перевыпустить всех» даёт клавиатура.
pub fn port_result(lang: Lang, out: &crate::vpn::wire::PortOut) -> String {
    let (old, new) = (out.old, out.new);
    if !out.changed {
        return match lang {
            Lang::Ru => format!("🔌 Порт уже {new}/udp — ничего не менялось."),
            Lang::En => format!("🔌 The port is already {new}/udp — nothing changed."),
        };
    }
    let firewall = match lang {
        Lang::Ru => format!("Если у провайдера сервера свой файрвол, откройте там UDP-порт {new}."),
        Lang::En => {
            format!("If the server provider has its own firewall, open UDP port {new} there.")
        }
    };
    let done = out.regenerated.unwrap_or(0);
    match (lang, out.failed.unwrap_or(0)) {
        (Lang::Ru, 0) => format!(
            "✅ Порт сменён: {old} → {new}/udp. Перевыпущено клиентов: {done} — каждому нужно заново импортировать конфиг.\n{firewall}"
        ),
        (Lang::En, 0) => format!(
            "✅ Port changed: {old} → {new}/udp. Clients regenerated: {done} — each one has to import the config again.\n{firewall}"
        ),
        (Lang::Ru, failed) => format!(
            "⚠️ Порт сменён: {old} → {new}/udp, но перевыпущены не все: перевыпущено {done}, не удалось {failed}. Клиенты со старым конфигом не подключатся — перевыпустите всех.\n{firewall}"
        ),
        (Lang::En, failed) => format!(
            "⚠️ Port changed: {old} → {new}/udp, but not every client was regenerated: regenerated {done}, failed {failed}. Clients with the old config will not connect — regenerate all.\n{firewall}"
        ),
    }
}
/// Итог `exit-ip`: пустая строка — адрес выхода выключен.
pub fn exit_ip_result(lang: Lang, out: &crate::vpn::wire::ExitIpOut) -> String {
    let main = match (lang, out.exit_ip.is_empty()) {
        (Lang::Ru, true) => {
            "✅ Адрес выхода выключен: клиенты выходят через основной адрес сервера.".to_string()
        }
        (Lang::En, true) => {
            "✅ Exit address disabled: clients go out through the server's main address."
                .to_string()
        }
        (Lang::Ru, false) => format!("✅ Адрес выхода: {}", html_escape(&out.exit_ip)),
        (Lang::En, false) => format!("✅ Exit address: {}", html_escape(&out.exit_ip)),
    };
    match (lang, out.changed) {
        (_, true) => main,
        (Lang::Ru, false) => format!("{main} (без изменений)"),
        (Lang::En, false) => format!("{main} (no changes)"),
    }
}

// --- экран пользователя «Мои конфиги» ---
/// Локальная дата `дд.мм.гггг` (без времени) — срок доступа, дата создания.
pub fn fmt_date(epoch: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(epoch, 0)
        .single()
        .map(|d| d.format("%d.%m.%Y").to_string())
        .unwrap_or_else(|| epoch.to_string())
}
pub fn btn_my_configs(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🔑 Мои конфиги",
        Lang::En => "🔑 My configs",
    }
    .to_string()
}
pub fn btn_help(lang: Lang) -> String {
    pick(lang, "ℹ️ Помощь", "ℹ️ Help")
}
/// Абзац объявления; `text` — уже готовый (экранированный) HTML.
pub fn motd_block(text: &str) -> String {
    format!("📢 {text}")
}
/// Заголовок экрана с объявлением отдельным абзацем под ним.
pub fn with_motd(title: String, motd: Option<&str>) -> String {
    match motd {
        Some(m) => format!("{title}\n\n{}", motd_block(m)),
        None => title,
    }
}
/// Экран помощи: свой текст владельца, затем строка поддержки. Оба уже
/// готовый HTML; незаданный блок пропускается.
pub fn help_screen(lang: Lang, help: Option<&str>, support: Option<&str>) -> String {
    let support = support.map(|s| pick(lang, &format!("Поддержка: {s}"), &format!("Support: {s}")));
    [help.map(str::to_string), support]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n\n")
}
pub fn btn_my_issue(lang: Lang) -> String {
    match lang {
        Lang::Ru => "➕ Выпустить конфиг",
        Lang::En => "➕ Issue a config",
    }
    .to_string()
}
pub fn btn_language(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🌐 Язык",
        Lang::En => "🌐 Language",
    }
    .to_string()
}
pub fn btn_my_delete(lang: Lang) -> String {
    match lang {
        Lang::Ru => "🗑 Удалить",
        Lang::En => "🗑 Delete",
    }
    .to_string()
}
pub fn btn_my_yes(lang: Lang) -> String {
    match lang {
        Lang::Ru => "✅ Да",
        Lang::En => "✅ Yes",
    }
    .to_string()
}
pub fn my_configs_title(lang: Lang, used: i64, limit: i64) -> String {
    match lang {
        Lang::Ru => format!("🔑 <b>Мои конфиги</b> — {used} из {limit}"),
        Lang::En => format!("🔑 <b>My configs</b> — {used} of {limit}"),
    }
}
/// Строка срока доступа: `None` — бессрочно.
pub fn my_access_line(lang: Lang, expires_at: Option<i64>) -> String {
    match (lang, expires_at) {
        (Lang::Ru, Some(t)) => format!("Доступ до {}", fmt_date(t)),
        (Lang::En, Some(t)) => format!("Access until {}", fmt_date(t)),
        (Lang::Ru, None) => "Доступ бессрочный".to_string(),
        (Lang::En, None) => "Access without an end date".to_string(),
    }
}
/// Дописывает приписку о продлении отдельным абзацем (`renew` уже готовый HTML).
fn with_renew(text: String, renew: Option<&str>) -> String {
    match renew {
        Some(r) => format!("{text}\n\n{r}"),
        None => text,
    }
}
/// Слово вместо даты для пользователя без срока доступа.
pub fn no_end_date(lang: Lang) -> String {
    match lang {
        Lang::Ru => "бессрочно",
        Lang::En => "no end date",
    }
    .to_string()
}
/// `support` — готовый (уже экранированный) контакт поддержки; `None` —
/// прежняя формулировка про администратора.
pub fn my_limit_reached(lang: Lang, support: Option<&str>) -> String {
    match (lang, support) {
        (Lang::Ru, None) => {
            "Лимит исчерпан — удалите ненужный конфиг или обратитесь к администратору.".to_string()
        }
        (Lang::Ru, Some(s)) => {
            format!("Лимит исчерпан — удалите ненужный конфиг или напишите: {s}.")
        }
        (Lang::En, None) => {
            "Limit reached — delete a config you no longer need or contact the administrator."
                .to_string()
        }
        (Lang::En, Some(s)) => {
            format!("Limit reached — delete a config you no longer need or contact: {s}.")
        }
    }
}
pub fn my_expired(lang: Lang, support: Option<&str>, renew: Option<&str>) -> String {
    let text = match (lang, support) {
        (Lang::Ru, None) => "⛔ Срок доступа истёк, обратитесь к администратору.".to_string(),
        (Lang::Ru, Some(s)) => format!("⛔ Срок доступа истёк, напишите: {s}."),
        (Lang::En, None) => "⛔ Your access has expired, contact the administrator.".to_string(),
        (Lang::En, Some(s)) => format!("⛔ Your access has expired, contact: {s}."),
    };
    with_renew(text, renew)
}
pub fn my_ask_label(lang: Lang, max: usize) -> String {
    match lang {
        Lang::Ru => format!(
            "Введите метку нового конфига — например «phone» или «laptop».\n\
             Латинские буквы, цифры, «-» и «_», до {max} символов."
        ),
        Lang::En => format!(
            "Enter a label for the new config — for example \"phone\" or \"laptop\".\n\
             Latin letters, digits, \"-\" and \"_\", up to {max} characters."
        ),
    }
}
pub fn my_bad_label(lang: Lang, max: usize) -> String {
    match lang {
        Lang::Ru => format!(
            "Такая метка не подходит. Введите другую — например «phone» или «laptop» \
             (латиница, цифры, «-» и «_», до {max} символов)."
        ),
        Lang::En => format!(
            "This label won't do. Enter another one — for example \"phone\" or \"laptop\" \
             (Latin letters, digits, \"-\" and \"_\", up to {max} characters)."
        ),
    }
}
pub fn my_label_taken(lang: Lang) -> String {
    match lang {
        Lang::Ru => "Такая метка уже занята — введите другую.",
        Lang::En => "This label is already taken — enter another one.",
    }
    .to_string()
}
pub fn my_issued(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Конфиг <b>{n}</b> выпущен."),
        Lang::En => format!("✅ Config <b>{n}</b> issued."),
    }
}
pub fn my_regenerated(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("✅ Конфиг <b>{n}</b> перевыпущен — импортируйте новый файл."),
        Lang::En => format!("✅ Config <b>{n}</b> reissued — import the new file."),
    }
}
pub fn my_deleted(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("🗑 Конфиг <b>{n}</b> удалён."),
        Lang::En => format!("🗑 Config <b>{n}</b> deleted."),
    }
}
/// Карточка своего конфига. Строки даты создания и последнего подключения —
/// только если они известны.
pub fn my_card(lang: Lang, name: &str, created: Option<i64>, last: Option<&str>) -> String {
    let mut lines = vec![format!("📱 <b>{}</b>", html_escape(name))];
    if let Some(t) = created {
        lines.push(match lang {
            Lang::Ru => format!("Создан: {}", fmt_date(t)),
            Lang::En => format!("Created: {}", fmt_date(t)),
        });
    }
    if let Some(l) = last {
        lines.push(match lang {
            Lang::Ru => format!("Последнее подключение: {l}"),
            Lang::En => format!("Last connection: {l}"),
        });
    }
    lines.join("\n")
}
pub fn my_confirm_regen(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!(
            "Перевыпустить <b>{n}</b>?\nСтарый файл перестанет работать — \
             после перевыпуска импортируйте новый."
        ),
        Lang::En => format!(
            "Reissue <b>{n}</b>?\nThe old file will stop working — \
             import the new one afterwards."
        ),
    }
}
pub fn my_confirm_delete(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("Удалить <b>{n}</b>? Подключиться с ним больше не получится."),
        Lang::En => format!("Delete <b>{n}</b>? It will no longer connect."),
    }
}

// --- раздел «Пользователи» у владельца ---
fn pick(lang: Lang, ru: &str, en: &str) -> String {
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
    .to_string()
}
/// Как человека показывают в списках: имя, а без него — `ID {id}`.
pub fn user_label(u: &crate::store::UserRow) -> String {
    if u.name.trim().is_empty() {
        format!("ID {}", u.user_id)
    } else {
        u.name.clone()
    }
}
pub fn btn_users(lang: Lang) -> String {
    pick(lang, "👥 Пользователи", "👥 Users")
}
pub fn users_title(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("👥 <b>Пользователи</b> ({count}):"),
        Lang::En => format!("👥 <b>Users</b> ({count}):"),
    }
}
pub fn users_empty(lang: Lang) -> String {
    pick(
        lang,
        "👥 <b>Пользователи</b>\nПока никого нет. Добавьте человека или отправьте ссылку-приглашение.",
        "👥 <b>Users</b>\nNobody yet. Add someone or send an invite link.",
    )
}
pub fn btn_user_add(lang: Lang) -> String {
    pick(lang, "➕ Добавить", "➕ Add")
}
pub fn btn_user_invite(lang: Lang) -> String {
    pick(lang, "🔗 Ссылка-приглашение", "🔗 Invite link")
}
pub fn btn_user_invites_revoke(lang: Lang) -> String {
    pick(lang, "Отозвать все ссылки", "Revoke all links")
}
pub fn btn_users_resume(lang: Lang) -> String {
    pick(lang, "▶️ Возобновить сроки", "▶️ Resume deadlines")
}
pub fn user_not_found(lang: Lang) -> String {
    pick(lang, "Пользователь не найден.", "User not found.")
}
/// Карточка пользователя; `limit_default` — лимит не личный.
pub fn user_card(lang: Lang, u: &crate::store::UserRow, used: i64, limit: i64, now: i64) -> String {
    let who = if u.name.trim().is_empty() {
        format!("ID {}", u.user_id)
    } else {
        let at = u
            .username
            .as_deref()
            .map(|n| format!(" (@{})", html_escape(n)))
            .unwrap_or_default();
        format!("{}{at} · ID {}", html_escape(&u.name), u.user_id)
    };
    let default = match (lang, u.max_configs) {
        (_, Some(_)) => "",
        (Lang::Ru, None) => " (лимит по умолчанию)",
        (Lang::En, None) => " (default limit)",
    };
    let expired = u.expires_at.is_some_and(|e| e <= now);
    let access = match (lang, u.expires_at) {
        (Lang::Ru, None) => "Доступ: бессрочно".to_string(),
        (Lang::En, None) => "Access: no end date".to_string(),
        (Lang::Ru, Some(t)) => format!(
            "Доступ: до {}{}",
            fmt_date(t),
            if expired { " ⛔ истёк" } else { "" }
        ),
        (Lang::En, Some(t)) => format!(
            "Access: until {}{}",
            fmt_date(t),
            if expired { " ⛔ expired" } else { "" }
        ),
    };
    match lang {
        Lang::Ru => format!(
            "👤 <b>{who}</b>\nКонфиги: {used} из {limit}{default}\n{access}\nДобавлен: {}",
            fmt_date(u.added_at)
        ),
        Lang::En => format!(
            "👤 <b>{who}</b>\nConfigs: {used} of {limit}{default}\n{access}\nAdded: {}",
            fmt_date(u.added_at)
        ),
    }
}
pub fn btn_user_configs(lang: Lang) -> String {
    pick(lang, "🔑 Конфиги", "🔑 Configs")
}
pub fn btn_user_limit(lang: Lang) -> String {
    pick(lang, "🔢 Лимит", "🔢 Limit")
}
pub fn btn_user_expiry(lang: Lang) -> String {
    pick(lang, "⏳ Срок", "⏳ Deadline")
}
pub fn btn_user_delete(lang: Lang) -> String {
    pick(lang, "🗑 Удалить пользователя", "🗑 Delete user")
}
pub fn user_configs_title(lang: Lang, label: &str, count: usize) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!("🔑 Конфиги <b>{n}</b> ({count}):"),
        Lang::En => format!("🔑 Configs of <b>{n}</b> ({count}):"),
    }
}
pub fn ask_user_limit(lang: Lang) -> String {
    pick(
        lang,
        "Введите лимит конфигов (0–50) или нажмите «По умолчанию»:",
        "Enter the config limit (0–50) or press “Default”:",
    )
}
pub fn bad_user_limit(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Нужно целое число от 0 до 50. Введите ещё раз:",
        "⚠️ An integer from 0 to 50 is required. Try again:",
    )
}
pub fn btn_user_limit_default(lang: Lang) -> String {
    pick(lang, "По умолчанию", "Default")
}
pub fn user_limit_set(lang: Lang, limit: Option<i64>) -> String {
    match (lang, limit) {
        (Lang::Ru, Some(n)) => format!("✅ Лимит: {n}."),
        (Lang::Ru, None) => "✅ Лимит по умолчанию.".to_string(),
        (Lang::En, Some(n)) => format!("✅ Limit: {n}."),
        (Lang::En, None) => "✅ Default limit.".to_string(),
    }
}
pub fn user_expiry_title(lang: Lang, expires_at: Option<i64>) -> String {
    let cur = match (lang, expires_at) {
        (Lang::Ru, Some(t)) => format!("до {}", fmt_date(t)),
        (Lang::Ru, None) => "бессрочно".to_string(),
        (Lang::En, Some(t)) => format!("until {}", fmt_date(t)),
        (Lang::En, None) => "no end date".to_string(),
    };
    match lang {
        Lang::Ru => format!("⏳ <b>Срок доступа</b>: {cur}\nСрок прибавляется к текущей дате окончания (истёкший — к сегодняшнему дню)."),
        Lang::En => format!("⏳ <b>Access deadline</b>: {cur}\nTime is added to the current end date (an expired one — to today)."),
    }
}
pub fn btn_user_exp_add(lang: Lang, days: u32) -> String {
    match (lang, days) {
        (Lang::Ru, 365) => "+1 год".to_string(),
        (Lang::En, 365) => "+1 year".to_string(),
        (Lang::Ru, d) => format!("+{d} дней"),
        (Lang::En, d) => format!("+{d} days"),
    }
}
pub fn btn_user_exp_custom(lang: Lang) -> String {
    pick(lang, "✏️ Ввести", "✏️ Enter")
}
pub fn btn_user_exp_never(lang: Lang) -> String {
    pick(lang, "♾ Бессрочно", "♾ No end date")
}
pub fn user_expiry_set(lang: Lang, expires_at: Option<i64>) -> String {
    match (lang, expires_at) {
        (Lang::Ru, Some(t)) => format!("✅ Доступ до {}.", fmt_date(t)),
        (Lang::Ru, None) => "✅ Доступ бессрочный.".to_string(),
        (Lang::En, Some(t)) => format!("✅ Access until {}.", fmt_date(t)),
        (Lang::En, None) => "✅ Access has no end date.".to_string(),
    }
}
pub fn user_delete_choice(lang: Lang, label: &str, configs: i64) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!(
            "🗑 Удалить пользователя <b>{n}</b>?\nУ него {configs} конфиг(ов). Выберите, что сделать с ними:"
        ),
        Lang::En => format!(
            "🗑 Delete user <b>{n}</b>?\nThey have {configs} config(s). Choose what to do with them:"
        ),
    }
}
pub fn btn_user_delete_keep(lang: Lang) -> String {
    pick(lang, "🔓 Оставить конфиги", "🔓 Keep configs")
}
pub fn confirm_user_delete_all(lang: Lang, label: &str, configs: i64) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!(
            "⚠️ Удалить <b>{n}</b> и его конфиги ({configs})? Они перестанут работать, вернуть их нельзя."
        ),
        Lang::En => format!(
            "⚠️ Delete <b>{n}</b> and their configs ({configs})? They will stop working for good."
        ),
    }
}
pub fn user_delete_running(lang: Lang) -> String {
    pick(
        lang,
        "🗑 Удаляю конфиги пользователя…",
        "🗑 Removing the user's configs…",
    )
}
pub fn user_deleted(lang: Lang, label: &str, configs_removed: bool) -> String {
    let n = html_escape(label);
    match (lang, configs_removed) {
        (Lang::Ru, true) => format!("✅ Пользователь <b>{n}</b> и его конфиги удалены."),
        (Lang::Ru, false) => format!("✅ Пользователь <b>{n}</b> удалён, конфиги остались."),
        (Lang::En, true) => format!("✅ User <b>{n}</b> and their configs deleted."),
        (Lang::En, false) => format!("✅ User <b>{n}</b> deleted, configs kept."),
    }
}
pub fn user_delete_partial(lang: Lang, label: &str, left: usize) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!(
            "⚠️ Не удалось удалить конфигов: {left}. Пользователь <b>{n}</b> оставлен — повторите позже."
        ),
        Lang::En => format!(
            "⚠️ Could not delete {left} config(s). User <b>{n}</b> was kept — try again later."
        ),
    }
}
pub fn user_delete_failed(lang: Lang, label: &str) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!("⚠️ Не удалось удалить пользователя <b>{n}</b> — повторите позже."),
        Lang::En => format!("⚠️ Could not delete user <b>{n}</b> — try again later."),
    }
}
/// Сообщение самому пользователю при удалении.
pub fn user_access_revoked(lang: Lang) -> String {
    pick(
        lang,
        "⛔ Ваш доступ отозван.",
        "⛔ Your access has been revoked.",
    )
}
pub fn btn_user_default_limit(lang: Lang, n: i64) -> String {
    match lang {
        Lang::Ru => format!("👥 Лимит конфигов по умолчанию: {n}"),
        Lang::En => format!("👥 Default config limit: {n}"),
    }
}
pub fn ask_user_default_limit(lang: Lang) -> String {
    pick(
        lang,
        "Введите лимит конфигов по умолчанию для пользователей (0–50):",
        "Enter the default config limit for users (0–50):",
    )
}

// --- добавление пользователей ---
pub fn btn_pick_users(lang: Lang) -> String {
    pick(lang, "👤 Выбрать людей", "👤 Pick people")
}
pub fn btn_pick_cancel(lang: Lang) -> String {
    pick(lang, "❌ Отмена", "❌ Cancel")
}
pub fn user_pick_prompt(lang: Lang) -> String {
    pick(
        lang,
        "Нажмите «👤 Выбрать людей» под полем ввода и отметьте до 10 человек.",
        "Tap «👤 Pick people» below the input field and select up to 10 people.",
    )
}
pub fn user_pick_done(lang: Lang) -> String {
    pick(lang, "Готово.", "Done.")
}
pub fn user_pick_cancelled(lang: Lang) -> String {
    pick(lang, "Добавление отменено.", "Adding cancelled.")
}
fn names_line(names: &[String]) -> String {
    names
        .iter()
        .map(|n| html_escape(n))
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn pick_added(lang: Lang, names: &[String]) -> String {
    let n = names_line(names);
    match lang {
        Lang::Ru => format!("✅ Добавлены: {n}"),
        Lang::En => format!("✅ Added: {n}"),
    }
}
pub fn pick_existed(lang: Lang, names: &[String]) -> String {
    let n = names_line(names);
    match lang {
        Lang::Ru => format!("ℹ️ Уже были: {n}"),
        Lang::En => format!("ℹ️ Already users: {n}"),
    }
}
pub fn pick_owners_skipped(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("ℹ️ Владельцы пропущены: {count}"),
        Lang::En => format!("ℹ️ Owners skipped: {count}"),
    }
}
pub fn pick_failed(lang: Lang, names: &[String]) -> String {
    let n = names_line(names);
    match lang {
        Lang::Ru => format!("⚠️ Не удалось добавить: {n}"),
        Lang::En => format!("⚠️ Could not add: {n}"),
    }
}
/// Новичок ещё не писал боту — Telegram не даёт написать ему первым.
/// `bot` — имя бота для ссылки; неизвестно — подсказка без ссылки.
pub fn user_not_started(lang: Lang, name: &str, bot: Option<&str>) -> String {
    let n = html_escape(name);
    match (lang, bot) {
        (Lang::Ru, Some(b)) => {
            format!("📨 {n} ещё не открывал бота — попросите открыть: https://t.me/{b}")
        }
        (Lang::Ru, None) => format!("📨 {n} ещё не открывал бота — попросите открыть бота."),
        (Lang::En, Some(b)) => {
            format!("📨 {n} hasn't opened the bot yet — ask them to open: https://t.me/{b}")
        }
        (Lang::En, None) => format!("📨 {n} hasn't opened the bot yet — ask them to open the bot."),
    }
}
/// Приветствие новому пользователю (перед экраном «Мои конфиги»).
pub fn user_welcome(lang: Lang) -> String {
    pick(
        lang,
        "👋 Вам открыт доступ к VPN. Здесь можно выпускать свои конфиги.",
        "👋 You now have VPN access. You can issue your own configs here.",
    )
}
pub fn user_invite_text(lang: Lang, url: &str, hours: i64) -> String {
    match lang {
        Lang::Ru => format!(
            "🔗 Одноразовая ссылка-приглашение (действует {hours} ч):\n<code>{url}</code>\nПерешлите её человеку — по ней он станет пользователем."
        ),
        Lang::En => format!(
            "🔗 One-time invite link (valid for {hours} h):\n<code>{url}</code>\nForward it to the person — it makes them a user."
        ),
    }
}
pub fn user_invites_revoked(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("🚫 Отозвано ссылок: {count}."),
        Lang::En => format!("🚫 Links revoked: {count}."),
    }
}
/// Уведомление владельцу: человек стал пользователем по ссылке.
pub fn owner_user_joined(lang: Lang, label: &str) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!("ℹ️ По ссылке-приглашению добавлен пользователь <b>{n}</b>."),
        Lang::En => format!("ℹ️ User <b>{n}</b> joined via invite link."),
    }
}
// --- передача существующего конфига пользователю ---
pub fn btn_assign(lang: Lang) -> String {
    pick(lang, "👤 Передать пользователю", "👤 Hand to a user")
}
pub fn btn_unassign(lang: Lang) -> String {
    pick(lang, "↩️ Забрать у пользователя", "↩️ Take back from user")
}
/// Строка карточки конфига, который принадлежит пользователю.
pub fn card_user_line(lang: Lang, label: &str) -> String {
    let n = html_escape(label);
    match lang {
        Lang::Ru => format!("\nПользователь: <b>{n}</b>"),
        Lang::En => format!("\nUser: <b>{n}</b>"),
    }
}
pub fn assign_pick_title(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("👤 Кому передать <b>{n}</b>?"),
        Lang::En => format!("👤 Who should get <b>{n}</b>?"),
    }
}
pub fn assign_no_users(lang: Lang) -> String {
    pick(
        lang,
        "Сначала добавьте пользователя в разделе «Пользователи» (или его срок уже истёк).",
        "Add a user in the “Users” section first (or their access has expired).",
    )
}
pub fn assign_refused(lang: Lang) -> String {
    pick(
        lang,
        "Передать не получилось: конфиг уже занят, удалён или у пользователя истёк срок.",
        "Could not hand it over: the config is taken or gone, or the user's access has expired.",
    )
}
pub fn assigned_ok(lang: Lang, name: &str, label: &str) -> String {
    let (n, l) = (html_escape(name), html_escape(label));
    match lang {
        Lang::Ru => format!("✅ Конфиг <b>{n}</b> передан пользователю <b>{l}</b>."),
        Lang::En => format!("✅ Config <b>{n}</b> handed to <b>{l}</b>."),
    }
}
pub fn unassigned_ok(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("↩️ Конфиг <b>{n}</b> снова ваш."),
        Lang::En => format!("↩️ Config <b>{n}</b> is yours again."),
    }
}
/// Сообщение пользователю: ему передали конфиг.
pub fn user_got_config(lang: Lang, name: &str) -> String {
    let n = html_escape(name);
    match lang {
        Lang::Ru => format!("🎁 Вам передан конфиг <b>{n}</b>. Он в разделе «Мои конфиги»."),
        Lang::En => format!("🎁 You were given the config <b>{n}</b>. Find it under “My configs”."),
    }
}
pub fn regen_all_users_note(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ У пользователей тоже сменятся ключи, им придётся перевыпустить конфиги самим.",
        "⚠️ Users' keys will change too; they will have to reissue their configs themselves.",
    )
}
pub fn btn_user_open_card(lang: Lang) -> String {
    pick(lang, "👤 Открыть карточку", "👤 Open card")
}
pub fn user_invite_owner(lang: Lang) -> String {
    pick(
        lang,
        "Вы владелец — ссылка не нужна.",
        "You are an owner — no link needed.",
    )
}

// --- срок доступа (фоновая задача) ---
/// Сколько осталось до срока: от суток — в днях, меньше — в часах; округление
/// вверх, чтобы «осталось 0» не появлялось до самого истечения.
pub fn fmt_left(lang: Lang, secs: i64) -> String {
    let secs = secs.max(1);
    if secs > 86_400 {
        let d = (secs + 86_399) / 86_400;
        match lang {
            Lang::Ru => format!("{d} дн."),
            Lang::En if d == 1 => "1 day".to_string(),
            Lang::En => format!("{d} days"),
        }
    } else {
        let h = (secs + 3_599) / 3_600;
        match lang {
            Lang::Ru => format!("{h} ч."),
            Lang::En if h == 1 => "1 hour".to_string(),
            Lang::En => format!("{h} hours"),
        }
    }
}
pub fn user_expiry_warn_user(
    lang: Lang,
    expires_at: i64,
    now: i64,
    support: Option<&str>,
    renew: Option<&str>,
) -> String {
    let left = fmt_left(lang, expires_at - now);
    let date = fmt_date(expires_at);
    let text = match (lang, support) {
        (Lang::Ru, None) => format!(
            "⏳ Срок доступа истекает через {left} ({date}). После этого конфиги \
             будут удалены. Чтобы продлить, обратитесь к администратору."
        ),
        (Lang::Ru, Some(s)) => format!(
            "⏳ Срок доступа истекает через {left} ({date}). После этого конфиги \
             будут удалены. Чтобы продлить, напишите: {s}."
        ),
        (Lang::En, None) => format!(
            "⏳ Your access expires in {left} ({date}). Your configs will then be \
             deleted. Contact the administrator to extend it."
        ),
        (Lang::En, Some(s)) => format!(
            "⏳ Your access expires in {left} ({date}). Your configs will then be \
             deleted. To extend it, contact: {s}."
        ),
    };
    with_renew(text, renew)
}
pub fn user_expiry_warn_owner(lang: Lang, label: &str, expires_at: i64, now: i64) -> String {
    let n = html_escape(label);
    let left = fmt_left(lang, expires_at - now);
    let date = fmt_date(expires_at);
    match lang {
        Lang::Ru => {
            format!("⏳ У пользователя <b>{n}</b> срок доступа истекает через {left} ({date}).")
        }
        Lang::En => format!("⏳ Access of user <b>{n}</b> expires in {left} ({date})."),
    }
}
/// `removed` — сколько конфигов удалено при истечении (0 — их уже не было).
pub fn user_expired_user(
    lang: Lang,
    removed: usize,
    support: Option<&str>,
    renew: Option<&str>,
) -> String {
    let text = match (lang, removed, support) {
        (Lang::Ru, 0, None) => {
            "⛔ Срок доступа истёк. Чтобы продлить доступ, обратитесь к администратору.".to_string()
        }
        (Lang::Ru, 0, Some(s)) => {
            format!("⛔ Срок доступа истёк. Чтобы продлить доступ, напишите: {s}.")
        }
        (Lang::Ru, k, None) => format!(
            "⛔ Срок доступа истёк, ваши конфиги удалены ({k}). Чтобы продлить доступ, \
             обратитесь к администратору."
        ),
        (Lang::Ru, k, Some(s)) => format!(
            "⛔ Срок доступа истёк, ваши конфиги удалены ({k}). Чтобы продлить доступ, \
             напишите: {s}."
        ),
        (Lang::En, 0, None) => {
            "⛔ Your access has expired. Contact the administrator to extend it.".to_string()
        }
        (Lang::En, 0, Some(s)) => {
            format!("⛔ Your access has expired. To extend it, contact: {s}.")
        }
        (Lang::En, k, None) => format!(
            "⛔ Your access has expired and your configs have been deleted ({k}). \
             Contact the administrator to extend it."
        ),
        (Lang::En, k, Some(s)) => format!(
            "⛔ Your access has expired and your configs have been deleted ({k}). \
             To extend it, contact: {s}."
        ),
    };
    with_renew(text, renew)
}
/// `removed` — сколько конфигов удалено на этом тике (0 — их уже не было).
pub fn user_expired_owner(lang: Lang, label: &str, removed: usize) -> String {
    let n = html_escape(label);
    match (lang, removed) {
        (Lang::Ru, 0) => format!("⛔ У пользователя <b>{n}</b> истёк срок доступа."),
        (Lang::Ru, k) => {
            format!("⛔ У пользователя <b>{n}</b> истёк срок доступа, удалено конфигов: {k}.")
        }
        (Lang::En, 0) => format!("⛔ Access of user <b>{n}</b> has expired."),
        (Lang::En, k) => {
            format!("⛔ Access of user <b>{n}</b> has expired, configs deleted: {k}.")
        }
    }
}
/// Баннер над списком пользователей, пока стоит стоп сроков.
pub fn users_hold_banner(lang: Lang) -> String {
    pick(
        lang,
        "⏸ <b>Сроки приостановлены</b> после восстановления БД: предупреждения \
         и удаление конфигов не выполняются. Проверьте сроки пользователей и \
         нажмите «▶️ Возобновить сроки».",
        "⏸ <b>Deadlines are paused</b> after the DB restore: no warnings and no \
         config deletion. Check the users' deadlines and press \
         «▶️ Resume deadlines».",
    )
}
/// Приписка к итогу восстановления, когда поставлен стоп сроков.
pub fn restore_users_hold(lang: Lang) -> String {
    pick(
        lang,
        "⏸ Сроки пользователей приостановлены — проверьте раздел «Пользователи».",
        "⏸ User deadlines are paused — check the «Users» section.",
    )
}
/// Приписка к итогу восстановления, когда стоп сроков поставить НЕ удалось.
pub fn restore_users_hold_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось приостановить сроки пользователей: они действуют по датам \
         из снимка, и конфиги «истёкших» будут удалены. Сразу проверьте сроки в \
         разделе «Пользователи».",
        "⚠️ Could not pause user deadlines: they now follow the snapshot's dates, \
         and configs of «expired» users will be deleted. Check the deadlines in \
         the «Users» section right away.",
    )
}
pub fn users_expiry_resumed(lang: Lang) -> String {
    pick(
        lang,
        "▶️ Сроки пользователей возобновлены.",
        "▶️ User deadlines resumed.",
    )
}

// --- редактор своих текстов (только владелец) ---
pub fn btn_texts(lang: Lang) -> String {
    pick(lang, "✏️ Тексты", "✏️ Texts")
}
/// Заголовок списка слотов: режим языков строкой под ним.
pub fn texts_title(lang: Lang, mode: LangMode) -> String {
    format!(
        "{}\n{}",
        pick(lang, "✏️ <b>Свои тексты</b>", "✏️ <b>Custom texts</b>"),
        btn_lang_mode(lang, mode)
    )
}
/// Название слота с эмодзи — в списке, на кнопке и в карточке.
pub fn slot_title(lang: Lang, slot: crate::texts::Slot) -> String {
    use crate::texts::Slot;
    match slot {
        Slot::ServiceName => pick(lang, "🏷 Название", "🏷 Service name"),
        Slot::Welcome => pick(lang, "👋 Приветствие", "👋 Welcome"),
        Slot::Motd => pick(lang, "📢 Объявление", "📢 Announcement"),
        Slot::ConfigNote => pick(lang, "📄 Инструкция к конфигу", "📄 Config instructions"),
        Slot::Support => pick(lang, "🆘 Поддержка", "🆘 Support"),
        Slot::RenewNote => pick(lang, "⏳ Как продлить", "⏳ How to renew"),
        Slot::Help => pick(lang, "ℹ️ Помощь", "ℹ️ Help"),
        Slot::Denied => pick(lang, "⛔ Ответ посторонним", "⛔ Reply to strangers"),
    }
}
/// Где показывается слот — строка под заголовком карточки.
pub fn slot_about(lang: Lang, slot: crate::texts::Slot) -> String {
    use crate::texts::Slot;
    match slot {
        Slot::ServiceName => pick(
            lang,
            "Название в заголовках бота вместо AmneziaWG.",
            "Name in the bot's headers instead of AmneziaWG.",
        ),
        Slot::Welcome => pick(
            lang,
            "Показывается новому пользователю вместо стандартного приветствия.",
            "Shown to a new user instead of the standard welcome.",
        ),
        Slot::Motd => pick(
            lang,
            "Абзац под заголовком главного экрана.",
            "A paragraph under the home screen header.",
        ),
        Slot::ConfigNote => pick(
            lang,
            "Приходит вместе с выданным конфигом.",
            "Sent along with an issued config.",
        ),
        Slot::Support => pick(
            lang,
            "Контакт поддержки: в помощи, при отказе и при истечении срока.",
            "Support contact: in help, on refusal and when access expires.",
        ),
        Slot::RenewNote => pick(
            lang,
            "Приписка к предупреждению об окончании срока.",
            "Added to the access expiry warning.",
        ),
        Slot::Help => pick(
            lang,
            "Экран «Помощь» у пользователей и групповых админов.",
            "The Help screen for users and group admins.",
        ),
        Slot::Denied => pick(
            lang,
            "Ответ тем, у кого нет доступа к боту.",
            "Reply to people without access to the bot.",
        ),
    }
}
/// Слот не задан (строка списка).
pub fn text_unset(lang: Lang) -> String {
    pick(lang, "не задано", "not set")
}
/// Язык слота не задан; `shown` — язык, текст которого видят вместо него.
pub fn text_lang_unset(lang: Lang, shown: Option<Lang>) -> String {
    match shown {
        Some(o) => match lang {
            Lang::Ru => format!("не задан (показывается {})", lang_code(o)),
            Lang::En => format!("not set ({} is shown)", lang_code(o)),
        },
        None => pick(lang, "не задан", "not set"),
    }
}
pub fn text_placeholders(lang: Lang, tokens: &str) -> String {
    match lang {
        Lang::Ru => format!("Подстановки: {tokens}"),
        Lang::En => format!("Placeholders: {tokens}"),
    }
}
pub fn text_limit(lang: Lang, limit: usize) -> String {
    match lang {
        Lang::Ru => format!("Лимит: {limit} символов"),
        Lang::En => format!("Limit: {limit} characters"),
    }
}
pub fn motd_audience_label(lang: Lang, a: crate::texts::Audience) -> String {
    use crate::texts::Audience;
    match a {
        Audience::All => pick(lang, "все", "everyone"),
        Audience::Users => pick(lang, "пользователи", "users"),
        Audience::Admins => pick(lang, "групповые админы", "group admins"),
    }
}
pub fn btn_motd_audience(lang: Lang, a: crate::texts::Audience) -> String {
    match lang {
        Lang::Ru => format!("👥 Аудитория: {}", motd_audience_label(lang, a)),
        Lang::En => format!("👥 Audience: {}", motd_audience_label(lang, a)),
    }
}
/// Срок объявления: `None` — бессрочно, иначе дата и признак «истекло».
pub fn motd_expiry_label(lang: Lang, expires_at: Option<i64>, now: i64) -> String {
    match expires_at {
        None => pick(lang, "без срока", "no end date"),
        Some(t) if t <= now => pick(lang, "истекло", "expired"),
        Some(t) => match lang {
            Lang::Ru => format!("до {}", fmt_date(t)),
            Lang::En => format!("until {}", fmt_date(t)),
        },
    }
}
/// Строки параметров объявления на его карточке.
pub fn motd_card_meta(lang: Lang, a: crate::texts::Audience, expiry: &str) -> String {
    match lang {
        Lang::Ru => format!(
            "Аудитория: {}\nСрок: {expiry}",
            motd_audience_label(lang, a)
        ),
        Lang::En => format!("Audience: {}\nEnd: {expiry}", motd_audience_label(lang, a)),
    }
}
pub fn btn_text_edit(lang: Lang, l: Lang) -> String {
    let _ = lang;
    format!("✏️ {}", lang_code(l))
}
pub fn btn_text_preview(lang: Lang, l: Lang) -> String {
    match lang {
        Lang::Ru => format!("👁 Предпросмотр {}", lang_code(l)),
        Lang::En => format!("👁 Preview {}", lang_code(l)),
    }
}
pub fn btn_text_reset(lang: Lang) -> String {
    pick(lang, "♻️ Сбросить", "♻️ Reset")
}
pub fn btn_text_reset_yes(lang: Lang) -> String {
    pick(lang, "♻️ Да, сбросить", "♻️ Yes, reset")
}
pub fn btn_text_back(lang: Lang) -> String {
    pick(lang, "‹ Назад", "‹ Back")
}
pub fn btn_text_save(lang: Lang) -> String {
    pick(lang, "✅ Сохранить", "✅ Save")
}
pub fn btn_text_redo(lang: Lang) -> String {
    pick(lang, "✏️ Заново", "✏️ Again")
}
pub fn btn_text_cancel(lang: Lang) -> String {
    pick(lang, "Отмена", "Cancel")
}
pub fn btn_motd_expiry(lang: Lang) -> String {
    pick(lang, "⏱ Срок", "⏱ End date")
}
pub fn btn_motd_expiry_clear(lang: Lang) -> String {
    pick(lang, "✖️ Снять срок", "✖️ Remove end date")
}
/// Просьба прислать текст слота; `title` — название слота, `l` — язык текста.
pub fn text_prompt(
    lang: Lang,
    title: &str,
    l: Lang,
    limit: usize,
    tokens: &str,
    plain: bool,
) -> String {
    let code = lang_code(l);
    let mut out = match lang {
        Lang::Ru => format!(
            "✏️ <b>{title}</b> · {code}\n\nПришлите текст одним сообщением. Оформление Telegram (жирный, курсив, ссылки) сохранится.\n{}",
            text_limit(lang, limit)
        ),
        Lang::En => format!(
            "✏️ <b>{title}</b> · {code}\n\nSend the text in one message. Telegram formatting (bold, italic, links) is kept.\n{}",
            text_limit(lang, limit)
        ),
    };
    if plain {
        out.push('\n');
        out.push_str(&pick(
            lang,
            "Одна строка, без оформления.",
            "One line, no formatting.",
        ));
    }
    if !tokens.is_empty() {
        out.push('\n');
        out.push_str(&text_placeholders(lang, tokens));
    }
    out
}
pub fn text_need_text(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Нужен текст — фото, стикеры и файлы не подходят.",
        "⚠️ Text is needed — photos, stickers and files won't do.",
    )
}
/// Почему текст не принят (без префикса) — для редактора и загрузки файла.
pub fn text_error_reason(lang: Lang, e: &crate::texts::TextError) -> String {
    use crate::texts::TextError;
    match e {
        TextError::Empty => pick(lang, "текст пустой.", "the text is empty."),
        TextError::TooLong { len, limit } => match lang {
            Lang::Ru => format!(
                "слишком длинный: {len} символов при лимите {limit} (подстановки считаются по наибольшей длине, многие эмодзи — за два символа)."
            ),
            Lang::En => format!(
                "too long: {len} characters, the limit is {limit} (placeholders count at their longest, many emoji count as two)."
            ),
        },
        TextError::MultiLine => pick(lang, "нужна одна строка.", "it must be one line."),
        TextError::BadTag(t) => match lang {
            Lang::Ru => format!("оформление «{}» не поддерживается.", html_escape(t)),
            Lang::En => format!("formatting “{}” is not supported.", html_escape(t)),
        },
        TextError::Unbalanced => pick(
            lang,
            "оформление вложено неправильно.",
            "formatting is nested incorrectly.",
        ),
        TextError::BadLink(l) => match lang {
            Lang::Ru => format!(
                "ссылка «{}» не принимается: только http, https и tg.",
                html_escape(l)
            ),
            Lang::En => format!(
                "link “{}” is not accepted: only http, https and tg.",
                html_escape(l)
            ),
        },
        TextError::Unescaped => pick(
            lang,
            "символы &lt;, &gt; и &amp; должны быть экранированы.",
            "the characters &lt;, &gt; and &amp; must be escaped.",
        ),
    }
}
pub fn text_rejected(lang: Lang, reason: &str) -> String {
    match lang {
        Lang::Ru => format!("⚠️ Текст не принят: {reason}"),
        Lang::En => format!("⚠️ Text rejected: {reason}"),
    }
}
pub fn text_preview_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось показать текст — Telegram его не принял.",
        "⚠️ Could not show the text — Telegram rejected it.",
    )
}
pub fn text_preview_header(lang: Lang, l: Lang) -> String {
    match lang {
        Lang::Ru => format!("👁 <i>Предпросмотр · {}</i>", lang_code(l)),
        Lang::En => format!("👁 <i>Preview · {}</i>", lang_code(l)),
    }
}
pub fn text_preview_stale(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Этот предпросмотр устарел — текст не сохранён. Откройте слот и пришлите текст заново.",
        "⚠️ This preview is outdated — the text was not saved. Open the slot and send the text again.",
    )
}
pub fn text_change_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось сохранить изменение.",
        "⚠️ Could not save the change.",
    )
}
pub fn text_save_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось сохранить текст.",
        "⚠️ Could not save the text.",
    )
}
/// Подтверждение сброса: сбрасываются оба языка, у объявления — и его параметры.
pub fn confirm_text_reset(lang: Lang, title: &str, motd: bool) -> String {
    let mut out = match lang {
        Lang::Ru => format!(
            "Сбросить <b>{title}</b>?\nУдалятся тексты на обоих языках (ru и en), даже если бот сейчас работает на одном. Вернётся стандартное поведение."
        ),
        Lang::En => format!(
            "Reset <b>{title}</b>?\nTexts in both languages (ru and en) are removed, even if the bot runs in one language now. The standard behaviour returns."
        ),
    };
    if motd {
        out.push('\n');
        out.push_str(&pick(
            lang,
            "Аудитория и срок объявления тоже сбросятся.",
            "The announcement's audience and end date are reset too.",
        ));
    }
    out
}
pub fn ask_motd_expiry(lang: Lang) -> String {
    pick(
        lang,
        "⏱ Через сколько снять объявление? Например 3d, 12h, 2w.",
        "⏱ When should the announcement end? E.g. 3d, 12h, 2w.",
    )
}
pub fn btn_motd_broadcast(lang: Lang) -> String {
    pick(lang, "📣 Разослать сейчас", "📣 Send to everyone now")
}
pub fn btn_motd_broadcast_yes(lang: Lang) -> String {
    pick(lang, "📣 Да, разослать", "📣 Yes, send")
}
/// Подтверждение рассылки объявления `n` получателям.
pub fn confirm_motd_broadcast(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Ru => format!(
            "📣 Разослать объявление сейчас?\nПолучателей: {n}. Каждый получит его отдельным сообщением на своём языке."
        ),
        Lang::En => format!(
            "📣 Send the announcement now?\nRecipients: {n}. Each gets it as a separate message in their language."
        ),
    }
}
pub fn motd_broadcast_nobody(lang: Lang) -> String {
    pick(
        lang,
        "📣 Получателей нет: под выбранную аудиторию сейчас никто не подходит.",
        "📣 No recipients: nobody matches the chosen audience right now.",
    )
}
pub fn motd_broadcast_unavailable(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Объявление не задано или истекло — рассылать нечего.",
        "⚠️ The announcement is not set or has ended — nothing to send.",
    )
}
pub fn motd_broadcast_busy(lang: Lang) -> String {
    pick(
        lang,
        "⏳ Рассылка уже идёт — дождитесь отчёта.",
        "⏳ A broadcast is already running — wait for its report.",
    )
}
/// Рассылка запущена в фоне на `n` получателей.
pub fn motd_broadcast_started(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Ru => {
            format!("📣 Рассылка запущена: получателей {n}. Отчёт придёт отдельным сообщением.")
        }
        Lang::En => {
            format!("📣 Broadcast started: {n} recipients. The report comes as a separate message.")
        }
    }
}
/// Отчёт инициатору по окончании рассылки.
pub fn motd_broadcast_report(lang: Lang, sent: usize, failed: usize) -> String {
    match lang {
        Lang::Ru => {
            format!("📣 Рассылка объявления завершена: доставлено {sent}, не доставлено {failed}.")
        }
        Lang::En => {
            format!("📣 Announcement broadcast finished: delivered {sent}, not delivered {failed}.")
        }
    }
}

// --- выгрузка и загрузка текстов файлом ---

/// Сколько символов значения из файла показывать в перечне проблем.
const IMPORT_VALUE_MAX: usize = 60;
/// Сколько символов сообщения разборщика TOML показывать.
const IMPORT_SYNTAX_MAX: usize = 300;

/// Значение из файла для показа: обрезано и экранировано.
fn file_value(s: &str, max: usize) -> String {
    html_escape(&cut(s, max))
}

pub fn btn_texts_export(lang: Lang) -> String {
    pick(lang, "📤 Выгрузить", "📤 Export")
}
pub fn btn_texts_import(lang: Lang) -> String {
    pick(lang, "📥 Загрузить", "📥 Import")
}
pub fn btn_texts_import_apply(lang: Lang) -> String {
    pick(lang, "✅ Применить", "✅ Apply")
}
pub fn texts_import_prompt(lang: Lang) -> String {
    pick(
        lang,
        "📥 Пришлите файл awgram-texts.toml (до 64 КБ).\nСлот или язык, которых нет в файле, не меняются; пустая строка очищает язык. Срок объявления и режим языков файл не трогает.",
        "📥 Send the awgram-texts.toml file (up to 64 KB).\nSlots or languages missing from the file stay as they are; an empty string clears that language. The announcement end date and the language mode are not touched.",
    )
}
pub fn texts_import_need_file(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Нужен файл — пришлите его документом.",
        "⚠️ A file is needed — send it as a document.",
    )
}
pub fn texts_import_refused(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Файл не принят, ничего не изменено:",
        "⚠️ The file was rejected, nothing changed:",
    )
}
/// Хвост перечня проблем: «и ещё N».
pub fn texts_import_more(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Ru => format!("…и ещё {n}"),
        Lang::En => format!("…and {n} more"),
    }
}
/// Одна проблема файла (без маркера списка).
pub fn import_error_line(lang: Lang, e: &crate::texts::ImportError) -> String {
    use crate::texts::{ImportError, TextError};
    match e {
        ImportError::NotUtf8 => pick(lang, "файл не в кодировке UTF-8.", "the file is not UTF-8."),
        ImportError::TooBig => pick(lang, "файл больше 64 КБ.", "the file is larger than 64 KB."),
        ImportError::Syntax(m) => match lang {
            Lang::Ru => format!(
                "файл не разобран как TOML: <code>{}</code>",
                file_value(m, IMPORT_SYNTAX_MAX)
            ),
            Lang::En => format!(
                "the file is not valid TOML: <code>{}</code>",
                file_value(m, IMPORT_SYNTAX_MAX)
            ),
        },
        ImportError::Version => pick(
            lang,
            "нет строки version = 1 или версия неизвестна.",
            "version = 1 is missing or the version is unknown.",
        ),
        ImportError::UnknownSlot(k) => match lang {
            Lang::Ru => format!("неизвестный слот [{}].", file_value(k, IMPORT_VALUE_MAX)),
            Lang::En => format!("unknown slot [{}].", file_value(k, IMPORT_VALUE_MAX)),
        },
        ImportError::UnknownKey { slot, key } => {
            let (slot, key) = (
                file_value(slot, IMPORT_VALUE_MAX),
                file_value(key, IMPORT_VALUE_MAX),
            );
            match lang {
                Lang::Ru => format!("[{slot}]: неизвестный ключ «{key}»."),
                Lang::En => format!("[{slot}]: unknown key “{key}”."),
            }
        }
        ImportError::Text { slot, lang: l, err } => {
            // Значения внутри ошибки — из файла: обрезаем, чтобы перечень
            // уместился в одно сообщение.
            let err = match err {
                TextError::BadTag(t) => TextError::BadTag(cut(t, IMPORT_VALUE_MAX)),
                TextError::BadLink(t) => TextError::BadLink(cut(t, IMPORT_VALUE_MAX)),
                other => other.clone(),
            };
            format!(
                "{} · {}: {}",
                slot_title(lang, *slot),
                lang_code(*l),
                text_error_reason(lang, &err)
            )
        }
        ImportError::Audience(v) => match lang {
            Lang::Ru => format!(
                "[motd]: аудитория «{}» — нужно all, users или admins.",
                file_value(v, IMPORT_VALUE_MAX)
            ),
            Lang::En => format!(
                "[motd]: audience “{}” — must be all, users or admins.",
                file_value(v, IMPORT_VALUE_MAX)
            ),
        },
    }
}
/// Обрезка без экранирования (экранирует потом `text_error_reason`).
fn cut(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        out.push('…');
    }
    out
}
/// Сводка перед применением файла.
pub fn texts_import_summary(lang: Lang, d: &crate::texts::ImportDiff) -> String {
    let (c, x, s) = (d.changed, d.cleared, d.same);
    match lang {
        Lang::Ru => format!(
            "📥 Файл проверен.\nИзменится: {c}\nОчистится: {x}\nБез изменений: {s}\n\nПрименить?"
        ),
        Lang::En => format!(
            "📥 The file is checked.\nWill change: {c}\nWill be cleared: {x}\nUnchanged: {s}\n\nApply?"
        ),
    }
}
pub fn texts_import_done(lang: Lang, d: &crate::texts::ImportDiff) -> String {
    let (c, x) = (d.changed, d.cleared);
    match lang {
        Lang::Ru => format!("✅ Файл применён: изменено {c}, очищено {x}."),
        Lang::En => format!("✅ The file is applied: {c} changed, {x} cleared."),
    }
}
pub fn texts_import_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось применить файл — ничего не изменено.",
        "⚠️ Could not apply the file — nothing changed.",
    )
}
pub fn texts_import_stale(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Эта сводка устарела — файл не применён. Загрузите его заново.",
        "⚠️ This summary is outdated — the file was not applied. Upload it again.",
    )
}
pub fn texts_export_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось отправить файл текстов.",
        "⚠️ Could not send the texts file.",
    )
}
pub fn texts_import_download_failed(lang: Lang) -> String {
    pick(
        lang,
        "⚠️ Не удалось скачать файл — пришлите его ещё раз.",
        "⚠️ Could not download the file — send it again.",
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn support_replaces_admin_clause() {
        for l in [Lang::Ru, Lang::En] {
            let base = my_limit_reached(l, None);
            let with = my_limit_reached(l, Some("@help"));
            assert!(with.contains("@help"));
            assert!(!with.contains("администратор") && !with.contains("administrator"));
            assert!(base.contains("администратор") || base.contains("administrator"));
            for t in [
                my_expired(l, Some("@help"), None),
                user_expiry_warn_user(l, 1000, 0, Some("@help"), None),
                user_expired_user(l, 0, Some("@help"), None),
                user_expired_user(l, 2, Some("@help"), None),
            ] {
                assert!(t.contains("@help"), "{t}");
                assert!(
                    !t.contains("администратор") && !t.contains("administrator"),
                    "{t}"
                );
            }
            assert!(!no_end_date(l).is_empty());
        }
    }
    #[test]
    fn renew_note_is_appended_as_paragraph() {
        let t = user_expired_user(Lang::Ru, 2, Some("@help"), Some("Оплата: карта"));
        assert!(t.ends_with("\n\nОплата: карта"));
        assert!(t.contains("@help"));
        let w = user_expiry_warn_user(Lang::En, 1000, 0, None, Some("Pay"));
        assert!(w.ends_with("\n\nPay"));
        assert!(w.contains("administrator"));
        assert!(my_expired(Lang::En, None, Some("Pay")).ends_with("\n\nPay"));
    }
    #[test]
    fn expired_texts_unchanged_without_custom() {
        assert_eq!(
            my_expired(Lang::Ru, None, None),
            "⛔ Срок доступа истёк, обратитесь к администратору."
        );
        assert_eq!(
            user_expired_user(Lang::En, 0, None, None),
            "⛔ Your access has expired. Contact the administrator to extend it."
        );
    }
    #[test]
    fn motd_and_help_strings() {
        assert_eq!(motd_block("Работы"), "📢 Работы");
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_help(l).is_empty());
            // Кнопка помощи и название слота «Помощь» — с одним значком.
            assert_eq!(btn_help(l), slot_title(l, crate::texts::Slot::Help));
            assert!(!help_screen(l, None, Some("@h")).is_empty());
        }
        assert!(help_screen(Lang::Ru, Some("Правила"), Some("@h")).starts_with("Правила"));
        assert!(help_screen(Lang::Ru, None, Some("@h")).contains("@h"));
        let both = help_screen(Lang::En, Some("Rules"), Some("@h"));
        assert!(
            both.starts_with("Rules\n\n") && both.contains("@h"),
            "{both}"
        );
        assert_eq!(help_screen(Lang::En, Some("Rules"), None), "Rules");
        assert_eq!(with_motd("T".into(), Some("X")), "T\n\n📢 X");
        assert_eq!(with_motd("T".into(), None), "T");
    }
    #[test]
    fn menu_title_default_and_custom() {
        assert_eq!(menu_title(Lang::Ru, None), "🔐 <b>AmneziaWG</b>");
        assert_eq!(menu_title(Lang::En, Some("⚡ Nord")), "<b>⚡ Nord</b>");
        assert_eq!(
            ga_menu_title(Lang::Ru, "<fam>", Some("Nord")),
            "<b>Nord</b> · 🗂 &lt;fam&gt;"
        );
        assert_eq!(
            ga_menu_title(Lang::En, "fam", None),
            "🔐 <b>AmneziaWG</b> · 🗂 fam"
        );
        assert_eq!(service_line("Nord"), "<b>Nord</b>");
    }

    use super::*;

    #[test]
    fn event_label_covers_client_history_user_kinds() {
        // В историю клиента из user_* попадают только передача и возврат
        // (у остальных событий нет клиента).
        for kind in ["user_assign", "user_unassign"] {
            for lang in [Lang::Ru, Lang::En] {
                assert_ne!(event_label(lang, kind), kind, "{kind} без подписи");
            }
        }
        assert_ne!(
            event_label(Lang::Ru, "user_assign"),
            event_label(Lang::En, "user_assign")
        );
    }

    #[test]
    fn event_label_covers_text_kinds() {
        for kind in [
            "text_set",
            "text_clear",
            "texts_import",
            "text_broadcast",
            "lang_mode",
        ] {
            for lang in [Lang::Ru, Lang::En] {
                assert_ne!(event_label(lang, kind), kind, "{kind} без подписи");
            }
            assert_ne!(event_label(Lang::Ru, kind), event_label(Lang::En, kind));
        }
    }

    #[test]
    fn user_add_texts_escape_names() {
        let names = vec!["a<b".to_string(), "c".to_string()];
        for lang in [Lang::Ru, Lang::En] {
            assert!(pick_added(lang, &names).contains("a&lt;b, c"));
            assert!(pick_existed(lang, &names).contains("a&lt;b"));
            assert!(pick_failed(lang, &names).contains("a&lt;b"));
            assert!(owner_user_joined(lang, "a<b").contains("a&lt;b"));
            let hint = user_not_started(lang, "a<b", Some("mybot"));
            assert!(hint.contains("a&lt;b") && hint.contains("https://t.me/mybot"));
            let bare = user_not_started(lang, "a<b", None);
            assert!(bare.contains("a&lt;b") && !bare.contains("t.me"), "{bare}");
        }
        assert!(user_not_started(Lang::Ru, "x", Some("b")).contains("ещё не открывал бота"));
    }

    #[test]
    fn my_texts_escape_names_and_skip_unknown_lines() {
        for lang in [Lang::Ru, Lang::En] {
            assert!(my_confirm_regen(lang, "a<b").contains("a&lt;b"));
            assert!(my_confirm_delete(lang, "a<b").contains("a&lt;b"));
            assert!(my_issued(lang, "a<b").contains("a&lt;b"));
            let bare = my_card(lang, "a<b", None, None);
            assert_eq!(bare.lines().count(), 1, "{bare}");
            assert!(bare.contains("a&lt;b"));
            assert_eq!(
                my_card(lang, "x", Some(0), Some("5 min")).lines().count(),
                3
            );
        }
        assert!(my_confirm_regen(Lang::Ru, "x").contains("перестанет работать"));
        assert!(my_access_line(Lang::Ru, None).contains("бессрочный"));
    }

    #[test]
    fn expiry_texts_escape_name_and_show_current() {
        for lang in [Lang::Ru, Lang::En] {
            let screen = expiry_edit_screen(lang, "a<b", "30 d");
            assert!(screen.contains("a&lt;b") && screen.contains("30 d"));
            let done = expiry_updated(lang, "a<b", "30 d");
            assert!(done.contains("a&lt;b") && done.contains("30 d"));
        }
    }

    #[test]
    fn rename_texts_show_names_and_hint() {
        for lang in [Lang::Ru, Lang::En] {
            let ask = ask_rename(lang, "alice", true);
            assert!(ask.contains("<b>alice</b>"));
            assert!(ask.contains(&ask_client_name(lang, true)));
            let done = renamed(lang, "alice", "bob");
            assert!(done.contains("<b>alice</b>") && done.contains("<b>bob</b>"));
            let warn = android_name_warning(lang, "a-very-long-name, x<y");
            assert!(warn.contains("15"));
            assert!(warn.contains("x&lt;y"), "имена экранируются");
        }
    }

    #[test]
    fn escapes_html_specials() {
        assert_eq!(html_escape("a<b>&c"), "a&lt;b&gt;&amp;c");
        assert_eq!(html_escape("<script>"), "&lt;script&gt;");
        assert_eq!(html_escape("plain"), "plain");
    }

    #[test]
    fn amp_escaped_first() {
        // & должен экранироваться до < и >, иначе получим двойное экранирование
        assert_eq!(html_escape("<"), "&lt;");
        assert!(!html_escape("a & b").contains("&amp;amp;"));
    }

    #[test]
    fn ask_client_name_mentions_spaces_and_slug_status() {
        for l in [Lang::Ru, Lang::En] {
            let on = ask_client_name(l, true);
            let off = ask_client_name(l, false);
            // промпт всегда предупреждает про замену пробелов
            assert!(on.contains('-'));
            assert!(off.contains('-'));
            // и различает вкл/выкл id-префикса
            assert_ne!(on, off);
            // лимит в сообщении об ошибке зависит от слага
            assert!(bad_name(l, true).contains("26"));
            assert!(bad_name(l, false).contains("32"));
        }
    }

    #[test]
    fn lang_roundtrip() {
        assert_eq!(parse_lang("ru"), Some(Lang::Ru));
        assert_eq!(parse_lang("en"), Some(Lang::En));
        assert_eq!(parse_lang("xx"), None);
        assert_eq!(lang_code(Lang::Ru), "ru");
        assert_eq!(lang_code(Lang::En), "en");
        assert_eq!(Lang::default(), Lang::Ru);
    }

    #[test]
    fn private_only_follows_mode() {
        use crate::texts::LangMode;
        // Строка билингвальна в режиме Both (язык может быть ещё не определён).
        let both = private_only(LangMode::Both);
        assert!(both.contains(" / "));
        assert!(both.contains("личном"));
        assert!(both.contains("private"));
        assert!(!private_only(LangMode::Ru).contains("private chat"));
        assert!(!private_only(LangMode::En).contains("личном"));
        assert!(!private_only(LangMode::Ru).is_empty());
        assert!(!private_only(LangMode::En).is_empty());
    }

    #[test]
    fn choose_language_follows_mode() {
        use crate::texts::LangMode;
        assert!(choose_language(LangMode::Both).contains(" / "));
        assert!(!choose_language(LangMode::Ru).contains("Choose"));
        assert!(!choose_language(LangMode::En).contains("Выберите"));
    }

    #[test]
    fn btn_lang_mode_nonempty_and_distinct() {
        use crate::texts::LangMode;
        for lang in [Lang::Ru, Lang::En] {
            let a = btn_lang_mode(lang, LangMode::Both);
            let b = btn_lang_mode(lang, LangMode::Ru);
            let c = btn_lang_mode(lang, LangMode::En);
            assert!(!a.is_empty() && a != b && b != c && a != c);
        }
    }

    #[test]
    fn all_messages_nonempty_both_langs() {
        let sample_row = crate::store::BackupRow {
            name: "awgram_backup_T.tar.gz".into(),
            created_at: 1,
            kind: crate::store::BackupKind::Manual,
            actor: None,
            comment: Some("c".into()),
            pinned: true,
            size: 1,
            sha256: None,
            has_db: true,
            clients: Some(1),
            groups: Some(0),
        };
        let snap = crate::vpn::BackupFile {
            name: "awg_backup_S.tar.gz".into(),
            path: "p".into(),
            size: 1,
            mtime: 1,
        };
        for l in [Lang::Ru, Lang::En] {
            assert!(!menu_title(l, None).is_empty());
            for mode in [
                crate::texts::LangMode::Both,
                crate::texts::LangMode::Ru,
                crate::texts::LangMode::En,
            ] {
                assert!(!btn_lang_mode(l, mode).is_empty());
                assert!(!private_only(mode).is_empty());
                assert!(!choose_language(mode).is_empty());
            }
            assert!(!access_denied(l).is_empty());
            // редактор своих текстов
            {
                use crate::texts::{Audience, Slot, TextError};
                assert!(!btn_texts(l).is_empty());
                for mode in [
                    crate::texts::LangMode::Both,
                    crate::texts::LangMode::Ru,
                    crate::texts::LangMode::En,
                ] {
                    assert!(!texts_title(l, mode).is_empty());
                }
                for s in Slot::ALL {
                    assert!(!slot_title(l, s).is_empty());
                    assert!(!slot_about(l, s).is_empty());
                }
                for a in [Audience::All, Audience::Users, Audience::Admins] {
                    assert!(!motd_audience_label(l, a).is_empty());
                    assert!(!btn_motd_audience(l, a).is_empty());
                    assert!(!motd_card_meta(l, a, "x").is_empty());
                }
                for e in [
                    TextError::Empty,
                    TextError::TooLong { len: 2, limit: 1 },
                    TextError::MultiLine,
                    TextError::BadTag("x<".into()),
                    TextError::Unbalanced,
                    TextError::BadLink("x".into()),
                    TextError::Unescaped,
                ] {
                    assert!(!text_error_reason(l, &e).is_empty());
                }
                assert!(text_error_reason(l, &TextError::BadTag("x<".into())).contains("x&lt;"));
                assert!(!text_unset(l).is_empty());
                assert!(!text_lang_unset(l, None).is_empty());
                assert!(text_lang_unset(l, Some(Lang::En)).contains("en"));
                assert!(!text_placeholders(l, "{name}").is_empty());
                assert!(!text_limit(l, 5).is_empty());
                assert!(!motd_expiry_label(l, None, 0).is_empty());
                assert!(!motd_expiry_label(l, Some(1), 5).is_empty());
                assert!(!motd_expiry_label(l, Some(9), 5).is_empty());
                assert!(!btn_text_edit(l, Lang::Ru).is_empty());
                assert!(!btn_text_preview(l, Lang::En).is_empty());
                assert!(!btn_text_reset(l).is_empty());
                assert!(!btn_text_reset_yes(l).is_empty());
                assert!(!btn_text_back(l).is_empty());
                assert!(!btn_text_save(l).is_empty());
                assert!(!btn_text_redo(l).is_empty());
                assert!(!btn_text_cancel(l).is_empty());
                assert!(!btn_motd_expiry(l).is_empty());
                assert!(!btn_motd_expiry_clear(l).is_empty());
                assert!(!text_prompt(l, "t", Lang::Ru, 5, "{x}", true).is_empty());
                assert!(!text_need_text(l).is_empty());
                assert!(!text_rejected(l, "r").is_empty());
                assert!(!text_preview_failed(l).is_empty());
                assert!(!text_preview_header(l, Lang::Ru).is_empty());
                assert!(!text_save_failed(l).is_empty());
                assert!(!text_preview_stale(l).is_empty());
                assert!(!text_change_failed(l).is_empty());
                assert!(!confirm_text_reset(l, "t", true).is_empty());
                assert!(!ask_motd_expiry(l).is_empty());
                assert!(!btn_motd_broadcast(l).is_empty());
                assert!(!btn_motd_broadcast_yes(l).is_empty());
                assert!(confirm_motd_broadcast(l, 7).contains('7'));
                assert!(!motd_broadcast_nobody(l).is_empty());
                assert!(!motd_broadcast_unavailable(l).is_empty());
                assert!(!motd_broadcast_busy(l).is_empty());
                assert!(motd_broadcast_started(l, 7).contains('7'));
                let r = motd_broadcast_report(l, 12, 3);
                assert!(r.contains("12") && r.contains('3'), "{r}");
                assert!(!btn_texts_export(l).is_empty());
                assert!(!btn_texts_import(l).is_empty());
                assert!(!btn_texts_import_apply(l).is_empty());
                assert!(!texts_import_prompt(l).is_empty());
                assert!(!texts_import_need_file(l).is_empty());
                assert!(!texts_import_refused(l).is_empty());
                assert!(texts_import_more(l, 15).contains("15"));
                let d = crate::texts::ImportDiff {
                    changed: 11,
                    cleared: 22,
                    same: 33,
                };
                let sm = texts_import_summary(l, &d);
                assert!(
                    sm.contains("11") && sm.contains("22") && sm.contains("33"),
                    "{sm}"
                );
                let dn = texts_import_done(l, &d);
                assert!(dn.contains("11") && dn.contains("22"), "{dn}");
                assert!(!texts_import_failed(l).is_empty());
                assert!(!texts_import_stale(l).is_empty());
                assert!(!texts_export_failed(l).is_empty());
                assert!(!texts_import_download_failed(l).is_empty());
                {
                    use crate::texts::ImportError as E;
                    for e in [
                        E::NotUtf8,
                        E::TooBig,
                        E::Syntax("s<".into()),
                        E::Version,
                        E::UnknownSlot("x<".into()),
                        E::UnknownKey {
                            slot: "help".into(),
                            key: "k<".into(),
                        },
                        E::Text {
                            slot: Slot::Help,
                            lang: Lang::En,
                            err: TextError::Empty,
                        },
                        E::Audience("a<".into()),
                    ] {
                        let line = import_error_line(l, &e);
                        assert!(!line.is_empty(), "{line}");
                        assert!(!line.contains("x<") && !line.contains("k<"), "{line}");
                    }
                }
            }
            assert!(!ask_client_name(l, true).is_empty());
            assert!(!ask_expiry(l).is_empty());
            assert!(!settings_title(l, true, true, true, true, true).is_empty());
            assert!(!backups_empty(l).is_empty());
            assert!(!backup_verifying(l).is_empty());
            assert!(!restore_done(l).is_empty());
            // карточка: имя экранируется
            let card = client_card(
                l,
                "a<b>",
                "🟢",
                "Активен",
                "10.0.0.2",
                "1 KB",
                "0 B",
                "никогда",
                "бессрочно",
            );
            assert!(card.contains("a&lt;b&gt;"));
            assert!(!card.contains("a<b>"));
            assert!(card.contains("🟢")); // цвет статуса передан напрямую (mark)

            assert!(!backup_auto_ok(l, "a<b>", "2.3 MB", 3, 5, 7, 1, Some("38.0 GB")).is_empty());
            assert!(backup_auto_ok(l, "a<b>", "2.3 MB", 3, 5, 7, 1, None).contains("&lt;b&gt;"));
            assert!(!backup_auto_failed(l, "boom", 3, "03.09.2026 03:00", None).is_empty());
            assert!(!backup_recovered(l, 4, "x").is_empty());

            assert!(!ask_backup_comment(l).is_empty());
            assert!(!comment_too_long(l, 200).is_empty());
            assert!(!backups_list_title(l, 5, 7, 1).is_empty());
            assert!(!installer_snapshots_label(l).is_empty());
            assert!(!backup_list_row(l, &sample_row).is_empty());
            assert!(!snapshot_row(l, &snap).is_empty());
            assert!(backup_card(l, &sample_row, Some(true)).contains("awgram_backup_T.tar.gz"));
            assert!(!backup_card(l, &sample_row, Some(false)).is_empty());
            assert!(!backup_card(l, &sample_row, None).is_empty());
            assert!(!installer_card_text(l, &snap).is_empty());
            assert!(!confirm_backup_delete(l, "n", Some("c")).is_empty());
            assert!(!backup_deleted(l).is_empty());
            assert!(!verify_result(l, true).is_empty() && !verify_result(l, false).is_empty());
            assert!(!comment_saved(l).is_empty());
            assert!(!pinned_toggled(l, true).is_empty());
            assert!(!unpin_first(l).is_empty());
            assert!(!confirm_restore(l, "n", true).is_empty());
            assert!(!restore_done_detail(l, true, true).is_empty());
            assert!(!restore_done_detail(l, true, false).is_empty());
            assert!(!restore_db_failed(l).is_empty());
            assert!(!ask_backup_upload(l).is_empty());
            assert!(!upload_processing(l).is_empty());
            assert!(!upload_not_a_file(l).is_empty());
            assert!(!upload_rejected(l, "r").is_empty());
            assert!(!upload_accepted(l, "n").is_empty());
            assert!(!backup_sched_title(
                l,
                &crate::store::BackupSchedule::default(),
                Some("x".into()),
                Some((3, "y".into()))
            )
            .is_empty());
            assert!(
                !backup_sched_title(l, &crate::store::BackupSchedule::default(), None, None)
                    .is_empty()
            );
            for p in [
                crate::store::Period::Off,
                crate::store::Period::Daily,
                crate::store::Period::Weekly,
                crate::store::Period::Monthly,
            ] {
                assert!(!btn_sched_period(l, p).is_empty());
            }
            assert!(!btn_sched_time(l, 3, 0).is_empty());
            assert!(!btn_sched_keep(l, 7).is_empty());
            assert!(!btn_sched_notify(l, true).is_empty());
            assert!(!btn_sched_db(l, false).is_empty());
            assert!(
                !format_error(l, &crate::backup::format::FormatError::NotInstallerArchive)
                    .is_empty()
            );
            // размер называется по-человечески, а не в байтах
            let too_large = format_error(
                l,
                &crate::backup::format::FormatError::TooLarge(30 * 1024 * 1024),
            );
            assert!(too_large.contains("30.0 MB"), "{too_large}");
            assert!(!error_text(l, &Error::BackupUnreadable("p".into())).is_empty());
        }
    }

    #[test]
    fn backup_unreadable_hint_names_installer_version() {
        // В hardened-режиме архив читается только с инсталлера v6.3.13+ и при ACL
        // от awgram-setup — подсказка называет обе причины.
        for l in [Lang::Ru, Lang::En] {
            let t = error_text(l, &Error::BackupUnreadable("p".into()));
            assert!(t.contains("v6.3.13"), "{t}");
            assert!(t.contains("awgram-setup"), "{t}");
        }
    }

    #[test]
    fn bad_expiry_hint_mentions_leading_zero() {
        // Срок с ведущим нулём бот отвергает сам (инсталлер с v6.4.0 его не принимает) —
        // подсказка называет причину и допустимый диапазон.
        assert!(bad_expiry(Lang::Ru).contains("ведущего нуля"));
        assert!(bad_expiry(Lang::Ru).contains("от 1 до 9999"));
        assert!(bad_expiry(Lang::En).contains("leading zero"));
        assert!(bad_expiry(Lang::En).contains("from 1 to 9999"));
    }

    #[test]
    fn backup_list_row_is_short_and_marks_pin() {
        fn sample_backup_row() -> crate::store::BackupRow {
            crate::store::BackupRow {
                name: "awgram_backup_T.tar.gz".into(),
                created_at: 1,
                kind: crate::store::BackupKind::Manual,
                actor: None,
                comment: Some("x".repeat(60)),
                pinned: true,
                size: 1,
                sha256: None,
                has_db: true,
                clients: Some(1),
                groups: Some(0),
            }
        }
        let mut r = sample_backup_row();
        assert!(backup_list_row(Lang::Ru, &r).contains('📌'));
        assert!(backup_list_row(Lang::Ru, &r).chars().count() <= 64);
        r.pinned = false;
        r.comment = None;
        assert!(!backup_list_row(Lang::En, &r).contains('📌'));
    }

    #[test]
    fn fmt_ts_is_local_dd_mm_yyyy() {
        let s = fmt_ts(Lang::Ru, 1_756_861_200);
        assert_eq!(s.len(), 16); // "03.09.2026 03:00"
        assert_eq!(&s[2..3], ".");
        assert_eq!(&s[10..11], " ");
    }

    #[test]
    fn status_label_mark_known_marks_translated() {
        assert_eq!(status_label_mark(Lang::Ru, "🟢"), "Онлайн");
        assert_eq!(status_label_mark(Lang::En, "🟢"), "Online");
        assert_eq!(status_label_mark(Lang::Ru, "🟡"), "Не подключался");
        assert_eq!(status_label_mark(Lang::En, "🟡"), "Never connected");
        assert_eq!(status_label_mark(Lang::Ru, "🔴"), "Оффлайн");
        assert_eq!(status_label_mark(Lang::En, "🔴"), "Offline");
    }

    #[test]
    fn client_exists_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            let msg = client_exists(l, "alice");
            assert!(!msg.is_empty());
            assert!(msg.contains("alice"));
        }
    }

    #[test]
    fn client_exists_escapes_html() {
        // Имя проходит validate_name (без <>), но html_escape не должен
        // давать двойное экранирование (&amp;amp;).
        let msg = client_exists(Lang::Ru, "alice");
        assert!(!msg.contains("&amp;amp;"));
    }

    #[test]
    fn error_text_covers_variants() {
        use crate::error::Error;
        for l in [Lang::Ru, Lang::En] {
            for e in [
                Error::Timeout,
                Error::Parse("x".into()),
                Error::ScriptFailed {
                    code: Some(1),
                    stderr: "secret".into(),
                },
                Error::Telegram("x".into()),
                Error::ClientExists("alice".into()),
            ] {
                let t = error_text(l, &e);
                assert!(!t.is_empty());
                assert!(!t.contains("secret")); // stderr не утекает
            }
        }
    }

    #[test]
    fn error_text_refused_is_nonempty_and_specific() {
        use crate::error::{Error, Refusal};
        let e = Error::Refused(Refusal::RollbackIncomplete);
        for l in [Lang::Ru, Lang::En] {
            assert_ne!(
                error_text(l, &e),
                error_text(l, &Error::Refused(Refusal::RolledBack))
            );
        }
        assert!(error_text(Lang::Ru, &Error::Refused(Refusal::PortBusy)).contains("занят"));
    }

    #[test]
    fn error_text_client_exists_is_specific() {
        use crate::error::Error;
        let e = Error::ClientExists("alice".into());
        assert!(error_text(Lang::Ru, &e).contains("существует"));
        assert!(error_text(Lang::En, &e).contains("exists"));
    }

    #[test]
    fn diagnose_strings_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_diagnose(l).is_empty());
            assert!(!diagnose_running(l).is_empty());
            let r = diagnose_result(l, "body <x>");
            assert!(r.contains("<pre>"));
            assert!(r.contains("&lt;x&gt;")); // вывод экранируется
        }
    }

    #[test]
    fn regen_strings_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_regen(l).is_empty());
            assert!(!regen_running(l).is_empty());
        }
    }

    #[test]
    fn btn_refresh_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_refresh(l).is_empty());
        }
    }

    #[test]
    fn regen_all_strings_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_regen_all(l).is_empty());
            assert!(!confirm_regen_all(l).is_empty());
            assert!(!btn_regen_all_go(l).is_empty());
            assert!(!btn_regen_all_routes(l).is_empty());
            assert!(!regen_all_running(l).is_empty());
            assert!(!regen_all_done(l).is_empty());
            assert!(!regen_all_partial(l).is_empty());
        }
    }

    #[test]
    fn backup_not_found_differs_from_client_not_found() {
        let ru_backup = backup_not_found(Lang::Ru);
        let en_backup = backup_not_found(Lang::En);
        let ru_client = not_found(Lang::Ru);
        let en_client = not_found(Lang::En);

        assert!(!ru_backup.is_empty());
        assert!(!en_backup.is_empty());
        assert!(ru_backup.contains("Бэкап"));
        assert!(en_backup.contains("Backup"));

        assert_ne!(ru_backup, ru_client);
        assert_ne!(en_backup, en_client);
    }

    #[test]
    fn error_text_covers_new_variants() {
        use crate::error::Error;
        for l in [Lang::Ru, Lang::En] {
            for e in [
                Error::ClientNotFound("ghost".into()),
                Error::RestoreRolledBack,
                Error::RestoreRollbackIncomplete,
            ] {
                let t = error_text(l, &e);
                assert!(!t.is_empty());
                assert!(!t.contains("ghost")); // имя не утекает
            }
        }
    }

    #[test]
    fn restore_rollback_incomplete_text_differs_from_rolled_back() {
        use crate::error::Error;
        for l in [Lang::Ru, Lang::En] {
            assert_ne!(
                error_text(l, &Error::RestoreRollbackIncomplete),
                error_text(l, &Error::RestoreRolledBack)
            );
        }
    }

    #[test]
    fn modify_strings_nonempty_both_langs() {
        use crate::vpn::validate::ModifyParam;
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_modify(l).is_empty());
            assert!(!ask_modify_param(l, ModifyParam::Keepalive).is_empty());
            assert!(!ask_modify_param(l, ModifyParam::Dns).is_empty());
            assert!(!modify_done(l, ModifyParam::Keepalive, "25").is_empty());
            assert!(!modify_param_label(l, ModifyParam::Keepalive).is_empty());
        }
    }

    #[test]
    fn restart_and_repair_strings_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_restart(l).is_empty());
            assert!(!btn_repair(l).is_empty());
            assert!(!confirm_restart(l).is_empty());
            assert!(!restart_done(l, true).is_empty());
            assert!(!restart_done(l, false).is_empty());
            assert!(!repair_result(l, 0).is_empty());
            assert!(!repair_result(l, 1).is_empty());
            assert!(!repair_result(l, 2).is_empty());
        }
    }

    #[test]
    fn block_ru_line_covers_all_cases() {
        use crate::vpn::wire::BlockRuState as B;
        let off = B::default();
        assert_eq!(
            block_ru_line(
                Lang::Ru,
                &B {
                    leftover: Some(false),
                    ..off.clone()
                }
            ),
            None
        );
        let on = B {
            enabled: true,
            in_force: Some(true),
            networks: Some(1234),
            ..off.clone()
        };
        assert!(block_ru_line(Lang::Ru, &on).unwrap().contains("1234"));
        assert!(block_ru_line(Lang::En, &on).unwrap().contains("1234"));
        let broken = B {
            enabled: true,
            in_force: Some(false),
            ..off.clone()
        };
        let t = block_ru_line(Lang::Ru, &broken).unwrap();
        assert!(t.contains("⚠️") && t.contains("не работает"), "{t}");
        assert!(block_ru_line(Lang::En, &broken)
            .unwrap()
            .contains("not working"));
        let unk = B {
            enabled: true,
            in_force: None,
            ..off.clone()
        };
        assert!(block_ru_line(Lang::Ru, &unk)
            .unwrap()
            .contains("не удалось проверить"));
        assert!(block_ru_line(Lang::En, &unk)
            .unwrap()
            .contains("could not verify"));
        let left = B {
            leftover: Some(true),
            ..off.clone()
        };
        assert!(block_ru_line(Lang::Ru, &left).unwrap().contains("Остатки"));
        assert!(block_ru_line(Lang::En, &left)
            .unwrap()
            .contains("Leftovers"));
        // Старый инсталлер: leftover и unverified отсутствуют — строки нет.
        assert_eq!(block_ru_line(Lang::Ru, &off), None);
        let lunk = B {
            leftover: None,
            unverified: Some("xtables-lock".into()),
            ..off
        };
        assert!(block_ru_line(Lang::Ru, &lunk)
            .unwrap()
            .contains("не удалось проверить остатки"));
        assert!(block_ru_line(Lang::En, &lunk)
            .unwrap()
            .contains("leftovers"));
    }

    #[test]
    fn check_card_shows_endpoint_and_exit() {
        use crate::vpn::wire::CheckReport;
        let r = CheckReport {
            endpoint: Some("1.2.3.4:443<b>".into()),
            exit_ip: Some("5.6.7.8".into()),
            ..Default::default()
        };
        let ru = check_card(Lang::Ru, &r);
        assert!(ru.contains("Вход: 1.2.3.4:443&lt;b&gt;"), "{ru}");
        assert!(ru.contains("Выход: 5.6.7.8"), "{ru}");
        let en = check_card(Lang::En, &r);
        assert!(en.contains("Entry:") && en.contains("Exit:"), "{en}");
        let none = check_card(Lang::Ru, &CheckReport::default());
        assert!(!none.contains("Вход") && !none.contains("Выход"));
        let empty = CheckReport {
            exit_ip: Some(String::new()),
            ..Default::default()
        };
        assert!(!check_card(Lang::Ru, &empty).contains("Выход"));
    }

    #[test]
    fn check_card_renders_status_emojis() {
        use crate::vpn::wire::CheckReport;
        let ok = CheckReport {
            ok: true,
            service: crate::vpn::wire::ServiceBlock {
                unit: "awg-quick@awg0".into(),
                active: true,
            },
            interface: crate::vpn::wire::InterfaceBlock {
                name: "awg0".into(),
                present: true,
                mtu: Some(1280),
                addresses: vec!["10.9.9.1/24".into()],
            },
            port: crate::vpn::wire::PortBlock {
                number: 39743,
                proto: "udp".into(),
                listening: true,
            },
            module: crate::vpn::wire::ModuleBlock { loaded: true },
            clients: crate::vpn::wire::ClientsBlock {
                total: 5,
                ..Default::default()
            },
            firewall: crate::vpn::wire::FirewallBlock {
                ufw_active: true,
                port_allowed: true,
            },
            protocol: None,
            protocol_error: None,
            endpoint: None,
            exit_ip: None,
            block_ru: None,
        };
        let text = check_card(Lang::Ru, &ok);
        assert!(text.contains("✅"));
        assert!(text.contains("39743"));
        assert!(text.contains("5"));

        let bad = CheckReport {
            ok: false,
            service: ok.service.clone(),
            ..ok.clone()
        };
        let bad_text = check_card(Lang::Ru, &bad);
        assert!(bad_text.contains("❌"));
    }

    #[test]
    fn check_card_shows_generation_when_installer_reports_it() {
        use crate::vpn::wire::CheckReport;
        let base = CheckReport {
            ok: true,
            ..Default::default()
        };
        // Инсталлер v5.36.0+: поколение по маркеру AWG_PROTOCOL.
        let gen31 = CheckReport {
            protocol: Some("3.1".into()),
            ..base.clone()
        };
        let ru = check_card(Lang::Ru, &gen31);
        assert!(ru.contains("Поколение") && ru.contains("3.1"), "{ru}");
        let en = check_card(Lang::En, &gen31);
        assert!(en.contains("generation") && en.contains("3.1"), "{en}");
        // Маркер не прочитан — предупреждение, а не молчание.
        let unreadable = CheckReport {
            protocol: None,
            protocol_error: Some("unreadable".into()),
            ..base.clone()
        };
        let ru = check_card(Lang::Ru, &unreadable);
        assert!(ru.contains("⚠️") && ru.contains("Поколение"), "{ru}");
        let en = check_card(Lang::En, &unreadable);
        assert!(en.contains("⚠️") && en.contains("generation"), "{en}");
        // Старый инсталлер без поля: строки поколения нет вовсе.
        assert!(!check_card(Lang::Ru, &base).contains("Поколение"));
        assert!(!check_card(Lang::En, &base).contains("generation"));
    }

    #[test]
    fn check_card_names_clients_in_both_folders() {
        use crate::vpn::wire::{CheckReport, ClientsBlock};
        // Инсталлер v6.6.0+: файлы клиента и в clients_dir, и в clients/.
        let r = CheckReport {
            ok: true,
            clients: ClientsBlock {
                total: 2,
                in_both_folders: vec!["alice".into(), "<b>".into()],
            },
            ..Default::default()
        };
        let ru = check_card(Lang::Ru, &r);
        assert!(
            ru.contains("⚠️") && ru.contains("alice") && ru.contains("&lt;b&gt;"),
            "{ru}"
        );
        assert!(ru.contains("двух папках"), "{ru}");
        let en = check_card(Lang::En, &r);
        assert!(en.contains("alice") && en.contains("both folders"), "{en}");
        // Поля нет (инсталлер старше) или список пуст — строки нет.
        let none = CheckReport {
            ok: true,
            ..Default::default()
        };
        assert!(!check_card(Lang::Ru, &none).contains("двух папках"));
        assert!(!check_card(Lang::En, &none).contains("both folders"));
    }

    #[test]
    fn bulk_strings_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!ask_bulk_prefix(l).is_empty());
            assert!(!ask_bulk_count(l).is_empty());
            assert!(!btn_bulk(l).is_empty());
            assert!(!bulk_creating(l).is_empty());
        }
    }

    #[test]
    fn bad_bulk_prefix_shows_actual_limit() {
        // Лимит зависит от slug-настройки — сообщение должно показывать
        // фактическую границу, а не захардкоженную.
        assert!(bad_bulk_prefix(Lang::Ru, 29).contains("29"));
        assert!(bad_bulk_prefix(Lang::En, 23).contains("23"));
    }

    #[test]
    fn routes_applied_line_shows_value_in_both_languages() {
        let ru = routes_applied_line(Lang::Ru, "10.0.0.0/8, fddd:2c4:2c4:2c4::/64");
        assert!(ru.contains("Маршруты"), "{ru}");
        assert!(ru.contains("10.0.0.0/8, fddd:2c4:2c4:2c4::/64"), "{ru}");
        let en = routes_applied_line(Lang::En, "10.0.0.0/8");
        assert!(en.contains("Routes"), "{en}");
        assert!(en.contains("10.0.0.0/8"), "{en}");
    }

    #[test]
    fn routes_applied_line_escapes_html() {
        let ru = routes_applied_line(Lang::Ru, "<b>");
        assert!(ru.contains("&lt;b&gt;"), "{ru}");
        assert!(!ru.contains("<b>"), "{ru}");
    }

    #[test]
    fn bulk_result_summary_created_only() {
        use crate::vpn::model::{AddResult, BulkResult};
        let res = BulkResult {
            created: vec![
                AddResult {
                    name: "a".into(),
                    conf_path: "/x".into(),
                    qr_path: "".into(),
                    uri: "".into(),
                    allowed_ips: None,
                },
                AddResult {
                    name: "b".into(),
                    conf_path: "/y".into(),
                    qr_path: "".into(),
                    uri: "".into(),
                    allowed_ips: None,
                },
            ],
            skipped: vec![],
        };
        let ru = bulk_result_summary(Lang::Ru, &res);
        let en = bulk_result_summary(Lang::En, &res);
        assert!(ru.contains("2"));
        assert!(en.contains("2"));
    }

    #[test]
    fn bulk_result_summary_with_skipped() {
        use crate::vpn::model::{AddResult, BulkResult, Skip, SkipReason};
        let res = BulkResult {
            created: vec![AddResult {
                name: "a".into(),
                conf_path: "/x".into(),
                qr_path: "".into(),
                uri: "".into(),
                allowed_ips: None,
            }],
            skipped: vec![Skip {
                name: "b".into(),
                reason: SkipReason::Exists,
            }],
        };
        let ru = bulk_result_summary(Lang::Ru, &res);
        assert!(ru.contains("1"));
        assert!(ru.contains("b"));
    }

    #[test]
    fn capacity_messages_nonempty_both_langs() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!capacity_insufficient(l, 4, 10).is_empty());
            assert!(!capacity_exhausted(l).is_empty());
            assert!(!capacity_unavailable(l).is_empty());
        }
    }

    #[test]
    fn deliver_toggle_buttons_nonempty() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_conf_toggle(l, true).is_empty());
            assert!(!btn_conf_toggle(l, false).is_empty());
            assert!(!btn_qr_toggle(l, true).is_empty());
            assert!(!btn_link_toggle(l, true).is_empty());
        }
    }

    #[test]
    fn card_artifact_buttons_nonempty() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!btn_card_qr(l).is_empty());
            assert!(!btn_card_link(l).is_empty());
            assert!(!btn_card_all(l).is_empty());
        }
    }

    #[test]
    fn artifact_missing_messages_nonempty() {
        for l in [Lang::Ru, Lang::En] {
            assert!(!qr_not_generated(l).is_empty());
            assert!(!link_unavailable(l).is_empty());
        }
    }

    #[test]
    fn clients_title_all_has_no_filter_label() {
        use crate::vpn::model::ClientFilter;
        // All → как clients_title, без пометки фильтра.
        let ru = clients_title_filtered(Lang::Ru, ClientFilter::All, None, 5, 10);
        let en = clients_title_filtered(Lang::En, ClientFilter::All, None, 5, 10);
        assert_eq!(ru, "👥 <b>Клиенты</b>:");
        assert_eq!(en, "👥 <b>Clients</b>:");
    }

    #[test]
    fn clients_title_filtered_shows_label_and_count() {
        use crate::vpn::model::ClientFilter;
        let ru = clients_title_filtered(Lang::Ru, ClientFilter::Online, None, 3, 10);
        assert!(ru.contains("🟢"));
        assert!(ru.contains("онлайн"));
        assert!(ru.contains("(3 из 10)"));
        let en = clients_title_filtered(Lang::En, ClientFilter::Never, None, 2, 8);
        assert!(en.contains("🟡"));
        assert!(en.contains("never"));
        assert!(en.contains("(2 of 8)"));
    }

    #[test]
    fn clients_title_filtered_shown_equals_total_drops_label() {
        use crate::vpn::model::ClientFilter;
        // Фильтр активен, но показаны все (напр. 3 из 3 онлайн) → без пометки.
        let ru = clients_title_filtered(Lang::Ru, ClientFilter::Online, None, 3, 3);
        assert_eq!(ru, "👥 <b>Клиенты</b>:");
    }

    #[test]
    fn clients_title_scoped_shows_group_and_count() {
        use crate::vpn::model::ClientFilter;
        // Групповой скоуп владельца обязан быть виден в заголовке даже при
        // фильтре «Все»: иначе список из одного клиента выглядит как «все
        // клиенты сервера» (реальный кейс: 1 показан, 4 на сервере).
        let ru = clients_title_filtered(Lang::Ru, ClientFilter::All, Some("family"), 1, 4);
        assert!(ru.contains("🗂 family"), "{ru}");
        assert!(ru.contains("(1 из 4)"), "{ru}");
        // Скоуп показывается и когда в группе все клиенты сервера.
        let full = clients_title_filtered(Lang::En, ClientFilter::All, Some("family"), 4, 4);
        assert!(full.contains("🗂 family"), "{full}");
        assert!(full.contains("(4 of 4)"), "{full}");
        // Скоуп + статус-фильтр — обе пометки.
        let both = clients_title_filtered(Lang::Ru, ClientFilter::Online, Some("family"), 1, 4);
        assert!(both.contains("🗂 family"), "{both}");
        assert!(both.contains("🟢 онлайн"), "{both}");
        // Имя группы экранируется (HTML parse mode).
        let esc = clients_title_filtered(Lang::Ru, ClientFilter::All, Some("<x>"), 1, 4);
        assert!(esc.contains("&lt;x&gt;"), "{esc}");
        // Без скоупа и без фильтра — прежний короткий заголовок.
        assert_eq!(
            clients_title_filtered(Lang::Ru, ClientFilter::All, None, 4, 4),
            "👥 <b>Клиенты</b>:"
        );
    }

    #[test]
    fn group_strings_bilingual_and_escaped() {
        for lang in [Lang::Ru, Lang::En] {
            assert!(!btn_groups(lang).is_empty());
            assert!(!ask_group_name(lang).is_empty());
            assert!(!slug_recommend(lang).is_empty());
        }
        // Имя с HTML-символами экранируется в карточках/сообщениях.
        assert!(group_created(Lang::Ru, "<x>").contains("&lt;x&gt;"));
        assert!(group_card(Lang::En, "<x>", 0, None, 0).contains("&lt;x&gt;"));
        // Квота: None → «безлимит», Some → число.
        assert!(group_card(Lang::Ru, "g", 1, Some(5), 1).contains('5'));
    }

    #[test]
    fn group_label_line_starts_on_new_line() {
        // Карточка клиента кончается строкой трафика без \n — строка группы
        // обязана сама начинаться с перевода строки, иначе приклеится к ней.
        for lang in [Lang::Ru, Lang::En] {
            assert!(group_label_line(lang, "g").starts_with('\n'));
        }
    }

    #[test]
    fn routes_title_truncates_long_current_value() {
        // Режим «Amnezia List» — сотня CIDR: заголовок обязан остаться коротким.
        let long = std::iter::repeat_n("10.0.0.0/8", 60)
            .collect::<Vec<_>>()
            .join(", ");
        let t = routes_title(
            Lang::Ru,
            "alice",
            Some(&long),
            Some(RoutePending::Routes("10.0.0.0/8")),
            RouteMode::Include,
        );
        assert!(
            t.chars().count() < 500,
            "заголовок слишком длинный: {}",
            t.chars().count()
        );
        assert!(t.contains('…'));
    }

    #[test]
    fn routes_title_escapes_name_and_reports_empty_selection() {
        let t = routes_title(Lang::Ru, "<x>", None, None, RouteMode::Include);
        assert!(t.contains("&lt;x&gt;"));
        assert!(t.contains("Ничего не выбрано"));
        let en = routes_title(Lang::En, "a", None, None, RouteMode::Include);
        assert!(en.contains("Nothing selected"));
    }

    #[test]
    fn routes_title_shows_current_and_pending() {
        let t = routes_title(
            Lang::Ru,
            "a",
            Some("0.0.0.0/0"),
            Some(RoutePending::Routes("10.0.0.0/8")),
            RouteMode::Include,
        );
        assert!(t.contains("Сейчас"));
        assert!(t.contains("Будет"));
        assert!(t.contains("10.0.0.0/8"));
    }

    #[test]
    fn routes_title_exclude_pending_is_a_summary_not_a_cidr_dump() {
        let t = routes_title(
            Lang::Ru,
            "a",
            None,
            Some(RoutePending::AllExcept("10.0.0.0/8, 192.168.1.0/24")),
            RouteMode::Exclude,
        );
        assert!(t.contains("всё, кроме"), "{t}");
        assert!(t.contains("<code>10.0.0.0/8, 192.168.1.0/24</code>"), "{t}");
        assert!(!t.contains("0.0.0.0/5"), "{t}");
        let en = routes_title(
            Lang::En,
            "a",
            None,
            Some(RoutePending::AllExcept("10.0.0.0/8")),
            RouteMode::Exclude,
        );
        assert!(en.contains("all except"), "{en}");
    }

    #[test]
    fn routes_title_hints_which_mode_is_active() {
        let inc = routes_title(Lang::Ru, "a", None, None, RouteMode::Include);
        assert!(inc.contains("Ничего не выбрано"));
        let exc = routes_title(Lang::Ru, "a", None, None, RouteMode::Exclude);
        assert!(exc.contains("исключ"), "{exc}");
        assert!(exc.contains("Ничего не выбрано"), "{exc}");
    }

    #[test]
    fn net_results_texts() {
        use crate::vpn::wire::{BlockRuOut, BlockRuState, ExitIpOut, PortOut};
        use crate::vpn::BlockRuOp;
        let port = |changed, regenerated, failed| PortOut {
            ok: None,
            old: 51820,
            new: 443,
            changed,
            regenerated,
            failed,
        };
        for l in [Lang::Ru, Lang::En] {
            assert!(port_result(l, &port(false, None, None)).contains("443"));
            let partial = port_result(l, &port(true, Some(3), Some(1)));
            assert!(partial.contains('3') && partial.contains('1'), "{partial}");
            assert!(partial.starts_with("⚠️"), "{partial}");
            assert!(port_result(l, &port(true, Some(4), Some(0))).starts_with("✅"));
        }
        let ru = port_result(Lang::Ru, &port(true, Some(3), Some(1)));
        assert!(ru.contains("перевыпущено 3, не удалось 1"), "{ru}");

        let off = ExitIpOut {
            ok: Some(true),
            exit_ip: String::new(),
            changed: true,
        };
        assert!(exit_ip_result(Lang::Ru, &off).contains("выключен"));
        let on = ExitIpOut {
            exit_ip: "198.51.100.2<".into(),
            changed: false,
            ..off
        };
        let ru = exit_ip_result(Lang::Ru, &on);
        assert!(
            ru.contains("198.51.100.2&lt;") && ru.contains("без изменений"),
            "{ru}"
        );

        let out = BlockRuOut {
            state: BlockRuState {
                enabled: true,
                in_force: Some(true),
                networks: Some(12),
                ..BlockRuState::default()
            },
            changed: Some(true),
        };
        let ru = block_ru_result(Lang::Ru, BlockRuOp::On, &out, "/root/awg/block-ru.extra<");
        assert!(ru.contains("12 сетей") && ru.contains("Изменено"), "{ru}");
        assert!(
            ru.contains("<code>/root/awg/block-ru.extra&lt;</code>"),
            "{ru}"
        );
        let upd = block_ru_result(Lang::En, BlockRuOp::Update, &out, "/x");
        assert!(
            !upd.contains("/x"),
            "подсказка — только после включения: {upd}"
        );
        let gone = BlockRuOut {
            state: BlockRuState::default(),
            changed: Some(false),
        };
        let ru = block_ru_result(Lang::Ru, BlockRuOp::Off, &gone, "/x");
        assert!(
            ru.contains("выключен") && ru.contains("Без изменений"),
            "{ru}"
        );
    }

    #[test]
    fn net_confirm_texts() {
        let ru = confirm_port(Lang::Ru, 51820, 443);
        assert!(
            ru.contains("перевыпущены") && ru.contains("файрвол"),
            "{ru}"
        );
        let en = confirm_exit_ip(Lang::En, Some("1.2.3.4<"));
        assert!(en.contains("1.2.3.4&lt;") && en.contains("restart"), "{en}");
        assert!(confirm_exit_ip(Lang::Ru, None).contains("перезапустится"));
    }
}
