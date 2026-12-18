//! Настраиваемые тексты бота: слоты, проверка разметки и подстановки.
//! Без Telegram: тексты читаются из `Store`, отправляют их вызывающие.

use serde::{Deserialize, Serialize};

use crate::i18n::{fmt_date, html_escape, no_end_date, Lang};
use crate::store::Store;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    ServiceName,
    Welcome,
    Motd,
    ConfigNote,
    Support,
    RenewNote,
    Help,
    Denied,
}

impl Slot {
    pub const ALL: [Slot; 8] = [
        Slot::ServiceName,
        Slot::Welcome,
        Slot::Motd,
        Slot::ConfigNote,
        Slot::Support,
        Slot::RenewNote,
        Slot::Help,
        Slot::Denied,
    ];

    /// Ключ слота в хранилище (`text:{key}:{ru|en}`).
    pub fn key(self) -> &'static str {
        match self {
            Slot::ServiceName => "service_name",
            Slot::Welcome => "welcome",
            Slot::Motd => "motd",
            Slot::ConfigNote => "config_note",
            Slot::Support => "support",
            Slot::RenewNote => "renew_note",
            Slot::Help => "help",
            Slot::Denied => "denied",
        }
    }

    pub fn from_key(k: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|s| s.key() == k)
    }

    /// Лимит видимых символов (по худшему случаю подстановок).
    pub fn limit(self) -> usize {
        match self {
            Slot::ServiceName => 32,
            Slot::Welcome => 1000,
            Slot::Motd => 600,
            Slot::ConfigNote => 1500,
            Slot::Support => 200,
            Slot::RenewNote => 600,
            Slot::Help => 3000,
            Slot::Denied => 600,
        }
    }

    /// Простой текст: без тегов, одна строка.
    pub fn plain(self) -> bool {
        matches!(self, Slot::ServiceName | Slot::Support)
    }

    /// Подстановки, доступные в слоте.
    pub fn vars(self) -> &'static [Var] {
        match self {
            Slot::ServiceName => &[],
            Slot::Support => &[Var::Service],
            Slot::Welcome => &[Var::Service, Var::Support, Var::Name, Var::Limit, Var::Date],
            Slot::RenewNote => &[Var::Service, Var::Support, Var::Date],
            Slot::Motd | Slot::ConfigNote | Slot::Help | Slot::Denied => {
                &[Var::Service, Var::Support]
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Var {
    Service,
    Support,
    Name,
    Limit,
    Date,
}

impl Var {
    const ALL: [Var; 5] = [Var::Service, Var::Support, Var::Name, Var::Limit, Var::Date];

    pub fn token(self) -> &'static str {
        match self {
            Var::Service => "{service}",
            Var::Support => "{support}",
            Var::Name => "{name}",
            Var::Limit => "{limit}",
            Var::Date => "{date}",
        }
    }

    /// Наибольшая видимая длина подставляемого значения.
    pub fn max_len(self) -> usize {
        match self {
            Var::Service => 32,
            Var::Support => 200,
            Var::Name => 64,
            Var::Limit => 2,
            Var::Date => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LangMode {
    #[default]
    Both,
    Ru,
    En,
}

impl LangMode {
    pub fn forced(self) -> Option<Lang> {
        match self {
            LangMode::Both => None,
            LangMode::Ru => Some(Lang::Ru),
            LangMode::En => Some(Lang::En),
        }
    }

    pub fn next(self) -> LangMode {
        match self {
            LangMode::Both => LangMode::Ru,
            LangMode::Ru => LangMode::En,
            LangMode::En => LangMode::Both,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextError {
    Empty,
    TooLong { len: usize, limit: usize },
    MultiLine,
    BadTag(String),
    Unbalanced,
    BadLink(String),
    Unescaped,
}

const ENTITIES: [&str; 4] = ["&lt;", "&gt;", "&amp;", "&quot;"];
const LINK_SCHEMES: [&str; 3] = ["http://", "https://", "tg://"];

/// Обратное к экранированию: `&lt; &gt; &quot; &amp;` -> символы.
/// `&amp;` разбирается последним, чтобы `&amp;lt;` дало `&lt;`, а не `<`.
pub fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

/// Экранирование значения: `html_escape` плюс `"`, чтобы значение
/// внутри `href="…"` не ломало атрибут.
fn escape_value(s: &str) -> String {
    html_escape(s).replace('"', "&quot;")
}

/// Убирает теги `<tg-emoji …>` и `</tg-emoji>`, оставляя внутренний текст.
fn drop_emoji_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let is_emoji = tail.starts_with("</tg-emoji>")
            || (tail.starts_with("<tg-emoji")
                && tail[9..].starts_with(|c: char| c == '>' || c.is_whitespace()));
        match tail.find('>') {
            Some(end) if is_emoji => rest = &tail[end + 1..],
            _ => {
                out.push('<');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Снимает все теги (для простых слотов). Одиночный `<` без `>` остаётся.
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        match rest[i..].find('>') {
            Some(end) => rest = &rest[i + end + 1..],
            None => {
                out.push('<');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Проверяет, что каждый `&` в `s` начинает допустимую сущность.
fn entities_ok(s: &str) -> bool {
    s.match_indices('&')
        .all(|(i, _)| ENTITIES.iter().any(|e| s[i..].starts_with(e)))
}

fn check_href(attrs: &str) -> Result<(), TextError> {
    let value = attrs
        .strip_prefix("href=\"")
        .and_then(|r| r.strip_suffix('"'))
        .filter(|v| !v.contains('"'))
        .ok_or_else(|| TextError::BadLink(attrs.to_string()))?;
    if !entities_ok(value) || value.contains('<') || value.contains('>') {
        return Err(TextError::Unescaped);
    }
    let plain = unescape(value).trim().to_ascii_lowercase();
    let ok = LINK_SCHEMES
        .iter()
        .any(|sc| plain.strip_prefix(sc).is_some_and(|r| !r.is_empty()));
    if ok {
        Ok(())
    } else {
        Err(TextError::BadLink(value.to_string()))
    }
}

fn check_attrs(name: &str, attrs: &str) -> Result<(), TextError> {
    match name {
        "a" => check_href(attrs),
        "pre" | "code" => {
            let ok = attrs.is_empty()
                || attrs
                    .strip_prefix("class=\"language-")
                    .and_then(|r| r.strip_suffix('"'))
                    .is_some_and(|l| {
                        !l.is_empty()
                            && l.chars()
                                .all(|c| c.is_ascii_alphanumeric() || "_+#-".contains(c))
                    });
            if ok {
                Ok(())
            } else {
                Err(TextError::BadTag(name.to_string()))
            }
        }
        "blockquote" if attrs == "expandable" || attrs.is_empty() => Ok(()),
        "b" | "i" | "u" | "s" | "tg-spoiler" if attrs.is_empty() => Ok(()),
        _ => Err(TextError::BadTag(name.to_string())),
    }
}

const TAGS: [&str; 9] = [
    "b",
    "i",
    "u",
    "s",
    "code",
    "pre",
    "a",
    "blockquote",
    "tg-spoiler",
];

/// Ручной сканер разметки: белый список, атрибуты, вложенность, экранирование.
/// Возвращает нормализованный текст: имена тегов приводятся к нижнему регистру.
fn validate_markup(s: &str) -> Result<String, TextError> {
    let mut out = String::with_capacity(s.len());
    let mut stack: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().unwrap_or_default();
        match c {
            '>' => return Err(TextError::Unescaped),
            '&' => {
                let e = ENTITIES
                    .iter()
                    .find(|e| rest.starts_with(**e))
                    .ok_or(TextError::Unescaped)?;
                out.push_str(e);
                i += e.len();
            }
            '<' => {
                let end = rest.find('>').ok_or(TextError::Unescaped)?;
                let inner = &rest[1..end];
                let (closing, body) = match inner.strip_prefix('/') {
                    Some(b) => (true, b),
                    None => (false, inner),
                };
                if !body.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    return Err(TextError::Unescaped);
                }
                let (name, attrs) = match body.split_once(char::is_whitespace) {
                    Some((n, a)) => (n, a.trim()),
                    None => (body, ""),
                };
                let lower = name.to_ascii_lowercase();
                let name = TAGS
                    .iter()
                    .find(|t| **t == lower)
                    .ok_or_else(|| TextError::BadTag(name.to_string()))?;
                if closing {
                    if !attrs.is_empty() {
                        return Err(TextError::BadTag((*name).to_string()));
                    }
                    if stack.pop() != Some(*name) {
                        return Err(TextError::Unbalanced);
                    }
                } else {
                    check_attrs(name, attrs)?;
                    stack.push(name);
                }
                out.push('<');
                if closing {
                    out.push('/');
                }
                out.push_str(name);
                if !attrs.is_empty() {
                    out.push(' ');
                    out.push_str(attrs);
                }
                out.push('>');
                i += end + 1;
            }
            _ => {
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    if stack.is_empty() {
        Ok(out)
    } else {
        Err(TextError::Unbalanced)
    }
}

/// Видимая длина в единицах UTF-16 (так считает Telegram): без тегов,
/// сущность = 1, подстановка = её максимум. Второе — есть ли видимый не пробел.
fn visible(slot: Slot, html: &str, vars: bool) -> (usize, bool) {
    let mut count = 0;
    let mut any = false;
    let mut in_tag = false;
    let mut i = 0;
    while i < html.len() {
        let rest = &html[i..];
        let c = rest.chars().next().unwrap_or_default();
        if in_tag {
            in_tag = c != '>';
            i += c.len_utf8();
            continue;
        }
        if c == '<' && rest.contains('>') {
            in_tag = true;
            i += 1;
            continue;
        }
        if c == '&' {
            if let Some(e) = ENTITIES.iter().find(|e| rest.starts_with(**e)) {
                count += 1;
                any = true;
                i += e.len();
                continue;
            }
        }
        if vars && c == '{' {
            if let Some(v) = slot.vars().iter().find(|v| rest.starts_with(v.token())) {
                count += v.max_len();
                any = true;
                i += v.token().len();
                continue;
            }
        }
        count += c.len_utf16();
        any |= !c.is_whitespace();
        i += c.len_utf8();
    }
    (count, any)
}

/// Видимая длина (в единицах UTF-16) по худшему случаю подстановок.
pub fn worst_len(slot: Slot, html: &str) -> usize {
    visible(slot, html, true).0
}

/// Приводит и проверяет текст слота; возвращает то, что хранится.
pub fn normalize(slot: Slot, html: &str) -> Result<String, TextError> {
    let text = drop_emoji_tags(html.trim());
    let text = if slot.plain() {
        let t = escape_value(&unescape(&strip_tags(&text)));
        let t = t.trim().to_string();
        if t.contains('\n') || t.contains('\r') {
            return Err(TextError::MultiLine);
        }
        t
    } else {
        validate_markup(&text)?
    };
    if !visible(slot, &text, false).1 {
        return Err(TextError::Empty);
    }
    let len = worst_len(slot, &text);
    if len > slot.limit() {
        return Err(TextError::TooLong {
            len,
            limit: slot.limit(),
        });
    }
    Ok(text)
}

#[derive(Default)]
pub struct Vars<'a> {
    pub service: &'a str,
    pub support: &'a str,
    pub name: Option<&'a str>,
    pub limit: Option<i64>,
    pub date: Option<&'a str>,
}

impl Vars<'_> {
    fn value(&self, v: Var) -> String {
        match v {
            Var::Service => escape_value(self.service),
            Var::Support => escape_value(self.support),
            Var::Name => escape_value(truncate_utf16(
                self.name.unwrap_or_default(),
                Var::Name.max_len(),
            )),
            Var::Limit => self.limit.map(|l| l.to_string()).unwrap_or_default(),
            Var::Date => escape_value(self.date.unwrap_or_default()),
        }
    }
}

/// Начало `s` не длиннее `max` единиц UTF-16, по границе символа.
fn truncate_utf16(s: &str, max: usize) -> &str {
    let mut units = 0;
    for (i, c) in s.char_indices() {
        units += c.len_utf16();
        if units > max {
            return &s[..i];
        }
    }
    s
}

/// Подставляет значения за один проход (значения не пересканируются).
/// Трогает только подстановки, разрешённые в слоте.
pub fn fill(slot: Slot, html: &str, v: &Vars) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let hit = Var::ALL
            .into_iter()
            .find(|x| slot.vars().contains(x) && rest.starts_with(x.token()));
        match hit {
            Some(x) => {
                out.push_str(&v.value(x));
                rest = &rest[x.token().len()..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Кому показывать объявление.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    #[default]
    All,
    Users,
    Admins,
}

impl Audience {
    pub fn next(self) -> Audience {
        match self {
            Audience::All => Audience::Users,
            Audience::Users => Audience::Admins,
            Audience::Admins => Audience::All,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Audience::All => "all",
            Audience::Users => "users",
            Audience::Admins => "admins",
        }
    }
    pub fn parse(s: &str) -> Option<Audience> {
        [Audience::All, Audience::Users, Audience::Admins]
            .into_iter()
            .find(|a| a.as_str() == s)
    }
}

/// Параметры объявления: аудитория и срок (unix-время, `None` — бессрочно).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MotdMeta {
    #[serde(default)]
    pub audience: Audience,
    #[serde(default)]
    pub expires_at: Option<i64>,
}

/// Название сервиса, пока владелец не задал своё.
pub const DEFAULT_SERVICE: &str = "AmneziaWG";

/// Текст слота на языке `want` с правилом пустого языка (хранится как есть).
fn resolve(store: &Store, slot: Slot, want: Lang) -> Option<String> {
    let ru = store.text(slot, Lang::Ru);
    let en = store.text(slot, Lang::En);
    pick(want, ru.as_deref(), en.as_deref()).map(|(t, _)| t.to_string())
}

/// Значения `{service}` и `{support}` для человека с языком `lang`, без
/// экранирования (`fill` экранирует сам). В поддержке уже подставлено
/// `{service}` — так её видят и в системных строках, и в предпросмотре.
pub fn service_and_support(store: &Store, lang: Lang) -> (String, String) {
    // Простые слоты хранятся уже экранированными: разворачиваем, чтобы
    // символы экранировались ровно один раз.
    let service = resolve(store, Slot::ServiceName, lang)
        .map(|s| unescape(&s))
        .unwrap_or_else(|| DEFAULT_SERVICE.to_string());
    let support = resolve(store, Slot::Support, lang)
        .map(|s| {
            let v = Vars {
                service: &service,
                ..Default::default()
            };
            unescape(&fill(Slot::Support, &s, &v))
        })
        .unwrap_or_default();
    (service, support)
}

/// Готовый к отправке HTML слота для человека с языком `lang` (с правилом пустого языка).
/// `None` — слот не задан или после подстановок в нём нет видимого текста
/// (пустое сообщение Telegram не примет; вызывающий берёт системный текст).
pub fn render(
    store: &Store,
    slot: Slot,
    lang: Lang,
    name: Option<&str>,
    limit: Option<i64>,
    date: Option<&str>,
) -> Option<String> {
    let html = resolve(store, slot, lang)?;
    let (service, support) = service_and_support(store, lang);
    let vars = Vars {
        service: &service,
        support: &support,
        name,
        limit,
        date,
    };
    let out = fill(slot, &html, &vars);
    visible(slot, &out, false).1.then_some(out)
}

/// Свои тексты владельца для системных сообщений: контакт поддержки и приписка
/// о продлении (с подстановкой даты окончания доступа или слова «бессрочно»).
/// Оба уже экранированный HTML; `None` — слот не задан.
pub fn support_and_renew(
    store: &Store,
    lang: Lang,
    expires_at: Option<i64>,
) -> (Option<String>, Option<String>) {
    let support = render(store, Slot::Support, lang, None, None, None);
    let date = expires_at.map_or_else(|| no_end_date(lang), fmt_date);
    let renew = render(store, Slot::RenewNote, lang, None, None, Some(&date));
    (support, renew)
}

/// Объявление для зрителя: None, если не задано, истекло или не его аудитория.
pub fn active_motd(
    store: &Store,
    lang: Lang,
    is_user: bool,
    is_admin: bool,
    now: i64,
) -> Option<String> {
    let meta = store.motd_meta();
    if meta.expires_at.is_some_and(|t| t <= now) {
        return None;
    }
    let seen = match meta.audience {
        Audience::All => is_user || is_admin,
        Audience::Users => is_user,
        Audience::Admins => is_admin,
    };
    if !seen {
        return None;
    }
    render(store, Slot::Motd, lang, None, None, None)
}

/// Правило пустого языка: свой язык, иначе другой.
pub fn pick<'a>(want: Lang, ru: Option<&'a str>, en: Option<&'a str>) -> Option<(&'a str, Lang)> {
    let (own, other) = match want {
        Lang::Ru => ((ru, Lang::Ru), (en, Lang::En)),
        Lang::En => ((en, Lang::En), (ru, Lang::Ru)),
    };
    own.0
        .map(|t| (t, own.1))
        .or_else(|| other.0.map(|t| (t, other.1)))
}

// --- выгрузка и загрузка файлом ---

/// Имя выгружаемого файла.
pub const EXPORT_FILE: &str = "awgram-texts.toml";
/// Наибольший размер загружаемого файла.
pub const IMPORT_MAX_BYTES: usize = 64 * 1024;

/// Одна правка из файла: `html == None` — очистить язык слота.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportItem {
    pub slot: Slot,
    pub lang: Lang,
    pub html: Option<String>,
}

/// Разобранный и проверенный файл: правки и аудитория объявления (если есть).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Import {
    pub items: Vec<ImportItem>,
    pub audience: Option<Audience>,
}

/// Проблема в загруженном файле.
#[derive(Debug, PartialEq, Eq)]
pub enum ImportError {
    NotUtf8,
    TooBig,
    Syntax(String),
    Version,
    UnknownSlot(String),
    UnknownKey {
        slot: String,
        key: String,
    },
    Text {
        slot: Slot,
        lang: Lang,
        err: TextError,
    },
    Audience(String),
}

/// Итог сравнения файла с текущими текстами.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportDiff {
    pub changed: usize,
    pub cleared: usize,
    pub same: usize,
}

const FILE_LANGS: [(Lang, &str); 2] = [(Lang::Ru, "ru"), (Lang::En, "en")];
const AUDIENCE_KEY: &str = "audience";

/// TOML-строка значения (многострочное — тройными кавычками, как решит `toml`).
fn toml_str(s: &str) -> String {
    toml::Value::String(s.to_string()).to_string()
}

/// Все слоты на обоих языках (незаданные — `""`) и аудитория объявления.
/// Срок объявления и режим языков в файл не входят.
pub fn export_toml(store: &Store) -> String {
    let mut out = String::from("version = 1\n");
    for slot in Slot::ALL {
        out.push_str(&format!("\n[{}]\n", slot.key()));
        for (l, key) in FILE_LANGS {
            let text = store.text(slot, l).unwrap_or_default();
            out.push_str(&format!("{key} = {}\n", toml_str(&text)));
        }
        if slot == Slot::Motd {
            let a = store.motd_meta().audience;
            out.push_str(&format!("{AUDIENCE_KEY} = {}\n", toml_str(a.as_str())));
        }
    }
    out
}

/// Разбор и проверка файла целиком. Любая ошибка — отказ; ошибки собираются все.
pub fn parse_toml(bytes: &[u8]) -> Result<Import, Vec<ImportError>> {
    if bytes.len() > IMPORT_MAX_BYTES {
        return Err(vec![ImportError::TooBig]);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| vec![ImportError::NotUtf8])?;
    // Блокноты Windows дописывают BOM в начало — он не часть файла.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut table: toml::Table =
        toml::from_str(text).map_err(|e| vec![ImportError::Syntax(e.to_string())])?;
    // Неизвестная версия — другой формат: остальное не проверяем.
    match table.remove("version") {
        Some(toml::Value::Integer(1)) => {}
        _ => return Err(vec![ImportError::Version]),
    }
    let mut errors = Vec::new();
    let mut imp = Import::default();
    for key in table.keys().filter(|k| Slot::from_key(k).is_none()) {
        errors.push(ImportError::UnknownSlot(key.clone()));
    }
    for slot in Slot::ALL {
        let Some(value) = table.get(slot.key()) else {
            continue;
        };
        let Some(section) = value.as_table() else {
            errors.push(ImportError::Syntax(format!(
                "`{}` must be a table",
                slot.key()
            )));
            continue;
        };
        parse_section(slot, section, &mut imp, &mut errors);
    }
    if errors.is_empty() {
        Ok(imp)
    } else {
        Err(errors)
    }
}

/// Таблица одного слота: языки (в порядке ru, en) и аудитория у объявления.
fn parse_section(
    slot: Slot,
    section: &toml::Table,
    imp: &mut Import,
    errors: &mut Vec<ImportError>,
) {
    let known = |k: &str| {
        FILE_LANGS.iter().any(|(_, key)| *key == k) || (slot == Slot::Motd && k == AUDIENCE_KEY)
    };
    for key in section.keys().filter(|k| !known(k)) {
        errors.push(ImportError::UnknownKey {
            slot: slot.key().to_string(),
            key: key.clone(),
        });
    }
    for (l, key) in FILE_LANGS {
        let Some(value) = section.get(key) else {
            continue;
        };
        let Some(raw) = value.as_str() else {
            errors.push(ImportError::Syntax(format!(
                "`{}.{key}` must be a string",
                slot.key()
            )));
            continue;
        };
        if raw.is_empty() {
            imp.items.push(ImportItem {
                slot,
                lang: l,
                html: None,
            });
            continue;
        }
        match normalize(slot, raw) {
            Ok(html) => imp.items.push(ImportItem {
                slot,
                lang: l,
                html: Some(html),
            }),
            Err(err) => errors.push(ImportError::Text { slot, lang: l, err }),
        }
    }
    if slot == Slot::Motd {
        if let Some(value) = section.get(AUDIENCE_KEY) {
            match value.as_str().and_then(Audience::parse) {
                Some(a) => imp.audience = Some(a),
                None => errors.push(ImportError::Audience(
                    value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_string),
                )),
            }
        }
    }
}

/// Что сделает применение файла: сколько изменится, очистится и останется прежним.
/// Смена аудитории объявления считается изменением.
pub fn import_diff(store: &Store, imp: &Import) -> ImportDiff {
    let mut d = ImportDiff {
        changed: 0,
        cleared: 0,
        same: 0,
    };
    for item in &imp.items {
        let current = store.text(item.slot, item.lang);
        match (&item.html, current) {
            (None, Some(_)) => d.cleared += 1,
            (Some(new), Some(old)) if *new == old => d.same += 1,
            (None, None) => d.same += 1,
            (Some(_), _) => d.changed += 1,
        }
    }
    if let Some(a) = imp.audience {
        if a == store.motd_meta().audience {
            d.same += 1;
        } else {
            d.changed += 1;
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn store() -> Store {
        Store::open_in_memory()
    }

    const LANGS: [Lang; 2] = [Lang::Ru, Lang::En];

    #[test]
    fn export_import_roundtrip_is_identity() {
        let a = store();
        let set = |slot, l, raw: &str| {
            assert!(a.set_text(slot, l, &normalize(slot, raw).unwrap()));
        };
        set(Slot::ServiceName, Lang::Ru, "Nord \"VPN\" 'x' & co");
        set(
            Slot::Welcome,
            Lang::Ru,
            "Привет, {name}!\n\nСтрока «2» 🔥\n\"\"\" ''' \\ \t табы",
        );
        set(
            Slot::Welcome,
            Lang::En,
            "<b>Hi</b> <a href=\"https://x.io/?a=1&amp;b=2\">x</a>",
        );
        set(Slot::Help, Lang::En, "line1\r\nline2\n<pre>code</pre>");
        set(
            Slot::Motd,
            Lang::En,
            "<tg-spoiler>s</tg-spoiler> &lt;tag&gt;",
        );
        a.set_motd_meta(&MotdMeta {
            audience: Audience::Users,
            expires_at: None,
        });
        let file = export_toml(&a);
        let imp = parse_toml(file.as_bytes()).unwrap();
        let b = store();
        assert!(b.apply_texts_import(&imp));
        for slot in Slot::ALL {
            for l in LANGS {
                assert_eq!(b.text(slot, l), a.text(slot, l), "{slot:?} {l:?}\n{file}");
            }
        }
        assert_eq!(b.motd_meta().audience, Audience::Users);
        let d = import_diff(&a, &imp);
        assert_eq!((d.changed, d.cleared), (0, 0), "{d:?}");
        // Все слоты в порядке Slot::ALL, у каждого оба языка.
        let mut at = 0;
        for slot in Slot::ALL {
            let i = file[at..].find(&format!("[{}]", slot.key())).unwrap() + at;
            at = i;
        }
        assert!(file.starts_with("version = 1\n"), "{file}");
    }

    #[test]
    fn export_never_contains_expiry_or_mode() {
        let s = store();
        s.set_motd_meta(&MotdMeta {
            audience: Audience::Admins,
            expires_at: Some(1_700_000_000),
        });
        s.set_lang_mode(LangMode::Ru);
        let file = export_toml(&s);
        assert!(!file.contains("expires"), "{file}");
        assert!(!file.contains("languages"), "{file}");
        assert!(file.contains("audience = \"admins\""), "{file}");
    }

    #[test]
    fn missing_key_untouched_empty_clears() {
        let s = store();
        s.set_text(Slot::Welcome, Lang::Ru, "р");
        s.set_text(Slot::Welcome, Lang::En, "e");
        s.set_text(Slot::Help, Lang::Ru, "h");
        let imp = parse_toml(b"version = 1\n[welcome]\nru = \"\"\n").unwrap();
        assert!(s.apply_texts_import(&imp));
        assert_eq!(s.text(Slot::Welcome, Lang::Ru), None);
        assert_eq!(s.text(Slot::Welcome, Lang::En).as_deref(), Some("e"));
        assert_eq!(s.text(Slot::Help, Lang::Ru).as_deref(), Some("h"));
    }

    #[test]
    fn parse_stores_normalised_text() {
        let imp = parse_toml(b"version = 1\n[help]\nen = \"  <B>x</B>  \"\n").unwrap();
        assert_eq!(
            imp.items,
            vec![ImportItem {
                slot: Slot::Help,
                lang: Lang::En,
                html: Some("<b>x</b>".into())
            }]
        );
        assert_eq!(imp.audience, None);
    }

    #[test]
    fn parse_rejects_bad_inputs() {
        assert_eq!(parse_toml(&[0xff, 0xfe]), Err(vec![ImportError::NotUtf8]));
        assert_eq!(
            parse_toml(&vec![b' '; IMPORT_MAX_BYTES + 1]),
            Err(vec![ImportError::TooBig])
        );
        assert!(matches!(
            parse_toml(b"version = 1\n[motd").unwrap_err()[0],
            ImportError::Syntax(_)
        ));
        assert_eq!(
            parse_toml(b"[motd]\nru = \"x\"").unwrap_err(),
            vec![ImportError::Version]
        );
        assert_eq!(
            parse_toml(b"version = 2").unwrap_err(),
            vec![ImportError::Version]
        );
        assert_eq!(
            parse_toml(b"version = 1\n[nope]\nru = \"x\"").unwrap_err(),
            vec![ImportError::UnknownSlot("nope".into())]
        );
    }

    #[test]
    fn parse_accepts_bom_and_rejects_wrong_types() {
        assert!(parse_toml("\u{feff}version = 1\n".as_bytes()).is_ok());
        assert!(matches!(
            parse_toml(b"version = \"1\"").unwrap_err()[..],
            [ImportError::Version]
        ));
        assert!(matches!(
            parse_toml(b"version = 1\nhelp = \"x\"").unwrap_err()[..],
            [ImportError::Syntax(_)]
        ));
        assert!(matches!(
            parse_toml(b"version = 1\n[help]\nru = 5").unwrap_err()[..],
            [ImportError::Syntax(_)]
        ));
    }

    #[test]
    fn parse_collects_all_text_errors() {
        let file = b"version = 1\n[help]\nen = \"<b>x\"\n[denied]\nru = \"a < b\"\nen = \"ok\"\n";
        assert_eq!(
            parse_toml(file).unwrap_err(),
            vec![
                ImportError::Text {
                    slot: Slot::Help,
                    lang: Lang::En,
                    err: TextError::Unbalanced
                },
                ImportError::Text {
                    slot: Slot::Denied,
                    lang: Lang::Ru,
                    err: TextError::Unescaped
                },
            ]
        );
    }

    #[test]
    fn parse_rejects_unknown_key_and_audience() {
        assert_eq!(
            parse_toml(b"version = 1\n[help]\nfr = \"x\"").unwrap_err(),
            vec![ImportError::UnknownKey {
                slot: "help".into(),
                key: "fr".into()
            }]
        );
        assert_eq!(
            parse_toml(b"version = 1\n[help]\naudience = \"all\"").unwrap_err(),
            vec![ImportError::UnknownKey {
                slot: "help".into(),
                key: "audience".into()
            }]
        );
        assert_eq!(
            parse_toml(b"version = 1\n[motd]\naudience = \"everyone\"").unwrap_err(),
            vec![ImportError::Audience("everyone".into())]
        );
        // Аудитория при пустом объявлении — допустима.
        let imp = parse_toml(b"version = 1\n[motd]\nru = \"\"\naudience = \"admins\"").unwrap();
        assert_eq!(imp.audience, Some(Audience::Admins));
    }

    #[test]
    fn import_refusal_changes_nothing() {
        let s = store();
        s.set_text(Slot::Help, Lang::Ru, "old");
        let file = b"version = 1\n[help]\nru = \"new\"\n[denied]\nru = \"<x>\"\n";
        assert!(parse_toml(file).is_err());
        assert_eq!(s.text(Slot::Help, Lang::Ru).as_deref(), Some("old"));
        assert_eq!(s.text(Slot::Denied, Lang::Ru), None);
    }

    #[test]
    fn apply_preserves_motd_expiry() {
        let s = store();
        s.set_motd_meta(&MotdMeta {
            audience: Audience::All,
            expires_at: Some(9),
        });
        let imp = parse_toml(b"version = 1\n[motd]\naudience = \"users\"").unwrap();
        assert!(s.apply_texts_import(&imp));
        assert_eq!(
            s.motd_meta(),
            MotdMeta {
                audience: Audience::Users,
                expires_at: Some(9)
            }
        );
        // Без аудитории в файле параметры объявления не трогаются.
        let imp = parse_toml(b"version = 1\n[motd]\nru = \"\"\nen = \"\"").unwrap();
        assert!(s.apply_texts_import(&imp));
        assert_eq!(s.motd_meta().audience, Audience::Users);
        assert_eq!(s.motd_meta().expires_at, Some(9));
    }

    #[test]
    fn import_diff_counts() {
        let s = store();
        s.set_text(Slot::Help, Lang::Ru, "old");
        s.set_text(Slot::Denied, Lang::Ru, "gone");
        s.set_text(Slot::Welcome, Lang::En, "same");
        let file =
            b"version = 1\n[help]\nru = \"new\"\n[denied]\nru = \"\"\n[welcome]\nen = \"same\"\n";
        let imp = parse_toml(file).unwrap();
        assert_eq!(
            import_diff(&s, &imp),
            ImportDiff {
                changed: 1,
                cleared: 1,
                same: 1
            }
        );
        // Очистка пустого и прежняя аудитория — без изменений; новая аудитория — изменение.
        let imp = parse_toml(b"version = 1\n[motd]\nru = \"\"\naudience = \"all\"").unwrap();
        assert_eq!(
            import_diff(&s, &imp),
            ImportDiff {
                changed: 0,
                cleared: 0,
                same: 2
            }
        );
        let imp = parse_toml(b"version = 1\n[motd]\naudience = \"users\"").unwrap();
        assert_eq!(import_diff(&s, &imp).changed, 1);
    }

    #[test]
    fn render_uses_fallback_language_and_service_default() {
        let s = store();
        s.set_text(Slot::Help, Lang::Ru, "{service}: помощь");
        assert_eq!(
            render(&s, Slot::Help, Lang::En, None, None, None).as_deref(),
            Some("AmneziaWG: помощь")
        );
        s.set_text(Slot::ServiceName, Lang::En, "Nord");
        assert_eq!(
            render(&s, Slot::Help, Lang::En, None, None, None).as_deref(),
            Some("Nord: помощь")
        );
        assert_eq!(render(&s, Slot::Denied, Lang::Ru, None, None, None), None);
    }

    #[test]
    fn render_shows_hidden_language_in_single_mode() {
        let s = store();
        s.set_text(Slot::Help, Lang::En, "help");
        s.set_lang_mode(LangMode::Ru);
        assert_eq!(
            render(&s, Slot::Help, s.lang(1), None, None, None).as_deref(),
            Some("help")
        );
    }

    #[test]
    fn render_escapes_plain_service_once() {
        let s = store();
        s.set_text(Slot::ServiceName, Lang::Ru, "A&amp;B");
        s.set_text(Slot::Help, Lang::Ru, "{service}");
        assert_eq!(
            render(&s, Slot::Help, Lang::Ru, None, None, None).as_deref(),
            Some("A&amp;B")
        );
    }

    #[test]
    fn render_plain_slots_return_stored_value() {
        let s = store();
        s.set_text(Slot::ServiceName, Lang::Ru, "A&amp;B");
        s.set_text(Slot::Support, Lang::Ru, "@help &amp; {service}");
        assert_eq!(
            render(&s, Slot::ServiceName, Lang::Ru, None, None, None).as_deref(),
            Some("A&amp;B")
        );
        assert_eq!(
            render(&s, Slot::Support, Lang::Ru, None, None, None).as_deref(),
            Some("@help &amp; A&amp;B")
        );
    }

    #[test]
    fn render_fills_support_name_limit_date() {
        let s = store();
        s.set_text(Slot::Support, Lang::Ru, "@sup");
        s.set_text(Slot::Welcome, Lang::Ru, "{name} {limit} {date} {support}");
        assert_eq!(
            render(
                &s,
                Slot::Welcome,
                Lang::Ru,
                Some("a<b"),
                Some(3),
                Some("01.02")
            )
            .as_deref(),
            Some("a&lt;b 3 01.02 @sup")
        );
    }

    #[test]
    fn render_support_expands_nested_service() {
        let s = store();
        s.set_text(Slot::ServiceName, Lang::Ru, "Nord");
        s.set_text(Slot::Support, Lang::Ru, "{service} help: @x");
        s.set_text(Slot::Help, Lang::Ru, "<b>{support}</b>");
        assert_eq!(
            render(&s, Slot::Help, Lang::Ru, None, None, None).as_deref(),
            Some("<b>Nord help: @x</b>")
        );
        // Экранирование — ровно один раз, в том числе у вложенного названия.
        s.set_text(Slot::ServiceName, Lang::Ru, "A&amp;B");
        s.set_text(Slot::Support, Lang::Ru, "{service} &lt;x&gt;");
        assert_eq!(
            render(&s, Slot::Help, Lang::Ru, None, None, None).as_deref(),
            Some("<b>A&amp;B &lt;x&gt;</b>")
        );
    }

    #[test]
    fn render_empty_after_fill_is_none() {
        let s = store();
        s.set_text(Slot::Welcome, Lang::Ru, "<b>{support}</b> ");
        assert_eq!(render(&s, Slot::Welcome, Lang::Ru, None, None, None), None);
        s.set_text(Slot::Motd, Lang::Ru, "{support}");
        assert_eq!(active_motd(&s, Lang::Ru, true, true, 0), None);
        s.set_text(Slot::Support, Lang::Ru, "@x");
        assert_eq!(
            render(&s, Slot::Welcome, Lang::Ru, None, None, None).as_deref(),
            Some("<b>@x</b> ")
        );
        assert_eq!(
            active_motd(&s, Lang::Ru, true, true, 0).as_deref(),
            Some("@x")
        );
    }

    #[test]
    fn active_motd_respects_audience_and_expiry() {
        let s = store();
        s.set_text(Slot::Motd, Lang::Ru, "м");
        assert!(active_motd(&s, Lang::Ru, true, false, 100).is_some());
        s.set_motd_meta(&MotdMeta {
            audience: Audience::Admins,
            expires_at: Some(200),
        });
        assert!(active_motd(&s, Lang::Ru, true, false, 100).is_none());
        assert!(active_motd(&s, Lang::Ru, true, true, 100).is_some());
        assert!(active_motd(&s, Lang::Ru, false, true, 200).is_none());
    }

    #[test]
    fn active_motd_unset_is_none() {
        let s = store();
        assert!(active_motd(&s, Lang::Ru, true, true, 0).is_none());
    }

    #[test]
    fn audience_cycle_and_parse() {
        assert_eq!(Audience::All.next(), Audience::Users);
        assert_eq!(Audience::Users.next(), Audience::Admins);
        assert_eq!(Audience::Admins.next(), Audience::All);
        for a in [Audience::All, Audience::Users, Audience::Admins] {
            assert_eq!(Audience::parse(a.as_str()), Some(a));
        }
        assert_eq!(Audience::parse("x"), None);
    }

    #[test]
    fn slot_keys_roundtrip() {
        for s in Slot::ALL {
            assert_eq!(Slot::from_key(s.key()), Some(s));
        }
        assert_eq!(Slot::from_key("nope"), None);
    }
    #[test]
    fn limits_match_spec() {
        assert_eq!(Slot::ServiceName.limit(), 32);
        assert_eq!(Slot::Welcome.limit(), 1000);
        assert_eq!(Slot::Motd.limit(), 600);
        assert_eq!(Slot::ConfigNote.limit(), 1500);
        assert_eq!(Slot::Support.limit(), 200);
        assert_eq!(Slot::RenewNote.limit(), 600);
        assert_eq!(Slot::Help.limit(), 3000);
        assert_eq!(Slot::Denied.limit(), 600);
    }
    #[test]
    fn normalize_accepts_whitelisted_markup() {
        let t = "<b>Hi</b> <a href=\"https://x.io\">x</a> <code>a &lt; b</code>";
        assert_eq!(normalize(Slot::Help, t).unwrap(), t);
    }
    #[test]
    fn normalize_rejects_unknown_tag() {
        assert_eq!(
            normalize(Slot::Help, "<script>x</script>"),
            Err(TextError::BadTag("script".into()))
        );
    }
    #[test]
    fn normalize_rejects_bad_nesting() {
        assert_eq!(
            normalize(Slot::Help, "<b><i>x</b></i>"),
            Err(TextError::Unbalanced)
        );
        assert_eq!(normalize(Slot::Help, "<b>x"), Err(TextError::Unbalanced));
    }
    #[test]
    fn normalize_rejects_js_link() {
        assert!(matches!(
            normalize(Slot::Help, "<a href=\"javascript:1\">x</a>"),
            Err(TextError::BadLink(_))
        ));
    }
    #[test]
    fn normalize_rejects_raw_angle_and_amp() {
        assert_eq!(normalize(Slot::Help, "a < b"), Err(TextError::Unescaped));
        assert_eq!(normalize(Slot::Help, "a & b"), Err(TextError::Unescaped));
    }
    #[test]
    fn normalize_plain_strips_tags_and_rejects_newline() {
        assert_eq!(
            normalize(Slot::ServiceName, "<b>Nord</b> VPN").unwrap(),
            "Nord VPN"
        );
        assert_eq!(normalize(Slot::Support, "a\nb"), Err(TextError::MultiLine));
    }
    #[test]
    fn normalize_drops_custom_emoji_tag() {
        assert_eq!(
            normalize(Slot::Motd, "<tg-emoji emoji-id=\"5\">🔥</tg-emoji> hi").unwrap(),
            "🔥 hi"
        );
    }
    #[test]
    fn normalize_empty_and_too_long() {
        assert_eq!(normalize(Slot::Motd, "  "), Err(TextError::Empty));
        assert_eq!(
            normalize(Slot::ServiceName, &"x".repeat(33)),
            Err(TextError::TooLong { len: 33, limit: 32 })
        );
    }
    #[test]
    fn worst_len_counts_placeholders_at_max() {
        assert_eq!(worst_len(Slot::Welcome, "<b>{name}</b>!"), 65);
        assert_eq!(worst_len(Slot::Motd, "{name}"), 6); /* не подстановка этого слота */
        let t = format!("{}{{support}}", "x".repeat(401));
        assert_eq!(
            normalize(Slot::Motd, &t),
            Err(TextError::TooLong {
                len: 601,
                limit: 600
            })
        );
    }
    #[test]
    fn fill_escapes_values() {
        let v = Vars {
            service: "A&B",
            support: "a<b",
            name: Some("<b>Bob</b> & co"),
            limit: Some(2),
            date: Some("01.01"),
        };
        assert_eq!(
            fill(
                Slot::Welcome,
                "<code>{name}</code> {service} {support} {limit} {date}",
                &v
            ),
            "<code>&lt;b&gt;Bob&lt;/b&gt; &amp; co</code> A&amp;B a&lt;b 2 01.01"
        );
    }
    #[test]
    fn fill_is_single_pass_and_leaves_unknown() {
        let v = Vars {
            service: "{support}",
            support: "S",
            ..Default::default()
        };
        assert_eq!(
            fill(Slot::Motd, "{service} {name} {foo}", &v),
            "{support} {name} {foo}"
        );
    }
    #[test]
    fn fill_truncates_name() {
        let long = "я".repeat(100);
        let v = Vars {
            name: Some(&long),
            ..Default::default()
        };
        assert_eq!(fill(Slot::Welcome, "{name}", &v).chars().count(), 64);
        // Имя из эмодзи (по две единицы UTF-16) — не больше 64 единиц, по границе символа.
        let emoji = "🔥".repeat(100);
        let v = Vars {
            name: Some(&emoji),
            ..Default::default()
        };
        assert_eq!(fill(Slot::Welcome, "{name}", &v), "🔥".repeat(32));
    }
    #[test]
    fn length_counts_utf16_units() {
        assert_eq!(
            normalize(Slot::ServiceName, &"🔥".repeat(20)),
            Err(TextError::TooLong { len: 40, limit: 32 })
        );
        assert_eq!(worst_len(Slot::Welcome, "🔥{name}"), 66);
        assert_eq!(worst_len(Slot::Help, "я&lt;"), 2);
    }
    #[test]
    fn pick_falls_back_to_other_language() {
        assert_eq!(pick(Lang::En, Some("р"), None), Some(("р", Lang::Ru)));
        assert_eq!(pick(Lang::En, Some("р"), Some("e")), Some(("e", Lang::En)));
        assert_eq!(pick(Lang::Ru, None, None), None);
    }
    #[test]
    fn lang_mode_forced_and_cycle() {
        assert_eq!(LangMode::Both.forced(), None);
        assert_eq!(LangMode::En.forced(), Some(Lang::En));
        assert_eq!(LangMode::Both.next().next().next(), LangMode::Both);
    }

    #[test]
    fn unescape_reverses_entities_without_double_decoding() {
        assert_eq!(
            unescape("a &lt; b &gt; &quot;c&quot; &amp; d"),
            "a < b > \"c\" & d"
        );
        assert_eq!(unescape("&amp;lt;"), "&lt;");
        assert_eq!(unescape(&html_escape("A&B <x>")), "A&B <x>");
    }

    #[test]
    fn plain_slot_stores_escaped_text() {
        assert_eq!(
            normalize(Slot::ServiceName, "A &amp; B").unwrap(),
            "A &amp; B"
        );
        assert_eq!(normalize(Slot::ServiceName, "A & B").unwrap(), "A &amp; B");
    }

    #[test]
    fn fill_escapes_quote_inside_href() {
        let v = Vars {
            name: Some("a\"b"),
            ..Default::default()
        };
        let out = fill(Slot::Welcome, "<a href=\"https://x.io/{name}\">x</a>", &v);
        assert!(out.contains("a&quot;b"), "{out}");
        assert!(!out.contains("a\"b"));
    }

    #[test]
    fn plain_slot_escapes_quote_and_unescape_reverses() {
        let stored = normalize(Slot::ServiceName, "A \"B\"").unwrap();
        assert_eq!(stored, "A &quot;B&quot;");
        assert_eq!(unescape(&stored), "A \"B\"");
    }

    #[test]
    fn normalize_lowercases_tag_names() {
        assert_eq!(normalize(Slot::Help, "<B>x</B>").unwrap(), "<b>x</b>");
        assert_eq!(
            normalize(Slot::Help, "<A href=\"https://x.io\">x</A>").unwrap(),
            "<a href=\"https://x.io\">x</a>"
        );
    }
}
