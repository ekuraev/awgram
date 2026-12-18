use std::sync::Arc;

use teloxide::dispatching::dialogue::InMemStorage;
use teloxide::dispatching::{HandlerExt, UpdateFilterExt};
use teloxide::net::Download;
use teloxide::prelude::*;
use teloxide::types::{CallbackQuery, InlineKeyboardMarkup, InputFile, MessageId, ParseMode};
use tokio::io::AsyncWriteExt;

use crate::auth::{resolve_role, Role};
use crate::bot::menu;
use crate::bot::network::{self, LongOpGuard};
use crate::bot::render::{self, format_client_card, format_stats};
use crate::bot::texts as editor;
use crate::bot::users;
use crate::bot::State;
use crate::config::Config;
use crate::i18n::{self, Lang};
use crate::store::{EventKind, ListScope, Store};
use crate::texts::{self, LangMode, Slot};
use crate::vpn::Vpn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedField {
    Period,
    Time,
    Keep,
    NotifyOk,
    IncludeDb,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Menu,
    Help,
    List,
    Add,
    Stats,
    Page(usize),
    ShowClient(String),
    ClientHistory(String),
    SendConf(String),
    AskDelete(String),
    ConfirmDelete(String),
    Recreate(String),
    Regen(String),
    RenameAsk(String),
    // Срок существующего клиента (экран «⏳ Срок»).
    ExpiryEdit(String),
    ExpirySetDays(String, u32),
    ExpiryExtendDays(String, u32),
    ExpiryCustomAsk(String),
    ExpiryClear(String),
    RegenAll,
    RegenAllRun(bool), // true = --reset-routes
    Expiry(String),    // "none" | "1d" | ... | "custom"
    Lang(String),      // "ru" | "en" — язык-гейт при первом /start
    Settings,
    SetLang(String), // "ru" | "en" — смена языка из экрана настроек
    SetPsk(bool),
    SetSlug(bool),
    LangModeCycle,
    AddPsk(bool),
    Backup,
    BackupNew,
    BackupList,
    BackupCard(crate::backup::Key),
    BackupDownload(crate::backup::Key),
    BackupDownloadAwg(crate::backup::Key),
    BackupRestore(crate::backup::Key),
    BackupRestoreYes(crate::backup::Key, bool), // true = вместе с БД бота
    BackupDelete(crate::backup::Key),
    BackupDeleteYes(crate::backup::Key),
    BackupComment(String), // ts бандла
    BackupCommentClear,
    BackupNewSkip,
    BackupPin(String, bool),
    BackupVerify(String),
    BackupUpload,
    BackupSchedule,
    BackupSchedSet(SchedField),
    Check,
    Diagnose,
    /// Запуск диагностики: `None` — без профиля оператора.
    DiagnoseRun(Option<String>),
    Modify(String),
    ModifyParam(String, crate::vpn::validate::ModifyParam),
    Restart,
    RestartRun,
    RepairModule,
    // --- Массовая генерация (#22) ---
    AddBulk,
    AddBulkRun(usize), // N клиентов для генерации (1..=MAX_BULK, валидируется в обработчике)
    BulkExpiry(String), // "none" | "1d" | ... | "custom" — общий срок для всей пачки
    AddBulkPsk(bool),  // true = включить PSK для генерируемых клиентов
    // --- Артефакты существующего клиента (повторная выдача) ---
    SendQr(String),
    SendLink(String),
    SendAll(String),
    // --- Тумблеры выдачи артефактов в настройках ---
    SetConf(bool),
    SetQr(bool),
    SetLink(bool),
    // --- Маршруты клиента, AllowedIPs (экран пресетов) ---
    RouteToggle(crate::vpn::validate::RouteKey),
    RouteMode,
    RouteCustom,
    RouteSkip,
    RouteApply,
    // --- Фильтр списка клиентов (#28) ---
    SetListFilter(crate::vpn::model::ClientFilter),
    // --- Группы (#20): делегирование управления групповым админам ---
    Groups,
    GroupCreate,
    GroupCard(i64),
    GroupRenameAsk(i64),
    GroupQuotaAsk(i64),
    GroupAdmins(i64),
    GroupAdminRemove(i64, i64),
    GroupInvite(i64),
    GroupInviteRevoke(i64),
    GroupAdminById(i64),
    GroupDeleteAsk(i64),
    GroupDeleteDetach(i64),
    GroupDeleteAllAsk(i64),
    GroupDeleteAllYes(i64),
    GroupRegenAsk(i64),
    GroupRegenRun(i64),
    GroupSelect(i64),
    GroupSelectMenu,
    MoveClientAsk(String),
    MoveClientTo(Option<i64>, String),
    GroupScopeAsk,
    GroupScopeSet(ListScope),
    // --- Раздел «🌐 Сеть» (только владелец) ---
    Network,
    NetBlockRuAsk(crate::vpn::BlockRuOp),
    NetBlockRuRun(crate::vpn::BlockRuOp),
    NetPortAsk,
    NetPortRun(u32),
    NetExitAsk,
    NetExitOffAsk,
    /// `None` — выключить адрес выхода.
    NetExitRun(Option<std::net::Ipv4Addr>),
    // --- Самообслуживание: свои конфиги пользователя (владение — по client_owner) ---
    MyConfigs,
    MyIssue,
    MyCard(String),
    MyRegenAsk(String),
    MyRegenRun(String),
    MyDeleteAsk(String),
    MyDeleteRun(String),
    // --- Пользователи: управление, только владелец ---
    Users,
    UsersPage(usize),
    UserCard(i64),
    UserConfigs(i64),
    UserLimitAsk(i64),
    UserLimitDefault(i64),
    UserExpiryMenu(i64),
    /// (id пользователя, дни: 30 | 90 | 365)
    UserExpiryAdd(i64, u32),
    UserExpiryCustomAsk(i64),
    UserExpiryClear(i64),
    UserDeleteAsk(i64),
    UserDeleteKeep(i64),
    UserDeleteAllAsk(i64),
    UserDeleteAllYes(i64),
    UserAddPick,
    UserInvite,
    UserInviteRevoke,
    UsersExpiryResume,
    SetUserLimitAsk,
    AssignAsk(String),
    /// (id пользователя, имя конфига)
    AssignTo(i64, String),
    Unassign(String),
    // --- Редактор своих текстов: только владелец ---
    Texts,
    TextSlot(Slot),
    TextEdit(Slot, Lang),
    TextSave,
    TextRedo,
    TextCancel,
    TextPreview(Slot, Lang),
    TextAskReset(Slot),
    TextReset(Slot),
    MotdAudience,
    MotdAskExpiry,
    MotdClearExpiry,
    /// «📣 Разослать сейчас»: подтверждение с числом получателей.
    MotdAskBroadcast,
    /// Подтверждённая рассылка объявления.
    MotdBroadcast,
    /// «📤 Выгрузить»: все тексты файлом.
    TextsExport,
    /// «📥 Загрузить»: просим файл текстов.
    TextsAskImport,
    /// «✅ Применить» сводки загрузки.
    TextsImportApply,
    Unknown,
}

fn parse_callback(data: &str) -> Action {
    match data {
        "menu" => Action::Menu,
        "help" => Action::Help,
        "list" => Action::List,
        "add" => Action::Add,
        "addbulk" => Action::AddBulk,
        "stats" => Action::Stats,
        "settings" => Action::Settings,
        "backup" => Action::Backup,
        "bk:new" => Action::BackupNew,
        "bk:list" => Action::BackupList,
        "bk:upload" => Action::BackupUpload,
        "bk:sched" => Action::BackupSchedule,
        "bk:new_skip" => Action::BackupNewSkip,
        "bk:comment_clear" => Action::BackupCommentClear,
        "check" => Action::Check,
        "diagnose" => Action::Diagnose,
        "regen_all" => Action::RegenAll,
        "regen_all_go" => Action::RegenAllRun(false),
        "regen_all_routes" => Action::RegenAllRun(true),
        "restart" => Action::Restart,
        "restart_go" => Action::RestartRun,
        "repair" => Action::RepairModule,
        "groups" => Action::Groups,
        "g:new" => Action::GroupCreate,
        "g:selmenu" => Action::GroupSelectMenu,
        "gscope" => Action::GroupScopeAsk,
        "aip:mode" => Action::RouteMode,
        "aip:custom" => Action::RouteCustom,
        "aip:skip" => Action::RouteSkip,
        "aip:apply" => Action::RouteApply,
        "diag:none" => Action::DiagnoseRun(None),
        "net" => Action::Network,
        "net:br:on" => Action::NetBlockRuAsk(crate::vpn::BlockRuOp::On),
        "net:br:off" => Action::NetBlockRuAsk(crate::vpn::BlockRuOp::Off),
        // «Обновить список» не меняет, открыто или закрыто, — без подтверждения.
        "net:br:upd" | "net:br:go:upd" => Action::NetBlockRuRun(crate::vpn::BlockRuOp::Update),
        "net:br:go:on" => Action::NetBlockRuRun(crate::vpn::BlockRuOp::On),
        "net:br:go:off" => Action::NetBlockRuRun(crate::vpn::BlockRuOp::Off),
        "net:port" => Action::NetPortAsk,
        "net:exit" => Action::NetExitAsk,
        "net:exit:off" => Action::NetExitOffAsk,
        "net:exit:go:off" => Action::NetExitRun(None),
        "my" => Action::MyConfigs,
        "my:new" => Action::MyIssue,
        "users" => Action::Users,
        "u:add" => Action::UserAddPick,
        "u:inv" => Action::UserInvite,
        "u:invrev" => Action::UserInviteRevoke,
        "u:resume" => Action::UsersExpiryResume,
        "set:ulimit" => Action::SetUserLimitAsk,
        "tx" => Action::Texts,
        _ => {
            if let Some(v) = data.strip_prefix("tx:") {
                // Редактор текстов: точные строки и префиксы разбирает сам модуль.
                editor::parse_tx(v).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("net:port:go:") {
                // Значение из callback проверяется как ввод: подделанный порт
                // не доходит до инсталлера. «Не текущий» решает сам скрипт
                // при запуске (`changed:false`).
                crate::vpn::validate::parse_port_input(v, 0)
                    .map(Action::NetPortRun)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("net:exit:go:") {
                crate::vpn::validate::parse_exit_ip_input(v)
                    .map(|ip| Action::NetExitRun(Some(ip)))
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("diag:") {
                // Идентификатор оператора — [a-z0-9_]+; иное не пропускаем к скрипту.
                if !v.is_empty()
                    && v.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                {
                    Action::DiagnoseRun(Some(v.to_string()))
                } else {
                    Action::Unknown
                }
            } else if let Some(v) = data.strip_prefix("g:card:") {
                v.parse().map(Action::GroupCard).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:ren:") {
                v.parse()
                    .map(Action::GroupRenameAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:quota:") {
                v.parse()
                    .map(Action::GroupQuotaAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:admdel:") {
                // ДО g:adm: (g:admdel:… тоже начинается с g:adm) — как delyes:/del:.
                let parts: Vec<&str> = v.splitn(2, ':').collect();
                match (
                    parts.first().and_then(|p| p.parse().ok()),
                    parts.get(1).and_then(|p| p.parse().ok()),
                ) {
                    (Some(g), Some(u)) => Action::GroupAdminRemove(g, u),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("g:admid:") {
                // ДО g:adm: — тот же принцип.
                v.parse()
                    .map(Action::GroupAdminById)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:adm:") {
                v.parse()
                    .map(Action::GroupAdmins)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:invrev:") {
                // ДО g:inv: — тот же принцип.
                v.parse()
                    .map(Action::GroupInviteRevoke)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:inv:") {
                v.parse()
                    .map(Action::GroupInvite)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:delallyes:") {
                // ДО g:delall: — тот же принцип.
                v.parse()
                    .map(Action::GroupDeleteAllYes)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:delall:") {
                // ДО g:del: — тот же принцип.
                v.parse()
                    .map(Action::GroupDeleteAllAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:deldetach:") {
                // ДО g:del: — тот же принцип.
                v.parse()
                    .map(Action::GroupDeleteDetach)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:del:") {
                v.parse()
                    .map(Action::GroupDeleteAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:regengo:") {
                // ДО g:regen: — тот же принцип.
                v.parse()
                    .map(Action::GroupRegenRun)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:regen:") {
                v.parse()
                    .map(Action::GroupRegenAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("g:sel:") {
                v.parse()
                    .map(Action::GroupSelect)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("gmoveto:") {
                // ДО gmove: (gmoveto:… начинается с gmove) — как delyes:/del:.
                let parts: Vec<&str> = v.splitn(2, ':').collect();
                match (parts.first(), parts.get(1)) {
                    (Some(&"none"), Some(name)) => Action::MoveClientTo(None, name.to_string()),
                    (Some(id), Some(name)) => id
                        .parse()
                        .map(|g| Action::MoveClientTo(Some(g), name.to_string()))
                        .unwrap_or(Action::Unknown),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("gmove:") {
                Action::MoveClientAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("gscope:") {
                match v {
                    "all" => Action::GroupScopeSet(crate::store::ListScope::All),
                    "none" => Action::GroupScopeSet(crate::store::ListScope::NoGroup),
                    id => id
                        .parse()
                        .map(|g| Action::GroupScopeSet(crate::store::ListScope::Group(g)))
                        .unwrap_or(Action::Unknown),
                }
            } else if let Some(v) = data.strip_prefix("aip:t:") {
                // Точные "aip:custom"/"aip:skip"/"aip:apply" разобраны выше —
                // с этим префиксом они не пересекаются (другой разделитель).
                crate::vpn::validate::RouteKey::parse_str(v)
                    .map(Action::RouteToggle)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("page:") {
                v.parse().map(Action::Page).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("client:") {
                Action::ShowClient(v.to_string())
            } else if let Some(v) = data.strip_prefix("conf:") {
                Action::SendConf(v.to_string())
            } else if let Some(v) = data.strip_prefix("qr:") {
                Action::SendQr(v.to_string())
            } else if let Some(v) = data.strip_prefix("uri:") {
                Action::SendLink(v.to_string())
            } else if let Some(v) = data.strip_prefix("all:") {
                Action::SendAll(v.to_string())
            } else if let Some(v) = data.strip_prefix("history:") {
                // "history" ничей не префикс среди существующих веток и сам не
                // конфликтует ни с одной из них — порядок относительно соседей
                // произвольный.
                Action::ClientHistory(v.to_string())
            } else if let Some(v) = data.strip_prefix("bulkadd:psk:") {
                // Must be checked before "bulk:" — same reason as delyes:/del:
                // ("bulkadd:..." also starts with "bulk", so "bulk:" would
                // prefix-match it and misparse as AddBulkRun("add:psk:on")).
                Action::AddBulkPsk(v == "on")
            } else if let Some(v) = data.strip_prefix("bulkexp:") {
                // Must be checked before "bulk:" — same reason as delyes:/del:
                // ("bulkexp:..." also starts with "bulk").
                Action::BulkExpiry(v.to_string())
            } else if let Some(v) = data.strip_prefix("bulk:") {
                // Проверяется ПОСЛЕ bulkadd:/bulkexp: (см. выше).
                v.parse().map(Action::AddBulkRun).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("delyes:") {
                // Must be checked before "del:" — otherwise "del:" prefix-matches
                // "delyes:..." and confirmed deletes get misparsed as delete-asks.
                Action::ConfirmDelete(v.to_string())
            } else if let Some(v) = data.strip_prefix("del:") {
                Action::AskDelete(v.to_string())
            } else if let Some(v) = data.strip_prefix("recreate:") {
                Action::Recreate(v.to_string())
            } else if let Some(v) = data.strip_prefix("regen:") {
                Action::Regen(v.to_string())
            } else if let Some(v) = data.strip_prefix("ren:") {
                Action::RenameAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("xpe:") {
                parse_expiry_days(v)
                    .map(|(d, n)| Action::ExpiryExtendDays(n, d))
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("xps:") {
                parse_expiry_days(v)
                    .map(|(d, n)| Action::ExpirySetDays(n, d))
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("xpc:") {
                Action::ExpiryCustomAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("xpn:") {
                Action::ExpiryClear(v.to_string())
            } else if let Some(v) = data.strip_prefix("xp:") {
                Action::ExpiryEdit(v.to_string())
            } else if let Some(v) = data.strip_prefix("exp:") {
                Action::Expiry(v.to_string())
            } else if let Some(v) = data.strip_prefix("add:psk:") {
                // No collision with the exact-match "add" arm above (that's a
                // full-string match, not a prefix), but kept ahead of any
                // future generic "add:" prefix for the same reason as
                // delyes:/del: and set:lang:/lang: below.
                Action::AddPsk(v == "on")
            } else if let Some(v) = data.strip_prefix("set:lang:") {
                // Must be checked before the general "lang:" prefix — same reason
                // as delyes:/del: above ("set:lang:ru" also starts with "set:").
                Action::SetLang(v.to_string())
            } else if data == "set:langmode" {
                Action::LangModeCycle
            } else if let Some(v) = data.strip_prefix("set:psk:") {
                Action::SetPsk(v == "on")
            } else if let Some(v) = data.strip_prefix("set:slug:") {
                Action::SetSlug(v == "on")
            } else if let Some(v) = data.strip_prefix("set:conf:") {
                Action::SetConf(v == "on")
            } else if let Some(v) = data.strip_prefix("set:qr:") {
                Action::SetQr(v == "on")
            } else if let Some(v) = data.strip_prefix("set:link:") {
                Action::SetLink(v == "on")
            } else if let Some(v) = data.strip_prefix("listfilter:") {
                // Фильтр списка клиентов (#28). "list" — точный match выше (не
                // префикс), так что listfilter: с ним не коллизирует.
                crate::vpn::model::ClientFilter::parse_str(v)
                    .map(Action::SetListFilter)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("lang:") {
                Action::Lang(v.to_string())
            } else if let Some(v) = data.strip_prefix("bk:restore_yes:") {
                // Must be checked before "bk:restore:" — otherwise "bk:restore:"
                // prefix-matches "bk:restore_yes:..." and confirmed restores get
                // misparsed as restore-asks (same pattern as delyes:/del:).
                let (key, mode) = match v.rsplit_once(':') {
                    Some(p) => p,
                    None => return Action::Unknown,
                };
                let with_db = match mode {
                    "db" => true,
                    "awg" => false,
                    _ => return Action::Unknown,
                };
                crate::backup::Key::parse(key)
                    .map(|k| Action::BackupRestoreYes(k, with_db))
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:restore:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupRestore)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:card:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupCard)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:dlawg:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupDownloadAwg)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:dl:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupDownload)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:del_yes:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupDeleteYes)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:del:") {
                crate::backup::Key::parse(v)
                    .map(Action::BackupDelete)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("bk:comment:") {
                match crate::backup::Key::parse(v) {
                    Some(crate::backup::Key::Bundle(ts)) => Action::BackupComment(ts),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("bk:pin:") {
                match v.rsplit_once(':') {
                    Some((ts, "on")) => crate::backup::Key::parse(ts)
                        .and_then(|k| match k {
                            crate::backup::Key::Bundle(t) => Some(Action::BackupPin(t, true)),
                            _ => None,
                        })
                        .unwrap_or(Action::Unknown),
                    Some((ts, "off")) => crate::backup::Key::parse(ts)
                        .and_then(|k| match k {
                            crate::backup::Key::Bundle(t) => Some(Action::BackupPin(t, false)),
                            _ => None,
                        })
                        .unwrap_or(Action::Unknown),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("bk:verify:") {
                match crate::backup::Key::parse(v) {
                    Some(crate::backup::Key::Bundle(ts)) => Action::BackupVerify(ts),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("bk:sched:") {
                match v {
                    "period" => Action::BackupSchedSet(SchedField::Period),
                    "time" => Action::BackupSchedSet(SchedField::Time),
                    "keep" => Action::BackupSchedSet(SchedField::Keep),
                    "notify" => Action::BackupSchedSet(SchedField::NotifyOk),
                    "db" => Action::BackupSchedSet(SchedField::IncludeDb),
                    _ => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("modparam:") {
                // ДО mod: — modparam:... тоже начинается с "mod", но другой разделитель.
                let parts: Vec<&str> = v.splitn(2, ':').collect();
                if parts.len() != 2 {
                    return Action::Unknown;
                }
                let name = parts[0].to_string();
                let param = match parts[1] {
                    "keepalive" => crate::vpn::validate::ModifyParam::Keepalive,
                    "dns" => crate::vpn::validate::ModifyParam::Dns,
                    "allowedips" => crate::vpn::validate::ModifyParam::AllowedIps,
                    "endpoint" => crate::vpn::validate::ModifyParam::Endpoint,
                    _ => return Action::Unknown,
                };
                Action::ModifyParam(name, param)
            } else if let Some(v) = data.strip_prefix("mod:") {
                Action::Modify(v.to_string())
            } else if let Some(v) = data.strip_prefix("my:c:") {
                Action::MyCard(v.to_string())
            } else if let Some(v) = data.strip_prefix("my:rg:") {
                Action::MyRegenRun(v.to_string())
            } else if let Some(v) = data.strip_prefix("my:r:") {
                Action::MyRegenAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("my:dg:") {
                Action::MyDeleteRun(v.to_string())
            } else if let Some(v) = data.strip_prefix("my:d:") {
                Action::MyDeleteAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("ua:") {
                Action::AssignAsk(v.to_string())
            } else if let Some(v) = data.strip_prefix("uun:") {
                Action::Unassign(v.to_string())
            } else if let Some(v) = data.strip_prefix("users:p:") {
                v.parse().map(Action::UsersPage).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:card:") {
                v.parse().map(Action::UserCard).unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:cfg:") {
                v.parse()
                    .map(Action::UserConfigs)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:limdef:") {
                v.parse()
                    .map(Action::UserLimitDefault)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:lim:") {
                v.parse()
                    .map(Action::UserLimitAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:expc:") {
                v.parse()
                    .map(Action::UserExpiryCustomAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:expclr:") {
                v.parse()
                    .map(Action::UserExpiryClear)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:exp:") {
                v.parse()
                    .map(Action::UserExpiryMenu)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:delkeep:") {
                v.parse()
                    .map(Action::UserDeleteKeep)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:delallyes:") {
                v.parse()
                    .map(Action::UserDeleteAllYes)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:delall:") {
                v.parse()
                    .map(Action::UserDeleteAllAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:del:") {
                v.parse()
                    .map(Action::UserDeleteAsk)
                    .unwrap_or(Action::Unknown)
            } else if let Some(v) = data.strip_prefix("u:expadd:") {
                // Дни — только из пресетов экрана; иное не пропускаем дальше.
                match v.split_once(':') {
                    Some((d, id)) => match (d.parse::<u32>(), id.parse::<i64>()) {
                        (Ok(d @ (30 | 90 | 365)), Ok(id)) => Action::UserExpiryAdd(id, d),
                        _ => Action::Unknown,
                    },
                    None => Action::Unknown,
                }
            } else if let Some(v) = data.strip_prefix("uat:") {
                match v.split_once(':') {
                    Some((id, name)) => id
                        .parse()
                        .map(|id| Action::AssignTo(id, name.to_string()))
                        .unwrap_or(Action::Unknown),
                    None => Action::Unknown,
                }
            } else {
                Action::Unknown
            }
        }
    }
}

type HandlerResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;
type MyDialogue = Dialogue<State, InMemStorage<State>>;

fn user_id_of_msg(msg: &Message) -> Option<i64> {
    msg.from.as_ref().map(|u| u.id.0 as i64)
}

fn user_id_of_cb(q: &CallbackQuery) -> i64 {
    q.from.id.0 as i64
}

pub(super) fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Своё название сервиса для языка зрителя (уже экранированное) или `None`.
pub(crate) fn service_name(store: &Store, lang: Lang) -> Option<String> {
    crate::texts::render(
        store,
        crate::texts::Slot::ServiceName,
        lang,
        None,
        None,
        None,
    )
}

/// Есть ли что показать на экране помощи: задан `help` или `support`.
pub(crate) fn help_available(store: &Store, lang: Lang) -> bool {
    texts::render(store, Slot::Help, lang, None, None, None).is_some()
        || texts::render(store, Slot::Support, lang, None, None, None).is_some()
}

/// Текст главного меню группового админа: заголовок (с группой, если она
/// известна) и объявление под ним. Единая точка для всех мест, где рисуется
/// его домашний экран. Аудитория объявления учитывает, есть ли у админа
/// строка в `users`.
pub(crate) fn ga_home_text(
    store: &Store,
    lang: Lang,
    uid: i64,
    group: Option<&str>,
    now: i64,
) -> String {
    let service = service_name(store, lang);
    let title = match group {
        Some(g) => i18n::ga_menu_title(lang, g, service.as_deref()),
        None => i18n::menu_title(lang, service.as_deref()),
    };
    let motd = crate::texts::active_motd(store, lang, store.user(uid).is_some(), true, now);
    i18n::with_motd(title, motd.as_deref())
}

/// Уводит синхронную работу с реактора — как `collector` уводит запись
/// статистики. Операции с бэкапами это tar/gzip, sha256 по сотням мегабайт и
/// SQLite: секунды заблокированного потока, за которые бот перестал бы
/// отвечать всем остальным. `JoinError` (паника внутри задачи или её отмена)
/// приходит наружу как `Error::Io`, а не роняет диспетчер.
async fn blocking<T, F>(f: F) -> crate::error::Result<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(f).await.map_err(|e| {
        crate::error::Error::Io(std::io::Error::other(format!(
            "фоновая задача прервана: {e}"
        )))
    })
}

/// Нормализует ввод комментария: trim, пустое → None, длиннее лимита → Err.
fn normalize_comment(raw: &str) -> Result<Option<String>, ()> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    if t.chars().count() > crate::backup::MAX_COMMENT_CHARS {
        return Err(());
    }
    Ok(Some(t.to_string()))
}

/// Предварительная проверка документа до скачивания: расширение и размер.
fn upload_precheck(file_name: Option<&str>, size: u32) -> Result<(), &'static str> {
    if size as u64 > crate::backup::format::MAX_UPLOAD_BYTES {
        return Err("too_large");
    }
    match file_name {
        Some(n) if n.ends_with(".tar.gz") => Ok(()),
        _ => Err("not_targz"),
    }
}

/// Обрезает вывод скрипта до лимита Telegram-сообщения (3500 байт, с запасом
/// на HTML-обёртку), округляя вниз до границы UTF-8-символа — байтовый индекс
/// может попасть внутрь многобайтового символа (кириллица в выводе скрипта).
fn truncate_for_message(body: String) -> String {
    if body.len() <= 3500 {
        return body;
    }
    let mut cut = 3500;
    while !body.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}\n…", &body[..cut])
}

/// Локальный текст сессии-таймаута: не входит в каталог `i18n` (см. brief
/// задачи 5 — новые фичи в других задачах), но всё равно локализуется, чтобы
/// не оставлять непереведённых строк в слое `bot/`.
fn session_expired_text(lang: Lang) -> &'static str {
    match lang {
        Lang::Ru => "Сессия устарела. Начните заново.",
        Lang::En => "Session expired. Start again.",
    }
}

/// Чей конфиг — для кнопок и текста карточки.
fn card_ownership(store: &Store, name: &str) -> menu::CardOwnership {
    if store.client_owner(name).is_some() {
        menu::CardOwnership::User
    } else if store.client_group(name).is_some() {
        menu::CardOwnership::InGroup
    } else {
        menu::CardOwnership::Free
    }
}

fn unknown_action_text(lang: Lang) -> &'static str {
    match lang {
        Lang::Ru => "Неизвестное действие.",
        Lang::En => "Unknown action.",
    }
}

/// Ответ постороннему: свой текст владельца (HTML, `true`) или обычный
/// «Доступ запрещён» (обычный текст, `false`).
fn denied_reply(store: &Store, lang: Lang) -> (String, bool) {
    match texts::render(store, Slot::Denied, lang, None, None, None) {
        Some(t) => (t, true),
        None => (i18n::access_denied(lang), false),
    }
}

/// Рендер экрана навигации (меню / список клиентов / страница списка)
/// редактированием сообщения, на кнопке которого нажали (`msg_id` — это
/// `q.message`). Применяется в `Action::Menu`, `Action::List`, `Action::Page`:
/// меню↔список↔пагинация эволюционируют в одном сообщении — без спама и без
/// глобального HashMap с message_id (его предлагал issue #16, но источник
/// редактируемого сообщения у нас уже есть — это само `q.message`).
///
/// Поведение при ошибках:
/// · `MessageNotModified` (контент не изменился — напр. 🔄 без изменений)
///   — глотаем, это успешный no-op;
/// · любая иная ошибка (сообщение удалено/не текст/устарело) — откат к
///   `send_message`, а со старого сообщения снимается inline-клавиатура
///   (пустой markup), чтобы в чате не висели две живых клавиатуры. Если
///   старое уже удалено — `edit_message_reply_markup` тоже упадёт, ошибку
///   игнорируем.
pub(super) async fn edit_or_send(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    text: String,
    kb: InlineKeyboardMarkup,
) {
    let text = render::pad_width(&text);
    let edit = bot
        .edit_message_text(chat, msg_id, text.clone())
        .reply_markup(kb.clone())
        .parse_mode(ParseMode::Html)
        .await;
    if let Err(e) = edit {
        match e {
            teloxide::errors::RequestError::Api(teloxide::errors::ApiError::MessageNotModified) => {
                // Контент не изменился (нажали 🔄 без изменений) — норма.
            }
            e => {
                tracing::debug!(error = %e, "edit_message_text не удался — отправляю новое");
                // Снимаем клавиатуру со старого сообщения — ниже уйдёт новое с
                // живой клавиатурой, и двух активных рядом быть не должно.
                let _ = bot
                    .edit_message_reply_markup(chat, msg_id)
                    .reply_markup(InlineKeyboardMarkup::default())
                    .await;
                let _ = bot
                    .send_message(chat, text)
                    .reply_markup(kb)
                    .parse_mode(ParseMode::Html)
                    .await;
            }
        }
    }
}

/// Экран правки срока: текущий срок (как на карточке клиента) и меню.
#[allow(clippy::too_many_arguments)]
async fn show_expiry_edit(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    settings: &Store,
    role: &Role,
    lang: Lang,
    uid: i64,
    name: &str,
) {
    match vpn.list_enriched().await {
        Ok(clients) => match clients.iter().find(|c| c.name == name) {
            Some(c) => {
                let exp = vpn.expiry_for(c);
                let current = crate::vpn::model::format_expiry(lang, now_epoch(), exp);
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    i18n::expiry_edit_screen(lang, name, &current),
                    menu::expiry_edit_menu(lang, name, &exp),
                )
                .await;
            }
            None => {
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    i18n::not_found(lang),
                    home_menu(role, lang, &vpn.caps().await, settings, uid),
                )
                .await;
            }
        },
        Err(e) => {
            edit_or_send(
                bot,
                chat,
                msg_id,
                i18n::error_text(lang, &e),
                home_menu(role, lang, &vpn.caps().await, settings, uid),
            )
            .await;
        }
    }
}

/// Применяет `op` к сроку клиента и показывает карточку с итогом.
/// `CronMissing` — успех с предупреждением: срок записан, но cron не
/// установлен (клиент не отключится сам).
#[allow(clippy::too_many_arguments)]
async fn apply_client_expiry(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    settings: &Store,
    role: &Role,
    lang: Lang,
    uid: i64,
    name: &str,
    op: crate::vpn::ExpiryOp,
) {
    use crate::error::{Error, Refusal};
    use crate::vpn::ExpiryOp;
    let details = match &op {
        ExpiryOp::Set(d) => format!("set {d}"),
        ExpiryOp::Extend(d) => format!("extend {d}"),
        ExpiryOp::Clear => "clear".to_string(),
    };
    let pid = progress(bot, chat, msg_id, i18n::expiry_updating(lang)).await;
    let res = vpn.expiry(name, op).await;
    let caps = vpn.caps().await;
    let card = menu::client_card(
        lang,
        name,
        role.is_owner(),
        card_ownership(settings, name),
        &caps,
    );
    let (out, warn) = match res {
        Ok(out) => (Some(out), None),
        Err(Error::Refused(Refusal::CronMissing)) => (
            None,
            Some(i18n::error_text(
                lang,
                &Error::Refused(Refusal::CronMissing),
            )),
        ),
        Err(e) => {
            tracing::error!(error = %e, "expiry провалился");
            edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), card).await;
            return;
        }
    };
    settings.log_event(
        now_epoch(),
        EventKind::Expiry,
        Some(name),
        Some(uid),
        Some(&details),
    );
    // Новый срок — из list (как на карточке); запасной путь — ответ команды.
    let from_list = match vpn.list_enriched().await {
        Ok(cs) => cs
            .iter()
            .find(|c| c.name == name)
            .map(|c| vpn.expiry_for(c)),
        Err(_) => None,
    };
    let exp = from_list.or_else(|| {
        out.as_ref()
            .map(|o| match (o.expires_at, &o.expires_at_error) {
                (_, Some(_)) => crate::vpn::model::Expiry::Unreadable,
                (Some(ts), None) => crate::vpn::model::Expiry::At(ts),
                (None, None) => crate::vpn::model::Expiry::Never,
            })
    });
    let current = exp
        .map(|e| crate::vpn::model::format_expiry(lang, now_epoch(), e))
        .unwrap_or_else(|| "—".to_string());
    let mut text = i18n::expiry_updated(lang, name, &current);
    if let Some(w) = warn {
        text = format!("{text}\n\n{w}");
    }
    edit_or_send(bot, chat, pid, text, card).await;
}

/// Индикатор «⏳ …» на месте нажатой кнопки: длительная операция не плодит
/// отдельное сообщение, которое потом надо удалять. Возвращает id сообщения,
/// РЕАЛЬНО показывающего прогресс — исходного (обычный случай) или нового,
/// если отредактировать не вышло. Дальше работают именно с ним.
pub(super) async fn progress(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    text: String,
) -> MessageId {
    let edit = bot
        .edit_message_text(chat, msg_id, text.clone())
        .reply_markup(InlineKeyboardMarkup::default())
        .parse_mode(ParseMode::Html)
        .await;
    match edit {
        Ok(_) => msg_id,
        Err(teloxide::errors::RequestError::Api(
            teloxide::errors::ApiError::MessageNotModified,
        )) => msg_id,
        Err(e) => {
            tracing::debug!(error = %e, "edit для индикатора не удался — отправляю новое");
            let _ = bot
                .edit_message_reply_markup(chat, msg_id)
                .reply_markup(InlineKeyboardMarkup::default())
                .await;
            match bot
                .send_message(chat, text)
                .parse_mode(ParseMode::Html)
                .await
            {
                Ok(m) => m.id,
                Err(_) => msg_id,
            }
        }
    }
}

/// Пресеты экрана автобэкапа: время суток (минуты всегда 0) и число
/// хранимых копий. Значение вне пресета переключается на первый элемент.
const SCHED_HOURS: [u8; 5] = [0, 3, 6, 12, 21];
const SCHED_KEEP: [u32; 4] = [3, 7, 14, 30];

/// Следующее значение из пресетов по кругу; текущее вне списка — первый элемент.
fn next_preset<T: Copy + PartialEq>(presets: &[T], cur: T) -> T {
    match presets.iter().position(|p| *p == cur) {
        Some(i) => presets[(i + 1) % presets.len()],
        None => presets[0],
    }
}

/// Применяет нажатие одной кнопки экрана автобэкапа к расписанию —
/// чистая функция без сайд-эффектов, легко тестируется отдельно от бота.
fn apply_sched_field(
    mut s: crate::store::BackupSchedule,
    f: SchedField,
) -> crate::store::BackupSchedule {
    match f {
        SchedField::Period => s.period = s.period.next(),
        SchedField::Time => {
            s.hour = next_preset(&SCHED_HOURS, s.hour);
            s.minute = 0;
        }
        SchedField::Keep => s.keep = next_preset(&SCHED_KEEP, s.keep),
        SchedField::NotifyOk => s.notify_ok = !s.notify_ok,
        SchedField::IncludeDb => s.include_db = !s.include_db,
    }
    s
}

/// Запуск диагностики (с профилем оператора или без) и показ отчёта как есть.
async fn run_diagnose(
    bot: &Bot,
    vpn: &Vpn,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    carrier: Option<String>,
) {
    let pid = progress(bot, chat, msg_id, i18n::diagnose_running(lang)).await;
    let res = match carrier.as_deref() {
        Some(id) => vpn.diagnose_carrier(id).await,
        None => vpn.diagnose().await,
    };
    let text = match res {
        Ok(body) => i18n::diagnose_result(lang, &truncate_for_message(body)),
        Err(e) => {
            tracing::error!(error = %e, "diagnose провалился");
            i18n::error_text(lang, &e)
        }
    };
    edit_or_send(
        bot,
        chat,
        pid,
        text,
        menu::main_menu(lang, &vpn.caps().await),
    )
    .await;
}

/// Рендер экрана «⚙️ Авто-бэкап»: текущее расписание, ближайший запуск
/// (или «Выключен») и, если сейчас идёт серия сбоев, отдельная строка о ней.
async fn show_backup_sched(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, store: &Store) {
    let s = store.backup_schedule();
    let (_, local) = crate::backup::schedule::local_now();
    let next = crate::backup::schedule::next_slot(&s, local)
        .map(|t| i18n::fmt_ts(lang, crate::backup::schedule::local_to_epoch(t)));
    let failure = store
        .backup_failure()
        .map(|f| (f.attempts, i18n::fmt_ts(lang, f.since)));
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::backup_sched_title(lang, &s, next, failure),
        menu::backup_sched_menu(lang, &s),
    )
    .await;
}

/// Скачивает присланный документ во временный файл по его `FileId`.
async fn download_document(
    bot: &Bot,
    file_id: &teloxide::types::FileId,
    dest: &std::path::Path,
) -> crate::error::Result<()> {
    let file = bot
        .get_file(file_id.clone())
        .await
        .map_err(|e| crate::error::Error::Telegram(e.to_string()))?;
    let mut dst = tokio::fs::File::create(dest).await?;
    bot.download_file(&file.path, &mut dst)
        .await
        .map_err(|e| crate::error::Error::Telegram(e.to_string()))?;
    // download_file делает write_all по чанкам, но не гарантирует, что данные
    // реально дошли до файла на диске (буферизация tokio::fs::File) — без
    // явного flush accept_upload (обычный std::fs) может прочитать
    // укороченный файл, а поздняя ошибка записи потеряется.
    dst.flush().await?;
    Ok(())
}

/// Скачивает присланный документ в память (размер проверен до вызова).
pub(super) async fn download_bytes(
    bot: &Bot,
    file_id: &teloxide::types::FileId,
) -> crate::error::Result<Vec<u8>> {
    let file = bot
        .get_file(file_id.clone())
        .await
        .map_err(|e| crate::error::Error::Telegram(e.to_string()))?;
    let mut buf = Vec::new();
    bot.download_file(&file.path, &mut buf)
        .await
        .map_err(|e| crate::error::Error::Telegram(e.to_string()))?;
    Ok(buf)
}

/// Итоговый экран ПОСЛЕ выдачи файлов: удаляет сообщение-источник и отправляет
/// результат вниз. Редактирование тут не годится — клавиатура осталась бы над
/// присланными файлами; delete+send держит её под ними, и при этом чат не
/// растёт: одно сообщение ушло, одно пришло.
pub(super) async fn finish_below(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    text: String,
    kb: InlineKeyboardMarkup,
) {
    let _ = bot.delete_message(chat, msg_id).await;
    let _ = bot
        .send_message(chat, render::pad_width(&text))
        .reply_markup(kb)
        .parse_mode(ParseMode::Html)
        .await;
}

/// Экран выбора маршрутов: заголовок и клавиатура собираются из одного набора
/// тумблеров (единственное место, где он превращается в строку AllowedIPs).
#[allow(clippy::too_many_arguments)]
async fn show_routes(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    ctx: &crate::bot::RouteCtx,
    sel: crate::vpn::validate::RouteSelection,
    subnet: Option<&str>,
    current: Option<&str>,
) {
    use crate::vpn::validate::{build_allowed_ips, NetPreset, RouteMode, V6Route};
    // Здесь важно только, есть ли что применять; IPv6-часть (она зависит от
    // инсталлера) выбирается при применении.
    let pending = build_allowed_ips(sel, subnet, V6Route::All);
    // В режиме исключений итог — два десятка CIDR; в заголовке показываем
    // сводку «всё, кроме …», сам список уйдёт в конфиг.
    let excluded = sel
        .nets()
        .map(NetPreset::cidr)
        .collect::<Vec<_>>()
        .join(", ");
    let pending = match (sel.mode, pending.as_deref()) {
        (_, None) => None,
        (RouteMode::Include, Some(v)) => Some(i18n::RoutePending::Routes(v)),
        (RouteMode::Exclude, Some(_)) => Some(i18n::RoutePending::AllExcept(&excluded)),
    };
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::routes_title(lang, ctx.name(), current, pending, sel.mode),
        menu::allowed_ips_menu(lang, sel, subnet, ctx.is_creating()),
    )
    .await;
}

/// Домашняя клавиатура по роли: владельцу — полное меню, групповому админу —
/// его сокращённое (кнопка смены группы при нескольких группах, «Мои
/// конфиги» — если он ещё и пользователь), пользователю — одна кнопка к его
/// конфигам: меню владельца он не видит никогда.
pub fn home_menu(
    role: &Role,
    lang: Lang,
    caps: &crate::vpn::InstallerCaps,
    settings: &Store,
    uid: i64,
) -> InlineKeyboardMarkup {
    match role {
        Role::GroupAdmin(groups) => menu::ga_main_menu(
            lang,
            groups.len() > 1,
            settings.user(uid).is_some(),
            help_available(settings, lang),
        ),
        Role::User => menu::user_home_menu(lang),
        Role::Owner | Role::Denied => menu::main_menu(lang, caps),
    }
}

/// Рабочая группа группового админа: единственная — сразу она; из нескольких —
/// сохранённый выбор, если он всё ещё валиден; иначе None (нужен экран выбора).
pub fn current_ga_group(settings: &Store, uid: i64, groups: &[i64]) -> Option<i64> {
    match groups {
        [only] => Some(*only),
        _ => settings.current_group(uid).filter(|g| groups.contains(g)),
    }
}

/// Клиент в зоне видимости роли? Владелец видит всех; групповой админ — только
/// клиентов своих групп (без группы — не видны). Логика в Role::can_see_client.
fn client_in_scope(role: &Role, settings: &Store, name: &str) -> bool {
    role.can_see_client(settings.client_group(name))
}

/// Можно ли роли переименовать клиента: владельцу — любого, групповому
/// админу — клиента своей группы (решение владельца). Проверяется дважды:
/// на кнопке (authorize) и перед применением в текстовом шаге — за время
/// диалога клиента могли перенести в чужую группу.
fn may_rename(role: &Role, settings: &Store, name: &str) -> bool {
    client_in_scope(role, settings, name)
}

/// `{дни}:{имя}` из `xpe:`/`xps:`. Дни — только из пресетов экрана срока:
/// произвольное число из подделанного callback не доходит до инсталлера.
fn parse_expiry_days(v: &str) -> Option<(u32, String)> {
    let (d, name) = v.split_once(':')?;
    let d: u32 = d.parse().ok()?;
    menu::EXPIRY_PRESET_DAYS
        .contains(&d)
        .then(|| (d, name.to_string()))
}

/// Можно ли роли менять срок клиента: тот же скоуп, что у остальных действий
/// над клиентом (владельцу — любой, групповому админу — своей группы).
fn may_edit_expiry(role: &Role, settings: &Store, name: &str) -> bool {
    client_in_scope(role, settings, name)
}

/// Единая точка авторизации callback-Action. Исчерпывающий match БЕЗ
/// wildcard — новый вариант Action не скомпилируется, пока автор явно не
/// отнесёт его к классу доступа (раньше guard'ы были размазаны по веткам
/// диспатча, и забытый guard в новом Action ничем не ловился).
fn authorize(action: &Action, role: &Role, settings: &Store, uid: i64) -> bool {
    use Action::*;
    if *role == Role::Denied {
        return false;
    }
    // Пользователь (самообслуживание) не входит в «доступно всем ролям»:
    // ему открыты только Menu/Lang/Unknown и свои конфиги (My*).
    let is_user = *role == Role::User;
    // Самообслуживание (все My*) — у кого есть строка в users, но не у
    // владельца: ему его конфиги не нужны, у него есть всё.
    let self_service = || !role.is_owner() && settings.user(uid).is_some();
    // Свой конфиг: живой клиент, владелец которого — этот uid. Чужие, ничьи и
    // удалённые конфиги не проходят.
    let owns = |name: &str| self_service() && settings.client_owner(name) == Some(uid);
    match action {
        Menu | Lang(_) | Unknown => true,
        // Экран помощи — пользователю и групповому админу; владельцу не нужен.
        Help => matches!(role, Role::User | Role::GroupAdmin(_)),
        MyConfigs | MyIssue => self_service(),
        MyCard(n) | MyRegenAsk(n) | MyRegenRun(n) | MyDeleteAsk(n) | MyDeleteRun(n) => owns(n),
        // Доступно всем аутентифицированным ролям. Шаги диалога создания
        // (срок, PSK, маршруты) — тоже: вход в диалог гейтится Add, а тот
        // открыт всем; правку маршрутов существующего клиента гейтит Modify
        // (owner-only) и повторная проверка роли в самой ветке.
        List | Add | Stats | Page(_) | Expiry(_) | AddPsk(_) | SetListFilter(_) | RouteToggle(_)
        | RouteMode | RouteCustom | RouteSkip | RouteApply => !is_user,
        // Экран/установка текущей группы: только GA, группа — только своя.
        GroupSelectMenu => matches!(role, Role::GroupAdmin(_)),
        GroupSelect(id) => matches!(role, Role::GroupAdmin(groups) if groups.contains(id)),
        // Действия над конкретным клиентом — по скоупу роли.
        ShowClient(name) | ClientHistory(name) | SendConf(name) | SendQr(name) | SendLink(name)
        | SendAll(name) | AskDelete(name) | ConfirmDelete(name) | Recreate(name) | Regen(name) => {
            client_in_scope(role, settings, name)
        }
        // Переименование — тоже по скоупу; та же проверка повторяется в
        // текстовом шаге перед применением.
        RenameAsk(name) => may_rename(role, settings, name),
        // Срок — по скоупу клиента, как и переименование; та же проверка
        // повторяется в текстовом шаге своего срока.
        ExpiryEdit(name)
        | ExpirySetDays(name, _)
        | ExpiryExtendDays(name, _)
        | ExpiryCustomAsk(name)
        | ExpiryClear(name) => may_edit_expiry(role, settings, name),
        // Всё остальное — только владелец.
        RegenAll
        | RegenAllRun(_)
        | AddBulk
        | AddBulkRun(_)
        | BulkExpiry(_)
        | AddBulkPsk(_)
        | Settings
        | SetLang(_)
        | SetPsk(_)
        | SetSlug(_)
        | LangModeCycle
        | SetConf(_)
        | SetQr(_)
        | SetLink(_)
        | Modify(_)
        | ModifyParam(_, _)
        | Restart
        | RestartRun
        | RepairModule
        | Backup
        | BackupNew
        | BackupList
        | BackupCard(_)
        | BackupDownload(_)
        | BackupDownloadAwg(_)
        | BackupRestore(_)
        | BackupRestoreYes(_, _)
        | BackupDelete(_)
        | BackupDeleteYes(_)
        | BackupComment(_)
        | BackupCommentClear
        | BackupNewSkip
        | BackupPin(_, _)
        | BackupVerify(_)
        | BackupUpload
        | BackupSchedule
        | BackupSchedSet(_)
        | Check
        | Diagnose
        | DiagnoseRun(_)
        | Groups
        | GroupCreate
        | GroupCard(_)
        | GroupRenameAsk(_)
        | GroupQuotaAsk(_)
        | GroupAdmins(_)
        | GroupAdminRemove(_, _)
        | GroupInvite(_)
        | GroupInviteRevoke(_)
        | GroupAdminById(_)
        | GroupDeleteAsk(_)
        | GroupDeleteDetach(_)
        | GroupDeleteAllAsk(_)
        | GroupDeleteAllYes(_)
        | GroupRegenAsk(_)
        | GroupRegenRun(_)
        | MoveClientAsk(_)
        | MoveClientTo(_, _)
        | GroupScopeAsk
        | GroupScopeSet(_)
        // Раздел «Сеть»; текстовые шаги (порт, адрес) проверяют роль заново.
        | Network
        | NetBlockRuAsk(_)
        | NetBlockRuRun(_)
        | NetPortAsk
        | NetPortRun(_)
        | NetExitAsk
        | NetExitOffAsk
        | NetExitRun(_)
        // Пользователи и назначение конфигов — только владелец.
        | Users
        | UsersPage(_)
        | UserCard(_)
        | UserConfigs(_)
        | UserLimitAsk(_)
        | UserLimitDefault(_)
        | UserExpiryMenu(_)
        | UserExpiryAdd(_, _)
        | UserExpiryCustomAsk(_)
        | UserExpiryClear(_)
        | UserDeleteAsk(_)
        | UserDeleteKeep(_)
        | UserDeleteAllAsk(_)
        | UserDeleteAllYes(_)
        | UserAddPick
        | UserInvite
        | UserInviteRevoke
        | UsersExpiryResume
        | SetUserLimitAsk
        | AssignAsk(_)
        | AssignTo(_, _)
        | Unassign(_)
        // Редактор своих текстов; текстовые шаги проверяют роль заново.
        | Texts
        | TextSlot(_)
        | TextEdit(_, _)
        | TextSave
        | TextRedo
        | TextCancel
        | TextPreview(_, _)
        | TextAskReset(_)
        | TextReset(_)
        | MotdAudience
        | MotdAskExpiry
        | MotdClearExpiry
        | MotdAskBroadcast
        | MotdBroadcast
        | TextsExport
        | TextsAskImport
        | TextsImportApply => role.is_owner(),
    }
}

/// Группа для привязки клиента в finish_add. При recreate — существующая
/// привязка: пересоздание не отвязывает клиента у владельца и не переносит
/// его в текущую группу группового админа (скоуп на объект уже перепроверен
/// вызывающим). Новому клиенту: групповому админу — его текущая группа,
/// владельцу — без группы. None — текущей группы нет (нужен экран выбора).
fn group_for_new_client(
    role: &Role,
    settings: &Store,
    uid: i64,
    recreate: bool,
    name: &str,
) -> Option<Option<i64>> {
    if recreate {
        return Some(settings.client_group(name));
    }
    match role {
        Role::GroupAdmin(groups) => current_ga_group(settings, uid, groups).map(Some),
        _ => Some(None),
    }
}

/// Привязка строки только что созданного клиента: группа (атомарно с квотой
/// для нового клиента с группой) и хозяин. Строка с этим именем могла остаться
/// от удалённого клиента — «воскресшая» не должна унаследовать ни его группу,
/// ни пользователя-хозяина, поэтому оба сбрасываются безусловно. При recreate
/// хозяин сохраняется (клиент тот же, пересоздаются только ключи).
fn bind_new_client(
    store: &Store,
    name: &str,
    group: Option<i64>,
    recreate: bool,
    now: i64,
) -> crate::store::QuotaAssign {
    let outcome = match group {
        Some(gid) if !recreate => store.try_assign_client_group(name, gid, now),
        _ => {
            store.assign_client_group(name, group, now);
            crate::store::QuotaAssign::Assigned
        }
    };
    if !recreate && !store.set_client_owner(name, None, now) {
        tracing::error!(client = name, "не удалось сбросить хозяина нового клиента");
    }
    outcome
}

/// Нужен ли откат создания: не-recreate клиент не влез в квоту группы
/// (проиграна гонка — ранняя проверка прошла, атомарная привязка нет).
fn add_needs_quota_rollback(recreate: bool, outcome: &crate::store::QuotaAssign) -> bool {
    !recreate && *outcome == crate::store::QuotaAssign::Full
}

/// Скоуп по роли: владельцу — сохранённый фильтр группы; групповому админу —
/// текущая группа или None (нужен экран выбора группы).
fn scope_for(role: &Role, settings: &Store, uid: i64) -> Option<ListScope> {
    match role {
        Role::GroupAdmin(groups) => current_ga_group(settings, uid, groups).map(ListScope::Group),
        _ => Some(settings.owner_scope(uid)),
    }
}

/// Домашний экран роли (правкой `msg_id`): владельцу — главное меню, GA —
/// его меню с объявлением (или выбор группы), пользователю — «Мои конфиги».
/// Общий путь для «Меню» и устаревшей кнопки «Помощь».
#[allow(clippy::too_many_arguments)]
async fn show_home(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    settings: &Store,
    vpn: &Vpn,
    role: &Role,
    uid: i64,
) {
    match role {
        Role::GroupAdmin(groups) => match current_ga_group(settings, uid, groups) {
            Some(gid) => {
                let gname = settings.group(gid).map(|g| g.name).unwrap_or_default();
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    ga_home_text(settings, lang, uid, Some(&gname), now_epoch()),
                    home_menu(role, lang, &vpn.caps().await, settings, uid),
                )
                .await;
            }
            None => show_group_select(bot, chat, msg_id, lang, settings, groups).await,
        },
        Role::User => users::show_my_configs(bot, chat, Some(msg_id), lang, settings, uid).await,
        Role::Owner | Role::Denied => {
            edit_or_send(
                bot,
                chat,
                msg_id,
                i18n::menu_title(lang, service_name(settings, lang).as_deref()),
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
    }
}

/// Экран выбора группы для группового админа (общий для List/Stats/Menu/Add).
async fn show_group_select(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    settings: &Store,
    groups: &[i64],
) {
    let rows: Vec<_> = groups.iter().filter_map(|g| settings.group(*g)).collect();
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::select_group_title(lang),
        menu::group_select_menu(lang, &rows),
    )
    .await;
}

/// Перерисовывает экран настроек: заголовок и клавиатура собираются из одних
/// и тех же текущих значений тумблеров (единственное место, где они читаются
/// для этого экрана).
async fn show_settings(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, settings: &Store) {
    edit_or_send(
        bot,
        chat,
        msg_id,
        i18n::settings_title(
            lang,
            settings.psk_default(),
            settings.name_slug(),
            settings.deliver_conf(),
            settings.deliver_qr(),
            settings.deliver_link(),
        ),
        menu::settings_menu(
            lang,
            settings.psk_default(),
            settings.name_slug(),
            settings.deliver_conf(),
            settings.deliver_qr(),
            settings.deliver_link(),
            settings.user_max_default(),
            settings.lang_mode(),
        ),
    )
    .await;
}

/// Сохраняет выбор языка пользователем. В принудительном режиме (`forced`)
/// язык один на всех: выбор игнорируется, сохранённый язык не трогаем.
/// Возвращает, был ли выбор записан.
fn apply_lang_choice(store: &Store, uid: i64, l: Lang) -> bool {
    if store.lang_mode().forced().is_some() {
        return false;
    }
    store.set_lang(uid, l);
    true
}

/// Код режима языков для детали события журнала.
fn lang_mode_code(m: LangMode) -> &'static str {
    match m {
        LangMode::Both => "both",
        LangMode::Ru => "ru",
        LangMode::En => "en",
    }
}

/// Перерисовывает карточку группы: заголовок и клавиатура из одного чтения БД.
/// `notice` — строка результата только что выполненного действия (админ удалён,
/// инвайт отозван). Она идёт первой строкой карточки, а не отдельным
/// сообщением: результат виден, а чат не растёт.
#[allow(clippy::too_many_arguments)]
async fn show_group_card(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    vpn: &Vpn,
    settings: &Store,
    id: i64,
    notice: Option<String>,
) {
    let Some(g) = settings.group(id) else {
        edit_or_send(
            bot,
            chat,
            msg_id,
            i18n::not_found(lang),
            menu::main_menu(lang, &vpn.caps().await),
        )
        .await;
        return;
    };
    let count = settings.group_client_count(id);
    let admins = settings.group_admin_ids(id);
    let has_invite = settings.active_invite(id, now_epoch()).is_some();
    let card = i18n::group_card(lang, &g.name, count, g.max_clients, admins.len());
    let text = match notice {
        Some(n) => format!("{n}\n\n{card}"),
        None => card,
    };
    edit_or_send(
        bot,
        chat,
        msg_id,
        text,
        menu::group_card_menu(lang, id, has_invite),
    )
    .await;
}

/// Перерисовывает экран списка бэкапов: сводит таблицу `backups` с
/// файловой системой (`reconcile`) и добавляет снапшоты инсталлера отдельным
/// блоком под основным списком.
async fn show_backup_list(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    vpn: &Arc<Vpn>,
    store: &Arc<Store>,
) {
    let (v, s) = (vpn.clone(), store.clone());
    let (mut rows, snaps) = blocking(move || {
        (
            crate::backup::service::reconcile(&v, &s),
            crate::backup::service::installer_snapshots(&v),
        )
    })
    .await
    .unwrap_or_default();
    // Строку, ts которой не разбирается обратно в Key, нарисовать нельзя:
    // кнопка карточки была бы мёртвой. `backups_list` такие пропускает, так
    // что и в счётчике заголовка их быть не должно.
    rows.retain(|r| {
        crate::backup::format::ts_from_bundle_name(&r.name)
            .and_then(crate::backup::Key::parse)
            .is_some()
    });
    if rows.is_empty() && snaps.is_empty() {
        edit_or_send(
            bot,
            chat,
            msg_id,
            i18n::backups_empty(lang),
            menu::backup_menu(lang),
        )
        .await;
        return;
    }
    let keep = store.backup_schedule().keep;
    let pinned = rows.iter().filter(|r| r.pinned).count();
    let mut title = i18n::backups_list_title(lang, rows.len(), keep, pinned);
    if !snaps.is_empty() {
        title.push('\n');
        title.push_str(&i18n::installer_snapshots_label(lang));
    }
    edit_or_send(
        bot,
        chat,
        msg_id,
        title,
        menu::backups_list(lang, &rows, &snaps),
    )
    .await;
}

/// Перерисовывает карточку одного бэкапа (бандл бота или снапшот инсталлера)
/// по ключу. `notice` — строка результата только что выполненного действия
/// (комментарий сохранён, пин переключён, проверка выполнена) — первой
/// строкой карточки, как в `show_group_card`. `verify` — результат последней
/// проверки sha256, если карточка открыта сразу после неё.
#[allow(clippy::too_many_arguments)]
async fn show_backup_card(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    vpn: &Arc<Vpn>,
    store: &Arc<Store>,
    key: &crate::backup::Key,
    notice: Option<String>,
    verify: Option<bool>,
) {
    use crate::backup::service::{find, Located};
    let (v, s, k) = (vpn.clone(), store.clone(), key.clone());
    let Some(located) = blocking(move || find(&v, &s, &k)).await.ok().flatten() else {
        edit_or_send(
            bot,
            chat,
            msg_id,
            i18n::backup_not_found(lang),
            menu::backup_menu(lang),
        )
        .await;
        return;
    };
    let (card, kb) = match located {
        Located::Bundle(row, _) => (
            i18n::backup_card(lang, &row, verify),
            menu::backup_card(lang, key.ts(), row.pinned),
        ),
        Located::Installer(bf) => (
            i18n::installer_card_text(lang, &bf),
            menu::installer_card(lang, key.ts()),
        ),
    };
    let text = match notice {
        Some(n) => format!("{n}\n\n{card}"),
        None => card,
    };
    edit_or_send(bot, chat, msg_id, text, kb).await;
}

/// Создаёт бэкап (ручной, с опциональным комментарием) и показывает карточку
/// результата. Общий путь для «пропустить комментарий» и для ответа текстом
/// в `State::AwaitingBackupComment`.
#[allow(clippy::too_many_arguments)]
async fn run_backup_create(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    cfg: &Arc<Config>,
    vpn: &Arc<Vpn>,
    store: &Arc<Store>,
    uid: i64,
    comment: Option<String>,
) {
    let pid = progress(bot, chat, msg_id, i18n::backup_creating(lang)).await;
    let s = store.backup_schedule();
    match crate::backup::service::create(
        vpn,
        store,
        crate::store::BackupKind::Manual,
        Some(uid),
        comment,
        s.include_db,
        s.keep,
    )
    .await
    {
        Ok(c) => {
            store.log_event(
                now_epoch(),
                EventKind::Backup,
                None,
                Some(uid),
                Some(&c.row.name),
            );
            // Удачный ручной бэкап закрывает серию сбоев так же, как удачный
            // автоматический: иначе планировщик продолжит ретраить по бэкоффу
            // и слать напоминания о сбое, хотя бэкап только что прошёл.
            let prev = store.backup_failure();
            store.set_backup_failure(None);
            if let Some(n) = crate::backup::schedule::after_success(prev.as_ref()) {
                let name = c.row.name.clone();
                crate::backup::notify::owners(bot, cfg, store, |l| {
                    (
                        i18n::backup_recovered(l, n, &name),
                        menu::backup_notice_menu(l),
                    )
                })
                .await;
            }
            let ts = crate::backup::format::ts_from_bundle_name(&c.row.name)
                .unwrap_or_default()
                .to_string();
            show_backup_card(
                bot,
                chat,
                pid,
                lang,
                vpn,
                store,
                &crate::backup::Key::Bundle(ts),
                Some(i18n::backup_done(lang, &c.row.name)),
                None,
            )
            .await;
        }
        Err(e) => {
            tracing::error!(error = %e, "backup провалился");
            edit_or_send(
                bot,
                chat,
                pid,
                i18n::error_text(lang, &e),
                menu::backup_menu(lang),
            )
            .await;
        }
    }
}

async fn message_handler(
    bot: Bot,
    dialogue: MyDialogue,
    msg: Message,
    cfg: Arc<Config>,
    vpn: Arc<Vpn>,
    settings: Arc<Store>,
) -> HandlerResult {
    if !msg.chat.is_private() {
        // Бот доставляет секреты (конфиги, QR, ссылки, бэкапы, диагностику) в чат
        // апдейта, а авторизует по user_id — в группе это грозит утечкой всем
        // участникам. Отклоняем до auth-гейта, чтобы вообще не трогать VPN/settings.
        bot.send_message(msg.chat.id, i18n::private_only(settings.lang_mode()))
            .await?;
        return Ok(());
    }

    // Инвайт-ссылка: /start inv_<token>. Обрабатывается ДО роль-гейта —
    // приглашённый ещё не имеет никакой роли. Токен одноразовый с TTL, так что
    // подбор мусорных токенов даёт лишь "ссылка недействительна".
    if let Some(payload) = msg
        .text()
        .and_then(|t| t.strip_prefix("/start inv_"))
        .map(str::trim)
    {
        let uid = user_id_of_msg(&msg).unwrap_or(0);
        let lang = settings.lang(uid);
        match settings.use_invite(payload, uid, now_epoch()) {
            crate::store::InviteUse::Joined(gid) => {
                let gname = settings.group(gid).map(|g| g.name).unwrap_or_default();
                settings.log_event(
                    now_epoch(),
                    EventKind::InviteUse,
                    None,
                    Some(uid),
                    Some(&format!("group={gid}")),
                );
                settings.log_event(
                    now_epoch(),
                    EventKind::AdminAdd,
                    None,
                    Some(uid),
                    Some(&format!("group={gid} via=invite")),
                );
                settings.set_current_group(uid, gid);
                // multi по факту: пользователь мог уже быть админом других
                // групп — кнопку смены группы прячем только при единственной.
                let multi = settings.admin_group_ids(uid).len() > 1;
                bot.send_message(
                    msg.chat.id,
                    render::pad_width(&i18n::joined_group(lang, &gname)),
                )
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::ga_main_menu(
                    lang,
                    multi,
                    settings.user(uid).is_some(),
                    help_available(&settings, lang),
                ))
                .await?;
                // Уведомить владельцев о новом админе.
                for owner in &cfg.admin_ids {
                    let _ = bot
                        .send_message(
                            ChatId(*owner),
                            i18n::owner_notified_join(settings.lang(*owner), uid, &gname),
                        )
                        .parse_mode(ParseMode::Html)
                        .await;
                }
            }
            crate::store::InviteUse::AlreadyAdmin(gid) => {
                let gname = settings.group(gid).map(|g| g.name).unwrap_or_default();
                let multi = settings.admin_group_ids(uid).len() > 1;
                bot.send_message(
                    msg.chat.id,
                    render::pad_width(&i18n::joined_group(lang, &gname)),
                )
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::ga_main_menu(
                    lang,
                    multi,
                    settings.user(uid).is_some(),
                    help_available(&settings, lang),
                ))
                .await?;
            }
            crate::store::InviteUse::Invalid => {
                bot.send_message(msg.chat.id, i18n::invite_invalid(lang))
                    .await?;
            }
        }
        dialogue.update(State::Idle).await?;
        return Ok(());
    }

    // Приглашение в пользователи: /start usr_<token>. Тоже ДО роль-гейта —
    // приглашённый пока Denied; владелец токен не тратит (см. join_by_invite).
    if let Some(token) = msg
        .text()
        .and_then(|t| t.strip_prefix("/start usr_"))
        .map(str::trim)
    {
        let Some(from) = msg.from.as_ref() else {
            return Ok(());
        };
        users::join_by_invite(
            &bot,
            msg.chat.id,
            &settings,
            &cfg.admin_ids,
            from.id.0 as i64,
            &from.full_name(),
            from.username.as_deref(),
            Some(from.first_name.as_str()),
            token,
        )
        .await;
        dialogue.update(State::Idle).await?;
        return Ok(());
    }

    let uid = user_id_of_msg(&msg).unwrap_or(0);
    let role = resolve_role(uid, &cfg.admin_ids, &settings);
    // Выбранные в Telegram люди: только владелец, только в ожидании выбора и
    // только ответ на нашу кнопку. Всё прочее молча игнорируется — иначе
    // кто угодно мог бы прислать users_shared и добавить себя.
    if let Some(shared) = msg.shared_users() {
        let state = dialogue.get().await?.unwrap_or_default();
        let awaiting = matches!(state, State::AwaitingUserPick { .. });
        if users::accept_shared(role.is_owner(), awaiting, shared.request_id.0) {
            dialogue.update(State::Idle).await?;
            users::finish_pick(
                &bot,
                msg.chat.id,
                settings.lang(uid),
                &settings,
                &cfg.admin_ids,
                uid,
                shared,
            )
            .await;
        } else if users::shared_is_stale(role.is_owner(), awaiting, shared.request_id.0) {
            // Выбор закрыт другим путём (кнопка, ссылка), а клавиатура
            // осталась — данные не трогаем, только снимаем её.
            bot.send_message(msg.chat.id, session_expired_text(settings.lang(uid)))
                .reply_markup(teloxide::types::KeyboardRemove::new())
                .await?;
        }
        return Ok(());
    }
    if role == Role::Denied {
        tracing::warn!(user_id = uid, "отклонён доступ (message)");
        let (text, html) = denied_reply(&settings, settings.lang(uid));
        let req = bot.send_message(msg.chat.id, text);
        if html {
            req.parse_mode(ParseMode::Html).await?;
        } else {
            req.await?;
        }
        return Ok(());
    }
    let lang = settings.lang(uid);
    if !role.is_owner() {
        if let Some(from) = msg.from.as_ref() {
            // Имя и @username в списке владельца — свежие (строки в users нет
            // — UPDATE ничего не тронет).
            settings.touch_user(uid, &from.full_name(), from.username.as_deref());
        }
    }

    let state = dialogue.get().await?.unwrap_or_default();
    // Пользователю доступны только свои диалоги: любой «чужой» state
    // (остался от прежней роли, например групповой админ → пользователь)
    // сбрасывается, а не исполняется — тексты владельца/GA ему закрыты.
    if role == Role::User && !matches!(state, State::Idle | State::AwaitingMyLabel { .. }) {
        dialogue.update(State::Idle).await?;
        bot.send_message(msg.chat.id, session_expired_text(lang))
            .await?;
        return Ok(());
    }
    // Команда посреди редактора текстов — выход из диалога: дальше как /start.
    let state = match state {
        State::AwaitingText { .. }
        | State::ConfirmText { .. }
        | State::AwaitingMotdExpiry { .. }
        | State::AwaitingTextsFile { .. }
            if editor::classify_input(msg.text()) == editor::Input::Leave =>
        {
            State::Idle
        }
        s => s,
    };
    match state {
        // Команда посреди ввода метки — выход из диалога на экран конфигов,
        // а не попытка сделать из «/start» метку.
        State::AwaitingMyLabel { .. } if msg.text().is_some_and(|t| t.starts_with('/')) => {
            dialogue.update(State::Idle).await?;
            users::show_my_configs(&bot, msg.chat.id, None, lang, &settings, uid).await;
        }
        State::AwaitingMyLabel { prompt } => {
            let label = msg.text().unwrap_or_default();
            match users::issue_config(&bot, msg.chat.id, prompt, &vpn, &settings, lang, uid, label)
                .await
            {
                Some(prompt) => dialogue.update(State::AwaitingMyLabel { prompt }).await?,
                None => dialogue.update(State::Idle).await?,
            }
        }
        State::AwaitingUserLimit {
            uid: target,
            prompt,
        } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            match users::parse_limit(msg.text().unwrap_or_default()) {
                Some(n) => {
                    dialogue.update(State::Idle).await?;
                    users::set_limit(
                        &bot,
                        msg.chat.id,
                        prompt,
                        lang,
                        &settings,
                        uid,
                        target,
                        Some(n),
                    )
                    .await;
                }
                None => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_user_limit(lang),
                        menu::user_limit_menu(lang, target),
                    )
                    .await;
                }
            }
        }
        State::AwaitingUserExpiry {
            uid: target,
            prompt,
        } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            match crate::vpn::validate::expiry_to_secs(msg.text().unwrap_or_default()) {
                Ok(secs) => {
                    dialogue.update(State::Idle).await?;
                    users::change_expiry(
                        &bot,
                        msg.chat.id,
                        prompt,
                        lang,
                        &vpn,
                        &settings,
                        uid,
                        target,
                        users::ExpiryChange::Add(secs),
                    )
                    .await;
                }
                Err(_) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        format!(
                            "{}\n\n{}",
                            i18n::bad_expiry(lang),
                            i18n::ask_custom_expiry(lang)
                        ),
                        menu::user_expiry_menu(lang, target),
                    )
                    .await;
                }
            }
        }
        State::AwaitingUserDefaultLimit { prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            match users::parse_limit(msg.text().unwrap_or_default()) {
                Some(n) => {
                    settings.set_user_max_default(n);
                    settings.log_event(
                        now_epoch(),
                        EventKind::UserLimit,
                        None,
                        Some(uid),
                        Some(&format!("default={n}")),
                    );
                    dialogue.update(State::Idle).await?;
                    show_settings(&bot, msg.chat.id, prompt, lang, &settings).await;
                }
                None => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_user_limit(lang),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingText {
            slot,
            lang: l,
            prompt,
        } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let name = msg
                .from
                .as_ref()
                .map(|f| f.first_name.clone())
                .unwrap_or_default();
            let next =
                editor::text_input(&bot, &msg, lang, &settings, slot, l, prompt, &name).await;
            dialogue.update(next).await?;
        }
        State::AwaitingTextsFile { prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let next = editor::import_file(&bot, &msg, lang, &settings, prompt).await;
            dialogue.update(next).await?;
        }
        State::AwaitingMotdExpiry { prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let next =
                editor::motd_expiry_input(&bot, msg.chat.id, prompt, lang, &settings, msg.text())
                    .await;
            dialogue.update(next).await?;
        }
        // Текст во время выбора людей («Отмена» или что угодно ещё) — выход
        // из выбора: клавиатура убирается, владелец возвращается в список.
        State::AwaitingUserPick { .. } => {
            dialogue.update(State::Idle).await?;
            if role.is_owner() {
                users::cancel_pick(&bot, msg.chat.id, lang, &settings).await;
            }
        }
        State::AwaitingName { prompt } => {
            let name = msg.text().unwrap_or_default().to_string();
            let slug = if settings.name_slug() {
                Some(crate::vpn::validate::gen_slug())
            } else {
                None
            };
            match crate::vpn::validate::normalize_name(&name, slug.as_deref()) {
                Ok(valid) => {
                    match vpn.exists(&valid).await {
                        Ok(false) => {
                            let confirm_line = match lang {
                                Lang::Ru => format!("Клиент: {valid}"),
                                Lang::En => format!("Client: {valid}"),
                            };
                            edit_or_send(
                                &bot,
                                msg.chat.id,
                                prompt,
                                format!("{confirm_line}\n{}", i18n::ask_expiry(lang)),
                                menu::expiry_menu(lang),
                            )
                            .await;
                            dialogue
                                .update(State::AwaitingExpiry {
                                    name: valid,
                                    recreate: false,
                                })
                                .await?;
                        }
                        Ok(true) => {
                            // Клавиатуру «Пересоздать» показываем только если этот
                            // клиент в скоупе роли — иначе групповой админ увидел бы
                            // кнопку для чужого клиента (клик всё равно блокирует
                            // client_in_scope в Action::Recreate, но предлагать её
                            // нельзя).
                            let kb = if client_in_scope(&role, &settings, &valid) {
                                menu::confirm_recreate(lang, &valid)
                            } else {
                                home_menu(&role, lang, &vpn.caps().await, &settings, uid)
                            };
                            edit_or_send(
                                &bot,
                                msg.chat.id,
                                prompt,
                                i18n::client_exists(lang, &valid),
                                kb,
                            )
                            .await;
                            dialogue.update(State::Idle).await?;
                        }
                        Err(e) => {
                            // list --json упал — не блокируем создание (fail-open).
                            tracing::warn!(error = %e, "exists check failed, proceeding without duplicate guard");
                            edit_or_send(
                                &bot,
                                msg.chat.id,
                                prompt,
                                i18n::ask_expiry(lang),
                                menu::expiry_menu(lang),
                            )
                            .await;
                            dialogue
                                .update(State::AwaitingExpiry {
                                    name: valid,
                                    recreate: false,
                                })
                                .await?;
                        }
                    }
                }
                Err(_e) => {
                    // Невалидное имя — остаёмся в том же state, вопрос
                    // перерисовывается с пометкой, а не дублируется.
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_name(lang, settings.name_slug()),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingCustomExpiry {
            name,
            recreate,
            prompt,
        } => {
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::validate_expiry(&raw) {
                Ok(exp) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::psk_step(lang, settings.psk_default()),
                        menu::psk_step(lang, settings.psk_default()),
                    )
                    .await;
                    dialogue
                        .update(State::AwaitingPsk {
                            name,
                            expires: Some(exp),
                            recreate,
                        })
                        .await?;
                }
                Err(_e) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_expiry(lang),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingModifyValue {
            name,
            param,
            prompt,
        } => {
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::parse_modify_value(param, &raw) {
                Ok(value) => {
                    let pid = progress(&bot, msg.chat.id, prompt, i18n::creating(lang)).await;
                    let res = vpn.modify(&name, param, &value).await;
                    let caps = vpn.caps().await;
                    match res {
                        Ok(out) => {
                            settings.log_event(
                                now_epoch(),
                                EventKind::Modify,
                                Some(&name),
                                Some(uid),
                                Some(param.as_str()),
                            );
                            edit_or_send(
                                &bot,
                                msg.chat.id,
                                pid,
                                i18n::modify_done(lang, param, &out.value),
                                menu::client_card(
                                    lang,
                                    &name,
                                    role.is_owner(),
                                    card_ownership(&settings, &name),
                                    &caps,
                                ),
                            )
                            .await;
                        }
                        Err(e) => {
                            tracing::error!(error = %e, "modify провалился");
                            edit_or_send(
                                &bot,
                                msg.chat.id,
                                pid,
                                i18n::error_text(lang, &e),
                                menu::client_card(
                                    lang,
                                    &name,
                                    role.is_owner(),
                                    card_ownership(&settings, &name),
                                    &caps,
                                ),
                            )
                            .await;
                        }
                    }
                    dialogue.exit().await?;
                }
                Err(_e) => {
                    // Невалидный ввод — остаёмся в том же state, даём попробовать снова.
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        format!("⚠️ {}", i18n::ask_modify_param(lang, param)),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingRenameName { old, prompt } => {
            // Права — заново: за время диалога клиента могли перенести в
            // чужую группу, а админа — снять с группы.
            if !may_rename(&role, &settings, &old) {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::access_denied(lang),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            // Имя — ровно как при создании (решение владельца): со слагом
            // к введённому добавляется новый случайный префикс.
            let slug_on = settings.name_slug();
            let slug = slug_on.then(crate::vpn::validate::gen_slug);
            let raw = msg.text().unwrap_or_default().to_string();
            // Невалидное, прежнее или занятое имя — остаёмся в диалоге:
            // предупреждение и вопрос заново в том же сообщении.
            let retry =
                |warn: String| format!("{warn}\n\n{}", i18n::ask_rename(lang, &old, slug_on));
            let new = match crate::vpn::validate::normalize_name(&raw, slug.as_deref()) {
                Ok(new) => new,
                Err(_) => {
                    let text = retry(i18n::bad_name(lang, slug_on));
                    edit_or_send(&bot, msg.chat.id, prompt, text, menu::cancel_menu(lang)).await;
                    return Ok(());
                }
            };
            if new == old {
                let text = retry(i18n::rename_unchanged(lang));
                edit_or_send(&bot, msg.chat.id, prompt, text, menu::cancel_menu(lang)).await;
                return Ok(());
            }
            match vpn.exists(&new).await {
                Ok(false) => {}
                Ok(true) => {
                    let taken = crate::error::Error::Refused(crate::error::Refusal::NameTaken);
                    let text = retry(i18n::error_text(lang, &taken));
                    edit_or_send(&bot, msg.chat.id, prompt, text, menu::cancel_menu(lang)).await;
                    return Ok(());
                }
                // list --json упал — не блокируем: занятое имя отвергнет сам
                // инсталлер (NameTaken).
                Err(e) => {
                    tracing::warn!(error = %e, "exists check failed, rename proceeds without duplicate guard");
                }
            }
            let pid = progress(&bot, msg.chat.id, prompt, i18n::renaming(lang)).await;
            // Блокировка реестра — на всё «rename на сервере → rename в базе»:
            // иначе сборщик, прочитавший stats до переименования, воскресит
            // старое имя. Сообщения в Telegram — уже после её снятия.
            // Раз сервер переименовал, любая строка `new` в базе устарела
            // (удалённый клиент, которого коллектор ещё не пометил): база
            // отодвигает её в `new#<id>`.
            let outcome = {
                let _roster = vpn.roster_lock().lock().await;
                match vpn.rename(&old, &new).await {
                    Ok(_) => Ok(settings.rename_client(&old, &new, now_epoch(), uid)),
                    Err(e) => Err(e),
                }
            };
            let caps = vpn.caps().await;
            match outcome {
                Ok(db) => {
                    let mut notes: Vec<String> = Vec::new();
                    if let Err(e) = db {
                        // На сервере клиент уже переименован — не откатываем,
                        // только предупреждаем, что история могла остаться.
                        tracing::error!(
                            error = %e,
                            old = old.as_str(),
                            new = new.as_str(),
                            "переименование не записано в базу бота"
                        );
                        notes.push(i18n::rename_history_not_moved(lang));
                    }
                    if new.chars().count() > crate::vpn::validate::ANDROID_NAME_MAX {
                        notes.push(i18n::android_name_warning(lang, &new));
                    }
                    let done = i18n::renamed(lang, &old, &new);
                    let text = if notes.is_empty() {
                        done
                    } else {
                        format!("{done}\n\n{}", notes.join("\n"))
                    };
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        pid,
                        text,
                        menu::client_card(
                            lang,
                            &new,
                            role.is_owner(),
                            card_ownership(&settings, &new),
                            &caps,
                        ),
                    )
                    .await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "rename провалился");
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        pid,
                        i18n::error_text(lang, &e),
                        menu::client_card(
                            lang,
                            &old,
                            role.is_owner(),
                            card_ownership(&settings, &old),
                            &caps,
                        ),
                    )
                    .await;
                }
            }
            dialogue.exit().await?;
        }
        State::AwaitingPort { current, prompt } => {
            // Права — заново, как в остальных шагах диалога.
            if !role.is_owner() {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::access_denied(lang),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            // «Не текущий» — по свежему check: порт могли сменить, пока шёл
            // диалог; при сбое check — тот, что показан в вопросе.
            let current = match vpn.check().await {
                Ok(r) => r.port.number,
                Err(e) => {
                    tracing::warn!(error = %e, "check при вводе порта провалился");
                    current
                }
            };
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::parse_port_input(&raw, current) {
                Ok(port) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::confirm_port(lang, current, port),
                        menu::net_confirm_menu(lang, &format!("net:port:go:{port}")),
                    )
                    .await;
                    dialogue.exit().await?;
                }
                Err(e) => {
                    let warn = match e {
                        crate::vpn::validate::ValidateError::SamePort => i18n::same_port(lang),
                        _ => i18n::bad_port(lang),
                    };
                    let text = format!("{warn}\n\n{}", i18n::ask_port(lang, current));
                    edit_or_send(&bot, msg.chat.id, prompt, text, menu::net_back_menu(lang)).await;
                    dialogue
                        .update(State::AwaitingPort { current, prompt })
                        .await?;
                }
            }
        }
        State::AwaitingExitIp { prompt } => {
            if !role.is_owner() {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::access_denied(lang),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::parse_exit_ip_input(&raw) {
                Ok(ip) => {
                    let ip = ip.to_string();
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::confirm_exit_ip(lang, Some(&ip)),
                        menu::net_confirm_menu(lang, &format!("net:exit:go:{ip}")),
                    )
                    .await;
                    dialogue.exit().await?;
                }
                Err(_) => {
                    let text =
                        format!("{}\n\n{}", i18n::bad_exit_ip(lang), i18n::ask_exit_ip(lang));
                    edit_or_send(&bot, msg.chat.id, prompt, text, menu::net_back_menu(lang)).await;
                }
            }
        }
        State::AwaitingClientExpiry { name, prompt } => {
            // Права — заново: клиента могли перенести в чужую группу.
            if !may_edit_expiry(&role, &settings, &name) {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::access_denied(lang),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::validate_expiry(&raw) {
                Ok(exp) => {
                    apply_client_expiry(
                        &bot,
                        msg.chat.id,
                        prompt,
                        &vpn,
                        &settings,
                        &role,
                        lang,
                        uid,
                        &name,
                        crate::vpn::ExpiryOp::Set(exp),
                    )
                    .await;
                    dialogue.exit().await?;
                }
                // Неверный формат — остаёмся в диалоге, подсказка как при создании.
                Err(_) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        format!(
                            "{}\n\n{}",
                            i18n::bad_expiry(lang),
                            i18n::ask_custom_expiry(lang)
                        ),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingRoutesCustom { ctx, prompt } => {
            // Ручной ввод CIDR: значение применяется сразу — и при создании
            // (клиент создаётся, затем modify), и при правке существующего.
            let raw = msg.text().unwrap_or_default().to_string();
            let Ok(value) = crate::vpn::validate::parse_allowed_ips(&raw) else {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    format!(
                        "⚠️ {}",
                        i18n::ask_modify_param(lang, crate::vpn::validate::ModifyParam::AllowedIps)
                    ),
                    menu::cancel_menu(lang),
                )
                .await;
                return Ok(());
            };
            apply_routes(
                &bot,
                msg.chat.id,
                prompt,
                &dialogue,
                &vpn,
                &settings,
                lang,
                &role,
                uid,
                ctx,
                Some(value.as_str()),
            )
            .await?;
        }
        State::AwaitingModifyParam { name, prompt } => {
            // Пользователь ввёл текст вместо нажатия кнопки выбора параметра —
            // не сбрасываем диалог, переспрашиваем с подсказкой.
            edit_or_send(
                &bot,
                msg.chat.id,
                prompt,
                format!("{} {}", i18n::modify_param_select_title(lang), name),
                menu::modify_param_menu(lang, &name),
            )
            .await;
        }
        State::AwaitingBulkPrefix { prompt } => {
            let prefix = msg.text().unwrap_or_default().to_string();
            // Худший случай сразу (count=MAX_BULK, slug по текущей настройке):
            // слишком длинный префикс отбивается на первом шаге, а не после
            // выбора срока и PSK в finish_bulk.
            let slug_enabled = settings.name_slug();
            match crate::vpn::validate::validate_bulk_prefix(prefix.trim(), slug_enabled) {
                Ok(()) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::ask_bulk_count(lang),
                        menu::bulk_count_menu(lang),
                    )
                    .await;
                    dialogue
                        .update(State::AwaitingBulkCount {
                            prefix: prefix.trim().to_string(),
                        })
                        .await?;
                }
                Err(_) => {
                    let max = crate::vpn::validate::max_bulk_prefix_len(slug_enabled);
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_bulk_prefix(lang, max),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingBulkCustomExpiry {
            prefix,
            count,
            prompt,
        } => {
            let raw = msg.text().unwrap_or_default().to_string();
            match crate::vpn::validate::validate_expiry(&raw) {
                Ok(exp) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::psk_step(lang, settings.psk_default()),
                        menu::bulk_psk_step(lang, settings.psk_default()),
                    )
                    .await;
                    dialogue
                        .update(State::AwaitingBulkPsk {
                            prefix,
                            count,
                            expires: Some(exp),
                        })
                        .await?;
                }
                Err(_) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_expiry(lang),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingGroupName { prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().trim().to_string();
            if raw.is_empty() || raw.chars().count() > 32 {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::bad_group_name(lang),
                    menu::cancel_menu(lang),
                )
                .await;
            } else {
                match settings.create_group(&raw, now_epoch()) {
                    Ok(_) => {
                        settings.log_event(
                            now_epoch(),
                            EventKind::GroupCreate,
                            None,
                            Some(uid),
                            Some(&raw),
                        );
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::group_created(lang, &raw),
                            menu::main_menu(lang, &vpn.caps().await),
                        )
                        .await;
                        dialogue.update(State::Idle).await?;
                    }
                    Err(crate::store::GroupError::NameTaken) => {
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::group_name_taken(lang, &raw),
                            menu::cancel_menu(lang),
                        )
                        .await;
                    }
                    // NotFound для INSERT недостижим — сворачиваем в общий сбой.
                    Err(crate::store::GroupError::Db | crate::store::GroupError::NotFound) => {
                        let err = crate::error::Error::Telegram("db".into());
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::error_text(lang, &err),
                            menu::main_menu(lang, &vpn.caps().await),
                        )
                        .await;
                        dialogue.update(State::Idle).await?;
                    }
                }
            }
        }
        State::AwaitingGroupRename { id, prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().trim().to_string();
            if raw.is_empty() || raw.chars().count() > 32 {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::bad_group_name(lang),
                    menu::cancel_menu(lang),
                )
                .await;
            } else {
                match settings.rename_group(id, &raw) {
                    Ok(()) => {
                        settings.log_event(
                            now_epoch(),
                            EventKind::GroupRename,
                            None,
                            Some(uid),
                            Some(&raw),
                        );
                        show_group_card(
                            &bot,
                            msg.chat.id,
                            prompt,
                            lang,
                            &vpn,
                            &settings,
                            id,
                            Some(i18n::group_renamed(lang, &raw)),
                        )
                        .await;
                        dialogue.update(State::Idle).await?;
                    }
                    Err(crate::store::GroupError::NameTaken) => {
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::group_name_taken(lang, &raw),
                            menu::cancel_menu(lang),
                        )
                        .await;
                    }
                    Err(crate::store::GroupError::NotFound) => {
                        // Группу удалили, пока владелец вводил новое имя.
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::not_found(lang),
                            menu::main_menu(lang, &vpn.caps().await),
                        )
                        .await;
                        dialogue.update(State::Idle).await?;
                    }
                    Err(crate::store::GroupError::Db) => {
                        let err = crate::error::Error::Telegram("db".into());
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::error_text(lang, &err),
                            menu::main_menu(lang, &vpn.caps().await),
                        )
                        .await;
                        dialogue.update(State::Idle).await?;
                    }
                }
            }
        }
        State::AwaitingGroupQuota { id, prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().trim().to_string();
            match raw.parse::<i64>() {
                Ok(n) if (0..=100_000).contains(&n) => {
                    let quota = if n == 0 { None } else { Some(n) };
                    if settings.set_group_quota(id, quota) {
                        settings.log_event(
                            now_epoch(),
                            EventKind::GroupQuota,
                            None,
                            Some(uid),
                            Some(&format!(
                                "group={id} quota={}",
                                quota.map_or_else(|| "unlimited".to_string(), |q| q.to_string())
                            )),
                        );
                        show_group_card(
                            &bot,
                            msg.chat.id,
                            prompt,
                            lang,
                            &vpn,
                            &settings,
                            id,
                            Some(i18n::group_quota_set(lang, quota)),
                        )
                        .await;
                    } else {
                        // Группу удалили, пока владелец вводил лимит.
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::not_found(lang),
                            menu::main_menu(lang, &vpn.caps().await),
                        )
                        .await;
                    }
                    dialogue.update(State::Idle).await?;
                }
                _ => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_group_quota(lang),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingGroupAdminId { id, prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default().trim().to_string();
            match raw.parse::<i64>() {
                Ok(new_admin) if new_admin > 0 => {
                    let first_admin_ever = !settings.has_any_group_admin();
                    let gname = settings.group(id).map(|g| g.name).unwrap_or_default();
                    if settings.add_group_admin(id, new_admin, uid, now_epoch()) {
                        settings.log_event(
                            now_epoch(),
                            EventKind::AdminAdd,
                            None,
                            Some(uid),
                            Some(&format!("group={id} user={new_admin} via=manual")),
                        );
                        show_group_card(
                            &bot,
                            msg.chat.id,
                            prompt,
                            lang,
                            &vpn,
                            &settings,
                            id,
                            Some(i18n::admin_added(lang, new_admin, &gname)),
                        )
                        .await;
                        if first_admin_ever && !settings.name_slug() {
                            bot.send_message(msg.chat.id, i18n::slug_recommend(lang))
                                .reply_markup(menu::slug_recommend_menu(lang))
                                .await?;
                        }
                    } else {
                        edit_or_send(
                            &bot,
                            msg.chat.id,
                            prompt,
                            i18n::admin_already(lang, new_admin),
                            menu::cancel_menu(lang),
                        )
                        .await;
                    }
                    dialogue.update(State::Idle).await?;
                }
                _ => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::bad_admin_id(lang),
                        menu::cancel_menu(lang),
                    )
                    .await;
                }
            }
        }
        State::AwaitingBackupComment { target, prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let raw = msg.text().unwrap_or_default();
            let comment = match normalize_comment(raw) {
                Ok(c) => c,
                Err(()) => {
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        prompt,
                        i18n::comment_too_long(lang, crate::backup::MAX_COMMENT_CHARS),
                        menu::backup_comment_menu(lang, target.is_some()),
                    )
                    .await;
                    return Ok(());
                }
            };
            dialogue.update(State::Idle).await?;
            match target {
                None => {
                    run_backup_create(
                        &bot,
                        msg.chat.id,
                        prompt,
                        lang,
                        &cfg,
                        &vpn,
                        &settings,
                        uid,
                        comment,
                    )
                    .await
                }
                Some(ts) => {
                    let name = crate::backup::format::bundle_name(&ts);
                    settings.set_backup_comment(&name, comment.as_deref());
                    show_backup_card(
                        &bot,
                        msg.chat.id,
                        prompt,
                        lang,
                        &vpn,
                        &settings,
                        &crate::backup::Key::Bundle(ts),
                        Some(i18n::comment_saved(lang)),
                        None,
                    )
                    .await;
                }
            }
        }
        State::AwaitingBackupUpload { prompt } => {
            if !role.is_owner() {
                dialogue.update(State::Idle).await?;
                return Ok(());
            }
            let Some(doc) = msg.document() else {
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::upload_not_a_file(lang),
                    menu::backup_upload_menu(lang),
                )
                .await;
                return Ok(());
            };
            if let Err(code) = upload_precheck(doc.file_name.as_deref(), doc.file.size) {
                let reason = match code {
                    "too_large" => i18n::format_error(
                        lang,
                        &crate::backup::format::FormatError::TooLarge(doc.file.size as u64),
                    ),
                    _ => i18n::upload_not_a_file(lang),
                };
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    prompt,
                    i18n::upload_rejected(lang, &reason),
                    menu::backup_upload_menu(lang),
                )
                .await;
                return Ok(());
            }
            let pid = progress(&bot, msg.chat.id, prompt, i18n::upload_processing(lang)).await;
            // Индикатор мог уйти в новое сообщение (edit не удался) — дальше
            // редактируем именно его, поэтому синхронизируем диалог: иначе
            // следующая попытка (или сообщение об ошибке ниже) отредактирует
            // устаревший prompt.
            dialogue
                .update(State::AwaitingBackupUpload { prompt: pid })
                .await?;
            let tmp = match tempfile::tempdir() {
                Ok(t) => t,
                Err(e) => {
                    tracing::error!(error = %e, "не удалось создать временную папку для загрузки бэкапа");
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        pid,
                        i18n::error_text(lang, &e.into()),
                        menu::backup_menu(lang),
                    )
                    .await;
                    dialogue.update(State::Idle).await?;
                    return Ok(());
                }
            };
            // Локальное имя — только basename присланного файла (без `/`,
            // без абсолютных путей), иначе дефолт.
            let local_name = doc
                .file_name
                .as_deref()
                .and_then(|n| std::path::Path::new(n).file_name())
                .map(|n| n.to_os_string())
                .unwrap_or_else(|| "upload.tar.gz".into());
            let local = tmp.path().join(local_name);
            if let Err(e) = download_document(&bot, &doc.file.id, &local).await {
                tracing::error!(error = %e, "скачивание присланного бэкапа провалилось");
                edit_or_send(
                    &bot,
                    msg.chat.id,
                    pid,
                    i18n::error_text(lang, &e),
                    menu::backup_upload_menu(lang),
                )
                .await;
                return Ok(());
            }
            let (v, s, l) = (vpn.clone(), settings.clone(), local.clone());
            let accepted =
                blocking(move || crate::backup::service::accept_upload(&v, &s, &l, Some(uid)))
                    .await
                    .and_then(|r| r);
            match accepted {
                Ok(row) => {
                    dialogue.update(State::Idle).await?;
                    settings.log_event(
                        now_epoch(),
                        EventKind::BackupUpload,
                        None,
                        Some(uid),
                        Some(&row.name),
                    );
                    let ts = crate::backup::format::ts_from_bundle_name(&row.name)
                        .unwrap_or_default()
                        .to_string();
                    show_backup_card(
                        &bot,
                        msg.chat.id,
                        pid,
                        lang,
                        &vpn,
                        &settings,
                        &crate::backup::Key::Bundle(ts),
                        Some(i18n::upload_accepted(lang, &row.name)),
                        None,
                    )
                    .await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "загрузка бэкапа не прошла проверку");
                    // Остаёмся в состоянии: пользователь может прислать другой файл.
                    edit_or_send(
                        &bot,
                        msg.chat.id,
                        pid,
                        i18n::upload_rejected(lang, &i18n::error_text(lang, &e)),
                        menu::backup_upload_menu(lang),
                    )
                    .await;
                }
            }
        }
        _ => {
            // /start и всё прочее.
            if !settings.has_lang(uid) {
                // Язык-гейт: пользователь ещё не выбрал язык — показать выбор
                // без parse_mode (choose_language() не содержит HTML-разметки).
                bot.send_message(msg.chat.id, i18n::choose_language(settings.lang_mode()))
                    .reply_markup(menu::language_select())
                    .await?;
            } else {
                // Приветствие, не дошедшее раньше (человек ещё не открывал
                // бота, когда его добавили), — перед домашним экраном.
                let tg_name = msg.from.as_ref().map(|f| f.first_name.as_str());
                users::send_welcome_if_pending(&bot, &settings, msg.chat.id, uid, tg_name).await;
                match &role {
                    Role::GroupAdmin(groups) => match current_ga_group(&settings, uid, groups) {
                        Some(gid) => {
                            let gname = settings.group(gid).map(|g| g.name).unwrap_or_default();
                            bot.send_message(
                                msg.chat.id,
                                render::pad_width(&ga_home_text(
                                    &settings,
                                    lang,
                                    uid,
                                    Some(&gname),
                                    now_epoch(),
                                )),
                            )
                            .reply_markup(home_menu(&role, lang, &vpn.caps().await, &settings, uid))
                            .parse_mode(ParseMode::Html)
                            .await?;
                        }
                        None => {
                            let rows: Vec<_> =
                                groups.iter().filter_map(|g| settings.group(*g)).collect();
                            bot.send_message(
                                msg.chat.id,
                                render::pad_width(&i18n::select_group_title(lang)),
                            )
                            .reply_markup(menu::group_select_menu(lang, &rows))
                            .await?;
                        }
                    },
                    // Домашний экран пользователя — его конфиги.
                    Role::User => {
                        users::show_my_configs(&bot, msg.chat.id, None, lang, &settings, uid).await;
                    }
                    Role::Owner | Role::Denied => {
                        bot.send_message(
                            msg.chat.id,
                            render::pad_width(&i18n::menu_title(
                                lang,
                                service_name(&settings, lang).as_deref(),
                            )),
                        )
                        .reply_markup(menu::main_menu(lang, &vpn.caps().await))
                        .parse_mode(ParseMode::Html)
                        .await?;
                    }
                }
            }
            dialogue.update(State::Idle).await?;
        }
    }
    Ok(())
}

/// Создание клиента: `add`, привязка к группе, индивидуальные маршруты и
/// выдача файлов. `allowed_ips` = None — клиент остаётся на глобальном режиме
/// маршрутизации сервера. Some — маршруты ставит сам `add` через
/// `--allowed-ips`, если инсталлер это умеет; на старом сервере `add_client`
/// откатывается на обычное создание, и тогда значение доставляет отдельный
/// `modify`. Порядок важен: `modify` перегенерирует .conf/QR/vpn://, поэтому
/// файлы уходят после него.
///
/// Сообщение-источник (`msg_id`) служит индикатором «⏳», а затем удаляется в
/// пользу итогового экрана под файлами — чат не растёт.
#[allow(clippy::too_many_arguments)]
async fn finish_add(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    settings: &Store,
    lang: Lang,
    name: &str,
    expires: Option<&str>,
    psk: bool,
    allowed_ips: Option<&str>,
    recreate: bool,
    uid: i64,
    group: Option<i64>,
    role: &Role,
) {
    let home = home_menu(role, lang, &vpn.caps().await, settings, uid);
    let pid = progress(bot, chat, msg_id, i18n::creating(lang)).await;
    // Квота группы: проверка непосредственно перед созданием. Best-effort:
    // при двух конкурентных созданиях обе проверки могут пройти до add —
    // перелёт максимум на глубину гонки, системно квота не копится. Только
    // для не-recreate: recreate удаляет старого клиента перед add и сохраняет
    // его группу (group_for_new_client), нетто-число клиентов не растёт.
    if !recreate {
        if let Some(gid) = group {
            if let Some(remaining) = settings.group_remaining(gid) {
                if remaining < 1 {
                    let quota = settings.group(gid).and_then(|g| g.max_clients).unwrap_or(0);
                    edit_or_send(bot, chat, pid, i18n::quota_reached(lang, quota), home).await;
                    return;
                }
            }
        }
    }
    if recreate {
        // Удаляем старого клиента перед созданием нового. Если remove упадёт —
        // не создаём нового, показываем ошибку; старый клиент остаётся.
        if let Err(e) = vpn.remove(name).await {
            tracing::error!(error = %e, "remove перед recreate провалился");
            edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), home).await;
            return;
        }
    }
    // Предупреждения, которые не отменяют успех: попадают в итоговый экран
    // отдельными строками, а не самостоятельными сообщениями.
    let mut notes: Vec<String> = Vec::new();
    match vpn.add_client(name, expires, psk, allowed_ips).await {
        Ok(out) => {
            let routes_applied = out.routes_applied;
            let mut res = out.res;
            // Что реально записано в .conf: инсталлер v5.32.0+ возвращает это
            // в ответе add (на dual-stack сервере — с дописанным IPv6). На
            // пути add+modify ниже подставится отправленное значение.
            let mut applied_routes: Option<String> = if routes_applied {
                res.allowed_ips.clone()
            } else {
                None
            };
            settings.log_event(
                now_epoch(),
                EventKind::ClientAdd,
                Some(name),
                Some(uid),
                None,
            );
            // Безусловно, а не только при Some(group): строка клиента с этим
            // именем могла остаться от ранее удалённого клиента с чужим
            // group_id (ON CONFLICT... DO UPDATE в assign_client_group её не
            // создаёт заново, а перезатирает). Без безусловного вызова при
            // group=None «воскресшая» строка сохранила бы старую привязку —
            // группа-владелец получил бы доступ к новому чужому клиенту.
            //
            // Привязка к группе. Для нового клиента с группой — атомарно с
            // квотой: ранняя проверка выше могла пройти у двух конкурентов
            // одновременно (vpn.add занимает секунды), решает только этот
            // вызов. Recreate и клиент без группы — как раньше (квота не
            // растёт / не применима); безусловность вызова при group=None
            // сохраняется — см. комментарий про «воскресшую» строку выше.
            let outcome = bind_new_client(settings, name, group, recreate, now_epoch());
            if add_needs_quota_rollback(recreate, &outcome) {
                // Компенсация: клиент создан, но в группу не влез — удаляем
                // его и показываем «квота исчерпана». Артефакты не выдаём:
                // клиент через мгновение перестанет существовать. В историю
                // попадают ОБА события (add выше уже залогирован) — она
                // отражает то, что реально произошло.
                let gid = group.expect("rollback только при Some(group)");
                if let Err(e) = vpn.remove(name).await {
                    // Откат не удался: клиент существует, но без группы —
                    // виден только владельцу, чинится вручную. Пользователю —
                    // честная ошибка.
                    tracing::error!(error = %e, client = name, "не удалось откатить клиента после гонки квоты");
                    edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), home).await;
                    return;
                }
                settings.log_event(
                    now_epoch(),
                    EventKind::ClientRemove,
                    Some(name),
                    Some(uid),
                    Some("quota race rollback"),
                );
                let quota = settings.group(gid).and_then(|g| g.max_clients).unwrap_or(0);
                edit_or_send(bot, chat, pid, i18n::quota_reached(lang, quota), home).await;
                return;
            }
            // Откат для старого инсталлера: маршруты не уехали вместе с
            // созданием, ставим их отдельно — до выдачи файлов, потому что
            // modify перезаписывает .conf и перегенерирует QR/vpn://, иначе
            // пользователь получил бы артефакты с серверными AllowedIPs. Сбой
            // modify клиента не отменяет: он рабочий, просто с маршрутами
            // сервера.
            if let Some(value) = allowed_ips.filter(|_| !routes_applied) {
                match vpn
                    .modify(name, crate::vpn::validate::ModifyParam::AllowedIps, value)
                    .await
                {
                    Ok(_) => {
                        settings.log_event(
                            now_epoch(),
                            EventKind::Modify,
                            Some(name),
                            Some(uid),
                            Some(crate::vpn::validate::ModifyParam::AllowedIps.as_str()),
                        );
                        // modify перегенерировал .conf/QR/vpn:// — пути те же,
                        // но `uri` из ответа `add` уже устарел (он читался с
                        // диска ДО правки). Перечитываем, иначе в чат уйдёт
                        // ссылка со старыми маршрутами. Сбой чтения не
                        // критичен: остаются пути от add, файлы по ним уже
                        // обновлены.
                        if let Ok(fresh) = vpn.existing_files(name) {
                            res = fresh;
                        }
                        applied_routes = Some(value.to_string());
                    }
                    Err(e) => {
                        tracing::error!(error = %e, client = name, "modify AllowedIPs после add провалился");
                        notes.push(i18n::routes_apply_failed(lang));
                    }
                }
            }
            if let Some(applied) = applied_routes.as_deref() {
                notes.push(i18n::routes_applied_line(lang, applied));
            }
            if name.chars().count() > crate::vpn::validate::ANDROID_NAME_MAX {
                notes.push(i18n::android_name_warning(lang, name));
            }
            // Фильтр выдачи по тумблерам настроек (deliver_conf/qr/link): после
            // создания шлём только включённые артефакты. Ручная повторная выдача
            // через карточку клиента (SendConf/SendQr/SendLink/SendAll) фильтр
            // игнорирует — это явный запрос конкретного файла.
            let (conf, qr, link) = (
                settings.deliver_conf(),
                settings.deliver_qr(),
                settings.deliver_link(),
            );
            match render::send_client_files_filtered(bot, chat, lang, &res, conf, qr, link).await {
                // Инструкция к конфигу — только за реально ушедшими файлами.
                Ok(()) if render::delivers_anything(&res, conf, qr, link) => {
                    render::send_config_note_logged(bot, chat, settings, lang).await;
                }
                Ok(()) => {}
                Err(e) => {
                    tracing::error!(error = %e, "не удалось отправить файлы клиента");
                    notes.push(i18n::error_text(lang, &e));
                }
            }
        }
        // Гонка: клиент появился между проверкой exists() и add — скрипт молча
        // пропустил создание (rc 0). Показываем то же предупреждение, что и при
        // обычном совпадении имени; кнопку «Пересоздать» — только если клиент
        // в скоупе роли (как в AwaitingName: групповому админу нельзя
        // предлагать пересоздание чужого клиента).
        Err(crate::error::Error::ClientExists(_)) => {
            let kb = if client_in_scope(role, settings, name) {
                menu::confirm_recreate(lang, name)
            } else {
                home
            };
            edit_or_send(bot, chat, pid, i18n::client_exists(lang, name), kb).await;
            return;
        }
        Err(e) => {
            // Клиент не создан — ранний return, чтобы общий хвост не слал
            // «Готово» следом за ошибкой (#40). Клавиатуру возвращаем: без
            // неё пользователь оставался бы без меню после сбоя.
            tracing::error!(error = %e, "add провалился");
            edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), home).await;
            return;
        }
    }
    let text = if notes.is_empty() {
        i18n::done(lang)
    } else {
        format!("{}\n\n{}", i18n::done(lang), notes.join("\n"))
    };
    finish_below(bot, chat, pid, text, home).await;
}

/// Применяет выбранные маршруты. При создании — доводит диалог до `finish_add`
/// (клиент создаётся, затем получает AllowedIPs), при правке — один `modify`
/// существующему клиенту. Общая точка для кнопки «Применить», «Как на сервере»
/// (`value = None`, только при создании) и ручного ввода CIDR.
#[allow(clippy::too_many_arguments)]
async fn apply_routes(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    dialogue: &MyDialogue,
    vpn: &Vpn,
    settings: &Store,
    lang: Lang,
    role: &Role,
    uid: i64,
    ctx: crate::bot::RouteCtx,
    value: Option<&str>,
) -> HandlerResult {
    match ctx {
        crate::bot::RouteCtx::Create {
            name,
            expires,
            recreate,
            psk,
        } => {
            // Recreate: право на объект проверялось на входе в Action::Recreate —
            // за время диалога (срок/PSK/маршруты) владелец мог отозвать группу
            // у админа или перенести клиента. Перепроверяем перед созданием.
            if recreate && !client_in_scope(role, settings, &name) {
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(role, lang, &vpn.caps().await, settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            // Группа для привязки: при recreate — существующая привязка
            // клиента; новому клиенту группового админа — его текущая группа
            // (стала недоступна за время диалога — не создаём «в никуда»).
            let group = match group_for_new_client(role, settings, uid, recreate, &name) {
                Some(g) => g,
                None => {
                    if let Role::GroupAdmin(groups) = role {
                        show_group_select(bot, chat, msg_id, lang, settings, groups).await;
                    }
                    dialogue.exit().await?;
                    return Ok(());
                }
            };
            finish_add(
                bot,
                chat,
                msg_id,
                vpn,
                settings,
                lang,
                &name,
                expires.as_deref(),
                psk,
                value,
                recreate,
                uid,
                group,
                role,
            )
            .await;
            dialogue.exit().await?;
        }
        crate::bot::RouteCtx::Bulk {
            prefix,
            count,
            expires,
            psk,
        } => {
            // Массовая генерация owner-only (гейт стоит на AddBulk* в
            // authorize); роль могла смениться за время диалога.
            if !role.is_owner() {
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(role, lang, &vpn.caps().await, settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            finish_bulk(
                bot,
                chat,
                msg_id,
                vpn,
                settings,
                lang,
                &prefix,
                count,
                expires.as_deref(),
                psk,
                value,
                uid,
            )
            .await;
            dialogue.exit().await?;
        }
        crate::bot::RouteCtx::Edit { name } => {
            // Правка чужих параметров — только владельцу (Modify тоже
            // owner-only; роль могла смениться за время диалога).
            if !role.is_owner() {
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(role, lang, &vpn.caps().await, settings, uid),
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            }
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(settings, &name),
                &caps,
            );
            let Some(value) = value else {
                // Пропуск шага существует только при создании — у существующего
                // клиента нечего «оставить как на сервере». Сюда попадает лишь
                // crafted callback: кнопки такого сочетания не дают.
                edit_or_send(
                    bot,
                    chat,
                    msg_id,
                    unknown_action_text(lang).to_string(),
                    card,
                )
                .await;
                dialogue.exit().await?;
                return Ok(());
            };
            let param = crate::vpn::validate::ModifyParam::AllowedIps;
            // `modify` пишет список как есть, а `add`/`regen` инсталлера
            // v6.0.0 вырезают из него адрес сервера (иначе Linux-клиент на
            // awg-quick заворачивает в туннель пакеты к самому серверу).
            // Делаем ту же дыру сами: конфиг после правки через бота совпадает
            // с тем, что выдал бы инсталлер, и предупреждения в его лог нет.
            let value = match vpn.client_endpoint_v4(&name) {
                Some(ip) => crate::vpn::validate::carve_host(value, ip),
                None => value.to_string(),
            };
            let pid = progress(bot, chat, msg_id, i18n::creating(lang)).await;
            match vpn.modify(&name, param, &value).await {
                Ok(out) => {
                    settings.log_event(
                        now_epoch(),
                        EventKind::Modify,
                        Some(&name),
                        Some(uid),
                        Some(param.as_str()),
                    );
                    edit_or_send(
                        bot,
                        chat,
                        pid,
                        i18n::modify_done(lang, param, &out.value),
                        card,
                    )
                    .await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "modify AllowedIPs провалился");
                    edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), card).await;
                }
            }
            dialogue.exit().await?;
        }
    }
    Ok(())
}

/// Завершающий шаг массовой генерации: превентивные проверки (вместо длинной
/// паузы в скрипте, после которой пользователь видит «ошибка»), затем один
/// вызов `add_many` и выдача альбома .conf одним `sendMediaGroup`.
///
/// Превентивный гейт состоит из трёх проверок до запуска скрипта:
/// · **имена**: `gen_bulk_names` с актуальным slug (smoke-проверка длины/символов);
/// · **capacity**: `vpn.capacity()` — `free == 0` или `free < count` не даём
///   начинать (неинформативно падать внутри add-many-цикла);
/// · **коллизии**: `vpn.list()` ∩ сгенерированные имена — хоть add_many и
///   превратит коллизии в `Skip`, лучше подсветить это ДО создания (fail-fast),
///   чтобы пользователь мог сменить префикс. `list` fail-open (warn + continue):
///   временную недоступность check/list не превращаем в молчаливый отказ.
///
/// Сами клиенты создаются через `add_many` (один вызов скрипта, один apply_config
/// в конце). Альбом .conf шлём только если включён тумблер `deliver_conf` и есть
/// хоть один созданный клиент (пустой альбом Telegram отклонит).
#[allow(clippy::too_many_arguments)]
async fn finish_bulk(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    vpn: &Vpn,
    settings: &Store,
    lang: Lang,
    prefix: &str,
    count: usize,
    expires: Option<&str>,
    psk: bool,
    allowed_ips: Option<&str>,
    uid: i64,
) {
    let home = menu::main_menu(lang, &vpn.caps().await);
    let pid = progress(bot, chat, msg_id, i18n::bulk_creating(lang)).await;

    // 1. Генерация имён (slug из настроек — единый для всей пачки, как в add).
    let slug = if settings.name_slug() {
        Some(crate::vpn::validate::gen_slug())
    } else {
        None
    };
    let names = match crate::vpn::validate::gen_bulk_names(prefix, count as u32, slug.as_deref()) {
        Ok(n) => n,
        Err(_) => {
            let max = crate::vpn::validate::max_bulk_prefix_len(slug.is_some());
            edit_or_send(bot, chat, pid, i18n::bad_bulk_prefix(lang, max), home).await;
            return;
        }
    };

    // 2. Превентивная проверка свободных адресов (capacity учитывает v4-подсеть).
    match vpn.capacity().await {
        Ok(cap) => {
            if cap.free == 0 {
                edit_or_send(bot, chat, pid, i18n::capacity_exhausted(lang), home).await;
                return;
            }
            if (cap.free as usize) < count {
                edit_or_send(
                    bot,
                    chat,
                    pid,
                    i18n::capacity_insufficient(lang, cap.free, count as u32),
                    home,
                )
                .await;
                return;
            }
        }
        Err(_) => {
            edit_or_send(bot, chat, pid, i18n::capacity_unavailable(lang), home).await;
            return;
        }
    }

    // 3. Превентивная проверка коллизий (сгенерированные имена ∩ существующие).
    // list() fail-open: если упал, не блокируем создание (add_many сам соберёт
    // коллизии в skipped и вернёт осмысленный результат).
    match vpn.list().await {
        Ok(existing) => {
            let existing_names: std::collections::HashSet<&str> =
                existing.iter().map(|c| c.name.as_str()).collect();
            if let Some(collision) = names.iter().find(|n| existing_names.contains(n.as_str())) {
                edit_or_send(bot, chat, pid, i18n::client_exists(lang, collision), home).await;
                return;
            }
        }
        Err(e) => {
            tracing::warn!(error = %e, "list для проверки коллизий упал — продолжаем (fail-open)");
        }
    }

    // 4. Один вызов add_many (сразу со всеми именами). add_many возвращает
    // BulkResult{created, skipped} — все результаты, не только первый.
    // Маршруты уезжают одним `--allowed-ips` на весь вызов. Отката на modify
    // здесь нет: он означал бы запуск скрипта на каждого клиента пачки.
    match vpn
        .add_many_clients(&names, expires, psk, allowed_ips)
        .await
    {
        Ok(out) => {
            let res = out.res;
            for r in &res.created {
                settings.log_event(
                    now_epoch(),
                    EventKind::ClientAdd,
                    Some(&r.name),
                    Some(uid),
                    Some("bulk"),
                );
                // Безусловно (см. finish_add): имя может быть переиспользовано
                // после удаления клиента с чужим group_id — bulk всегда
                // owner-only и без группы, поэтому явно отвязываем строку,
                // а не оставляем «воскресшую» привязку от прежнего клиента.
                bind_new_client(settings, &r.name, None, false, now_epoch());
            }
            // 5. Альбом .conf — одним sendMediaGroup (только если включён и есть
            // что отправлять; пустой альбом Telegram отклонит).
            let mut notes: Vec<String> = Vec::new();
            if allowed_ips.is_some() && !out.routes_applied {
                notes.push(i18n::routes_not_supported(lang));
            } else if let Some(applied) = res.created.first().and_then(|c| c.allowed_ips.as_deref())
            {
                // Одно значение на всю пачку — как и сам флаг --allowed-ips.
                notes.push(i18n::routes_applied_line(lang, applied));
            }
            // Длинные имена — одной строкой со списком, а не по строке на имя.
            let long: Vec<&str> = res
                .created
                .iter()
                .map(|c| c.name.as_str())
                .filter(|n| n.chars().count() > crate::vpn::validate::ANDROID_NAME_MAX)
                .collect();
            if !long.is_empty() {
                notes.push(i18n::android_name_warning(lang, &long.join(", ")));
            }
            if settings.deliver_conf() && !res.created.is_empty() {
                let conf_paths: Vec<String> =
                    res.created.iter().map(|c| c.conf_path.clone()).collect();
                match render::send_album(bot, chat, &conf_paths).await {
                    // Одна инструкция на всю пачку — после альбома.
                    Ok(()) => render::send_config_note_logged(bot, chat, settings, lang).await,
                    Err(e) => {
                        tracing::error!(error = %e, "альбом .conf не отправлен");
                        // Файлы созданы, но не доставлены — предупреждение в итоге.
                        notes.push(i18n::error_text(lang, &e));
                    }
                }
            }
            // 6. Итог: «Создано N» (+ список пропущенных с причинами, если есть).
            // Уходит вниз, под альбом .conf, вместо индикатора «⏳».
            let summary = i18n::bulk_result_summary(lang, &res);
            let text = if notes.is_empty() {
                summary
            } else {
                format!("{summary}\n\n{}", notes.join("\n"))
            };
            finish_below(bot, chat, pid, text, home).await;
        }
        Err(e) => {
            tracing::error!(error = %e, "add_many провалился");
            edit_or_send(bot, chat, pid, i18n::error_text(lang, &e), home).await;
        }
    }
}

/// Экран пустого списка клиентов. Клиентов нет вообще (`total == 0`) —
/// «Пока нет клиентов» + домашняя клавиатура. Пусто из-за фильтра/скоупа —
/// текст про фильтр + клавиатура с кнопками смены фильтра и скоупа: липкие
/// настройки иначе делают раздел недоступным (#20 — «Без группы» при
/// полностью распределённых клиентах).
fn empty_list_screen(
    lang: Lang,
    total: usize,
    filter: crate::vpn::model::ClientFilter,
    is_owner: bool,
    scope_label: Option<&str>,
    home: InlineKeyboardMarkup,
) -> (String, InlineKeyboardMarkup) {
    if total == 0 {
        (i18n::clients_empty(lang), home)
    } else {
        (
            i18n::clients_empty_filtered(lang),
            menu::clients_empty_menu(lang, filter, is_owner, scope_label),
        )
    }
}

/// Подпись текущего группового скоупа для заголовка списка и кнопки «🗂».
/// Только владельцу: групповой админ и так видит лишь свою группу, а
/// подпись со счётчиком «из N» раскрыла бы ему число клиентов всего сервера.
fn scope_label_for(
    lang: Lang,
    settings: &Store,
    scope: ListScope,
    is_owner: bool,
) -> Option<String> {
    if !is_owner {
        return None;
    }
    match scope {
        ListScope::All => None,
        ListScope::NoGroup => Some(i18n::no_group_label(lang)),
        ListScope::Group(g) => Some(
            settings
                .group(g)
                .map(|g| g.name)
                .unwrap_or_else(|| format!("#{g}")),
        ),
    }
}

/// Рендерит экран списка клиентов: list_enriched → filter+sort → expiries →
/// title → clients_list. Общая логика для Action::List / Action::Page /
/// Action::SetListFilter (различаются только страницей и тем, кто читает/
/// устанавливает фильтр из настроек). Пустой список — empty_list_screen.
#[allow(clippy::too_many_arguments)]
async fn render_clients_list(
    bot: &Bot,
    chat: ChatId,
    msg_id: MessageId,
    lang: Lang,
    vpn: &Vpn,
    settings: &Store,
    uid: i64,
    page: usize,
    scope: ListScope,
    home: InlineKeyboardMarkup,
    is_owner: bool,
) {
    // list_enriched = status_code из list (корректная трёхцветная классификация)
    // + last_handshake/rx/tx из stats (метка времени для кнопки). Чистый stats
    // (#27) терял жёлтый статус никогда не подключавшихся клиентов (inactive 🔴
    // вместо no_handshake 🟡) — см. vpn::Vpn::list_enriched.
    match vpn.list_enriched().await {
        Ok(all_clients) => {
            // Фильтр + сортировка «онлайн вперёд» (🟢 → 🔴 → 🟡, внутри — по имени).
            // apply_filter_and_sort возвращает owned Vec — clients_list берёт срез по странице.
            let filter = settings.client_filter(uid);
            let clients =
                crate::vpn::model::apply_filter_and_sort(&all_clients, filter, now_epoch());
            // Скоуп: групповому админу — его текущая группа; владельцу — выбранный
            // фильтр группы (Task 13) или все.
            let clients: Vec<_> = clients
                .into_iter()
                .filter(|c| scope.admits(settings.client_group(&c.name)))
                .collect();
            // Липкий скоуп обязан быть виден: в заголовке и на кнопке «🗂».
            // Групповому админу подписи нет, и «всего» для него — размер его
            // группы, а не всего сервера.
            let scope_label = scope_label_for(lang, settings, scope, is_owner);
            let total = if is_owner {
                all_clients.len()
            } else {
                all_clients
                    .iter()
                    .filter(|c| scope.admits(settings.client_group(&c.name)))
                    .count()
            };
            if clients.is_empty() {
                let (text, kb) = empty_list_screen(
                    lang,
                    all_clients.len(),
                    filter,
                    is_owner,
                    scope_label.as_deref(),
                    home,
                );
                edit_or_send(bot, chat, msg_id, text, kb).await;
                return;
            }
            // Полный вектор (не страница): clients_list индексирует expiries[i]
            // по глобальному i, срез по странице дал бы сдвиг меток на страницах > 0.
            let expiries: Vec<crate::vpn::model::Expiry> =
                clients.iter().map(|c| vpn.expiry_for(c)).collect();
            let title = i18n::clients_title_filtered(
                lang,
                filter,
                scope_label.as_deref(),
                clients.len(),
                total,
            );
            edit_or_send(
                bot,
                chat,
                msg_id,
                title,
                menu::clients_list(
                    lang,
                    &clients,
                    &expiries,
                    now_epoch(),
                    page,
                    8,
                    filter,
                    is_owner,
                    scope_label.as_deref(),
                    &settings.user_owned_names(),
                ),
            )
            .await;
        }
        Err(e) => {
            tracing::error!(error = %e, "stats провалился");
            edit_or_send(bot, chat, msg_id, i18n::error_text(lang, &e), home).await;
        }
    }
}

/// Текст на языке получателя.
type LangText = fn(Lang) -> String;

/// Кому из остальных владельцев и какую заметку о стопе сроков слать после
/// восстановления: всем `admin_ids`, кроме восстанавливавшего (он видит её
/// в итоге). Ни стопа, ни провала его записи — никому.
fn restore_hold_notices(
    admin_ids: &[i64],
    actor: i64,
    users_hold: bool,
    users_hold_failed: bool,
) -> Vec<(i64, LangText)> {
    let text: LangText = if users_hold_failed {
        i18n::restore_users_hold_failed
    } else if users_hold {
        i18n::restore_users_hold
    } else {
        return Vec::new();
    };
    admin_ids
        .iter()
        .filter(|&&id| id != actor)
        .map(|&id| (id, text))
        .collect()
}

async fn callback_handler(
    bot: Bot,
    dialogue: MyDialogue,
    q: CallbackQuery,
    cfg: Arc<Config>,
    vpn: Arc<Vpn>,
    settings: Arc<Store>,
    long_op: Arc<LongOpGuard>,
) -> HandlerResult {
    bot.answer_callback_query(q.id.clone()).await.ok();

    let src = match &q.message {
        Some(m) => m,
        None => return Ok(()),
    };
    if !src.chat().is_private() {
        // Секреты (конфиги, QR, ссылки, бэкапы, диагностика) уходят в чат
        // апдейта — в группе они утекли бы всем участникам. Callback уже
        // отвечен выше, тут просто молча отказываем без запуска VPN-действий.
        return Ok(());
    }
    let chat = src.chat().id;
    // Сообщение-источник кнопки: навигация (меню/список/страница) редактирует
    // его на месте через edit_or_send, а не отправляет новое — так меню↔список
    // живут в одном сообщении без спама и без глобального хранилища message_id.
    let msg_id = src.id();

    let uid = user_id_of_cb(&q);
    let role = resolve_role(uid, &cfg.admin_ids, &settings);
    if role == Role::Denied {
        tracing::warn!(user_id = uid, "отклонён доступ (callback)");
        return Ok(());
    }
    let lang = settings.lang(uid);
    if !role.is_owner() {
        settings.touch_user(uid, &q.from.full_name(), q.from.username.as_deref());
    }

    let data = q.data.clone().unwrap_or_default();
    let action = parse_callback(&data);
    // Единая авторизация. Отказ — молчаливый выход: callback уже отвечен в
    // начале функции, прежние guard'ы вели себя так же.
    if !authorize(&action, &role, &settings, uid) {
        return Ok(());
    }
    // Контекст фоновой задачи раздела «Сеть»: клоны живут дольше обработчика.
    let net_ctx = || network::OpCtx {
        bot: bot.clone(),
        vpn: Arc::clone(&vpn),
        store: Arc::clone(&settings),
        chat,
        lang,
        uid,
        clients_dir: cfg.clients_dir.clone(),
    };
    match action {
        Action::Menu => {
            dialogue.update(State::Idle).await?;
            show_home(&bot, chat, msg_id, lang, &settings, &vpn, &role, uid).await;
        }
        Action::Help => {
            let help = crate::texts::render(&settings, Slot::Help, lang, None, None, None);
            let support = crate::texts::render(&settings, Slot::Support, lang, None, None, None);
            if help.is_none() && support.is_none() {
                // Кнопка устарела (тексты сняли): просто домашний экран.
                show_home(&bot, chat, msg_id, lang, &settings, &vpn, &role, uid).await;
            } else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::help_screen(lang, help.as_deref(), support.as_deref()),
                    menu::help_menu(lang),
                )
                .await;
            }
        }
        Action::GroupSelectMenu => {
            if let Role::GroupAdmin(groups) = &role {
                show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
            }
        }
        Action::GroupSelect(id) => {
            // Принадлежность группы роли уже проверена в authorize —
            // здесь `groups` нужен только для рендера (groups.len()).
            if matches!(role, Role::GroupAdmin(_)) {
                settings.set_current_group(uid, id);
                let gname = settings.group(id).map(|g| g.name).unwrap_or_default();
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    ga_home_text(&settings, lang, uid, Some(&gname), now_epoch()),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
            }
        }
        Action::List => {
            // Экран списка: stats → filter+sort (фильтр из настроек) → скоуп роли → рендер.
            // Фильтр/сортировку/скоуп см. render_clients_list/scope_for.
            let scope = match scope_for(&role, &settings, uid) {
                Some(s) => s,
                None => {
                    if let Role::GroupAdmin(groups) = &role {
                        show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
                    }
                    return Ok(());
                }
            };
            render_clients_list(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                uid,
                0,
                scope,
                home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                role.is_owner(),
            )
            .await;
        }
        Action::Page(p) => {
            // Пагинация: тот же рендер, но страница p. Фильтр из настроек —
            // переживает навигацию по страницам (Action::Page его не меняет).
            let scope = match scope_for(&role, &settings, uid) {
                Some(s) => s,
                None => {
                    if let Role::GroupAdmin(groups) = &role {
                        show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
                    }
                    return Ok(());
                }
            };
            render_clients_list(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                uid,
                p,
                scope,
                home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                role.is_owner(),
            )
            .await;
        }
        Action::Stats => {
            let scope = match scope_for(&role, &settings, uid) {
                Some(s) => s,
                None => {
                    if let Role::GroupAdmin(groups) = &role {
                        show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
                    }
                    return Ok(());
                }
            };
            match vpn.list_enriched().await {
                Ok(mut clients) => {
                    clients.retain(|c| scope.admits(settings.client_group(&c.name)));
                    let now = now_epoch();
                    // Суммарный трафик: All — глобальный одним запросом,
                    // иначе — сумма пер-клиентских сводок отфильтрованного списка.
                    let summary = if scope == ListScope::All {
                        settings.traffic_summary(None, now)
                    } else {
                        let mut acc = crate::store::TrafficSummary::default();
                        for c in &clients {
                            acc.add(&settings.traffic_summary(Some(&c.name), now));
                        }
                        acc
                    };
                    let top = if scope == ListScope::All {
                        settings.top_clients(7, 5, now)
                    } else {
                        let names: std::collections::HashSet<&str> =
                            clients.iter().map(|c| c.name.as_str()).collect();
                        settings
                            .top_clients(7, 10_000, now)
                            .into_iter()
                            .filter(|(n, _)| names.contains(n.as_str()))
                            .take(5)
                            .collect()
                    };
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        format_stats(lang, &clients, now, &summary, &top),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
                Err(e) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::error_text(lang, &e),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
            }
        }
        Action::ShowClient(name) => match vpn.list_enriched().await {
            Ok(clients) => match clients.iter().find(|c| c.name == name) {
                Some(c) => {
                    let now = now_epoch();
                    let expiry = vpn.expiry_for(c);
                    let traffic = settings.traffic_summary(Some(&name), now);
                    let caps = vpn.caps().await;
                    let group_line = settings
                        .client_group(&name)
                        .and_then(|gid| settings.group(gid))
                        .map(|g| i18n::group_label_line(lang, &g.name))
                        .unwrap_or_default();
                    let user_line = settings
                        .client_owner(&name)
                        .and_then(|id| settings.user(id))
                        .map(|u| i18n::card_user_line(lang, &i18n::user_label(&u)))
                        .unwrap_or_default();
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        format!(
                            "{}{}{}",
                            format_client_card(lang, c, now, expiry, &traffic),
                            group_line,
                            user_line
                        ),
                        menu::client_card(
                            lang,
                            &name,
                            role.is_owner(),
                            card_ownership(&settings, &name),
                            &caps,
                        ),
                    )
                    .await;
                }
                None => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::not_found(lang),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
            },
            Err(e) => {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::error_text(lang, &e),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
            }
        },
        Action::ClientHistory(name) => {
            let now = now_epoch();
            let events = settings.client_events(&name, 10);
            edit_or_send(
                &bot,
                chat,
                msg_id,
                render::format_client_history(lang, &name, &events, now),
                menu::client_history(lang, &name),
            )
            .await;
        }
        Action::SendConf(name) => {
            // 📄 Конфиг — только .conf, без QR/ссылки (фильтр выдачи не применяется:
            // это ручная повторная выдача конкретного артефакта).
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(&settings, &name),
                &caps,
            );
            match vpn.existing_files(&name) {
                Ok(res) => {
                    if let Err(e) = bot
                        .send_document(chat, InputFile::file(&res.conf_path))
                        .await
                    {
                        let err = crate::error::Error::Telegram(e.to_string());
                        edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &err), card).await;
                    }
                }
                Err(e) => {
                    edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &e), card).await;
                }
            }
        }
        Action::SendQr(name) => {
            // 🖼 QR — опционален (qrencode может отсутствовать на сервере).
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(&settings, &name),
                &caps,
            );
            match vpn.existing_files(&name) {
                Ok(res) if std::path::Path::new(&res.qr_path).exists() => {
                    if let Err(e) = bot.send_photo(chat, InputFile::file(&res.qr_path)).await {
                        let err = crate::error::Error::Telegram(e.to_string());
                        edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &err), card).await;
                    }
                }
                Ok(_) => {
                    edit_or_send(&bot, chat, msg_id, i18n::qr_not_generated(lang), card).await;
                }
                Err(e) => {
                    edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &e), card).await;
                }
            }
        }
        Action::SendLink(name) => {
            // 🔗 Ссылка vpn:// — опциональна (qrencode генерирует её заодно с QR).
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(&settings, &name),
                &caps,
            );
            match vpn.existing_files(&name) {
                Ok(res) if !res.uri.is_empty() => {
                    // Ссылку кладём в само сообщение-карточку: её копируют
                    // прямо отсюда, отдельное сообщение только копило бы чат.
                    edit_or_send(&bot, chat, msg_id, i18n::import_link(lang, &res.uri), card).await;
                }
                Ok(_) => {
                    edit_or_send(&bot, chat, msg_id, i18n::link_unavailable(lang), card).await;
                }
                Err(e) => {
                    edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &e), card).await;
                }
            }
        }
        Action::SendAll(name) => {
            // 📦 Всё — безусловная выдача conf+QR+ссылка (фильтр настроек игнорируется:
            // пользователь явно запросил всё через карточку клиента).
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(&settings, &name),
                &caps,
            );
            match vpn.existing_files(&name) {
                Ok(res) => {
                    if let Err(e) = render::send_client_files(&bot, chat, lang, &res).await {
                        edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &e), card).await;
                    }
                }
                Err(e) => {
                    edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &e), card).await;
                }
            }
        }
        Action::AskDelete(name) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_delete(lang, &name),
                menu::confirm_delete(lang, &name),
            )
            .await;
        }
        Action::ConfirmDelete(name) => match vpn.remove(&name).await {
            Ok(()) => {
                // Место пользователя освобождается сразу, не ждём сборщика.
                settings.mark_client_removed(&name, now_epoch());
                settings.log_event(
                    now_epoch(),
                    EventKind::ClientRemove,
                    Some(&name),
                    Some(uid),
                    None,
                );
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::deleted(lang, &name),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
            }
            Err(e) => {
                tracing::error!(error = %e, "remove провалился");
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::error_text(lang, &e),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
            }
        },
        Action::Recreate(name) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_expiry(lang),
                menu::expiry_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingExpiry {
                    name,
                    recreate: true,
                })
                .await?;
        }
        Action::Regen(name) => {
            let pid = progress(&bot, chat, msg_id, i18n::regen_running(lang)).await;
            match vpn.regen_client(&name).await {
                Ok(res) => {
                    settings.log_event(now_epoch(), EventKind::Regen, Some(&name), Some(uid), None);
                    let text = match render::send_client_files(&bot, chat, lang, &res).await {
                        Ok(()) => {
                            render::send_config_note_logged(&bot, chat, &settings, lang).await;
                            i18n::done(lang)
                        }
                        Err(e) => {
                            tracing::error!(error = %e, "не удалось отправить файлы после regen");
                            i18n::error_text(lang, &e)
                        }
                    };
                    finish_below(
                        &bot,
                        chat,
                        pid,
                        text,
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "regen провалился");
                    edit_or_send(
                        &bot,
                        chat,
                        pid,
                        i18n::error_text(lang, &e),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
            }
        }
        Action::RegenAll => {
            let mut text = i18n::confirm_regen_all(lang);
            if settings.has_user_clients() {
                text = format!("{text}\n\n{}", i18n::regen_all_users_note(lang));
            }
            edit_or_send(&bot, chat, msg_id, text, menu::confirm_regen_all(lang)).await;
        }
        Action::RegenAllRun(reset_routes) => {
            let pid = progress(&bot, chat, msg_id, i18n::regen_all_running(lang)).await;
            let regen_all_result = vpn.regen_all(reset_routes).await;
            if regen_all_result.is_ok() {
                settings.log_event(now_epoch(), EventKind::RegenAll, None, Some(uid), None);
            }
            let text = match regen_all_result {
                Ok(crate::vpn::RegenAllOutcome::NoClients) => i18n::clients_empty(lang),
                Ok(crate::vpn::RegenAllOutcome::Done(_n)) => i18n::regen_all_done(lang),
                Ok(crate::vpn::RegenAllOutcome::Partial { .. }) => i18n::regen_all_partial(lang),
                Err(e) => {
                    tracing::error!(error = %e, "массовый regen провалился");
                    i18n::error_text(lang, &e)
                }
            };
            edit_or_send(
                &bot,
                chat,
                pid,
                text,
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::Add => {
            // Групповой админ без выбранной группы не может создавать «в никуда» —
            // сначала экран выбора группы (та же логика, что и в List).
            if let Role::GroupAdmin(groups) = &role {
                if current_ga_group(&settings, uid, groups).is_none() {
                    show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
                    return Ok(());
                }
            }
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_client_name(lang, settings.name_slug()),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingName { prompt: msg_id })
                .await?;
        }
        Action::Expiry(kind) => {
            let (name, recreate) = match dialogue.get().await?.unwrap_or_default() {
                State::AwaitingExpiry { name, recreate } => (name, recreate),
                _ => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        session_expired_text(lang).to_string(),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                    return Ok(());
                }
            };
            if kind == "custom" {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::ask_custom_expiry(lang),
                    menu::cancel_menu(lang),
                )
                .await;
                dialogue
                    .update(State::AwaitingCustomExpiry {
                        name,
                        recreate,
                        prompt: msg_id,
                    })
                    .await?;
            } else {
                let expires = if kind == "none" {
                    None
                } else {
                    Some(kind.clone())
                };
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::psk_step(lang, settings.psk_default()),
                    menu::psk_step(lang, settings.psk_default()),
                )
                .await;
                dialogue
                    .update(State::AwaitingPsk {
                        name,
                        expires,
                        recreate,
                    })
                    .await?;
            }
        }
        Action::AddPsk(psk) => {
            // PSK выбран — остался шаг маршрутов. Подсеть VPN спрашиваем у
            // check один раз, здесь: дальше экран живёт на тумблерах и лишних
            // запусков скрипта не делает.
            let (name, expires, recreate) = match dialogue.get().await?.unwrap_or_default() {
                State::AwaitingPsk {
                    name,
                    expires,
                    recreate,
                } => (name, expires, recreate),
                _ => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        session_expired_text(lang).to_string(),
                        home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                    return Ok(());
                }
            };
            // Пересоздание удаляет клиента и создаёт заново, поэтому его
            // индивидуальные маршруты потерялись бы молча. Клиент ещё жив
            // (remove произойдёт в finish_add) — читаем их и предзаполняем
            // тумблеры, чтобы «Применить» вернуло то же самое.
            let current = if recreate {
                vpn.client_allowed_ips(&name)
            } else {
                None
            };
            // Инсталлер v6.0.0 вырезает адрес сервера из списка: сверяем с
            // пресетом, терпя дыру у IPv4 из Endpoint того же конфига.
            let server_ip = if recreate {
                vpn.client_endpoint_v4(&name)
            } else {
                None
            };
            let subnet = vpn.vpn_subnet().await;
            let sel = current
                .as_deref()
                .and_then(|v| {
                    crate::vpn::validate::selection_from_value_with_hole(
                        v,
                        subnet.as_deref(),
                        server_ip,
                    )
                })
                .unwrap_or_default();
            let ctx = crate::bot::RouteCtx::Create {
                name,
                expires,
                recreate,
                psk,
            };
            show_routes(
                &bot,
                chat,
                msg_id,
                lang,
                &ctx,
                sel,
                subnet.as_deref(),
                current.as_deref(),
            )
            .await;
            dialogue
                .update(State::AwaitingRoutes {
                    ctx,
                    sel,
                    subnet,
                    current,
                })
                .await?;
        }
        Action::RouteToggle(_) | Action::RouteMode => {
            let State::AwaitingRoutes {
                ctx,
                mut sel,
                subnet,
                current,
            } = dialogue.get().await?.unwrap_or_default()
            else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                return Ok(());
            };
            match action {
                Action::RouteToggle(key) => sel.toggle(key),
                _ => sel.toggle_mode(),
            }
            show_routes(
                &bot,
                chat,
                msg_id,
                lang,
                &ctx,
                sel,
                subnet.as_deref(),
                current.as_deref(),
            )
            .await;
            dialogue
                .update(State::AwaitingRoutes {
                    ctx,
                    sel,
                    subnet,
                    current,
                })
                .await?;
        }
        Action::RouteCustom => {
            let State::AwaitingRoutes { ctx, .. } = dialogue.get().await?.unwrap_or_default()
            else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                return Ok(());
            };
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_modify_param(lang, crate::vpn::validate::ModifyParam::AllowedIps),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingRoutesCustom {
                    ctx,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::RouteSkip | Action::RouteApply => {
            let State::AwaitingRoutes {
                ctx, sel, subnet, ..
            } = dialogue.get().await?.unwrap_or_default()
            else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                )
                .await;
                return Ok(());
            };
            // «Как на сервере» — значение не задаём вовсе; «Применить» —
            // собираем строку из тумблеров (пустой набор кнопку не показывает,
            // но craftable callback обрабатываем как пропуск).
            let value = if action == Action::RouteSkip {
                None
            } else {
                let v6 = vpn.v6_route().await;
                crate::vpn::validate::build_allowed_ips(sel, subnet.as_deref(), v6)
            };
            apply_routes(
                &bot,
                chat,
                msg_id,
                &dialogue,
                &vpn,
                &settings,
                lang,
                &role,
                uid,
                ctx,
                value.as_deref(),
            )
            .await?;
        }
        Action::AddBulk => {
            // Шаг 1/4 массового диалога: запрос префикса (текстовый ввод, а не
            // кнопка). Валидация префикса — на следующем шаге (gen_bulk_names с
            // count=1 как smoke-проверка), тут только приглашение к вводу.
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_bulk_prefix(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingBulkPrefix { prompt: msg_id })
                .await?;
        }
        Action::AddBulkRun(count) => {
            // callback_data — untrusted input (craftable). Клавиатура эмитит
            // только 1/3/5/10, но защищаемся от crafted bulk:N извне.
            if count == 0 || count > crate::vpn::validate::MAX_BULK as usize {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    session_expired_text(lang).to_string(),
                    menu::main_menu(lang, &vpn.caps().await),
                )
                .await;
                return Ok(());
            }
            // Шаг 2/4: префикс уже введён (AwaitingBulkCount хранит его) —
            // переходим к выбору срока. Кол-во пришло из кнопки bulk_count_menu
            // (1/3/5/10 — префикс уже валиден, max=MAX_BULK держит клавиатура).
            let prefix = match dialogue.get().await?.unwrap_or_default() {
                State::AwaitingBulkCount { prefix } => prefix,
                _ => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        session_expired_text(lang).to_string(),
                        menu::main_menu(lang, &vpn.caps().await),
                    )
                    .await;
                    return Ok(());
                }
            };
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_expiry(lang),
                menu::bulk_expiry_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingBulkExpiry { prefix, count })
                .await?;
        }
        Action::BulkExpiry(kind) => {
            // Шаг 3/4: срок выбран. «custom» → текстовый ввод срока,
            // иначе — переход к выбору PSK с уже готовым expires.
            let (prefix, count) = match dialogue.get().await?.unwrap_or_default() {
                State::AwaitingBulkExpiry { prefix, count } => (prefix, count),
                _ => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        session_expired_text(lang).to_string(),
                        menu::main_menu(lang, &vpn.caps().await),
                    )
                    .await;
                    return Ok(());
                }
            };
            if kind == "custom" {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::ask_custom_expiry(lang),
                    menu::cancel_menu(lang),
                )
                .await;
                dialogue
                    .update(State::AwaitingBulkCustomExpiry {
                        prefix,
                        count,
                        prompt: msg_id,
                    })
                    .await?;
            } else {
                let expires = if kind == "none" {
                    None
                } else {
                    Some(kind.clone())
                };
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::psk_step(lang, settings.psk_default()),
                    menu::bulk_psk_step(lang, settings.psk_default()),
                )
                .await;
                dialogue
                    .update(State::AwaitingBulkPsk {
                        prefix,
                        count,
                        expires,
                    })
                    .await?;
            }
        }
        Action::AddBulkPsk(psk) => {
            // Шаг 4/4: PSK выбран — финальный забег (превентивные проверки +
            // add_many + альбом). После finish_bulk диалог закрывается.
            let (prefix, count, expires) = match dialogue.get().await?.unwrap_or_default() {
                State::AwaitingBulkPsk {
                    prefix,
                    count,
                    expires,
                } => (prefix, count, expires),
                _ => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        session_expired_text(lang).to_string(),
                        menu::main_menu(lang, &vpn.caps().await),
                    )
                    .await;
                    return Ok(());
                }
            };
            // Шаг маршрутов для пачки показываем, только если инсталлер
            // принимает `--allowed-ips`: одним флагом он ставит их всем за
            // один вызов. На старом сервере пришлось бы звать `modify` на
            // каждого клиента, поэтому там шага просто нет.
            if vpn.supports_add_allowed_ips().await {
                let subnet = vpn.vpn_subnet().await;
                let ctx = crate::bot::RouteCtx::Bulk {
                    prefix,
                    count,
                    expires,
                    psk,
                };
                let sel = crate::vpn::validate::RouteSelection::default();
                show_routes(&bot, chat, msg_id, lang, &ctx, sel, subnet.as_deref(), None).await;
                dialogue
                    .update(State::AwaitingRoutes {
                        ctx,
                        sel,
                        subnet,
                        current: None,
                    })
                    .await?;
                return Ok(());
            }
            finish_bulk(
                &bot,
                chat,
                msg_id,
                &vpn,
                &settings,
                lang,
                &prefix,
                count,
                expires.as_deref(),
                psk,
                None,
                uid,
            )
            .await;
            dialogue.exit().await?;
        }
        Action::Settings => {
            // Сюда ведёт «Назад» из редактора текстов — брошенный ввод не
            // должен съесть следующее сообщение.
            dialogue.update(State::Idle).await?;
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::Modify(name) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::modify_param_select_title(lang),
                menu::modify_param_menu(lang, &name),
            )
            .await;
            dialogue
                .update(State::AwaitingModifyParam {
                    name,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::RenameAsk(name) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_rename(lang, &name, settings.name_slug()),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingRenameName {
                    old: name,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::ExpiryEdit(name) => {
            show_expiry_edit(&bot, chat, msg_id, &vpn, &settings, &role, lang, uid, &name).await;
        }
        Action::ExpirySetDays(name, d) => {
            let op = crate::vpn::ExpiryOp::Set(format!("{d}d"));
            apply_client_expiry(
                &bot, chat, msg_id, &vpn, &settings, &role, lang, uid, &name, op,
            )
            .await;
        }
        Action::ExpiryExtendDays(name, d) => {
            let op = crate::vpn::ExpiryOp::Extend(format!("{d}d"));
            apply_client_expiry(
                &bot, chat, msg_id, &vpn, &settings, &role, lang, uid, &name, op,
            )
            .await;
        }
        Action::ExpiryClear(name) => {
            let op = crate::vpn::ExpiryOp::Clear;
            apply_client_expiry(
                &bot, chat, msg_id, &vpn, &settings, &role, lang, uid, &name, op,
            )
            .await;
        }
        Action::ExpiryCustomAsk(name) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_custom_expiry(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingClientExpiry {
                    name,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::ModifyParam(name, param) => {
            // AllowedIPs — не текстовый ввод, а тот же экран пресетов, что и
            // при создании: тумблеры предзаполняются текущим значением клиента.
            if param == crate::vpn::validate::ModifyParam::AllowedIps {
                let current = vpn.client_allowed_ips(&name);
                // Дыра у адреса сервера (инсталлер v6.0.0) — не «задано вручную».
                let server_ip = vpn.client_endpoint_v4(&name);
                let subnet = vpn.vpn_subnet().await;
                let sel = current
                    .as_deref()
                    .and_then(|v| {
                        crate::vpn::validate::selection_from_value_with_hole(
                            v,
                            subnet.as_deref(),
                            server_ip,
                        )
                    })
                    .unwrap_or_default();
                let ctx = crate::bot::RouteCtx::Edit { name };
                show_routes(
                    &bot,
                    chat,
                    msg_id,
                    lang,
                    &ctx,
                    sel,
                    subnet.as_deref(),
                    current.as_deref(),
                )
                .await;
                dialogue
                    .update(State::AwaitingRoutes {
                        ctx,
                        sel,
                        subnet,
                        current,
                    })
                    .await?;
                return Ok(());
            }
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_modify_param(lang, param),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingModifyValue {
                    name,
                    param,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::Restart => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_restart(lang),
                menu::confirm_restart_menu(lang),
            )
            .await;
        }
        Action::RestartRun => {
            let pid = progress(&bot, chat, msg_id, i18n::creating(lang)).await;
            let text = match vpn.restart().await {
                Ok(out) => {
                    settings.log_event(now_epoch(), EventKind::Restart, None, Some(uid), None);
                    i18n::restart_done(lang, out.active)
                }
                Err(e) => {
                    tracing::error!(error = %e, "restart провалился");
                    i18n::error_text(lang, &e)
                }
            };
            edit_or_send(
                &bot,
                chat,
                pid,
                text,
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::RepairModule => {
            let pid = progress(&bot, chat, msg_id, i18n::creating(lang)).await;
            let text = match vpn.repair_module().await {
                Ok(rc) => {
                    settings.log_event(now_epoch(), EventKind::Repair, None, Some(uid), None);
                    i18n::repair_result(lang, rc)
                }
                Err(e) => {
                    tracing::error!(error = %e, "repair-module провалился");
                    i18n::error_text(lang, &e)
                }
            };
            edit_or_send(
                &bot,
                chat,
                pid,
                text,
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::Lang(code) => {
            let chosen = i18n::parse_lang(&code);
            if chosen.is_none() && settings.lang_mode().forced().is_none() {
                // «🌐 Язык» с экрана пользователя (`lang:pick`): тот же выбор,
                // что при первом запуске.
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::choose_language(settings.lang_mode()),
                    menu::language_select(),
                )
                .await;
            } else {
                // В принудительном режиме и выбор, и `lang:pick` сводятся к
                // перерисовке домашнего экрана на языке из стора.
                if let Some(l) = chosen {
                    apply_lang_choice(&settings, uid, l);
                }
                let l = settings.lang(uid);
                // Язык известен — ждущее приветствие уходит отдельным
                // сообщением. Экран выбора тогда убираем, чтобы домашний
                // экран встал под приветствием, а не над ним.
                let welcomed = users::send_welcome_if_pending(
                    &bot,
                    &settings,
                    chat,
                    uid,
                    Some(q.from.first_name.as_str()),
                )
                .await;
                if welcomed {
                    let _ = bot.delete_message(chat, msg_id).await;
                }
                if role == Role::User {
                    let at = (!welcomed).then_some(msg_id);
                    users::show_my_configs(&bot, chat, at, l, &settings, uid).await;
                } else {
                    let text = match &role {
                        Role::GroupAdmin(groups) => {
                            let gname = current_ga_group(&settings, uid, groups)
                                .and_then(|g| settings.group(g))
                                .map(|g| g.name);
                            ga_home_text(&settings, l, uid, gname.as_deref(), now_epoch())
                        }
                        _ => i18n::menu_title(l, service_name(&settings, l).as_deref()),
                    };
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        text,
                        home_menu(&role, l, &vpn.caps().await, &settings, uid),
                    )
                    .await;
                }
            }
        }
        Action::SetLang(code) => {
            if let Some(l) = i18n::parse_lang(&code) {
                apply_lang_choice(&settings, uid, l);
            }
            let lang = settings.lang(uid);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetPsk(on) => {
            settings.set_psk_default(on);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetSlug(on) => {
            settings.set_name_slug(on);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::LangModeCycle => {
            let next = settings.lang_mode().next();
            if settings.set_lang_mode(next) {
                settings.log_event(
                    now_epoch(),
                    EventKind::LangModeSet,
                    None,
                    Some(uid),
                    Some(lang_mode_code(next)),
                );
            }
            // Язык владельца мог смениться (принудительный режим) — читаем заново.
            let lang = settings.lang(uid);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetConf(on) => {
            settings.set_deliver_conf(on);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetQr(on) => {
            settings.set_deliver_qr(on);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetLink(on) => {
            settings.set_deliver_link(on);
            show_settings(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::SetListFilter(f) => {
            // Фильтр — персональная настройка: групповой админ, переключая свой
            // список, не меняет вид владельцу (и наоборот). Скоуп (какие
            // клиенты вообще видны) считается отдельно через scope_for,
            // как в List/Page.
            settings.set_client_filter(uid, f);
            let scope = match scope_for(&role, &settings, uid) {
                Some(s) => s,
                None => {
                    if let Role::GroupAdmin(groups) = &role {
                        show_group_select(&bot, chat, msg_id, lang, &settings, groups).await;
                    }
                    return Ok(());
                }
            };
            // Сохраняем фильтр персистентно, затем перерисовываем список с
            // НУЛЕВОЙ страницей — содержимое сменилось, старая страница могла
            // стать невалидной (напр. был на стр.2 оффлайн, переключил на онлайн).
            render_clients_list(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                uid,
                0,
                scope,
                home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                role.is_owner(),
            )
            .await;
        }
        Action::Backup => {
            dialogue.update(State::Idle).await?;
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::backup_menu_title(lang),
                menu::backup_menu(lang),
            )
            .await;
        }
        Action::BackupNew => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_backup_comment(lang),
                menu::backup_comment_menu(lang, false),
            )
            .await;
            dialogue
                .update(State::AwaitingBackupComment {
                    target: None,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::BackupNewSkip => {
            dialogue.update(State::Idle).await?;
            run_backup_create(&bot, chat, msg_id, lang, &cfg, &vpn, &settings, uid, None).await;
        }
        Action::BackupList => {
            dialogue.update(State::Idle).await?;
            show_backup_list(&bot, chat, msg_id, lang, &vpn, &settings).await;
        }
        Action::BackupCard(key) => {
            dialogue.update(State::Idle).await?;
            show_backup_card(&bot, chat, msg_id, lang, &vpn, &settings, &key, None, None).await;
        }
        Action::BackupComment(ts) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_backup_comment(lang),
                menu::backup_comment_menu(lang, true),
            )
            .await;
            dialogue
                .update(State::AwaitingBackupComment {
                    target: Some(ts),
                    prompt: msg_id,
                })
                .await?;
        }
        Action::BackupCommentClear => {
            let st = dialogue.get().await?.unwrap_or_default();
            dialogue.update(State::Idle).await?;
            if let State::AwaitingBackupComment {
                target: Some(ts), ..
            } = st
            {
                let name = crate::backup::format::bundle_name(&ts);
                settings.set_backup_comment(&name, None);
                show_backup_card(
                    &bot,
                    chat,
                    msg_id,
                    lang,
                    &vpn,
                    &settings,
                    &crate::backup::Key::Bundle(ts),
                    Some(i18n::comment_saved(lang)),
                    None,
                )
                .await;
            } else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::backup_menu_title(lang),
                    menu::backup_menu(lang),
                )
                .await;
            }
        }
        Action::BackupPin(ts, on) => {
            let name = crate::backup::format::bundle_name(&ts);
            if settings.backup_row(&name).is_some() {
                settings.set_backup_pinned(&name, on);
            }
            show_backup_card(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                &crate::backup::Key::Bundle(ts),
                Some(i18n::pinned_toggled(lang, on)),
                None,
            )
            .await;
        }
        Action::BackupVerify(ts) => {
            let pid = progress(&bot, chat, msg_id, i18n::backup_verifying(lang)).await;
            let (v, s, t) = (vpn.clone(), settings.clone(), ts.clone());
            let res = blocking(move || crate::backup::service::verify(&v, &s, &t))
                .await
                .and_then(|r| r);
            match res {
                Ok(ok) => {
                    show_backup_card(
                        &bot,
                        chat,
                        pid,
                        lang,
                        &vpn,
                        &settings,
                        &crate::backup::Key::Bundle(ts),
                        Some(i18n::verify_result(lang, ok)),
                        Some(ok),
                    )
                    .await
                }
                Err(e) => {
                    tracing::error!(error = %e, "verify провалился");
                    edit_or_send(
                        &bot,
                        chat,
                        pid,
                        i18n::error_text(lang, &e),
                        menu::backup_menu(lang),
                    )
                    .await
                }
            }
        }
        Action::BackupDownload(key) => {
            use crate::backup::service::{find, Located};
            let (v, s, k) = (vpn.clone(), settings.clone(), key.clone());
            let located = blocking(move || find(&v, &s, &k)).await.ok().flatten();
            let path = match located {
                Some(Located::Bundle(_, p)) => p,
                Some(Located::Installer(bf)) => bf.path,
                None => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::backup_not_found(lang),
                        menu::backup_menu(lang),
                    )
                    .await;
                    return Ok(());
                }
            };
            if let Err(e) = bot.send_document(chat, InputFile::file(&path)).await {
                tracing::error!(error = %e, "send_document провалился");
                let err = crate::error::Error::Telegram(e.to_string());
                show_backup_card(
                    &bot,
                    chat,
                    msg_id,
                    lang,
                    &vpn,
                    &settings,
                    &key,
                    Some(i18n::error_text(lang, &err)),
                    None,
                )
                .await;
            }
        }
        Action::BackupDownloadAwg(key) => {
            let crate::backup::Key::Bundle(ts) = &key else {
                show_backup_card(&bot, chat, msg_id, lang, &vpn, &settings, &key, None, None).await;
                return Ok(());
            };
            let (v, t) = (vpn.clone(), ts.clone());
            let res = blocking(move || crate::backup::service::extract_inner(&v, &t))
                .await
                .and_then(|r| r);
            match res {
                Ok((_tmp, inner)) => {
                    if let Err(e) = bot.send_document(chat, InputFile::file(&inner)).await {
                        tracing::error!(error = %e, "send_document провалился");
                        let err = crate::error::Error::Telegram(e.to_string());
                        show_backup_card(
                            &bot,
                            chat,
                            msg_id,
                            lang,
                            &vpn,
                            &settings,
                            &key,
                            Some(i18n::error_text(lang, &err)),
                            None,
                        )
                        .await;
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, "extract_inner провалился");
                    show_backup_card(
                        &bot,
                        chat,
                        msg_id,
                        lang,
                        &vpn,
                        &settings,
                        &key,
                        Some(i18n::error_text(lang, &e)),
                        None,
                    )
                    .await
                }
            }
        }
        Action::BackupDelete(key) => {
            use crate::backup::service::{find, Located};
            let (v, s, k) = (vpn.clone(), settings.clone(), key.clone());
            let located = blocking(move || find(&v, &s, &k)).await.ok().flatten();
            match located {
                Some(Located::Bundle(row, _)) if row.pinned => {
                    show_backup_card(
                        &bot,
                        chat,
                        msg_id,
                        lang,
                        &vpn,
                        &settings,
                        &key,
                        Some(i18n::unpin_first(lang)),
                        None,
                    )
                    .await;
                }
                Some(Located::Bundle(row, _)) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::confirm_backup_delete(lang, &row.name, row.comment.as_deref()),
                        menu::confirm_backup_delete(lang, &key),
                    )
                    .await
                }
                Some(Located::Installer(bf)) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::confirm_backup_delete(lang, &bf.name, None),
                        menu::confirm_backup_delete(lang, &key),
                    )
                    .await
                }
                None => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::backup_not_found(lang),
                        menu::backup_menu(lang),
                    )
                    .await
                }
            }
        }
        Action::BackupDeleteYes(key) => {
            let (v, s, k) = (vpn.clone(), settings.clone(), key.clone());
            let res = blocking(move || crate::backup::service::delete(&v, &s, &k))
                .await
                .and_then(|r| r);
            match res {
                Ok(()) => {
                    settings.log_event(
                        now_epoch(),
                        EventKind::BackupDelete,
                        None,
                        Some(uid),
                        Some(key.ts()),
                    );
                    show_backup_list(&bot, chat, msg_id, lang, &vpn, &settings).await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "delete бэкапа провалился");
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::error_text(lang, &e),
                        menu::backup_menu(lang),
                    )
                    .await
                }
            }
        }
        Action::BackupRestore(key) => {
            use crate::backup::service::{find, Located};
            let (v, s, k) = (vpn.clone(), settings.clone(), key.clone());
            let located = blocking(move || find(&v, &s, &k)).await.ok().flatten();
            match located {
                Some(Located::Bundle(row, _)) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::confirm_restore(lang, &row.name, row.has_db),
                        menu::confirm_restore(lang, &key, row.has_db),
                    )
                    .await
                }
                Some(Located::Installer(bf)) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::confirm_restore(lang, &bf.name, false),
                        menu::confirm_restore(lang, &key, false),
                    )
                    .await
                }
                None => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::backup_not_found(lang),
                        menu::backup_menu(lang),
                    )
                    .await
                }
            }
        }
        Action::BackupRestoreYes(key, with_db) => {
            let pid = progress(&bot, chat, msg_id, i18n::restoring(lang)).await;
            let text = match crate::backup::service::restore(&vpn, &settings, &key, with_db).await {
                Ok(out) => {
                    let db_err = if out.db_error.is_some() {
                        " db_err=1"
                    } else {
                        ""
                    };
                    // Событие пишем ПОСЛЕ restore БД — попадает в восстановленную БД.
                    settings.log_event(
                        now_epoch(),
                        EventKind::Restore,
                        None,
                        Some(uid),
                        Some(&format!("{} db={}{db_err}", key.encode(), out.db)),
                    );
                    let mut text = i18n::restore_done_detail(lang, out.awg, out.db);
                    // AWG восстановлен, а БД — нет: это не общий провал, но и
                    // молчать нельзя, иначе владелец будет думать, что вернулось всё.
                    if out.db_error.is_some() {
                        text.push('\n');
                        text.push_str(&i18n::restore_db_failed(lang));
                    }
                    if out.users_hold {
                        text.push('\n');
                        text.push_str(&i18n::restore_users_hold(lang));
                    }
                    if out.users_hold_failed {
                        text.push('\n');
                        text.push_str(&i18n::restore_users_hold_failed(lang));
                    }
                    // Остальные владельцы узнают о стопе отдельным сообщением
                    // на своём языке; доставка не важна.
                    for (owner, note) in restore_hold_notices(
                        &cfg.admin_ids,
                        uid,
                        out.users_hold,
                        out.users_hold_failed,
                    ) {
                        let _ = bot
                            .send_message(ChatId(owner), note(settings.lang(owner)))
                            .await;
                    }
                    text
                }
                Err(e) => {
                    tracing::error!(error = %e, "restore провалился");
                    i18n::error_text(lang, &e)
                }
            };
            edit_or_send(
                &bot,
                chat,
                pid,
                text,
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::BackupUpload => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_backup_upload(lang),
                menu::backup_upload_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingBackupUpload { prompt: msg_id })
                .await?;
        }
        Action::BackupSchedule => {
            dialogue.update(State::Idle).await?;
            show_backup_sched(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::BackupSchedSet(f) => {
            let s = apply_sched_field(settings.backup_schedule(), f);
            settings.set_backup_schedule(&s);
            show_backup_sched(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::Check => {
            let pid = progress(&bot, chat, msg_id, i18n::check_running(lang)).await;
            let text = match vpn.check().await {
                Ok(report) => i18n::check_card(lang, &report),
                Err(e) => {
                    tracing::error!(error = %e, "check провалился");
                    i18n::error_text(lang, &e)
                }
            };
            edit_or_send(
                &bot,
                chat,
                pid,
                text,
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::Diagnose => {
            let carriers = vpn.caps().await.carriers;
            if carriers.is_empty() {
                // Список операторов не разобран — прежнее поведение.
                run_diagnose(&bot, &vpn, chat, msg_id, lang, None).await;
            } else {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::diagnose_pick_carrier(lang),
                    menu::diagnose_carrier_menu(lang, &carriers),
                )
                .await;
            }
        }
        Action::DiagnoseRun(carrier) => {
            run_diagnose(&bot, &vpn, chat, msg_id, lang, carrier).await;
        }
        Action::Groups => {
            let groups: Vec<(crate::store::GroupRow, i64)> = settings
                .list_groups()
                .into_iter()
                .map(|g| {
                    let n = settings.group_client_count(g.id);
                    (g, n)
                })
                .collect();
            let title = if groups.is_empty() {
                i18n::groups_empty(lang)
            } else {
                i18n::groups_title(lang, groups.len())
            };
            edit_or_send(&bot, chat, msg_id, title, menu::groups_menu(lang, &groups)).await;
        }
        Action::GroupCreate => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_group_name(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingGroupName { prompt: msg_id })
                .await?;
        }
        Action::GroupCard(id) => {
            show_group_card(&bot, chat, msg_id, lang, &vpn, &settings, id, None).await;
        }
        Action::GroupRenameAsk(id) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_group_name(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingGroupRename { id, prompt: msg_id })
                .await?;
        }
        Action::GroupQuotaAsk(id) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_group_quota(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingGroupQuota { id, prompt: msg_id })
                .await?;
        }
        Action::GroupAdmins(id) => {
            let admins = settings.group_admin_ids(id);
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            let title = if admins.is_empty() {
                i18n::group_admins_empty(lang)
            } else {
                i18n::group_admins_title(lang, &name)
            };
            edit_or_send(
                &bot,
                chat,
                msg_id,
                title,
                menu::group_admins_menu(lang, id, &admins),
            )
            .await;
        }
        Action::GroupAdminRemove(id, admin_uid) => {
            settings.remove_group_admin(id, admin_uid);
            settings.log_event(
                now_epoch(),
                EventKind::AdminRemove,
                None,
                Some(uid),
                Some(&format!("group={id} user={admin_uid}")),
            );
            show_group_card(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                id,
                Some(i18n::admin_removed(lang, admin_uid)),
            )
            .await;
        }
        Action::GroupDeleteAsk(id) => {
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            let count = settings.group_client_count(id);
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::group_delete_choice(lang, &name, count),
                menu::group_delete_choice_menu(lang, id),
            )
            .await;
        }
        Action::GroupDeleteDetach(id) => {
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            settings.delete_group(id);
            settings.log_event(
                now_epoch(),
                EventKind::GroupDelete,
                None,
                Some(uid),
                Some(&format!("detach {name}")),
            );
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::group_deleted(lang, &name),
                menu::main_menu(lang, &vpn.caps().await),
            )
            .await;
        }
        Action::GroupDeleteAllAsk(id) => {
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            let count = settings.group_client_count(id);
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_delete_group_clients(lang, &name, count),
                menu::confirm_group_delete_clients_menu(lang, id),
            )
            .await;
        }
        Action::GroupDeleteAllYes(id) => {
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            let clients = settings.group_client_names(id);
            let pid = progress(&bot, chat, msg_id, i18n::group_delete_running(lang)).await;
            let mut failed = 0usize;
            for c in &clients {
                match vpn.remove(c).await {
                    Ok(()) => {
                        settings.log_event(
                            now_epoch(),
                            EventKind::ClientRemove,
                            Some(c),
                            Some(uid),
                            Some("group_delete"),
                        );
                    }
                    Err(e) => {
                        failed += 1;
                        tracing::error!(error = %e, client = %c, "remove при удалении группы провалился");
                    }
                }
            }
            if failed == 0 {
                settings.delete_group(id);
                settings.log_event(
                    now_epoch(),
                    EventKind::GroupDelete,
                    None,
                    Some(uid),
                    Some(&format!("with_clients {name}")),
                );
                edit_or_send(
                    &bot,
                    chat,
                    pid,
                    i18n::group_deleted(lang, &name),
                    menu::main_menu(lang, &vpn.caps().await),
                )
                .await;
            } else {
                // Часть клиентов не удалилась — группу не трогаем, чтобы не
                // потерять привязку выживших. Владелец повторит после починки.
                let err = crate::error::Error::Telegram(format!("{failed} clients not removed"));
                edit_or_send(
                    &bot,
                    chat,
                    pid,
                    i18n::error_text(lang, &err),
                    menu::main_menu(lang, &vpn.caps().await),
                )
                .await;
            }
        }
        Action::GroupInvite(id) => {
            let first_admin_ever = !settings.has_any_group_admin();
            let Some(token) = settings.create_invite(id, uid, now_epoch()) else {
                // Ошибка БД: ссылки нет — честная ошибка вместо «успеха»
                // с мёртвым токеном.
                let err = crate::error::Error::Telegram("db".into());
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::error_text(lang, &err),
                    menu::group_card_menu(lang, id, false),
                )
                .await;
                return Ok(());
            };
            settings.log_event(
                now_epoch(),
                EventKind::InviteCreate,
                None,
                Some(uid),
                Some(&format!("group={id}")),
            );
            let me = bot.get_me().await?;
            let username = me.username.clone().unwrap_or_default();
            let url = format!("https://t.me/{username}?start=inv_{token}");
            let hours = crate::store::INVITE_TTL_SECS / 3600;
            // Ссылка живёт в самой карточке группы: её копируют отсюда, а
            // отдельное сообщение просто копило бы чат.
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::invite_link_text(lang, &url, hours),
                menu::group_card_menu(lang, id, true),
            )
            .await;
            if first_admin_ever && !settings.name_slug() {
                bot.send_message(chat, i18n::slug_recommend(lang))
                    .reply_markup(menu::slug_recommend_menu(lang))
                    .await?;
            }
        }
        Action::GroupInviteRevoke(id) => {
            settings.revoke_invite(id);
            settings.log_event(
                now_epoch(),
                EventKind::InviteRevoke,
                None,
                Some(uid),
                Some(&format!("group={id}")),
            );
            show_group_card(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                id,
                Some(i18n::invite_revoked(lang)),
            )
            .await;
        }
        Action::GroupAdminById(id) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_admin_id(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingGroupAdminId { id, prompt: msg_id })
                .await?;
        }
        Action::MoveClientAsk(name) => {
            let groups = settings.list_groups();
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::move_client_title(lang, &name),
                menu::move_client_menu(lang, &name, &groups),
            )
            .await;
        }
        Action::MoveClientTo(target, name) => {
            // Целевая группа могла исчезнуть между показом меню (Task 13
            // ревью, Important) и кликом (другой владелец удалил её) — без
            // этой проверки assign_client_group молча пишет висячий
            // group_id (FK не включены), а client_moved соврал бы, что
            // клиент отвязан от группы.
            let caps = vpn.caps().await;
            let card = menu::client_card(
                lang,
                &name,
                role.is_owner(),
                card_ownership(&settings, &name),
                &caps,
            );
            // Конфиг пользователя в группу не уходит (кнопки нет — это
            // защита от поддельного callback).
            if settings.client_owner(&name).is_some() {
                edit_or_send(&bot, chat, msg_id, i18n::assign_refused(lang), card).await;
                return Ok(());
            }
            let gname = if let Some(id) = target {
                let Some(g) = settings.group(id) else {
                    edit_or_send(&bot, chat, msg_id, i18n::not_found(lang), card).await;
                    return Ok(());
                };
                // Квота действует и на перенос: полная группа не принимает клиентов
                // (владелец сначала поднимает лимит). Проверка и привязка — атомарно
                // в store (TOCTOU-фикс); no-op переноса в свою же группу разрешён там же.
                match settings.try_assign_client_group(&name, id, now_epoch()) {
                    crate::store::QuotaAssign::Assigned => {}
                    crate::store::QuotaAssign::Full => {
                        let quota = g.max_clients.unwrap_or(0);
                        edit_or_send(&bot, chat, msg_id, i18n::quota_reached(lang, quota), card)
                            .await;
                        return Ok(());
                    }
                    crate::store::QuotaAssign::Db => {
                        let err = crate::error::Error::Telegram("db".into());
                        edit_or_send(&bot, chat, msg_id, i18n::error_text(lang, &err), card).await;
                        return Ok(());
                    }
                }
                Some(g.name)
            } else {
                settings.assign_client_group(&name, None, now_epoch());
                None
            };
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::client_moved(lang, &name, gname.as_deref()),
                card,
            )
            .await;
        }
        Action::GroupRegenAsk(id) => {
            let name = settings.group(id).map(|g| g.name).unwrap_or_default();
            let count = settings.group_client_count(id);
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_group_regen(lang, &name, count),
                menu::confirm_group_regen_menu(lang, id),
            )
            .await;
        }
        Action::GroupRegenRun(id) => {
            let clients = settings.group_client_names(id);
            let pid = progress(&bot, chat, msg_id, i18n::regen_all_running(lang)).await;
            let (mut ok, mut failed) = (0usize, 0usize);
            for c in &clients {
                match vpn.regen_client(c).await {
                    Ok(_) => {
                        ok += 1;
                        settings.log_event(
                            now_epoch(),
                            EventKind::Regen,
                            Some(c),
                            Some(uid),
                            Some("group_regen"),
                        );
                    }
                    Err(e) => {
                        failed += 1;
                        tracing::error!(error = %e, client = %c, "regen в группе провалился");
                    }
                }
            }
            edit_or_send(
                &bot,
                chat,
                pid,
                i18n::group_regen_done(lang, ok, failed),
                menu::group_card_menu(lang, id, settings.active_invite(id, now_epoch()).is_some()),
            )
            .await;
        }
        Action::GroupScopeAsk => {
            let groups = settings.list_groups();
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::scope_title(lang),
                menu::group_scope_menu(lang, &groups, settings.owner_scope(uid)),
            )
            .await;
        }
        Action::GroupScopeSet(scope) => {
            settings.set_owner_scope(uid, scope);
            render_clients_list(
                &bot,
                chat,
                msg_id,
                lang,
                &vpn,
                &settings,
                uid,
                0,
                scope,
                home_menu(&role, lang, &vpn.caps().await, &settings, uid),
                role.is_owner(),
            )
            .await;
        }
        Action::Network => {
            dialogue.update(State::Idle).await?;
            network::show(&bot, chat, msg_id, lang, &vpn).await;
        }
        Action::NetBlockRuAsk(op) => {
            let go = match op {
                crate::vpn::BlockRuOp::On => "net:br:go:on",
                crate::vpn::BlockRuOp::Off => "net:br:go:off",
                crate::vpn::BlockRuOp::Update => "net:br:go:upd",
            };
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_block_ru(lang, op),
                menu::net_confirm_menu(lang, go),
            )
            .await;
        }
        Action::NetPortAsk => match vpn.check().await {
            Ok(report) => {
                let current = report.port.number;
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::ask_port(lang, current),
                    menu::net_back_menu(lang),
                )
                .await;
                dialogue
                    .update(State::AwaitingPort {
                        current,
                        prompt: msg_id,
                    })
                    .await?;
            }
            Err(e) => {
                tracing::error!(error = %e, "check перед сменой порта провалился");
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::error_text(lang, &e),
                    menu::net_back_menu(lang),
                )
                .await;
            }
        },
        Action::NetExitAsk => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_exit_ip(lang),
                menu::net_back_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingExitIp { prompt: msg_id })
                .await?;
        }
        Action::NetExitOffAsk => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::confirm_exit_ip(lang, None),
                menu::net_confirm_menu(lang, "net:exit:go:off"),
            )
            .await;
        }
        // Подтверждённые длинные операции — в фон (см. `network::start`).
        Action::NetBlockRuRun(op) => {
            network::start(net_ctx(), msg_id, &long_op, network::NetOp::BlockRu(op)).await;
        }
        Action::NetPortRun(port) => {
            network::start(net_ctx(), msg_id, &long_op, network::NetOp::Port(port)).await;
        }
        Action::NetExitRun(ip) => {
            network::start(net_ctx(), msg_id, &long_op, network::NetOp::ExitIp(ip)).await;
        }
        // --- «Мои конфиги» (владение и роль проверены в authorize) ---
        Action::MyConfigs => {
            dialogue.update(State::Idle).await?;
            users::show_my_configs(&bot, chat, Some(msg_id), lang, &settings, uid).await;
        }
        Action::MyIssue => {
            if users::ask_label(&bot, chat, msg_id, lang, &settings, uid).await {
                dialogue
                    .update(State::AwaitingMyLabel { prompt: msg_id })
                    .await?;
            }
        }
        Action::MyCard(name) => {
            // Брошенный ввод метки не должен съесть следующий текст.
            dialogue.update(State::Idle).await?;
            users::show_my_card(&bot, chat, msg_id, &vpn, &settings, lang, &name).await;
        }
        Action::MyRegenAsk(name) => {
            // Брошенный ввод метки не должен съесть следующий текст.
            dialogue.update(State::Idle).await?;
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::my_confirm_regen(lang, &name),
                menu::my_confirm_menu(lang, &format!("my:rg:{name}"), &format!("my:c:{name}")),
            )
            .await;
        }
        Action::MyRegenRun(name) => {
            // Брошенный ввод метки не должен съесть следующий текст.
            dialogue.update(State::Idle).await?;
            users::regen_own(&bot, chat, msg_id, &vpn, &settings, lang, uid, &name).await;
        }
        Action::MyDeleteAsk(name) => {
            // Брошенный ввод метки не должен съесть следующий текст.
            dialogue.update(State::Idle).await?;
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::my_confirm_delete(lang, &name),
                menu::my_confirm_menu(lang, &format!("my:dg:{name}"), &format!("my:c:{name}")),
            )
            .await;
        }
        Action::MyDeleteRun(name) => {
            // Брошенный ввод метки не должен съесть следующий текст.
            dialogue.update(State::Idle).await?;
            users::delete_own(&bot, chat, msg_id, &vpn, &settings, lang, uid, &name).await;
        }
        // Раздел «Пользователи» у владельца. Любой переход сбрасывает
        // брошенный текстовый ввод, чтобы он не съел следующее сообщение.
        Action::Users => {
            dialogue.update(State::Idle).await?;
            users::show_users(&bot, chat, msg_id, lang, &settings, 0).await;
        }
        Action::UsersPage(page) => {
            dialogue.update(State::Idle).await?;
            users::show_users(&bot, chat, msg_id, lang, &settings, page).await;
        }
        Action::UserCard(id) => {
            dialogue.update(State::Idle).await?;
            users::show_user_card(&bot, chat, msg_id, lang, &settings, id, None).await;
        }
        Action::UserConfigs(id) => {
            dialogue.update(State::Idle).await?;
            users::show_user_configs(&bot, chat, msg_id, lang, &settings, id).await;
        }
        Action::UserLimitAsk(id) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_user_limit(lang),
                menu::user_limit_menu(lang, id),
            )
            .await;
            dialogue
                .update(State::AwaitingUserLimit {
                    uid: id,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::UserLimitDefault(id) => {
            dialogue.update(State::Idle).await?;
            users::set_limit(&bot, chat, msg_id, lang, &settings, uid, id, None).await;
        }
        Action::UserExpiryMenu(id) => {
            dialogue.update(State::Idle).await?;
            users::show_user_expiry_menu(&bot, chat, msg_id, lang, &settings, id).await;
        }
        Action::UserExpiryAdd(id, days) => {
            dialogue.update(State::Idle).await?;
            let change = users::ExpiryChange::Add(i64::from(days) * 86_400);
            users::change_expiry(&bot, chat, msg_id, lang, &vpn, &settings, uid, id, change).await;
        }
        Action::UserExpiryCustomAsk(id) => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_custom_expiry(lang),
                menu::user_expiry_menu(lang, id),
            )
            .await;
            dialogue
                .update(State::AwaitingUserExpiry {
                    uid: id,
                    prompt: msg_id,
                })
                .await?;
        }
        Action::UserExpiryClear(id) => {
            dialogue.update(State::Idle).await?;
            let change = users::ExpiryChange::Clear;
            users::change_expiry(&bot, chat, msg_id, lang, &vpn, &settings, uid, id, change).await;
        }
        Action::UserDeleteAsk(id) => {
            dialogue.update(State::Idle).await?;
            match settings.user(id) {
                Some(u) => {
                    edit_or_send(
                        &bot,
                        chat,
                        msg_id,
                        i18n::user_delete_choice(
                            lang,
                            &i18n::user_label(&u),
                            settings.user_client_count(id),
                        ),
                        menu::user_delete_choice_menu(lang, id),
                    )
                    .await;
                }
                None => users::show_user_card(&bot, chat, msg_id, lang, &settings, id, None).await,
            }
        }
        Action::UserDeleteKeep(id) => {
            users::delete_user(&bot, chat, msg_id, &vpn, &settings, lang, uid, id, false).await;
        }
        Action::UserDeleteAllAsk(id) => match settings.user(id) {
            Some(u) => {
                edit_or_send(
                    &bot,
                    chat,
                    msg_id,
                    i18n::confirm_user_delete_all(
                        lang,
                        &i18n::user_label(&u),
                        settings.user_client_count(id),
                    ),
                    menu::confirm_user_delete_all_menu(lang, id),
                )
                .await;
            }
            None => users::show_user_card(&bot, chat, msg_id, lang, &settings, id, None).await,
        },
        Action::UserDeleteAllYes(id) => {
            users::delete_user(&bot, chat, msg_id, &vpn, &settings, lang, uid, id, true).await;
        }
        Action::SetUserLimitAsk => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::ask_user_default_limit(lang),
                menu::cancel_menu(lang),
            )
            .await;
            dialogue
                .update(State::AwaitingUserDefaultLimit { prompt: msg_id })
                .await?;
        }
        Action::UserAddPick => {
            if let Some(prompt) = users::start_pick(&bot, chat, lang).await {
                dialogue.update(State::AwaitingUserPick { prompt }).await?;
            }
        }
        Action::UserInvite => {
            users::create_invite(&bot, chat, msg_id, lang, &settings, uid).await;
        }
        Action::UserInviteRevoke => {
            users::revoke_invites(&bot, chat, msg_id, lang, &settings, uid).await;
        }
        Action::UsersExpiryResume => {
            dialogue.update(State::Idle).await?;
            users::resume_expiry(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::AssignAsk(name) => {
            let now = now_epoch();
            let users: Vec<_> = settings
                .list_users()
                .into_iter()
                .filter(|u| !users::user_is_expired(u, now))
                .collect();
            let (text, kb) = if users.is_empty() {
                (
                    i18n::assign_no_users(lang),
                    menu::client_card(
                        lang,
                        &name,
                        true,
                        card_ownership(&settings, &name),
                        &vpn.caps().await,
                    ),
                )
            } else {
                (
                    i18n::assign_pick_title(lang, &name),
                    menu::assign_pick_menu(lang, &name, &users),
                )
            };
            edit_or_send(&bot, chat, msg_id, text, kb).await;
        }
        Action::AssignTo(id, name) => {
            // Перепроверка и запись — под замком реестра: им же пользуются
            // выпуск конфигов и сборщик сроков. Telegram — уже после.
            let ok = {
                let _roster = vpn.roster_lock().lock().await;
                users::can_assign(&settings, &name, id, now_epoch())
                    && settings.set_client_owner(&name, Some(id), now_epoch())
            };
            let caps = vpn.caps().await;
            let card =
                menu::client_card(lang, &name, true, card_ownership(&settings, &name), &caps);
            if !ok {
                edit_or_send(&bot, chat, msg_id, i18n::assign_refused(lang), card).await;
                return Ok(());
            }
            settings.log_event(
                now_epoch(),
                EventKind::UserAssign,
                Some(&name),
                Some(uid),
                Some(&format!("user={id}")),
            );
            let label = settings
                .user(id)
                .map(|u| i18n::user_label(&u))
                .unwrap_or_else(|| format!("ID {id}"));
            // Ошибка отправки (пользователь не открывал бота) не важна.
            let _ = bot
                .send_message(ChatId(id), i18n::user_got_config(settings.lang(id), &name))
                .parse_mode(ParseMode::Html)
                .await;
            let card =
                menu::client_card(lang, &name, true, card_ownership(&settings, &name), &caps);
            edit_or_send(
                &bot,
                chat,
                msg_id,
                i18n::assigned_ok(lang, &name, &label),
                card,
            )
            .await;
        }
        Action::Unassign(name) => {
            let ok = {
                let _roster = vpn.roster_lock().lock().await;
                settings.client_owner(&name).is_some()
                    && settings.set_client_owner(&name, None, now_epoch())
            };
            let caps = vpn.caps().await;
            let card =
                menu::client_card(lang, &name, true, card_ownership(&settings, &name), &caps);
            if ok {
                settings.log_event(
                    now_epoch(),
                    EventKind::UserUnassign,
                    Some(&name),
                    Some(uid),
                    None,
                );
                edit_or_send(&bot, chat, msg_id, i18n::unassigned_ok(lang, &name), card).await;
            } else {
                edit_or_send(&bot, chat, msg_id, i18n::assign_refused(lang), card).await;
            }
        }
        // Редактор своих текстов. Переходы сбрасывают брошенный ввод; шаги,
        // которым нужен диалог, берут его состояние до сброса.
        Action::Texts => {
            dialogue.update(State::Idle).await?;
            editor::show_list(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::TextSlot(slot) => {
            dialogue.update(State::Idle).await?;
            editor::show_card(&bot, chat, msg_id, lang, &settings, slot).await;
        }
        Action::TextEdit(slot, l) => {
            let next = editor::ask_text(&bot, chat, msg_id, lang, &settings, slot, l).await;
            dialogue.update(next).await?;
        }
        Action::TextSave => {
            let state = dialogue.get().await?.unwrap_or_default();
            dialogue.update(State::Idle).await?;
            editor::save(&bot, chat, msg_id, lang, &settings, uid, state).await;
        }
        Action::TextRedo => {
            let state = dialogue.get().await?.unwrap_or_default();
            let next = editor::redo(&bot, chat, msg_id, lang, &settings, state).await;
            dialogue.update(next).await?;
        }
        Action::TextCancel => {
            let state = dialogue.get().await?.unwrap_or_default();
            dialogue.update(State::Idle).await?;
            editor::cancel(&bot, chat, msg_id, lang, &settings, state).await;
        }
        Action::TextPreview(slot, l) => {
            dialogue.update(State::Idle).await?;
            let name = q.from.first_name.clone();
            editor::preview(&bot, chat, msg_id, lang, &settings, slot, l, &name).await;
        }
        Action::TextAskReset(slot) => {
            dialogue.update(State::Idle).await?;
            editor::ask_reset(&bot, chat, msg_id, lang, slot).await;
        }
        Action::TextReset(slot) => {
            dialogue.update(State::Idle).await?;
            editor::reset(&bot, chat, msg_id, lang, &settings, uid, slot).await;
        }
        Action::MotdAudience => {
            dialogue.update(State::Idle).await?;
            editor::cycle_audience(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::MotdAskExpiry => {
            let next = editor::ask_motd_expiry(&bot, chat, msg_id, lang).await;
            dialogue.update(next).await?;
        }
        Action::MotdClearExpiry => {
            dialogue.update(State::Idle).await?;
            editor::clear_motd_expiry(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::MotdAskBroadcast => {
            dialogue.update(State::Idle).await?;
            editor::ask_broadcast(&bot, chat, msg_id, lang, &settings, &cfg.admin_ids).await;
        }
        Action::MotdBroadcast => {
            dialogue.update(State::Idle).await?;
            editor::broadcast(&bot, chat, msg_id, lang, &settings, uid, &cfg.admin_ids).await;
        }
        Action::TextsExport => {
            dialogue.update(State::Idle).await?;
            editor::export(&bot, chat, msg_id, lang, &settings).await;
        }
        Action::TextsAskImport => {
            let next = editor::ask_import(&bot, chat, msg_id, lang).await;
            dialogue.update(next).await?;
        }
        Action::TextsImportApply => {
            let state = dialogue.get().await?.unwrap_or_default();
            dialogue.update(State::Idle).await?;
            editor::apply_import(&bot, chat, msg_id, lang, &settings, uid, state).await;
        }
        Action::Unknown => {
            edit_or_send(
                &bot,
                chat,
                msg_id,
                unknown_action_text(lang).to_string(),
                home_menu(&role, lang, &vpn.caps().await, &settings, uid),
            )
            .await;
        }
    }
    Ok(())
}

/// dptree-схема для `Dispatcher`. Зависимости (`Arc<Vpn>`, `Arc<Config>`,
/// `Arc<Store>`, `Arc<LongOpGuard>`, `InMemStorage<State>`) регистрируются в
/// `main` через `dptree::deps![...]`.
pub fn schema() -> teloxide::dispatching::UpdateHandler<Box<dyn std::error::Error + Send + Sync>> {
    dptree::entry()
        .enter_dialogue::<Update, InMemStorage<State>, State>()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler))
}

#[cfg(test)]
mod tests {
    #[test]
    fn denied_text_for_stranger() {
        use crate::texts::Slot;
        let store = Store::open_in_memory();
        assert_eq!(
            denied_reply(&store, Lang::Ru),
            (i18n::access_denied(Lang::Ru), false)
        );
        assert!(store.set_text(Slot::Support, Lang::Ru, "@x"));
        assert!(store.set_text(Slot::Denied, Lang::Ru, "Напишите {support}"));
        assert_eq!(
            denied_reply(&store, Lang::Ru),
            ("Напишите @x".to_string(), true)
        );
    }
    #[test]
    fn lang_button_ignored_in_single_mode() {
        use crate::texts::LangMode;
        let store = Store::open_in_memory();
        let uid = 7;
        assert!(apply_lang_choice(&store, uid, Lang::Ru));
        store.set_lang_mode(LangMode::En);
        assert!(!apply_lang_choice(&store, uid, Lang::Ru));
        assert!(!apply_lang_choice(&store, uid, Lang::En));
        store.set_lang_mode(LangMode::Both);
        // Сохранённый язык не перезаписан выбором в принудительном режиме.
        assert_eq!(store.lang(uid), Lang::Ru);
        assert!(apply_lang_choice(&store, uid, Lang::En));
        assert_eq!(store.lang(uid), Lang::En);
    }

    #[test]
    fn restore_hold_notices_go_to_other_owners() {
        let owners = [1, 2, 3];
        let ids = |v: &[(i64, LangText)]| v.iter().map(|p| p.0).collect::<Vec<_>>();
        // стоп поставлен: всем, кроме восстанавливавшего
        let v = restore_hold_notices(&owners, 2, true, false);
        assert_eq!(ids(&v), vec![1, 3]);
        assert!(v
            .iter()
            .all(|(_, f)| f(Lang::En) == i18n::restore_users_hold(Lang::En)));
        // стоп не записался — предупреждение о провале
        let v = restore_hold_notices(&owners, 1, false, true);
        assert_eq!(ids(&v), vec![2, 3]);
        assert!(v
            .iter()
            .all(|(_, f)| f(Lang::Ru) == i18n::restore_users_hold_failed(Lang::Ru)));
        // ни того ни другого — никому
        assert!(restore_hold_notices(&owners, 1, false, false).is_empty());
        // владелец один — некому
        assert!(restore_hold_notices(&[1], 1, true, false).is_empty());
    }

    #[test]
    fn bind_new_client_resets_stale_owner_but_recreate_keeps_it() {
        let store = Store::open_in_memory();
        // (a) имя когда-то принадлежало пользователю и было удалено
        store.set_client_owner("k7q-phone", Some(10), 1);
        store.mark_client_removed("k7q-phone", 2);
        let out = bind_new_client(&store, "k7q-phone", None, false, 3);
        assert_eq!(out, crate::store::QuotaAssign::Assigned);
        assert_eq!(store.client_owner("k7q-phone"), None);
        assert!(store.client_live("k7q-phone"));
        // (b) recreate: хозяин остаётся
        store.set_client_owner("mine", Some(10), 1);
        bind_new_client(&store, "mine", None, true, 4);
        assert_eq!(store.client_owner("mine"), Some(10));
        // (c) группа: новый клиент в группе без квоты, и «воскресший» без группы
        let g = store.create_group("fam", 1).expect("группа");
        store.set_client_owner("grp", Some(10), 1);
        store.mark_client_removed("grp", 2);
        assert_eq!(
            bind_new_client(&store, "grp", Some(g), false, 5),
            crate::store::QuotaAssign::Assigned
        );
        assert_eq!(store.client_group("grp"), Some(g));
        assert_eq!(store.client_owner("grp"), None);
        bind_new_client(&store, "grp", None, false, 6);
        assert_eq!(store.client_group("grp"), None);
    }

    use super::*;

    #[test]
    fn normalize_comment_rules() {
        assert_eq!(normalize_comment("  "), Ok(None));
        assert_eq!(
            normalize_comment(" до апдейта "),
            Ok(Some("до апдейта".into()))
        );
        assert_eq!(
            normalize_comment(&"я".repeat(200)),
            Ok(Some("я".repeat(200)))
        );
        assert_eq!(normalize_comment(&"я".repeat(201)), Err(()));
    }

    #[test]
    fn upload_precheck_rules() {
        assert_eq!(upload_precheck(Some("a.tar.gz"), 10), Ok(()));
        assert_eq!(upload_precheck(Some("a.zip"), 10), Err("not_targz"));
        assert_eq!(upload_precheck(None, 10), Err("not_targz"));
        assert_eq!(
            upload_precheck(
                Some("a.tar.gz"),
                crate::backup::format::MAX_UPLOAD_BYTES as u32
            ),
            Ok(())
        );
        assert_eq!(
            upload_precheck(
                Some("a.tar.gz"),
                (crate::backup::format::MAX_UPLOAD_BYTES + 1) as u32
            ),
            Err("too_large")
        );
    }

    #[test]
    fn apply_sched_field_cycles_presets() {
        use crate::store::{BackupSchedule, Period};
        let s = BackupSchedule::default();
        let s = apply_sched_field(s, SchedField::Period);
        assert_eq!(s.period, Period::Daily);
        let s = apply_sched_field(s, SchedField::Time);
        assert_eq!((s.hour, s.minute), (6, 0));
        let mut t = s.clone();
        t.hour = 21;
        assert_eq!(apply_sched_field(t, SchedField::Time).hour, 0);
        let mut odd = s.clone();
        odd.hour = 13;
        assert_eq!(apply_sched_field(odd, SchedField::Time).hour, 0);
        let s = apply_sched_field(s, SchedField::Keep);
        assert_eq!(s.keep, 14);
        let mut k = s.clone();
        k.keep = 30;
        assert_eq!(apply_sched_field(k, SchedField::Keep).keep, 3);
        let s = apply_sched_field(s, SchedField::NotifyOk);
        assert!(!s.notify_ok);
        let s = apply_sched_field(s, SchedField::IncludeDb);
        assert!(!s.include_db);
    }

    #[test]
    fn home_menu_for_group_admin_has_no_owner_buttons() {
        let caps = crate::vpn::InstallerCaps {
            rename: true,
            expiry: true,
            block_ru: true,
            port: true,
            exit_ip: true,
            carriers: vec!["mts".into()],
        };
        let store = Store::open_in_memory();
        for lang in [Lang::Ru, Lang::En] {
            let kb = home_menu(&Role::GroupAdmin(vec![1, 2]), lang, &caps, &store, 7);
            let data: Vec<String> = kb
                .inline_keyboard
                .iter()
                .flatten()
                .filter_map(|b| match &b.kind {
                    teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                    _ => None,
                })
                .collect();
            assert!(!data.is_empty());
            assert!(!data.contains(&"net".to_string()));
        }
        let owner = home_menu(&Role::Owner, Lang::Ru, &caps, &store, 1);
        assert!(owner.inline_keyboard.iter().flatten().any(|b| matches!(
            &b.kind,
            teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == "net"
        )));
    }

    /// Пользователю — никогда меню владельца: только кнопка к его конфигам.
    /// Групповой админ со строкой в users получает её в своём меню.
    #[test]
    fn home_menu_for_user_is_my_configs_only() {
        let caps = crate::vpn::InstallerCaps::default();
        let store = Store::open_in_memory();
        store.add_user(42, "Ann", None, 1, 10);
        let data = |kb: InlineKeyboardMarkup| -> Vec<String> {
            kb.inline_keyboard
                .iter()
                .flatten()
                .filter_map(|b| match &b.kind {
                    teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(
            data(home_menu(&Role::User, Lang::Ru, &caps, &store, 42)),
            vec!["my"]
        );
        let ga = Role::GroupAdmin(vec![1]);
        assert!(data(home_menu(&ga, Lang::Ru, &caps, &store, 42)).contains(&"my".to_string()));
        assert!(!data(home_menu(&ga, Lang::Ru, &caps, &store, 43)).contains(&"my".to_string()));
    }

    #[test]
    fn group_for_new_client_recreate_preserves_binding() {
        // Recreate не трогает привязку: владелец не отвязывает клиента от его
        // группы, групповой админ не переносит клиента в свою текущую группу.
        let store = Store::open_in_memory();
        let a = store.create_group("a", 0).unwrap();
        let b = store.create_group("b", 0).unwrap();
        store.assign_client_group("alice", Some(a), 10);
        assert_eq!(
            group_for_new_client(&Role::Owner, &store, 1, true, "alice"),
            Some(Some(a))
        );
        store.add_group_admin(a, 42, 1, 0);
        store.add_group_admin(b, 42, 1, 0);
        store.set_current_group(42, b);
        let ga = Role::GroupAdmin(vec![a, b]);
        assert_eq!(
            group_for_new_client(&ga, &store, 42, true, "alice"),
            Some(Some(a))
        );
        // Клиент без группы у владельца остаётся без группы.
        assert_eq!(
            group_for_new_client(&Role::Owner, &store, 1, true, "nogroup"),
            Some(None)
        );
    }

    #[test]
    fn group_for_new_client_new_client_by_role() {
        // Новый клиент: групповому админу — его текущая группа (нет текущей →
        // None: нужен экран выбора), владельцу — без группы.
        let store = Store::open_in_memory();
        let a = store.create_group("a", 0).unwrap();
        let b = store.create_group("b", 0).unwrap();
        store.set_current_group(42, b);
        let ga = Role::GroupAdmin(vec![a, b]);
        assert_eq!(
            group_for_new_client(&ga, &store, 42, false, "bob"),
            Some(Some(b))
        );
        assert_eq!(
            group_for_new_client(&Role::Owner, &store, 1, false, "bob"),
            Some(None)
        );
        // Сохранённая текущая группа отозвана → выбор группы.
        let ga_only_a = Role::GroupAdmin(vec![a, b]);
        store.set_current_group(43, 999);
        assert_eq!(
            group_for_new_client(&ga_only_a, &store, 43, false, "bob"),
            None
        );
    }

    #[test]
    fn add_rollback_only_for_new_client_full() {
        use crate::store::QuotaAssign;
        // Откат (удалить созданного клиента) — только когда НОВЫЙ клиент
        // проиграл гонку квоты. Recreate квоту не проверяет, Db — деградация
        // без отката (клиент остаётся без группы, как раньше).
        assert!(add_needs_quota_rollback(false, &QuotaAssign::Full));
        assert!(!add_needs_quota_rollback(true, &QuotaAssign::Full));
        assert!(!add_needs_quota_rollback(false, &QuotaAssign::Assigned));
        assert!(!add_needs_quota_rollback(false, &QuotaAssign::Db));
    }

    #[test]
    fn parses_all_actions() {
        assert_eq!(parse_callback("menu"), Action::Menu);
        assert_eq!(parse_callback("list"), Action::List);
        assert_eq!(parse_callback("add"), Action::Add);
        assert_eq!(parse_callback("stats"), Action::Stats);
        assert_eq!(parse_callback("page:3"), Action::Page(3));
        assert_eq!(
            parse_callback("client:alice"),
            Action::ShowClient("alice".into())
        );
        assert_eq!(
            parse_callback("conf:alice"),
            Action::SendConf("alice".into())
        );
        assert_eq!(
            parse_callback("del:alice"),
            Action::AskDelete("alice".into())
        );
        assert_eq!(
            parse_callback("delyes:alice"),
            Action::ConfirmDelete("alice".into())
        );
        assert_eq!(
            parse_callback("recreate:alice"),
            Action::Recreate("alice".into())
        );
        assert_eq!(parse_callback("exp:30d"), Action::Expiry("30d".into()));
        assert_eq!(
            parse_callback("exp:custom"),
            Action::Expiry("custom".into())
        );
        assert_eq!(parse_callback("settings"), Action::Settings);
        assert_eq!(parse_callback("lang:ru"), Action::Lang("ru".into()));
        assert_eq!(parse_callback("lang:en"), Action::Lang("en".into()));
        assert_eq!(parse_callback("set:lang:ru"), Action::SetLang("ru".into()));
        assert_eq!(parse_callback("set:lang:en"), Action::SetLang("en".into()));
        assert_eq!(parse_callback("set:psk:on"), Action::SetPsk(true));
        assert_eq!(parse_callback("set:psk:off"), Action::SetPsk(false));
        assert_eq!(parse_callback("set:slug:on"), Action::SetSlug(true));
        assert_eq!(parse_callback("set:slug:off"), Action::SetSlug(false));
        assert_eq!(parse_callback("set:langmode"), Action::LangModeCycle);
        assert_eq!(parse_callback("add:psk:on"), Action::AddPsk(true));
        assert_eq!(parse_callback("add:psk:off"), Action::AddPsk(false));
        assert_eq!(parse_callback("backup"), Action::Backup);
        assert_eq!(parse_callback("bk:new"), Action::BackupNew);
        assert_eq!(parse_callback("bk:list"), Action::BackupList);
        let k = crate::backup::Key::Bundle("2026-09-03_03-00-00.123".into());
        let ik = crate::backup::Key::Installer("T".into());
        assert_eq!(
            parse_callback("bk:card:2026-09-03_03-00-00.123"),
            Action::BackupCard(k.clone())
        );
        assert_eq!(
            parse_callback("bk:card:i:T"),
            Action::BackupCard(ik.clone())
        );
        assert_eq!(
            parse_callback("bk:dl:i:T"),
            Action::BackupDownload(ik.clone())
        );
        assert_eq!(
            parse_callback("bk:dlawg:2026-09-03_03-00-00.123"),
            Action::BackupDownloadAwg(k.clone())
        );
        assert_eq!(
            parse_callback("bk:restore:i:T"),
            Action::BackupRestore(ik.clone())
        );
        assert_eq!(
            parse_callback("bk:restore_yes:2026-09-03_03-00-00.123:db"),
            Action::BackupRestoreYes(k.clone(), true)
        );
        assert_eq!(
            parse_callback("bk:restore_yes:i:T:awg"),
            Action::BackupRestoreYes(ik.clone(), false)
        );
        assert_eq!(parse_callback("bk:restore_yes:i:T:zzz"), Action::Unknown);
        assert_eq!(
            parse_callback("bk:del:i:T"),
            Action::BackupDelete(ik.clone())
        );
        assert_eq!(
            parse_callback("bk:del_yes:2026-09-03_03-00-00.123"),
            Action::BackupDeleteYes(k.clone())
        );
        assert_eq!(
            parse_callback("bk:comment:T"),
            Action::BackupComment("T".into())
        );
        assert_eq!(parse_callback("bk:comment:i:T"), Action::Unknown);
        assert_eq!(
            parse_callback("bk:pin:T:on"),
            Action::BackupPin("T".into(), true)
        );
        assert_eq!(
            parse_callback("bk:pin:T:off"),
            Action::BackupPin("T".into(), false)
        );
        assert_eq!(
            parse_callback("bk:verify:T"),
            Action::BackupVerify("T".into())
        );
        assert_eq!(parse_callback("bk:upload"), Action::BackupUpload);
        assert_eq!(parse_callback("bk:new_skip"), Action::BackupNewSkip);
        assert_eq!(
            parse_callback("bk:comment_clear"),
            Action::BackupCommentClear
        );
        assert_eq!(parse_callback("bk:sched"), Action::BackupSchedule);
        assert_eq!(
            parse_callback("bk:sched:period"),
            Action::BackupSchedSet(SchedField::Period)
        );
        assert_eq!(
            parse_callback("bk:sched:time"),
            Action::BackupSchedSet(SchedField::Time)
        );
        assert_eq!(
            parse_callback("bk:sched:keep"),
            Action::BackupSchedSet(SchedField::Keep)
        );
        assert_eq!(
            parse_callback("bk:sched:notify"),
            Action::BackupSchedSet(SchedField::NotifyOk)
        );
        assert_eq!(
            parse_callback("bk:sched:db"),
            Action::BackupSchedSet(SchedField::IncludeDb)
        );
        assert_eq!(parse_callback("bk:sched:nope"), Action::Unknown);
        assert_eq!(parse_callback("bk:card:a/b"), Action::Unknown);
        assert_eq!(parse_callback("check"), Action::Check);
        assert_eq!(parse_callback("garbage"), Action::Unknown);
    }

    #[test]
    fn parse_history_callback() {
        assert_eq!(
            parse_callback("history:alice"),
            Action::ClientHistory("alice".to_string())
        );
    }

    #[test]
    fn parse_callback_help() {
        assert_eq!(parse_callback("help"), Action::Help);
    }

    #[test]
    fn help_available_follows_slots() {
        use crate::texts::Slot;
        let store = Store::open_in_memory();
        assert!(!help_available(&store, Lang::Ru));
        assert!(store.set_text(Slot::Support, Lang::Ru, "@h"));
        assert!(help_available(&store, Lang::Ru));
        let store = Store::open_in_memory();
        assert!(store.set_text(Slot::Help, Lang::En, "Rules"));
        assert!(help_available(&store, Lang::Ru), "пустой язык берёт другой");
    }

    #[test]
    fn ga_home_text_appends_motd_by_audience() {
        use crate::texts::{Audience, MotdMeta, Slot};
        let store = Store::open_in_memory();
        store.add_user(7, "Ann", None, 1, 10);
        assert!(store.set_text(Slot::Motd, Lang::Ru, "Работы"));
        let plain = i18n::ga_menu_title(Lang::Ru, "fam", None);
        let t = ga_home_text(&store, Lang::Ru, 7, Some("fam"), 100);
        assert_eq!(t, format!("{plain}\n\n📢 Работы"));
        store.set_motd_meta(&MotdMeta {
            audience: Audience::Users,
            expires_at: None,
        });
        // админ с строкой в users видит объявление для пользователей
        assert!(ga_home_text(&store, Lang::Ru, 7, Some("fam"), 100).contains("📢"));
        // админ без строки в users — нет
        assert_eq!(ga_home_text(&store, Lang::Ru, 8, Some("fam"), 100), plain);
        // без группы — заголовок без группы
        assert_eq!(
            ga_home_text(&store, Lang::Ru, 8, None, 100),
            i18n::menu_title(Lang::Ru, None)
        );
    }

    #[test]
    fn parse_callback_listfilter_variants() {
        use crate::vpn::model::ClientFilter;
        assert_eq!(
            parse_callback("listfilter:all"),
            Action::SetListFilter(ClientFilter::All)
        );
        assert_eq!(
            parse_callback("listfilter:online"),
            Action::SetListFilter(ClientFilter::Online)
        );
        assert_eq!(
            parse_callback("listfilter:offline"),
            Action::SetListFilter(ClientFilter::Offline)
        );
        assert_eq!(
            parse_callback("listfilter:never"),
            Action::SetListFilter(ClientFilter::Never)
        );
        // Неизвестное значение фильтра → Unknown (craftable callback guard).
        assert_eq!(parse_callback("listfilter:garbage"), Action::Unknown);
    }

    #[test]
    fn parse_callback_listfilter_does_not_collide_with_list() {
        // "list" — точный match (Action::List), "listfilter:..." — префикс.
        // Они не должны пересекаться.
        assert_eq!(parse_callback("list"), Action::List);
        assert!(matches!(
            parse_callback("listfilter:all"),
            Action::SetListFilter(_)
        ));
    }

    #[test]
    fn parse_callback_diagnose() {
        assert_eq!(parse_callback("diagnose"), Action::Diagnose);
        assert_eq!(parse_callback("diag:none"), Action::DiagnoseRun(None));
        assert_eq!(
            parse_callback("diag:tele2_msk"),
            Action::DiagnoseRun(Some("tele2_msk".into()))
        );
        assert_eq!(parse_callback("diag:Bad id;"), Action::Unknown);
        assert_eq!(parse_callback("diag:"), Action::Unknown);
    }

    #[test]
    fn parse_callback_regen_client() {
        assert_eq!(parse_callback("regen:alice"), Action::Regen("alice".into()));
    }

    #[test]
    fn parse_callback_rename() {
        assert_eq!(
            parse_callback("ren:alice"),
            Action::RenameAsk("alice".into())
        );
        // regen: не перехватывается ren: и наоборот.
        assert_eq!(parse_callback("regen:alice"), Action::Regen("alice".into()));
    }

    /// Текстовый шаг переименования повторяет проверку прав: роль могла
    /// смениться, а клиента — перенести в чужую группу за время диалога.
    #[test]
    fn rename_flow_text_step_rejects_foreign_client() {
        let store = Store::open_in_memory();
        let mine = store.create_group("a", 0).unwrap();
        let foreign = store.create_group("b", 0).unwrap();
        store.add_group_admin(mine, 42, 1, 0);
        store.assign_client_group("mine", Some(mine), 10);
        store.assign_client_group("theirs", Some(foreign), 10);
        let ga = Role::GroupAdmin(vec![mine]);
        assert!(may_rename(&ga, &store, "mine"));
        assert!(!may_rename(&ga, &store, "theirs"));
        assert!(!may_rename(&ga, &store, "free"));
        assert!(may_rename(&Role::Owner, &store, "theirs"));
        assert!(!may_rename(&Role::Denied, &store, "mine"));
        // Перенос в чужую группу посреди диалога — доступ пропадает.
        store.assign_client_group("mine", Some(foreign), 20);
        assert!(!may_rename(&ga, &store, "mine"));
    }

    #[test]
    fn parse_callback_client_expiry() {
        assert_eq!(
            parse_callback("xp:alice"),
            Action::ExpiryEdit("alice".into())
        );
        assert_eq!(
            parse_callback("xpe:30:alice"),
            Action::ExpiryExtendDays("alice".into(), 30)
        );
        assert_eq!(
            parse_callback("xps:180:alice"),
            Action::ExpirySetDays("alice".into(), 180)
        );
        assert_eq!(
            parse_callback("xpc:alice"),
            Action::ExpiryCustomAsk("alice".into())
        );
        assert_eq!(
            parse_callback("xpn:alice"),
            Action::ExpiryClear("alice".into())
        );
        // Дни вне пресетов {7, 30, 90, 180} и мусор — Unknown.
        for bad in [
            "xpe:31:alice",
            "xps:0:alice",
            "xps:x:alice",
            "xpe:30",
            "xps:1:a",
        ] {
            assert_eq!(parse_callback(bad), Action::Unknown, "{bad}");
        }
    }

    #[test]
    fn parse_callback_regen_all_variants() {
        assert_eq!(parse_callback("regen_all"), Action::RegenAll);
        assert_eq!(parse_callback("regen_all_go"), Action::RegenAllRun(false));
        assert_eq!(
            parse_callback("regen_all_routes"),
            Action::RegenAllRun(true)
        );
        // "regen_all…" не должен съедаться префиксом "regen:" (там двоеточие).
        assert_eq!(parse_callback("regen:alice"), Action::Regen("alice".into()));
    }

    #[test]
    fn parses_bulk_and_artifact_actions() {
        assert_eq!(parse_callback("bulk:1"), Action::AddBulkRun(1));
        assert_eq!(parse_callback("bulk:10"), Action::AddBulkRun(10));
        assert_eq!(parse_callback("qr:alice"), Action::SendQr("alice".into()));
        assert_eq!(
            parse_callback("uri:alice"),
            Action::SendLink("alice".into())
        );
        assert_eq!(parse_callback("all:alice"), Action::SendAll("alice".into()));
        assert_eq!(parse_callback("set:conf:on"), Action::SetConf(true));
        assert_eq!(parse_callback("set:conf:off"), Action::SetConf(false));
        assert_eq!(parse_callback("set:qr:on"), Action::SetQr(true));
        assert_eq!(parse_callback("set:link:on"), Action::SetLink(true));
    }

    #[test]
    fn parse_callback_addbulk_keyword() {
        assert_eq!(parse_callback("addbulk"), Action::AddBulk);
    }

    #[test]
    fn parse_callback_bulk_expiry_and_psk() {
        assert_eq!(
            parse_callback("bulkexp:none"),
            Action::BulkExpiry("none".into())
        );
        assert_eq!(
            parse_callback("bulkexp:30d"),
            Action::BulkExpiry("30d".into())
        );
        assert_eq!(parse_callback("bulkadd:psk:on"), Action::AddBulkPsk(true));
        assert_eq!(parse_callback("bulkadd:psk:off"), Action::AddBulkPsk(false));
    }

    #[test]
    fn parse_callback_no_collision_uri_vs_other_prefixes() {
        // "uri:" не должен коллизировать с существующими префиксами
        assert_eq!(
            parse_callback("uri:alice"),
            Action::SendLink("alice".into())
        );
        // "all:" — тоже уникален
        assert_eq!(parse_callback("all:alice"), Action::SendAll("alice".into()));
    }

    #[test]
    fn parse_callback_modify_and_restart_and_repair() {
        assert_eq!(parse_callback("mod:alice"), Action::Modify("alice".into()));
        // modparam: должен парситься ДО mod: (длинный префикс), но mod:alice не
        // начинается с modparam:, так что отдельная проверка не нужна — проверяем сам modparam:.
        assert!(matches!(
            parse_callback("modparam:alice:keepalive"),
            Action::ModifyParam(_, _)
        ));
        assert_eq!(parse_callback("restart"), Action::Restart);
        assert_eq!(parse_callback("restart_go"), Action::RestartRun);
        assert_eq!(parse_callback("repair"), Action::RepairModule);
    }

    #[test]
    fn parse_callback_modparam_before_mod_prefix() {
        // modparam:... не должен триггерить mod: — но они разные по разделителю.
        // Проверка: modparam:x:y не парсится как Action::Modify.
        let r = parse_callback("modparam:x:keepalive");
        assert!(!matches!(r, Action::Modify(_)));
    }

    #[test]
    fn parse_callback_group_actions() {
        assert_eq!(parse_callback("groups"), Action::Groups);
        assert_eq!(parse_callback("g:new"), Action::GroupCreate);
        assert_eq!(parse_callback("g:card:5"), Action::GroupCard(5));
        assert_eq!(parse_callback("g:ren:5"), Action::GroupRenameAsk(5));
        assert_eq!(parse_callback("g:quota:5"), Action::GroupQuotaAsk(5));
        assert_eq!(parse_callback("g:adm:5"), Action::GroupAdmins(5));
        assert_eq!(
            parse_callback("g:admdel:5:42"),
            Action::GroupAdminRemove(5, 42)
        );
        assert_eq!(parse_callback("g:inv:5"), Action::GroupInvite(5));
        assert_eq!(parse_callback("g:invrev:5"), Action::GroupInviteRevoke(5));
        assert_eq!(parse_callback("g:admid:5"), Action::GroupAdminById(5));
        assert_eq!(parse_callback("g:del:5"), Action::GroupDeleteAsk(5));
        assert_eq!(
            parse_callback("g:deldetach:5"),
            Action::GroupDeleteDetach(5)
        );
        assert_eq!(parse_callback("g:delall:5"), Action::GroupDeleteAllAsk(5));
        assert_eq!(
            parse_callback("g:delallyes:5"),
            Action::GroupDeleteAllYes(5)
        );
        assert_eq!(parse_callback("g:regen:5"), Action::GroupRegenAsk(5));
        assert_eq!(parse_callback("g:regengo:5"), Action::GroupRegenRun(5));
        assert_eq!(parse_callback("g:sel:5"), Action::GroupSelect(5));
        assert_eq!(parse_callback("g:selmenu"), Action::GroupSelectMenu);
        assert_eq!(
            parse_callback("gmove:alice"),
            Action::MoveClientAsk("alice".into())
        );
        assert_eq!(
            parse_callback("gmoveto:none:alice"),
            Action::MoveClientTo(None, "alice".into())
        );
        assert_eq!(
            parse_callback("gmoveto:7:alice"),
            Action::MoveClientTo(Some(7), "alice".into())
        );
        // мусор → Unknown
        assert_eq!(parse_callback("g:card:x"), Action::Unknown);
        assert_eq!(parse_callback("gmoveto:xx:alice"), Action::Unknown);
    }

    #[test]
    fn parse_callback_group_scope() {
        use crate::store::ListScope;
        assert_eq!(parse_callback("gscope"), Action::GroupScopeAsk);
        assert_eq!(
            parse_callback("gscope:all"),
            Action::GroupScopeSet(ListScope::All)
        );
        assert_eq!(
            parse_callback("gscope:none"),
            Action::GroupScopeSet(ListScope::NoGroup)
        );
        assert_eq!(
            parse_callback("gscope:7"),
            Action::GroupScopeSet(ListScope::Group(7))
        );
        assert_eq!(parse_callback("gscope:x"), Action::Unknown);
    }

    #[test]
    fn empty_list_screen_no_clients_keeps_home_menu() {
        // Клиентов нет вообще — фильтровать нечего, остаётся домашнее меню.
        let home = menu::main_menu(Lang::Ru, &crate::vpn::InstallerCaps::default());
        let (text, kb) = empty_list_screen(
            Lang::Ru,
            0,
            crate::vpn::model::ClientFilter::All,
            true,
            None,
            home.clone(),
        );
        assert_eq!(text, i18n::clients_empty(Lang::Ru));
        assert_eq!(kb, home);
    }

    #[test]
    fn empty_list_screen_filtered_keeps_filter_controls() {
        // Тупик #20: клиенты есть, но липкий фильтр/скоуп дал пустую
        // выборку — экран обязан оставить кнопки смены фильтра и скоупа.
        let (text, kb) = empty_list_screen(
            Lang::Ru,
            3,
            crate::vpn::model::ClientFilter::All,
            true,
            Some("family"),
            menu::main_menu(Lang::Ru, &crate::vpn::InstallerCaps::default()),
        );
        assert_eq!(text, i18n::clients_empty_filtered(Lang::Ru));
        let dbg = format!("{kb:?}");
        assert!(dbg.contains("\"gscope\""));
        assert!(dbg.contains("listfilter:all"));
    }

    #[test]
    fn truncate_for_message_respects_char_boundary() {
        // Трёхбайтовый символ: 3500 не кратно 3 → индекс попадает внутрь
        // символа, обрезка должна откатиться к границе, а не паниковать.
        let long = "€".repeat(1500); // 4500 байт
        let cut = truncate_for_message(long);
        assert!(cut.ends_with('…'));
        assert!(cut.len() <= 3504); // ≤3500 (до границы символа) + "\n…" (4 байта)
        let short = "ok".to_string();
        assert_eq!(truncate_for_message(short), "ok");
    }

    /// Замораживает контракт между слоем клавиатур (`menu`) и парсером
    /// callback-данных (`parse_callback`): каждая строка, которую эмитят
    /// клавиатуры, должна разбираться в осмысленный `Action`, а не в
    /// `Action::Unknown`. Это защищает от расхождения префиксов при
    /// будущих изменениях.
    #[test]
    fn all_menu_callback_data_parse_to_known_actions() {
        use crate::vpn::model::Client;
        use teloxide::types::{InlineKeyboardButtonKind, InlineKeyboardMarkup};

        fn all_callback_data(kb: &InlineKeyboardMarkup) -> Vec<String> {
            kb.inline_keyboard
                .iter()
                .flatten()
                .filter_map(|b| match &b.kind {
                    InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                    _ => None,
                })
                .collect()
        }

        let sample_client = Client {
            name: "alice".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        };

        let sample_backup = crate::vpn::BackupFile {
            name: "awg_backup_x.tar.gz".into(),
            path: "x.tar.gz".into(),
            size: 1,
            mtime: 1,
        };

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

        fn sample_group() -> crate::store::GroupRow {
            crate::store::GroupRow {
                id: 1,
                name: "family".into(),
                max_clients: None,
                created_at: 0,
            }
        }

        let keyboards = vec![
            menu::main_menu(Lang::Ru, &crate::vpn::InstallerCaps::default()),
            menu::expiry_menu(Lang::Ru),
            menu::client_card(
                Lang::Ru,
                "alice",
                true,
                menu::CardOwnership::Free,
                &crate::vpn::InstallerCaps {
                    rename: true,
                    expiry: true,
                    ..Default::default()
                },
            ),
            menu::expiry_edit_menu(Lang::Ru, "alice", &crate::vpn::model::Expiry::At(1)),
            menu::expiry_edit_menu(Lang::Ru, "alice", &crate::vpn::model::Expiry::Never),
            menu::confirm_delete(Lang::Ru, "bob"),
            menu::confirm_recreate(Lang::Ru, "alice"),
            menu::clients_list(
                Lang::Ru,
                &[sample_client],
                &[],
                0,
                0,
                8,
                crate::vpn::model::ClientFilter::All,
                true,
                Some("family"),
                &Default::default(),
            ),
            menu::language_select(),
            menu::settings_menu(
                Lang::Ru,
                false,
                false,
                false,
                false,
                false,
                2,
                LangMode::Both,
            ),
            menu::settings_menu(Lang::Ru, true, true, true, true, true, 2, LangMode::Both),
            menu::bulk_count_menu(Lang::Ru),
            menu::bulk_expiry_menu(Lang::Ru),
            menu::psk_step(Lang::Ru, false),
            menu::psk_step(Lang::Ru, true),
            menu::backup_menu(Lang::Ru),
            menu::backups_list(Lang::Ru, &[sample_row], &[sample_backup]),
            menu::backup_card(Lang::Ru, "T", true),
            menu::backup_card(Lang::Ru, "T", false),
            menu::installer_card(Lang::Ru, "T"),
            menu::confirm_restore(Lang::Ru, &crate::backup::Key::Bundle("T".into()), true),
            menu::confirm_restore(Lang::Ru, &crate::backup::Key::Installer("T".into()), false),
            menu::confirm_backup_delete(Lang::Ru, &crate::backup::Key::Bundle("T".into())),
            menu::backup_comment_menu(Lang::Ru, false),
            menu::backup_comment_menu(Lang::Ru, true),
            menu::backup_upload_menu(Lang::Ru),
            menu::backup_sched_menu(Lang::Ru, &crate::store::BackupSchedule::default()),
            menu::backup_notice_menu(Lang::Ru),
            menu::modify_param_menu(Lang::Ru, "alice"),
            menu::confirm_restart_menu(Lang::Ru),
            menu::groups_menu(Lang::Ru, &[(sample_group(), 2)]),
            menu::group_card_menu(Lang::Ru, 1, true),
            menu::group_card_menu(Lang::Ru, 1, false),
            menu::group_admins_menu(Lang::Ru, 1, &[42]),
            menu::group_delete_choice_menu(Lang::Ru, 1),
            menu::confirm_group_delete_clients_menu(Lang::Ru, 1),
            menu::confirm_group_regen_menu(Lang::Ru, 1),
            menu::group_select_menu(Lang::Ru, &[sample_group()]),
            menu::ga_main_menu(Lang::Ru, true, true, true),
            menu::help_menu(Lang::Ru),
            menu::user_home_menu(Lang::Ru),
            menu::my_configs_menu(
                Lang::Ru,
                &["k7q-phone".to_string()],
                true,
                true,
                LangMode::Both,
                true,
            ),
            menu::my_config_card_menu(Lang::Ru, "k7q-phone"),
            menu::my_confirm_menu(Lang::Ru, "my:rg:k7q-phone", "my:c:k7q-phone"),
            menu::my_confirm_menu(Lang::Ru, "my:dg:k7q-phone", "my:c:k7q-phone"),
            menu::my_back_menu(Lang::Ru),
            menu::my_expired_menu(Lang::Ru, true),
            menu::move_client_menu(Lang::Ru, "alice", &[sample_group()]),
            menu::group_scope_menu(Lang::Ru, &[sample_group()], ListScope::Group(1)),
            menu::clients_empty_menu(
                Lang::Ru,
                crate::vpn::model::ClientFilter::All,
                true,
                Some("family"),
            ),
            menu::slug_recommend_menu(Lang::Ru),
            menu::cancel_menu(Lang::Ru),
            menu::allowed_ips_menu(
                Lang::Ru,
                crate::vpn::validate::RouteSelection::with_nets(
                    crate::vpn::validate::RouteMode::Include,
                    &[crate::vpn::validate::NetPreset::Net10],
                ),
                Some("10.9.9.0/24"),
                true,
            ),
            menu::allowed_ips_menu(
                Lang::Ru,
                crate::vpn::validate::RouteSelection::default(),
                None,
                false,
            ),
        ];

        for kb in &keyboards {
            for data in all_callback_data(kb) {
                assert_ne!(
                    parse_callback(&data),
                    Action::Unknown,
                    "callback data {data:?} did not parse to a known Action"
                );
            }
        }
    }

    /// По одному образцу каждого варианта Action — база для проверки полноты
    /// таблицы `authorize_table` ниже. Vec (в отличие от match в `authorize`)
    /// сам по себе не заставит компилятор напомнить про новый вариант,
    /// поэтому здесь есть отдельная компайл-страховка (см. ниже).
    fn coverage_samples() -> Vec<Action> {
        use Action::*;
        let k = crate::backup::Key::Bundle("T".into());
        let ik = crate::backup::Key::Installer("T".into());
        let samples = vec![
            Menu,
            List,
            Add,
            Stats,
            Page(0),
            ShowClient("s".into()),
            ClientHistory("s".into()),
            SendConf("s".into()),
            AskDelete("s".into()),
            ConfirmDelete("s".into()),
            Recreate("s".into()),
            Regen("s".into()),
            RenameAsk("s".into()),
            ExpiryEdit("s".into()),
            ExpirySetDays("s".into(), 30),
            ExpiryExtendDays("s".into(), 30),
            ExpiryCustomAsk("s".into()),
            ExpiryClear("s".into()),
            RegenAll,
            RegenAllRun(false),
            Expiry("none".into()),
            Lang("ru".into()),
            Settings,
            SetLang("ru".into()),
            SetPsk(false),
            SetSlug(false),
            LangModeCycle,
            AddPsk(false),
            Backup,
            BackupNew,
            BackupList,
            BackupCard(k.clone()),
            BackupDownload(k.clone()),
            BackupDownloadAwg(k.clone()),
            BackupRestore(ik.clone()),
            BackupRestoreYes(k.clone(), true),
            BackupDelete(k.clone()),
            BackupDeleteYes(k.clone()),
            BackupComment("T".into()),
            BackupCommentClear,
            BackupNewSkip,
            BackupPin("T".into(), true),
            BackupVerify("T".into()),
            BackupUpload,
            BackupSchedule,
            BackupSchedSet(SchedField::Period),
            Check,
            Diagnose,
            DiagnoseRun(None),
            Modify("s".into()),
            ModifyParam("s".into(), crate::vpn::validate::ModifyParam::Dns),
            Restart,
            RestartRun,
            RepairModule,
            AddBulk,
            AddBulkRun(1),
            BulkExpiry("none".into()),
            AddBulkPsk(false),
            SendQr("s".into()),
            SendLink("s".into()),
            SendAll("s".into()),
            SetConf(false),
            SetQr(false),
            SetLink(false),
            RouteToggle(crate::vpn::validate::RouteKey::Net(
                crate::vpn::validate::NetPreset::Net10,
            )),
            RouteMode,
            RouteCustom,
            RouteSkip,
            RouteApply,
            SetListFilter(crate::vpn::model::ClientFilter::All),
            Groups,
            GroupCreate,
            GroupCard(0),
            GroupRenameAsk(0),
            GroupQuotaAsk(0),
            GroupAdmins(0),
            GroupAdminRemove(0, 0),
            GroupInvite(0),
            GroupInviteRevoke(0),
            GroupAdminById(0),
            GroupDeleteAsk(0),
            GroupDeleteDetach(0),
            GroupDeleteAllAsk(0),
            GroupDeleteAllYes(0),
            GroupRegenAsk(0),
            GroupRegenRun(0),
            GroupSelect(0),
            GroupSelectMenu,
            MoveClientAsk("s".into()),
            MoveClientTo(None, "s".into()),
            GroupScopeAsk,
            GroupScopeSet(crate::store::ListScope::All),
            Network,
            NetBlockRuAsk(crate::vpn::BlockRuOp::On),
            NetBlockRuRun(crate::vpn::BlockRuOp::On),
            NetPortAsk,
            NetPortRun(443),
            Help,
            MyConfigs,
            MyIssue,
            MyCard("s".into()),
            MyRegenAsk("s".into()),
            MyRegenRun("s".into()),
            MyDeleteAsk("s".into()),
            MyDeleteRun("s".into()),
            Users,
            UsersPage(0),
            UserCard(0),
            UserConfigs(0),
            UserLimitAsk(0),
            UserLimitDefault(0),
            UserExpiryMenu(0),
            UserExpiryAdd(0, 30),
            UserExpiryCustomAsk(0),
            UserExpiryClear(0),
            UserDeleteAsk(0),
            UserDeleteKeep(0),
            UserDeleteAllAsk(0),
            UserDeleteAllYes(0),
            UserAddPick,
            UserInvite,
            UserInviteRevoke,
            UsersExpiryResume,
            SetUserLimitAsk,
            AssignAsk("s".into()),
            AssignTo(0, "s".into()),
            Unassign("s".into()),
            NetExitAsk,
            NetExitOffAsk,
            NetExitRun(None),
            Texts,
            TextSlot(Slot::Help),
            TextEdit(Slot::Help, crate::i18n::Lang::Ru),
            TextSave,
            TextRedo,
            TextCancel,
            TextPreview(Slot::Help, crate::i18n::Lang::En),
            TextAskReset(Slot::Help),
            TextReset(Slot::Help),
            MotdAudience,
            MotdAskExpiry,
            MotdClearExpiry,
            MotdAskBroadcast,
            MotdBroadcast,
            TextsExport,
            TextsAskImport,
            TextsImportApply,
            Unknown,
        ];

        // Компайл-страховка: исчерпывающий match без wildcard по каждому
        // образцу. Добавили вариант в Action — этот match перестал
        // собираться, пока сюда не добавлен образец нового варианта (а
        // значит, и напоминание дописать для него строку в authorize_table).
        for sample in &samples {
            match sample {
                Menu => {}
                List => {}
                Add => {}
                Stats => {}
                Page(_) => {}
                ShowClient(_) => {}
                ClientHistory(_) => {}
                SendConf(_) => {}
                AskDelete(_) => {}
                ConfirmDelete(_) => {}
                Recreate(_) => {}
                Regen(_) => {}
                RenameAsk(_) => {}
                ExpiryEdit(_) => {}
                ExpirySetDays(_, _) => {}
                ExpiryExtendDays(_, _) => {}
                ExpiryCustomAsk(_) => {}
                ExpiryClear(_) => {}
                RegenAll => {}
                RegenAllRun(_) => {}
                Expiry(_) => {}
                Lang(_) => {}
                Settings => {}
                SetLang(_) => {}
                SetPsk(_) => {}
                SetSlug(_) => {}
                LangModeCycle => {}
                AddPsk(_) => {}
                Backup => {}
                BackupNew => {}
                BackupList => {}
                BackupCard(_) => {}
                BackupDownload(_) => {}
                BackupDownloadAwg(_) => {}
                BackupRestore(_) => {}
                BackupRestoreYes(_, _) => {}
                BackupDelete(_) => {}
                BackupDeleteYes(_) => {}
                BackupComment(_) => {}
                BackupCommentClear => {}
                BackupNewSkip => {}
                BackupPin(_, _) => {}
                BackupVerify(_) => {}
                BackupUpload => {}
                BackupSchedule => {}
                BackupSchedSet(_) => {}
                Check => {}
                Diagnose => {}
                DiagnoseRun(_) => {}
                Modify(_) => {}
                ModifyParam(_, _) => {}
                Restart => {}
                RestartRun => {}
                RepairModule => {}
                AddBulk => {}
                AddBulkRun(_) => {}
                BulkExpiry(_) => {}
                AddBulkPsk(_) => {}
                SendQr(_) => {}
                SendLink(_) => {}
                SendAll(_) => {}
                SetConf(_) => {}
                SetQr(_) => {}
                SetLink(_) => {}
                RouteToggle(_) => {}
                RouteMode => {}
                RouteCustom => {}
                RouteSkip => {}
                RouteApply => {}
                SetListFilter(_) => {}
                Groups => {}
                GroupCreate => {}
                GroupCard(_) => {}
                GroupRenameAsk(_) => {}
                GroupQuotaAsk(_) => {}
                GroupAdmins(_) => {}
                GroupAdminRemove(_, _) => {}
                GroupInvite(_) => {}
                GroupInviteRevoke(_) => {}
                GroupAdminById(_) => {}
                GroupDeleteAsk(_) => {}
                GroupDeleteDetach(_) => {}
                GroupDeleteAllAsk(_) => {}
                GroupDeleteAllYes(_) => {}
                GroupRegenAsk(_) => {}
                GroupRegenRun(_) => {}
                GroupSelect(_) => {}
                GroupSelectMenu => {}
                MoveClientAsk(_) => {}
                MoveClientTo(_, _) => {}
                GroupScopeAsk => {}
                GroupScopeSet(_) => {}
                Network => {}
                NetBlockRuAsk(_) => {}
                NetBlockRuRun(_) => {}
                NetPortAsk => {}
                NetPortRun(_) => {}
                NetExitAsk => {}
                NetExitOffAsk => {}
                NetExitRun(_) => {}
                Help => {}
                MyConfigs | MyIssue | UsersExpiryResume | Users | UserAddPick | UserInvite
                | UserInviteRevoke | SetUserLimitAsk => {}
                MyCard(_) | MyRegenAsk(_) | MyRegenRun(_) | MyDeleteAsk(_) | MyDeleteRun(_)
                | AssignAsk(_) | Unassign(_) => {}
                UsersPage(_)
                | UserCard(_)
                | UserConfigs(_)
                | UserLimitAsk(_)
                | UserLimitDefault(_)
                | UserExpiryMenu(_)
                | UserExpiryCustomAsk(_)
                | UserExpiryClear(_)
                | UserDeleteAsk(_)
                | UserDeleteKeep(_)
                | UserDeleteAllAsk(_)
                | UserDeleteAllYes(_) => {}
                UserExpiryAdd(_, _) | AssignTo(_, _) => {}
                Texts | TextSave | TextRedo | TextCancel | MotdAudience | MotdAskExpiry
                | MotdClearExpiry | MotdAskBroadcast | MotdBroadcast => {}
                TextsExport | TextsAskImport | TextsImportApply => {}
                TextSlot(_) | TextAskReset(_) | TextReset(_) => {}
                TextEdit(_, _) | TextPreview(_, _) => {}
                Unknown => {}
            }
        }

        samples
    }

    /// Табличный тест гейта авторизации: каждая строка — один Action и
    /// ожидаемый доступ для owner/GA (снято с текущего поведения диспатча).
    /// Denied проверяется отдельно на каждой строке — защита в глубину.
    #[test]
    fn authorize_table() {
        use crate::store::ListScope;
        let store = Store::open_in_memory();
        let ga_group = store.create_group("a", 0).unwrap();
        let foreign = store.create_group("b", 0).unwrap();
        store.add_group_admin(ga_group, 42, 1, 0);
        store.assign_client_group("mine", Some(ga_group), 10);
        store.assign_client_group("theirs", Some(foreign), 10);
        // "free" — клиент без группы (строки в БД нет — client_group → None).
        let owner = Role::Owner;
        let ga = Role::GroupAdmin(vec![ga_group]);
        let denied = Role::Denied;
        // 999 — настоящий пользователь, и «mine» — его живой конфиг: общая
        // таблица проверяет реального пользователя, а не uid без строки в
        // users, и на «своём» клиенте ему всё равно открыты только My*.
        // Хозяин назначается до группы: set_client_owner сбрасывает группу,
        // а таблице нужен клиент, который одновременно и в группе GA, и чей-то.
        store.add_user(999, "Ann", None, 1, 10);
        store.set_client_owner("mine", Some(999), 10);
        store.assign_client_group("mine", Some(ga_group), 10);
        let k = crate::backup::Key::Bundle("T".into());
        let ik = crate::backup::Key::Installer("T".into());

        // (action, разрешено owner, разрешено ga)
        let table: Vec<(Action, bool, bool)> = vec![
            // Общие.
            (Action::Menu, true, true),
            (Action::List, true, true),
            (Action::Add, true, true),
            (Action::Stats, true, true),
            (Action::Page(0), true, true),
            (Action::Expiry("1d".into()), true, true),
            (Action::AddPsk(true), true, true),
            (
                Action::RouteToggle(crate::vpn::validate::RouteKey::Net(
                    crate::vpn::validate::NetPreset::Net10,
                )),
                true,
                true,
            ),
            (Action::RouteMode, true, true),
            (Action::RouteCustom, true, true),
            (Action::RouteSkip, true, true),
            (Action::RouteApply, true, true),
            (Action::Lang("ru".into()), true, true),
            (
                Action::SetListFilter(crate::vpn::model::ClientFilter::All),
                true,
                true,
            ),
            (Action::Unknown, true, true),
            // Выбор группы: только GA, и только своя.
            (Action::GroupSelectMenu, false, true),
            (Action::GroupSelect(ga_group), false, true),
            (Action::GroupSelect(foreign), false, false),
            // Клиентские: владелец — все, GA — только свой скоуп.
            (Action::ShowClient("mine".into()), true, true),
            (Action::ShowClient("theirs".into()), true, false),
            (Action::ShowClient("free".into()), true, false),
            (Action::ClientHistory("mine".into()), true, true),
            (Action::ClientHistory("theirs".into()), true, false),
            (Action::SendConf("mine".into()), true, true),
            (Action::SendConf("theirs".into()), true, false),
            (Action::SendQr("mine".into()), true, true),
            (Action::SendQr("theirs".into()), true, false),
            (Action::SendLink("mine".into()), true, true),
            (Action::SendLink("theirs".into()), true, false),
            (Action::SendAll("mine".into()), true, true),
            (Action::SendAll("theirs".into()), true, false),
            (Action::AskDelete("mine".into()), true, true),
            (Action::AskDelete("theirs".into()), true, false),
            (Action::ConfirmDelete("mine".into()), true, true),
            (Action::ConfirmDelete("theirs".into()), true, false),
            (Action::Recreate("mine".into()), true, true),
            (Action::Recreate("theirs".into()), true, false),
            (Action::Regen("mine".into()), true, true),
            (Action::Regen("theirs".into()), true, false),
            (Action::RenameAsk("mine".into()), true, true),
            (Action::RenameAsk("theirs".into()), true, false),
            (Action::RenameAsk("free".into()), true, false),
            (Action::ExpiryEdit("mine".into()), true, true),
            (Action::ExpiryEdit("theirs".into()), true, false),
            (Action::ExpirySetDays("mine".into(), 30), true, true),
            (Action::ExpirySetDays("theirs".into(), 30), true, false),
            (Action::ExpiryExtendDays("mine".into(), 7), true, true),
            (Action::ExpiryExtendDays("theirs".into(), 7), true, false),
            (Action::ExpiryCustomAsk("mine".into()), true, true),
            (Action::ExpiryCustomAsk("theirs".into()), true, false),
            (Action::ExpiryClear("mine".into()), true, true),
            (Action::ExpiryClear("theirs".into()), true, false),
            (Action::ExpiryClear("free".into()), true, false),
            // Owner-only.
            (Action::RegenAll, true, false),
            (Action::RegenAllRun(false), true, false),
            (Action::AddBulk, true, false),
            (Action::AddBulkRun(3), true, false),
            (Action::BulkExpiry("1d".into()), true, false),
            (Action::AddBulkPsk(true), true, false),
            (Action::Settings, true, false),
            (Action::SetLang("en".into()), true, false),
            (Action::SetPsk(true), true, false),
            (Action::SetSlug(true), true, false),
            (Action::LangModeCycle, true, false),
            (Action::SetConf(true), true, false),
            (Action::SetQr(true), true, false),
            (Action::SetLink(true), true, false),
            (Action::Modify("mine".into()), true, false),
            (
                Action::ModifyParam("mine".into(), crate::vpn::validate::ModifyParam::Dns),
                true,
                false,
            ),
            (Action::Restart, true, false),
            (Action::RestartRun, true, false),
            (Action::RepairModule, true, false),
            (Action::Backup, true, false),
            (Action::BackupNew, true, false),
            (Action::BackupList, true, false),
            (Action::BackupCard(k.clone()), true, false),
            (Action::BackupDownload(k.clone()), true, false),
            (Action::BackupDownloadAwg(k.clone()), true, false),
            (Action::BackupRestore(ik.clone()), true, false),
            (Action::BackupRestoreYes(k.clone(), true), true, false),
            (Action::BackupDelete(k.clone()), true, false),
            (Action::BackupDeleteYes(k.clone()), true, false),
            (Action::BackupComment("T".into()), true, false),
            (Action::BackupCommentClear, true, false),
            (Action::BackupNewSkip, true, false),
            (Action::BackupPin("T".into(), true), true, false),
            (Action::BackupVerify("T".into()), true, false),
            (Action::BackupUpload, true, false),
            (Action::BackupSchedule, true, false),
            (Action::BackupSchedSet(SchedField::Period), true, false),
            (Action::Check, true, false),
            (Action::Diagnose, true, false),
            (Action::DiagnoseRun(None), true, false),
            (Action::DiagnoseRun(Some("x".into())), true, false),
            (Action::Groups, true, false),
            (Action::GroupCreate, true, false),
            (Action::GroupCard(ga_group), true, false),
            (Action::GroupRenameAsk(ga_group), true, false),
            (Action::GroupQuotaAsk(ga_group), true, false),
            (Action::GroupAdmins(ga_group), true, false),
            (Action::GroupAdminRemove(ga_group, 42), true, false),
            (Action::GroupInvite(ga_group), true, false),
            (Action::GroupInviteRevoke(ga_group), true, false),
            (Action::GroupAdminById(ga_group), true, false),
            (Action::GroupDeleteAsk(ga_group), true, false),
            (Action::GroupDeleteDetach(ga_group), true, false),
            (Action::GroupDeleteAllAsk(ga_group), true, false),
            (Action::GroupDeleteAllYes(ga_group), true, false),
            (Action::GroupRegenAsk(ga_group), true, false),
            (Action::GroupRegenRun(ga_group), true, false),
            (Action::MoveClientAsk("mine".into()), true, false),
            (
                Action::MoveClientTo(Some(ga_group), "mine".into()),
                true,
                false,
            ),
            (Action::GroupScopeAsk, true, false),
            (Action::GroupScopeSet(ListScope::All), true, false),
            // Раздел «Сеть» — только владелец.
            (Action::Network, true, false),
            (
                Action::NetBlockRuAsk(crate::vpn::BlockRuOp::On),
                true,
                false,
            ),
            (
                Action::NetBlockRuAsk(crate::vpn::BlockRuOp::Off),
                true,
                false,
            ),
            (
                Action::NetBlockRuRun(crate::vpn::BlockRuOp::Update),
                true,
                false,
            ),
            (Action::NetPortAsk, true, false),
            (Action::NetPortRun(443), true, false),
            (Action::NetExitAsk, true, false),
            // Пользователи: управление — только владелец; My* — владельцу и GA
            // без строки в users недоступны.
            // Помощь: пользователю и GA; владельцу не нужна.
            (Action::Help, false, true),
            (Action::MyConfigs, false, false),
            (Action::MyIssue, false, false),
            (Action::MyCard("mine".into()), false, false),
            (Action::MyRegenAsk("mine".into()), false, false),
            (Action::MyRegenRun("mine".into()), false, false),
            (Action::MyDeleteAsk("mine".into()), false, false),
            (Action::MyDeleteRun("mine".into()), false, false),
            (Action::Users, true, false),
            (Action::UsersPage(0), true, false),
            (Action::UserCard(7), true, false),
            (Action::UserConfigs(7), true, false),
            (Action::UserLimitAsk(7), true, false),
            (Action::UserLimitDefault(7), true, false),
            (Action::UserExpiryMenu(7), true, false),
            (Action::UserExpiryAdd(7, 30), true, false),
            (Action::UserExpiryCustomAsk(7), true, false),
            (Action::UserExpiryClear(7), true, false),
            (Action::UserDeleteAsk(7), true, false),
            (Action::UserDeleteKeep(7), true, false),
            (Action::UserDeleteAllAsk(7), true, false),
            (Action::UserDeleteAllYes(7), true, false),
            (Action::UserAddPick, true, false),
            (Action::UserInvite, true, false),
            (Action::UserInviteRevoke, true, false),
            (Action::UsersExpiryResume, true, false),
            (Action::SetUserLimitAsk, true, false),
            (Action::AssignAsk("mine".into()), true, false),
            (Action::AssignTo(7, "mine".into()), true, false),
            (Action::Unassign("mine".into()), true, false),
            (Action::Texts, true, false),
            (Action::TextSlot(Slot::Motd), true, false),
            (Action::TextEdit(Slot::Help, Lang::En), true, false),
            (Action::TextSave, true, false),
            (Action::TextRedo, true, false),
            (Action::TextCancel, true, false),
            (Action::TextPreview(Slot::Welcome, Lang::Ru), true, false),
            (Action::TextAskReset(Slot::Denied), true, false),
            (Action::TextReset(Slot::Denied), true, false),
            (Action::MotdAudience, true, false),
            (Action::MotdAskExpiry, true, false),
            (Action::MotdClearExpiry, true, false),
            (Action::MotdAskBroadcast, true, false),
            (Action::MotdBroadcast, true, false),
            (Action::TextsExport, true, false),
            (Action::TextsAskImport, true, false),
            (Action::TextsImportApply, true, false),
            (Action::NetExitOffAsk, true, false),
            (Action::NetExitRun(None), true, false),
            (
                Action::NetExitRun(Some(std::net::Ipv4Addr::new(198, 51, 100, 2))),
                true,
                false,
            ),
        ];

        // Ассерт полноты: на каждый вариант Action (образцы из
        // coverage_samples) в таблице выше должна найтись хотя бы одна
        // строка — иначе новый вариант получит проверку доступа в
        // authorize(), но проскочит мимо теста молча.
        let table_discriminants: std::collections::HashSet<_> = table
            .iter()
            .map(|(action, _, _)| std::mem::discriminant(action))
            .collect();
        for sample in coverage_samples() {
            assert!(
                table_discriminants.contains(&std::mem::discriminant(&sample)),
                "authorize_table не содержит строки для варианта {sample:?} — допишите строку в table"
            );
        }

        for (action, owner_ok, ga_ok) in &table {
            assert_eq!(
                authorize(action, &owner, &store, 1),
                *owner_ok,
                "owner: {action:?}"
            );
            assert_eq!(authorize(action, &ga, &store, 42), *ga_ok, "ga: {action:?}");
            // Denied не проходит НИЧЕГО — защита в глубину (обычно отсекается
            // раньше, на входе в handle_callback).
            assert!(
                !authorize(action, &denied, &store, 999),
                "denied: {action:?}"
            );
            // Пользователь: сверх Menu/Lang/Unknown — только My* (все строки
            // My* в таблице — над его «mine»), ничего владельческого и
            // группового даже над собственным конфигом.
            let user_ok = matches!(
                action,
                Action::Menu
                    | Action::Lang(_)
                    | Action::Unknown
                    | Action::Help
                    | Action::MyConfigs
                    | Action::MyIssue
                    | Action::MyCard(_)
                    | Action::MyRegenAsk(_)
                    | Action::MyRegenRun(_)
                    | Action::MyDeleteAsk(_)
                    | Action::MyDeleteRun(_)
            );
            assert_eq!(
                authorize(action, &Role::User, &store, 999),
                user_ok,
                "user: {action:?}"
            );
        }
    }

    #[test]
    fn parse_user_callbacks() {
        assert_eq!(
            parse_callback("my:rg:k7q-phone"),
            Action::MyRegenRun("k7q-phone".into())
        );
        assert_eq!(
            parse_callback("my:r:k7q-phone"),
            Action::MyRegenAsk("k7q-phone".into())
        );
        assert_eq!(
            parse_callback("my:dg:k7q-phone"),
            Action::MyDeleteRun("k7q-phone".into())
        );
        assert_eq!(
            parse_callback("my:d:k7q-phone"),
            Action::MyDeleteAsk("k7q-phone".into())
        );
        assert_eq!(parse_callback("my"), Action::MyConfigs);
        assert_eq!(parse_callback("my:new"), Action::MyIssue);
        assert_eq!(parse_callback("users:p:2"), Action::UsersPage(2));
        assert_eq!(parse_callback("users:p:x"), Action::Unknown);
        assert_eq!(
            parse_callback("u:expadd:30:123"),
            Action::UserExpiryAdd(123, 30)
        );
        assert_eq!(parse_callback("u:expadd:7:123"), Action::Unknown);
        assert_eq!(parse_callback("u:expadd:30:x"), Action::Unknown);
        assert_eq!(
            parse_callback("uat:123:alice"),
            Action::AssignTo(123, "alice".into())
        );
        assert_eq!(parse_callback("uat:x:alice"), Action::Unknown);
        assert_eq!(
            parse_callback("ua:alice"),
            Action::AssignAsk("alice".into())
        );
        assert_eq!(
            parse_callback("uun:alice"),
            Action::Unassign("alice".into())
        );
        assert_eq!(parse_callback("u:limdef:5"), Action::UserLimitDefault(5));
        assert_eq!(parse_callback("u:lim:5"), Action::UserLimitAsk(5));
        assert_eq!(parse_callback("u:exp:5"), Action::UserExpiryMenu(5));
        assert_eq!(parse_callback("u:expc:5"), Action::UserExpiryCustomAsk(5));
        assert_eq!(parse_callback("u:expclr:5"), Action::UserExpiryClear(5));
        assert_eq!(parse_callback("u:del:5"), Action::UserDeleteAsk(5));
        assert_eq!(parse_callback("u:delkeep:5"), Action::UserDeleteKeep(5));
        assert_eq!(parse_callback("u:delall:5"), Action::UserDeleteAllAsk(5));
        assert_eq!(parse_callback("u:delallyes:5"), Action::UserDeleteAllYes(5));
        assert_eq!(parse_callback("u:card:5"), Action::UserCard(5));
        assert_eq!(parse_callback("u:cfg:5"), Action::UserConfigs(5));
        assert_eq!(parse_callback("u:card:x"), Action::Unknown);
        assert_eq!(parse_callback("users"), Action::Users);
        assert_eq!(parse_callback("u:add"), Action::UserAddPick);
        assert_eq!(parse_callback("u:inv"), Action::UserInvite);
        assert_eq!(parse_callback("u:invrev"), Action::UserInviteRevoke);
        assert_eq!(parse_callback("u:resume"), Action::UsersExpiryResume);
        assert_eq!(parse_callback("set:ulimit"), Action::SetUserLimitAsk);
    }

    /// store: пользователь 42 владеет "k7q-phone"; "alice" ничья; "bob" у 43.
    fn users_store() -> Store {
        let store = Store::open_in_memory();
        store.add_user(42, "Ann", None, 1, 10);
        store.add_user(43, "Ben", None, 1, 10);
        store.set_client_owner("k7q-phone", Some(42), 10);
        store.set_client_owner("bob", Some(43), 10);
        store.set_client_owner("alice", None, 10);
        store
    }

    #[test]
    fn user_role_reaches_only_own_configs() {
        use crate::store::ListScope;
        let store = users_store();
        let role = Role::User;
        let ok = |a: Action| authorize(&a, &role, &store, 42);
        let own = "k7q-phone";
        for a in [
            Action::Menu,
            Action::MyConfigs,
            Action::MyIssue,
            Action::MyCard(own.into()),
            Action::MyRegenAsk(own.into()),
            Action::MyRegenRun(own.into()),
            Action::MyDeleteAsk(own.into()),
            Action::MyDeleteRun(own.into()),
        ] {
            assert!(ok(a), "своё должно проходить");
        }
        for n in ["alice", "bob", "ghost"] {
            for a in [
                Action::MyCard(n.into()),
                Action::MyRegenAsk(n.into()),
                Action::MyRegenRun(n.into()),
                Action::MyDeleteAsk(n.into()),
                Action::MyDeleteRun(n.into()),
            ] {
                assert!(!ok(a), "чужое/ничьё не проходит: {n}");
            }
        }
        let denied = [
            Action::List,
            Action::Add,
            Action::Stats,
            Action::Page(0),
            Action::Expiry("none".into()),
            Action::AddPsk(true),
            Action::SetListFilter(crate::vpn::model::ClientFilter::All),
            Action::RouteMode,
            Action::RouteApply,
            Action::ShowClient(own.into()),
            Action::ClientHistory(own.into()),
            Action::SendConf(own.into()),
            Action::SendQr(own.into()),
            Action::SendLink(own.into()),
            Action::SendAll(own.into()),
            Action::AskDelete(own.into()),
            Action::Regen(own.into()),
            Action::Recreate(own.into()),
            Action::ConfirmDelete(own.into()),
            Action::RenameAsk(own.into()),
            Action::ExpiryEdit(own.into()),
            Action::ExpiryClear(own.into()),
            Action::Modify(own.into()),
            Action::MoveClientAsk(own.into()),
            Action::Settings,
            Action::Users,
            Action::UserCard(42),
            Action::UserLimitAsk(42),
            Action::UserDeleteAllYes(42),
            Action::AssignTo(42, "alice".into()),
            Action::AssignAsk("alice".into()),
            Action::Unassign(own.into()),
            Action::Groups,
            Action::GroupSelectMenu,
            Action::Backup,
            Action::Network,
            Action::RegenAll,
            Action::GroupScopeSet(ListScope::All),
        ];
        for a in denied {
            assert!(!ok(a), "пользователю закрыто");
        }
        assert!(ok(Action::Lang("ru".into())));
        assert!(ok(Action::Unknown));
    }

    #[test]
    fn owner_only_user_admin_actions() {
        let store = users_store();
        let actions = || {
            vec![
                Action::Users,
                Action::UsersPage(1),
                Action::UserCard(42),
                Action::UserConfigs(42),
                Action::UserLimitAsk(42),
                Action::UserLimitDefault(42),
                Action::UserExpiryMenu(42),
                Action::UserExpiryAdd(42, 30),
                Action::UserExpiryCustomAsk(42),
                Action::UserExpiryClear(42),
                Action::UserDeleteAsk(42),
                Action::UserDeleteKeep(42),
                Action::UserDeleteAllAsk(42),
                Action::UserDeleteAllYes(42),
                Action::UserAddPick,
                Action::UserInvite,
                Action::UserInviteRevoke,
                Action::UsersExpiryResume,
                Action::SetUserLimitAsk,
                Action::AssignAsk("alice".into()),
                Action::AssignTo(42, "alice".into()),
                Action::Unassign("k7q-phone".into()),
            ]
        };
        for a in actions() {
            assert!(authorize(&a, &Role::Owner, &store, 1), "owner: {a:?}");
            assert!(
                !authorize(&a, &Role::GroupAdmin(vec![1]), &store, 5),
                "ga: {a:?}"
            );
            assert!(!authorize(&a, &Role::User, &store, 42), "user: {a:?}");
            assert!(!authorize(&a, &Role::Denied, &store, 9), "denied: {a:?}");
        }
    }

    #[test]
    fn group_admin_with_user_row_gets_my_actions() {
        let store = users_store();
        let ga = Role::GroupAdmin(vec![1]);
        // Без строки в users — My* закрыты.
        assert!(!authorize(&Action::MyConfigs, &ga, &store, 77));
        assert!(!authorize(
            &Action::MyCard("k7q-phone".into()),
            &ga,
            &store,
            77
        ));
        // Со строкой — открыты (42 — пользователь и по совместительству GA).
        assert!(authorize(&Action::MyConfigs, &ga, &store, 42));
        assert!(authorize(&Action::MyIssue, &ga, &store, 42));
        assert!(authorize(
            &Action::MyRegenRun("k7q-phone".into()),
            &ga,
            &store,
            42
        ));
        assert!(!authorize(
            &Action::MyRegenRun("bob".into()),
            &ga,
            &store,
            42
        ));
        // Владельцу строки в users не бывает: My* закрыты.
        assert!(!authorize(&Action::MyConfigs, &Role::Owner, &store, 1));
    }

    /// Владельцу не открыт ни один My*, даже если у него (например, после
    /// смены конфигурации) есть строка в users и живой свой конфиг.
    #[test]
    fn owner_gets_no_my_actions_even_with_user_row() {
        let store = users_store();
        store.add_user(1, "Owner", None, 1, 10);
        store.set_client_owner("own-cfg", Some(1), 10);
        let n = "own-cfg";
        for a in [
            Action::MyConfigs,
            Action::MyIssue,
            Action::MyCard(n.into()),
            Action::MyRegenAsk(n.into()),
            Action::MyRegenRun(n.into()),
            Action::MyDeleteAsk(n.into()),
            Action::MyDeleteRun(n.into()),
        ] {
            assert!(!authorize(&a, &Role::Owner, &store, 1), "owner: {a:?}");
        }
    }

    #[test]
    fn removed_config_is_not_owned() {
        let store = users_store();
        assert!(authorize(
            &Action::MyRegenRun("k7q-phone".into()),
            &Role::User,
            &store,
            42
        ));
        store.mark_client_removed("k7q-phone", 20);
        assert!(!authorize(
            &Action::MyRegenRun("k7q-phone".into()),
            &Role::User,
            &store,
            42
        ));
        assert!(!authorize(
            &Action::MyCard("k7q-phone".into()),
            &Role::User,
            &store,
            42
        ));
    }

    #[test]
    fn parse_callback_route_toggles_and_actions() {
        use crate::vpn::validate::{NetPreset, RouteKey};
        assert_eq!(
            parse_callback("aip:t:10"),
            Action::RouteToggle(RouteKey::Net(NetPreset::Net10))
        );
        assert_eq!(
            parse_callback("aip:t:172"),
            Action::RouteToggle(RouteKey::Net(NetPreset::Net172))
        );
        assert_eq!(
            parse_callback("aip:t:192"),
            Action::RouteToggle(RouteKey::Net(NetPreset::Net192))
        );
        assert_eq!(
            parse_callback("aip:t:192.1"),
            Action::RouteToggle(RouteKey::Net(NetPreset::Net192_1))
        );
        assert_eq!(
            parse_callback("aip:t:vpn"),
            Action::RouteToggle(RouteKey::Vpn)
        );
        assert_eq!(
            parse_callback("aip:t:all"),
            Action::RouteToggle(RouteKey::All)
        );
        assert_eq!(
            parse_callback("aip:t:local"),
            Action::RouteToggle(RouteKey::Local)
        );
        assert_eq!(parse_callback("aip:custom"), Action::RouteCustom);
        assert_eq!(parse_callback("aip:skip"), Action::RouteSkip);
        assert_eq!(parse_callback("aip:apply"), Action::RouteApply);
        assert_eq!(parse_callback("aip:mode"), Action::RouteMode);
    }

    #[test]
    fn parse_callback_route_rejects_unknown_keys() {
        // callback_data подделывается — неизвестный пресет не должен молча
        // превращаться в какой-то из существующих.
        assert_eq!(parse_callback("aip:t:"), Action::Unknown);
        assert_eq!(parse_callback("aip:t:0.0.0.0/0"), Action::Unknown);
        assert_eq!(parse_callback("aip:"), Action::Unknown);
        assert_eq!(parse_callback("aip"), Action::Unknown);
    }

    #[test]
    fn parse_callback_network() {
        use crate::vpn::BlockRuOp;
        use std::net::Ipv4Addr;
        assert_eq!(parse_callback("net"), Action::Network);
        assert_eq!(
            parse_callback("net:br:on"),
            Action::NetBlockRuAsk(BlockRuOp::On)
        );
        assert_eq!(
            parse_callback("net:br:off"),
            Action::NetBlockRuAsk(BlockRuOp::Off)
        );
        // «Обновить список» — без подтверждения.
        assert_eq!(
            parse_callback("net:br:upd"),
            Action::NetBlockRuRun(BlockRuOp::Update)
        );
        assert_eq!(
            parse_callback("net:br:go:on"),
            Action::NetBlockRuRun(BlockRuOp::On)
        );
        assert_eq!(
            parse_callback("net:br:go:off"),
            Action::NetBlockRuRun(BlockRuOp::Off)
        );
        assert_eq!(parse_callback("net:port"), Action::NetPortAsk);
        assert_eq!(parse_callback("net:port:go:443"), Action::NetPortRun(443));
        assert_eq!(parse_callback("net:exit"), Action::NetExitAsk);
        assert_eq!(parse_callback("net:exit:off"), Action::NetExitOffAsk);
        assert_eq!(parse_callback("net:exit:go:off"), Action::NetExitRun(None));
        assert_eq!(
            parse_callback("net:exit:go:198.51.100.2"),
            Action::NetExitRun(Some(Ipv4Addr::new(198, 51, 100, 2)))
        );
    }

    #[test]
    fn parse_callback_network_revalidates_values() {
        // callback_data подделывается — значение проверяется так же, как ввод.
        for bad in [
            "net:",
            "net:br",
            "net:br:go:",
            "net:br:go:status",
            "net:br:maybe",
            "net:port:go:",
            "net:port:go:0",
            "net:port:go:0443",
            "net:port:go:65536",
            "net:port:go:443;rm",
            "net:exit:go:",
            "net:exit:go:198.51.100.2/32",
            "net:exit:go:::1",
            "net:exit:go:999.1.1.1",
            "net:exit:go:127.0.0.1",
            "net:xyz",
        ] {
            assert_eq!(parse_callback(bad), Action::Unknown, "{bad}");
        }
    }

    #[test]
    fn parse_callback_texts() {
        assert_eq!(parse_callback("tx"), Action::Texts);
        assert_eq!(parse_callback("tx:s:motd"), Action::TextSlot(Slot::Motd));
        assert_eq!(
            parse_callback("tx:e:help:en"),
            Action::TextEdit(Slot::Help, Lang::En)
        );
        assert_eq!(
            parse_callback("tx:e:config_note:ru"),
            Action::TextEdit(Slot::ConfigNote, Lang::Ru)
        );
        assert_eq!(
            parse_callback("tx:p:welcome:ru"),
            Action::TextPreview(Slot::Welcome, Lang::Ru)
        );
        assert_eq!(parse_callback("tx:save"), Action::TextSave);
        assert_eq!(parse_callback("tx:redo"), Action::TextRedo);
        assert_eq!(parse_callback("tx:cancel"), Action::TextCancel);
        assert_eq!(
            parse_callback("tx:ar:denied"),
            Action::TextAskReset(Slot::Denied)
        );
        assert_eq!(
            parse_callback("tx:r:denied"),
            Action::TextReset(Slot::Denied)
        );
        assert_eq!(parse_callback("tx:aud"), Action::MotdAudience);
        // Точные строки — раньше префиксов: tx:expclr не становится tx:exp.
        assert_eq!(parse_callback("tx:exp"), Action::MotdAskExpiry);
        assert_eq!(parse_callback("tx:expclr"), Action::MotdClearExpiry);
        assert_eq!(parse_callback("tx:bc"), Action::MotdAskBroadcast);
        assert_eq!(parse_callback("tx:bcgo"), Action::MotdBroadcast);
        assert_eq!(parse_callback("tx:out"), Action::TextsExport);
        assert_eq!(parse_callback("tx:in"), Action::TextsAskImport);
        assert_eq!(parse_callback("tx:inok"), Action::TextsImportApply);
        // Неизвестное — как прочие неизвестные callback.
        for bad in [
            "tx:e:nope:en",
            "tx:e:help:de",
            "tx:e:help",
            "tx:s:",
            "tx:p:help:en:x",
            "tx:zzz",
            "tx:",
        ] {
            assert_eq!(parse_callback(bad), Action::Unknown, "{bad}");
        }
    }

    #[test]
    fn text_editor_actions_owner_only() {
        let store = Store::open_in_memory();
        let actions = [
            Action::Texts,
            Action::TextSlot(Slot::Help),
            Action::TextEdit(Slot::Help, Lang::Ru),
            Action::TextSave,
            Action::TextRedo,
            Action::TextCancel,
            Action::TextPreview(Slot::Help, Lang::Ru),
            Action::TextAskReset(Slot::Help),
            Action::TextReset(Slot::Help),
            Action::MotdAudience,
            Action::MotdAskExpiry,
            Action::MotdClearExpiry,
            Action::MotdAskBroadcast,
            Action::MotdBroadcast,
            Action::TextsExport,
            Action::TextsAskImport,
            Action::TextsImportApply,
        ];
        for a in &actions {
            assert!(authorize(a, &Role::Owner, &store, 1), "owner: {a:?}");
            for role in [Role::GroupAdmin(vec![1]), Role::User, Role::Denied] {
                assert!(!authorize(a, &role, &store, 5), "{role:?}: {a:?}");
            }
        }
    }
}
