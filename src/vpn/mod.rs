pub mod cidr;
pub mod model;
pub mod runner;
pub mod validate;
pub mod wire;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::config::Config;
use crate::error::Result;
use model::{AddResult, Client};
use runner::{run, RunSpec};

/// Кэш ответа на вопрос «умеет ли установленный скрипт `add --allowed-ips`».
const CAP_UNKNOWN: u8 = 0;
const CAP_YES: u8 = 1;
const CAP_NO: u8 = 2;

/// Итог создания клиента: файлы плюс признак, применились ли индивидуальные
/// маршруты самим `add`. `false` — либо их не задавали, либо установленный
/// инсталлер флага не знает, и доставить их должен отдельный `modify`.
#[derive(Debug)]
pub struct AddOutcome {
    pub res: AddResult,
    pub routes_applied: bool,
}

/// То же для массового создания. Отката на `modify` тут нет: он означал бы
/// вызов скрипта на каждого клиента пачки, с применением конфигурации сервера
/// каждый раз. Не применились — говорим об этом в итоге.
#[derive(Debug)]
pub struct BulkOutcome {
    pub res: model::BulkResult,
    pub routes_applied: bool,
}

pub struct Vpn {
    script: PathBuf,
    sudo_prefix: String,
    timeout_secs: u64,
    clients_dir: PathBuf,
    /// Умеет ли скрипт `add --allowed-ips`: CAP_UNKNOWN до первого вопроса.
    /// Меняется только вместе с обновлением инсталлера, то есть с
    /// перезапуском бота, поэтому кэш живёт всё время процесса.
    add_allowed_ips: AtomicU8,
    /// Знает ли `add` флаг `--no-psk` (инсталлер v6.3.0+, где новый клиент
    /// получает PresharedKey по умолчанию). Кэш по тем же правилам.
    add_no_psk: AtomicU8,
    /// Дописывает ли инсталлер адрес «стока» IPv6 к списку с `2000::/3`
    /// (v5.36.2+). Кэш по тем же правилам, что и `add_allowed_ips`.
    v6_sink: AtomicU8,
    /// Команды и операторы, которые умеет инсталлер, из той же справки.
    /// Заполняется только успешным `--help`, сбой не кэшируется.
    caps: tokio::sync::OnceCell<InstallerCaps>,
    /// Момент последнего неудачного чтения `--help` (отрицательный кэш `caps()`).
    caps_failed_at: std::sync::Mutex<Option<std::time::Instant>>,
    /// Общая блокировка реестра клиентов: изменяющие операции и сборщик
    /// статистики не должны идти по скрипту одновременно.
    roster: tokio::sync::Mutex<()>,
}

/// Возможности инсталлера, прочитанные из `--help`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstallerCaps {
    pub rename: bool,
    pub expiry: bool,
    pub block_ru: bool,
    pub port: bool,
    pub exit_ip: bool,
    /// Операторы для `diagnose --carrier`.
    pub carriers: Vec<String>,
}

/// Разбирает текст справки: команды по подстрокам, операторов — из списка
/// после метки «Доступные:» / «Available:» с продолжением на следующих
/// строках, пока они с отступа и не начинаются с `-`.
pub fn parse_help_caps(help: &str) -> InstallerCaps {
    let mut caps = InstallerCaps {
        rename: help.contains("rename <"),
        expiry: help.contains("expiry <"),
        block_ru: help.contains("block-ru"),
        port: help.contains("port <"),
        exit_ip: help.contains("exit-ip <"),
        carriers: Vec::new(),
    };
    let mut lines = help.lines();
    for line in lines.by_ref() {
        let rest = ["Доступные:", "Available:"]
            .iter()
            .find_map(|m| line.find(m).map(|i| &line[i + m.len()..]));
        let Some(rest) = rest else { continue };
        let is_word = |w: &str| {
            w.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        };
        caps.carriers.extend(
            rest.split_whitespace()
                .filter(|w| is_word(w))
                .map(String::from),
        );
        for next in lines.by_ref() {
            let t = next.trim();
            // Следующая строка («Exit code: 1», другая опция) — не продолжение
            // списка: в нём только слова из `[a-z0-9_]`.
            if !next.starts_with(char::is_whitespace)
                || t.is_empty()
                || t.starts_with('-')
                || !t.split_whitespace().all(is_word)
            {
                break;
            }
            caps.carriers.extend(t.split_whitespace().map(String::from));
        }
        break;
    }
    caps
}

/// Первая версия инсталлера, которая сама дописывает адрес стока IPv6 в
/// `Address`, когда в AllowedIPs есть `2000::/3` без `::/0`.
const V6_SINK_SINCE: (u32, u32, u32) = (5, 36, 2);

/// Номер версии из шапки `--help` («Скрипт управления AmneziaWG (v5.37.0)»,
/// у старых релизов — «AmneziaWG 2.0 (v5.21.0)», в английской версии —
/// «AmneziaWG management script (v5.37.0)»).
fn parse_script_version(help: &str) -> Option<(u32, u32, u32)> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"\(v(\d+)\.(\d+)\.(\d+)\)").expect("literal"));
    let c = re.captures(help)?;
    let n = |i: usize| c[i].parse::<u32>().ok();
    Some((n(1)?, n(2)?, n(3)?))
}

fn cap(yes: bool) -> u8 {
    if yes {
        CAP_YES
    } else {
        CAP_NO
    }
}

/// Аварийный конверт (`ok:false`), которым manage-скрипт отвечает на отказ
/// команды: причина уходит в журнал, наружу — ошибка операции (текст скрипта
/// пользователю не показывается). `None`, если stdout — не аварийный конверт.
fn envelope_failure(command: &str, out: &str) -> Option<crate::error::Error> {
    let env = wire::try_error_envelope(out)?;
    tracing::error!(command, error = %env.error, rc = env.rc, "аварийный конверт");
    Some(crate::error::Error::ScriptFailed {
        code: Some(env.rc),
        stderr: env.error,
    })
}

/// Таймаут долгих операций (секунды): скачивание списка сетей block-ru, смена
/// порта и адреса выхода перезапускают сервис и перевыпускают файлы клиентов.
pub const LONG_OP_TIMEOUT_SECS: u64 = 1200;

/// Через сколько секунд после неудачного `--help` `caps()` пробует снова.
const CAPS_RETRY_SECS: u64 = 60;

/// Пора ли перечитывать справку: сбоя не было или окно ожидания истекло.
fn caps_probe_due(
    failed_at: Option<std::time::Instant>,
    now: std::time::Instant,
    window: std::time::Duration,
) -> bool {
    failed_at.is_none_or(|t| now.saturating_duration_since(t) >= window)
}

/// Операция над сроком клиента; строка срока уже прошла `validate_expiry`.
#[derive(Debug, Clone, PartialEq)]
pub enum ExpiryOp {
    Set(String),
    Extend(String),
    Clear,
}

/// Таймаут `block-ru <op>`: все операции долгие (`off` ждёт flock до 120 с).
fn block_ru_timeout(_op: BlockRuOp) -> u64 {
    LONG_OP_TIMEOUT_SECS
}

/// Подкоманда `block-ru` с изменением состояния.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlockRuOp {
    On,
    Off,
    Update,
}

/// Сопоставляет строку `error` аварийного конверта с типизированным отказом
/// (по префиксам и суффиксам; тексты — `_JSON_ERR` инсталлера v6.8.0).
/// `client not found` сюда не входит: он зависит от имени клиента.
pub fn classify_refusal(error: &str) -> Option<crate::error::Refusal> {
    use crate::error::Refusal as R;
    let e = error.trim();
    if e.contains("rollback incomplete") {
        return Some(R::RollbackIncomplete);
    }
    if e.contains("rolled back") {
        return Some(R::RolledBack);
    }
    const PREFIXES: [(&str, R); 18] = [
        ("client already exists", R::NameTaken),
        ("files of the new name already exist", R::NameTaken),
        ("client files are in both folders", R::BothFolders),
        ("client has no expiry", R::NoExpiry),
        ("expiry unreadable", R::ExpiryUnreadable),
        ("expiry written, cron not installed", R::CronMissing),
        ("config locked", R::ConfigBusy),
        ("config lock timeout", R::ConfigBusy),
        ("cannot open config lock", R::ConfigBusy),
        ("port busy", R::PortBusy),
        ("invalid port", R::PortInvalid),
        ("exit address not on an interface", R::ExitNotOnInterface),
        ("exit address equals entry address", R::ExitEqualsEntry),
        ("exit address with IPv6 tunnel", R::ExitWithIpv6),
        ("invalid exit address", R::ExitInvalid),
        (
            "list of Russian networks not downloaded",
            R::BlockRuNotDownloaded,
        ),
        ("block-ru is off", R::BlockRuOff),
        ("block-ru lock busy", R::BlockRuBusy),
    ];
    for (prefix, r) in PREFIXES {
        if e.starts_with(prefix) {
            return Some(r);
        }
    }
    e.starts_with("block-ru removed incompletely")
        .then_some(R::BlockRuIncomplete)
}

/// Аварийный конверт → ошибка: известный отказ — `Refused`, `client not found`
/// — `ClientNotFound(name)` (если имя известно), остальное — прежний
/// `ScriptFailed` с причиной в журнале.
fn refusal_failure(command: &str, out: &str, name: Option<&str>) -> Option<crate::error::Error> {
    use crate::error::Error;
    let env = wire::try_error_envelope(out)?;
    if let Some(r) = classify_refusal(&env.error) {
        tracing::warn!(command, error = %env.error, rc = env.rc, "отказ инсталлера");
        return Some(Error::Refused(r));
    }
    if let (Some(n), true) = (name, env.error.trim() == "client not found") {
        return Some(Error::ClientNotFound(n.to_string()));
    }
    envelope_failure(command, out)
}

impl Vpn {
    pub fn from_config(cfg: &Config) -> Vpn {
        Vpn {
            script: cfg.manage_script.clone(),
            sudo_prefix: cfg.sudo_prefix.clone(),
            timeout_secs: cfg.op_timeout_secs,
            clients_dir: cfg.clients_dir.clone(),
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        }
    }

    fn spec(&self) -> RunSpec<'_> {
        RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: self.timeout_secs,
            extra_env: &[],
        }
    }

    pub async fn list(&self) -> Result<Vec<Client>> {
        let (out, code) = run(&self.spec(), &["list", "--json"]).await?;
        // list печатает голый JSON-массив — нет status-конверта. Ненулевой exit
        // всегда означает ошибку выполнения; вывод уходит в stderr-контекст.
        if code != 0 {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: out,
            });
        }
        model::parse_client_list(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))
    }

    pub async fn stats(&self) -> Result<Vec<Client>> {
        let (out, code) = run(&self.spec(), &["stats", "--json"]).await?;
        // stats печатает голый JSON-массив — нет status-конверта. Ненулевой exit
        // всегда означает ошибку выполнения; вывод уходит в stderr-контекст.
        if code != 0 {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: out,
            });
        }
        model::parse_client_list(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))
    }

    /// Клиенты с детальным `status_code` (из `list`) + `last_handshake`/`rx`/`tx`
    /// (из `stats`). Экрану списка нужны обе градации: `list` даёт корректную
    /// трёхцветную классификацию (no_handshake/no_data/key_error), а `stats` —
    /// только временную метку handshake для кнопки.
    ///
    /// Регрессия #27: переключение списка на `stats` ради `last_handshake`
    /// потеряло жёлтый статус для клиентов, никогда не подключавшихся — `stats`
    /// маркирует их `inactive` (🔴), а `list` — `no_handshake` (🟡). Здесь `list`
    /// остаётся авторитетным источником `status_code`, а `stats` лишь обогащает
    /// меткой времени и трафиком по имени.
    ///
    /// `stats` fail-open: при его отказе список показывается по `list` (status_code
    /// корректен, handshake отсутствует) — лучше, чем полностью прятать список.
    /// Отказ `list` пробрасывается как ошибка (показывать нечего).
    pub async fn list_enriched(&self) -> Result<Vec<Client>> {
        let mut base = self.list().await?;
        match self.stats().await {
            Ok(stats) => {
                for c in &mut base {
                    if let Some(s) = stats.iter().find(|s| s.name == c.name) {
                        c.last_handshake = s.last_handshake;
                        c.rx = s.rx;
                        c.tx = s.tx;
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "list_enriched: stats недоступен, список без handshake");
            }
        }
        Ok(base)
    }

    /// Проверяет, существует ли клиент с таким именем (через `list --json`).
    /// Авторитетно: отражает реальное состояние WireGuard, а не только файлы на диске.
    pub async fn exists(&self, name: &str) -> Result<bool> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let clients = self.list().await?;
        Ok(clients.iter().any(|c| c.name == name))
    }

    /// Умеет ли установленный `manage_amneziawg.sh` принимать `--allowed-ips`
    /// у `add`. Спрашиваем у самого скрипта: `--help` печатает перечень флагов
    /// и номер версии, ничего не меняет и не требует root. Для флага смотрим
    /// на сам флаг, а не на номер версии: на полуобновлённом сервере номер и
    /// реальность расходятся.
    ///
    /// Ответ кэшируется: он меняется только вместе с обновлением инсталлера,
    /// то есть с перезапуском бота. Сбой запуска НЕ кэшируем — временная
    /// ошибка не должна навсегда выключить флаг.
    pub async fn supports_add_allowed_ips(&self) -> bool {
        if self.add_allowed_ips.load(Ordering::Relaxed) == CAP_UNKNOWN {
            self.probe_help().await;
        }
        self.add_allowed_ips.load(Ordering::Relaxed) == CAP_YES
    }

    /// IPv6-часть для режима исключений. Признака в справке у стока нет,
    /// поэтому здесь сверяем номер версии manage. Известная дыра —
    /// полуобновлённый сервер (manage ≥ v5.36.2, awg_common.sh старее патчем):
    /// сток не допишется (`modify` лишь предупредит в stderr), и IPv6 такого
    /// клиента пойдёт мимо туннеля. Инсталлер обновляет оба файла парой, так
    /// что случай редкий и лечится `regen` после обновления. Справка не
    /// прочиталась — `::/0`: без стока `2000::/3` пустил бы IPv6 мимо туннеля.
    pub async fn v6_route(&self) -> validate::V6Route {
        if self.v6_sink.load(Ordering::Relaxed) == CAP_UNKNOWN {
            self.probe_help().await;
        }
        if self.v6_sink.load(Ordering::Relaxed) == CAP_YES {
            validate::V6Route::Sink
        } else {
            validate::V6Route::All
        }
    }

    /// Флаг PSK для `add`. С v6.3.0 инсталлер выдаёт PresharedKey каждому
    /// новому клиенту, если не сказано иное (а на сервере, поставленном с
    /// `--no-psk`, — наоборот), поэтому выбор из бота передаётся явно в обе
    /// стороны: `--psk` либо `--no-psk`. Старый скрипт `--no-psk` не знает —
    /// ему флаг не шлём: без `--psk` клиент там и так без PSK. Справка не
    /// прочиталась — тоже не шлём: неизвестная опция уронила бы создание.
    async fn psk_flag(&self, psk: bool) -> Option<&'static str> {
        if psk {
            return Some("--psk");
        }
        if self.add_no_psk.load(Ordering::Relaxed) == CAP_UNKNOWN {
            self.probe_help().await;
        }
        (self.add_no_psk.load(Ordering::Relaxed) == CAP_YES).then_some("--no-psk")
    }

    /// После отказа скрипта разобрать аргументы: был ли в них `--no-psk`,
    /// обещанный справкой. Если да — запоминаем, что флага нет, и вызывающий
    /// повторяет `add` без него (клиента отвергнутый вызов не создал).
    fn drop_no_psk(&self, psk: bool) -> bool {
        !psk && self
            .add_no_psk
            .compare_exchange(CAP_YES, CAP_NO, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }

    /// Возможности инсталлера из `--help`. Успешная справка кэшируется
    /// навсегда; после сбоя `--help` не перечитывается `CAPS_RETRY_SECS`
    /// секунд, всё это время — `InstallerCaps::default()`.
    pub async fn caps(&self) -> InstallerCaps {
        if self.caps.get().is_none() {
            let due = caps_probe_due(
                *self.caps_failed_at.lock().unwrap(),
                std::time::Instant::now(),
                std::time::Duration::from_secs(CAPS_RETRY_SECS),
            );
            if due {
                self.probe_help().await;
                *self.caps_failed_at.lock().unwrap() = if self.caps.get().is_none() {
                    Some(std::time::Instant::now())
                } else {
                    None
                };
            }
        }
        self.caps.get().cloned().unwrap_or_default()
    }

    /// Блокировка реестра клиентов, общая для сборщика и операций бота.
    pub fn roster_lock(&self) -> &tokio::sync::Mutex<()> {
        &self.roster
    }

    /// Читает `--help` и раскладывает ответ по кэшам возможностей. Уже
    /// известный ответ не переписывает: `add_allowed_ips` мог быть сброшен в
    /// CAP_NO после отказа скрипта.
    async fn probe_help(&self) {
        // Ответу верим только если справка действительно напечаталась: явный
        // `--help` выходит с нулём и непустым stdout. Пустой вывод или
        // ненулевой код — мы ничего не узнали, а не «флага нет».
        let out = match run(&self.spec(), &["--help"]).await {
            Ok((out, 0)) if !out.trim().is_empty() => out,
            Ok((_, code)) => {
                tracing::warn!(code, "справка manage не прочиталась — не кэширую ответ");
                return;
            }
            Err(e) => {
                tracing::warn!(error = %e, "справка manage недоступна — не кэширую ответ");
                return;
            }
        };
        let _ = self.caps.set(parse_help_caps(&out));
        let flag = out.contains("--allowed-ips");
        let no_psk = out.contains("--no-psk");
        let sink = parse_script_version(&out).is_some_and(|v| v >= V6_SINK_SINCE);
        for (slot, yes) in [
            (&self.add_allowed_ips, flag),
            (&self.add_no_psk, no_psk),
            (&self.v6_sink, sink),
        ] {
            let _ =
                slot.compare_exchange(CAP_UNKNOWN, cap(yes), Ordering::Relaxed, Ordering::Relaxed);
        }
    }

    /// Создаёт клиента, по возможности сразу с индивидуальными маршрутами.
    /// `routes_applied=false` в ответе означает, что маршруты придётся
    /// доставлять отдельным `modify`: либо их не задавали, либо скрипт флага
    /// не знает. Отказ разбора аргументов клиента НЕ создаёт, поэтому откат
    /// безопасен — повторный `add` не наткнётся на уже существующее имя.
    pub async fn add_client(
        &self,
        name: &str,
        expires: Option<&str>,
        psk: bool,
        allowed_ips: Option<&str>,
    ) -> Result<AddOutcome> {
        if let Some(value) = allowed_ips {
            if self.supports_add_allowed_ips().await {
                match self.add_raw(name, expires, psk, Some(value)).await? {
                    Some(res) => {
                        return Ok(AddOutcome {
                            res,
                            routes_applied: true,
                        })
                    }
                    None => {
                        // Справка обещала флаг, а скрипт его не принял. Такое
                        // бывает на сервере, где половины инсталлера разной
                        // версии. Запоминаем и дальше идём старым путём.
                        tracing::warn!(
                            "manage не принял --allowed-ips вопреки справке — перехожу на add+modify"
                        );
                        self.add_allowed_ips.store(CAP_NO, Ordering::Relaxed);
                    }
                }
            }
        }
        Ok(AddOutcome {
            res: self.add(name, expires, psk).await?,
            routes_applied: false,
        })
    }

    pub async fn add(&self, name: &str, expires: Option<&str>, psk: bool) -> Result<AddResult> {
        let mut res = self.add_raw(name, expires, psk, None).await?;
        if res.is_none() && self.drop_no_psk(psk) {
            tracing::warn!("manage не принял --no-psk вопреки справке — повторяю add без флага");
            res = self.add_raw(name, expires, psk, None).await?;
        }
        res.ok_or_else(|| {
            // Без `--allowed-ips` и `--no-psk` отвергать нечего: все прочие
            // аргументы скрипт знает с v5.21.0.
            crate::error::Error::Parse("add: скрипт не принял аргументы".into())
        })
    }

    /// Общая реализация `add`. `Ok(None)` — скрипт отверг аргументы целиком:
    /// на неизвестную опцию он печатает справку и НИЧЕГО не создаёт, а
    /// аварийный конверт приходит с `command:"help"` вместо `"add"`. Это
    /// единственный достоверный признак того, что флага на сервере нет.
    async fn add_raw(
        &self,
        name: &str,
        expires: Option<&str>,
        psk: bool,
        allowed_ips: Option<&str>,
    ) -> Result<Option<AddResult>> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let mut args: Vec<String> = vec!["add".into(), name.clone(), "--json".into()];
        if let Some(exp) = expires {
            let exp = validate::validate_expiry(exp)
                .map_err(|e| crate::error::Error::Parse(e.to_string()))?;
            args.push(format!("--expires={exp}"));
        }
        if let Some(flag) = self.psk_flag(psk).await {
            args.push(flag.into());
        }
        if let Some(aip) = allowed_ips {
            let aip = validate::parse_allowed_ips(aip)
                .map_err(|e| crate::error::Error::Parse(e.to_string()))?;
            args.push(format!("--allowed-ips={aip}"));
        }
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let (out, code) = run(&self.spec(), &arg_refs).await?;
        // add печатает JSON-конверт ДАЖЕ при exit 1 (status:"exists" и т.п.) —
        // парсим всегда. Но пустой stdout — скрипт упал ДО печати, это не JSON.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("add: пустой stdout (exit {code})"),
            });
        }
        if let Some(env) = wire::try_error_envelope(&out) {
            if env.command != "add" {
                tracing::debug!(error = %env.error, "manage отверг аргументы add");
                return Ok(None);
            }
            // Конверт с command="add" — настоящий отказ создания, например
            // «awg_common.sh устарела» на полуобновлённом сервере. Ниже он
            // станет ошибкой разбора (пользователю секреты не показываем),
            // поэтому причину пишем в лог: иначе она пропадёт совсем.
            tracing::error!(error = %env.error, rc = env.rc, "add завершился ошибкой");
        }
        let parsed =
            wire::parse_add(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let entry = parsed
            .results
            .into_iter()
            .next()
            .ok_or_else(|| crate::error::Error::Parse("add: пустой results[]".into()))?;
        match entry.status {
            wire::AddStatus::Created => Ok(Some(AddResult {
                name: entry.name,
                conf_path: entry.conf.unwrap_or_default(),
                qr_path: entry.qr.unwrap_or_default(),
                uri: read_vpnuri_content(&entry.vpnuri.unwrap_or_default()),
                allowed_ips: entry.allowed_ips,
            })),
            wire::AddStatus::Exists => Err(crate::error::Error::ClientExists(name)),
            wire::AddStatus::InvalidName => {
                Err(crate::error::Error::Parse("add: невалидное имя".into()))
            }
            wire::AddStatus::Error | wire::AddStatus::Unknown => Err(crate::error::Error::Parse(
                "add: ошибка создания клиента".into(),
            )),
        }
    }

    /// Массовое создание: один вызов `add n1 n2 … nN --expires=.. [--psk] --json`.
    /// Инсталлер v5.21.2 создаёт каждого в цикле с одним `apply_config` в конце.
    /// Итерирует ВСЕ `results[]` (в отличие от `add`, берущего только первый):
    /// `created` → `AddResult` с путями, прочие статусы → `Skip`. Стандартный
    /// таймаут `op_timeout_secs` (N≤10 укладывается с запасом).
    /// Массовое создание, по возможности сразу с индивидуальными маршрутами:
    /// `--allowed-ips` применяется ко всей пачке одним вызовом, как
    /// `--expires`. Отката на `modify` тут нет — он означал бы вызов скрипта
    /// на каждого клиента; не приняли флаг, значит создаём с маршрутами
    /// сервера и говорим об этом (`routes_applied=false`).
    pub async fn add_many_clients(
        &self,
        names: &[String],
        expires: Option<&str>,
        psk: bool,
        allowed_ips: Option<&str>,
    ) -> Result<BulkOutcome> {
        if let Some(value) = allowed_ips {
            if self.supports_add_allowed_ips().await {
                match self.add_many_raw(names, expires, psk, Some(value)).await? {
                    Some(res) => {
                        return Ok(BulkOutcome {
                            res,
                            routes_applied: true,
                        })
                    }
                    None => {
                        tracing::warn!(
                            "manage не принял --allowed-ips вопреки справке — создаю пачку без индивидуальных маршрутов"
                        );
                        self.add_allowed_ips.store(CAP_NO, Ordering::Relaxed);
                    }
                }
            }
        }
        Ok(BulkOutcome {
            res: self.add_many(names, expires, psk).await?,
            routes_applied: false,
        })
    }

    pub async fn add_many(
        &self,
        names: &[String],
        expires: Option<&str>,
        psk: bool,
    ) -> Result<crate::vpn::model::BulkResult> {
        let mut res = self.add_many_raw(names, expires, psk, None).await?;
        if res.is_none() && self.drop_no_psk(psk) {
            tracing::warn!(
                "manage не принял --no-psk вопреки справке — повторяю add (пачка) без флага"
            );
            res = self.add_many_raw(names, expires, psk, None).await?;
        }
        res.ok_or_else(|| crate::error::Error::Parse("add_many: скрипт не принял аргументы".into()))
    }

    /// Общая реализация. `Ok(None)` — аргументы отвергнуты целиком, см.
    /// `add_raw`: клиенты при этом не создаются.
    async fn add_many_raw(
        &self,
        names: &[String],
        expires: Option<&str>,
        psk: bool,
        allowed_ips: Option<&str>,
    ) -> Result<Option<crate::vpn::model::BulkResult>> {
        use crate::vpn::model::{BulkResult, Skip, SkipReason};
        // Валидируем каждое имя до запуска скрипта (argument-injection guard).
        // `Result` алиас тут = crate::error::Result, поэтому турбофиш ограничиваем
        // ошибкой validate::ValidateError явно, а затем маппим в Error::Parse.
        let validated: Vec<String> = names
            .iter()
            .map(|n| validate::validate_name(n))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let mut args: Vec<String> = vec!["add".into()];
        args.extend(validated);
        args.push("--json".into());
        if let Some(exp) = expires {
            let exp = validate::validate_expiry(exp)
                .map_err(|e| crate::error::Error::Parse(e.to_string()))?;
            args.push(format!("--expires={exp}"));
        }
        if let Some(flag) = self.psk_flag(psk).await {
            args.push(flag.into());
        }
        if let Some(aip) = allowed_ips {
            let aip = validate::parse_allowed_ips(aip)
                .map_err(|e| crate::error::Error::Parse(e.to_string()))?;
            args.push(format!("--allowed-ips={aip}"));
        }
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let (out, code) = run(&self.spec(), &arg_refs).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("add_many: пустой stdout (exit {code})"),
            });
        }
        if let Some(env) = wire::try_error_envelope(&out) {
            if env.command != "add" {
                tracing::debug!(error = %env.error, "manage отверг аргументы add (пачка)");
                return Ok(None);
            }
            tracing::error!(error = %env.error, rc = env.rc, "add (пачка) завершился ошибкой");
        }
        let parsed =
            wire::parse_add(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        if parsed.results.is_empty() {
            return Err(crate::error::Error::Parse(
                "add_many: пустой results[]".into(),
            ));
        }
        let mut created = Vec::new();
        let mut skipped = Vec::new();
        for entry in parsed.results {
            match entry.status {
                wire::AddStatus::Created => created.push(crate::vpn::model::AddResult {
                    name: entry.name,
                    conf_path: entry.conf.unwrap_or_default(),
                    qr_path: entry.qr.unwrap_or_default(),
                    uri: read_vpnuri_content(&entry.vpnuri.unwrap_or_default()),
                    allowed_ips: entry.allowed_ips,
                }),
                wire::AddStatus::Exists => skipped.push(Skip {
                    name: entry.name,
                    reason: SkipReason::Exists,
                }),
                wire::AddStatus::InvalidName => skipped.push(Skip {
                    name: entry.name,
                    reason: SkipReason::InvalidName,
                }),
                wire::AddStatus::Error | wire::AddStatus::Unknown => skipped.push(Skip {
                    name: entry.name,
                    reason: SkipReason::Error,
                }),
            }
        }
        Ok(Some(BulkResult { created, skipped }))
    }

    pub async fn remove(&self, name: &str) -> Result<()> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: self.timeout_secs,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let args = ["remove", &name, "--json", "--yes"];
        let (out, code) = run(&spec, &args).await?;
        // remove печатает JSON-конверт при exit 1 (status:"not_found") — парсим всегда.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("remove: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_remove(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let entry = parsed
            .results
            .into_iter()
            .next()
            .ok_or_else(|| crate::error::Error::Parse("remove: пустой results[]".into()))?;
        match entry.status {
            wire::RemoveStatus::Removed => Ok(()),
            wire::RemoveStatus::NotFound => Err(crate::error::Error::ClientNotFound(name)),
            _ => Err(crate::error::Error::Parse("remove: ошибка".into())),
        }
    }

    /// Перевыпускает файлы одного клиента (`regen <name>`): ключи и IP
    /// сохраняются, `.conf`/QR/URI создаются заново. Пути берутся из JSON-конверта
    /// v5.21.0 (`results[0].conf/qr/vpnuri`), а не угадываются по имени.
    pub async fn regen_client(&self, name: &str) -> Result<AddResult> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let args = ["regen", &name, "--json"];
        let (out, code) = run(&self.spec(), &args).await?;
        // regen печатает JSON-конверт при exit 1 (status:"not_found") — парсим всегда.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("regen: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_regen(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let entry = parsed
            .results
            .into_iter()
            .next()
            .ok_or_else(|| crate::error::Error::Parse("regen: пустой results[]".into()))?;
        match entry.status {
            wire::RegenStatus::Regenerated => Ok(AddResult {
                name: entry.name,
                conf_path: entry.conf.unwrap_or_default(),
                qr_path: entry.qr.unwrap_or_default(),
                uri: read_vpnuri_content(&entry.vpnuri.unwrap_or_default()),
                allowed_ips: None,
            }),
            wire::RegenStatus::NotFound => Err(crate::error::Error::ClientNotFound(name)),
            _ => Err(crate::error::Error::Parse("regen: ошибка".into())),
        }
    }

    /// Перевыпускает файлы всех клиентов. Различает «нет клиентов» (no-op),
    /// полный успех и частичный провал — UI показывает разные сообщения.
    /// Таймаут ×3 — массовый regen пропорционален числу клиентов.
    pub async fn regen_all(&self, reset_routes: bool) -> Result<RegenAllOutcome> {
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: self.timeout_secs * 3,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let mut args: Vec<&str> = vec!["regen"];
        if reset_routes {
            args.push("--reset-routes");
        }
        args.push("--json");
        args.push("--yes");
        let (out, code) = run(&spec, &args).await?;
        // regen_all печатает JSON при partial-failure (ok:false, failed>0) — exit 1,
        // но regenerated/failed авторитетны. Парсим всегда.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("regen: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_regen(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        if parsed.regenerated == 0 && parsed.failed == 0 {
            Ok(RegenAllOutcome::NoClients)
        } else if parsed.failed == 0 {
            Ok(RegenAllOutcome::Done(parsed.regenerated))
        } else {
            Ok(RegenAllOutcome::Partial {
                ok: parsed.regenerated,
                failed: parsed.failed,
            })
        }
    }

    /// Папка файлов клиента (`.conf`, `.png`, `.vpnuri`). Инсталлер v6.6.0 с
    /// `--clients-subdir` кладёт их в `clients_dir/clients`, иначе — прямо в
    /// `clients_dir`. Порядок тот же, что у `awg_client_dir` инсталлера: папка,
    /// где лежит `.conf`, `clients/` раньше корня. `.conf` нет нигде — корень
    /// (вызывающий всё равно сообщит, что файлов нет). `name` уже проверен.
    /// Метка срока (`expiry/`) и бэкапы (`backups/`) в подпапку не переезжают.
    fn client_files_dir(&self, name: &str) -> PathBuf {
        let sub = self.clients_dir.join("clients");
        if sub.join(format!("{name}.conf")).exists() {
            sub
        } else {
            self.clients_dir.clone()
        }
    }

    /// Повторная выдача уже созданных файлов клиента (для кнопки «📄 Конфиг»
    /// и как последний шаг `add`). Только `.conf` обязателен — QR (`.png`) и ссылка
    /// (`.vpnuri`) создаются скриптом условно (например, если `qrencode` не установлен).
    pub fn existing_files(&self, name: &str) -> Result<AddResult> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let dir = self.client_files_dir(&name);
        let conf = dir.join(format!("{name}.conf"));
        let qr = dir.join(format!("{name}.png"));
        let uri_path = dir.join(format!("{name}.vpnuri"));
        if !conf.exists() {
            return Err(crate::error::Error::Parse(
                "файлы клиента не найдены".into(),
            ));
        }
        let uri = std::fs::read_to_string(&uri_path)
            .unwrap_or_default()
            .trim()
            .to_string();
        Ok(AddResult {
            name,
            conf_path: conf.to_string_lossy().into_owned(),
            qr_path: qr.to_string_lossy().into_owned(),
            uri,
            allowed_ips: None,
        })
    }

    /// Читает срок действия клиента из `<clients_dir>/expiry/<name>` (epoch, сек).
    /// None, если файла нет или содержимое не в канонической форме скрипта
    /// (`parse_expiry_marker`) — тогда срок не определён, показываем как
    /// бессрочный, как и сам скрипт в проверке истечения.
    pub fn client_expiry(&self, name: &str) -> Option<i64> {
        let name = validate::validate_name(name).ok()?;
        let path = self.clients_dir.join("expiry").join(&name);
        let raw = std::fs::read_to_string(path).ok()?;
        model::parse_expiry_marker(&raw)
    }

    /// Срок действия клиента для показа. Источник правды — ответ `list --json`
    /// (инсталлер v5.32.0+ отдаёт `expires_at`/`expires_at_error`): он не
    /// требует доступа к файлам и умеет сказать «метка есть, но не читается».
    /// Если инсталлер старше и полей в ответе нет — читаем `expiry/<имя>` с
    /// диска, как раньше.
    pub fn expiry_for(&self, c: &model::Client) -> model::Expiry {
        c.list_expiry()
            .unwrap_or_else(|| match self.client_expiry(&c.name) {
                Some(ts) => model::Expiry::At(ts),
                None => model::Expiry::Never,
            })
    }

    /// Текущие AllowedIPs клиента из его `.conf` (см. `client_files_dir`).
    /// Нужны экрану выбора маршрутов, чтобы показать уже заданное значение и
    /// предзаполнить тумблеры. `list --json` этого поля не отдаёт, поэтому
    /// читаем файл — тот же источник, что и у `existing_files`/`client_expiry`.
    /// None: файла нет, ключа нет или значение пустое.
    pub fn client_allowed_ips(&self, name: &str) -> Option<String> {
        self.client_conf_value(name, "AllowedIPs")
    }

    /// IPv4-адрес сервера из `Endpoint` того же `.conf`. Инсталлер v6.0.0
    /// вырезает его из AllowedIPs клиента при `add`/`regen`; экран маршрутов
    /// по нему терпит дыру при сверке с пресетом, а правка через `modify`
    /// вырезает его сама. None: файла или ключа нет, либо там имя хоста или
    /// IPv6 — у них дыры не бывает.
    pub fn client_endpoint_v4(&self, name: &str) -> Option<std::net::Ipv4Addr> {
        validate::endpoint_v4(&self.client_conf_value(name, "Endpoint")?)
    }

    /// Значение ключа из `.conf` клиента (папка — `client_files_dir`; регистр
    /// ключа не важен). None: файла нет, ключа нет или значение пустое.
    fn client_conf_value(&self, name: &str, key: &str) -> Option<String> {
        let name = validate::validate_name(name).ok()?;
        let path = self.client_files_dir(&name).join(format!("{name}.conf"));
        let raw = std::fs::read_to_string(path).ok()?;
        raw.lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    /// Подсеть VPN (`10.9.9.0/24`) для одноимённого пресета маршрутов. Берётся
    /// из `check` — единственного источника адресов интерфейса. Ошибка check
    /// или отсутствие IPv4 — не повод ломать экран: возвращаем None, кнопки
    /// пресета просто не будет.
    pub async fn vpn_subnet(&self) -> Option<String> {
        let report = self.check().await.ok()?;
        validate::vpn_subnet_from_addresses(&report.interface.addresses)
    }

    /// Свободные адреса в подсети сервера для превентивной проверки массовой
    /// генерации. `total` = usable-хостов v4-подсети (минус network+broadcast),
    /// `free` = total − 1 (сервер) − existing. Берёт первый IPv4 из
    /// `interface.addresses` (v6 /64 — безгранична, не ограничивает); кол-во
    /// существующих — из `clients.total` того же check-отчёта (один вызов
    /// скрипта, без отдельного `list`). Нет v4 или addresses пуст → `Err`
    /// (интерфейс не поднят / check недоступен).
    pub async fn capacity(&self) -> Result<crate::vpn::model::CapacityInfo> {
        let report = self.check().await?;
        let cidr_v4 = report
            .interface
            .addresses
            .iter()
            .find(|a| !a.contains(':'))
            .ok_or_else(|| {
                crate::error::Error::Parse("capacity: нет IPv4-адреса интерфейса".into())
            })?;
        let prefix_len = cidr_v4
            .rsplit('/')
            .nth(0)
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&p| p <= 32)
            .ok_or_else(|| {
                crate::error::Error::Parse(format!("capacity: некорректный CIDR {cidr_v4}"))
            })?;
        // usable_hosts(/N) = 2^(32−N) − 2 (минус network + broadcast).
        // /31 и /32 — вырожденные (point-to-point), но формула даёт 0/−1;
        // берём max(0, ...) чтобы не уйти в underflow.
        let total = if prefix_len >= 31 {
            0
        } else {
            (1u32 << (32 - prefix_len)).saturating_sub(2)
        };
        let existing = report.clients.total;
        let free = total.saturating_sub(1).saturating_sub(existing);
        Ok(crate::vpn::model::CapacityInfo { free, total })
    }

    /// `clients_dir/backups` — сюда пишет сам инсталлер (и режет до 10).
    pub fn backups_dir(&self) -> PathBuf {
        self.clients_dir.join("backups")
    }

    /// Подкаталог бота: инсталлер ищет с `-maxdepth 1` и его не трогает.
    pub fn bot_backups_dir(&self) -> PathBuf {
        self.backups_dir().join("awgram")
    }

    /// Читает `clients_dir/backups/`, отбирая только `*.tar.gz`, отсортированные по mtime убыв.
    pub fn list_backups(&self) -> Result<Vec<BackupFile>> {
        let dir = self.backups_dir();
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let path = e.path();
                let name = e.file_name().to_string_lossy().into_owned();
                if !name.ends_with(".tar.gz") {
                    continue;
                }
                let meta = match e.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if !meta.is_file() {
                    // Директория с именем вида "x.tar.gz" не должна попадать в список
                    // бэкапов — только обычные файлы.
                    continue;
                }
                let mtime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                out.push(BackupFile {
                    name,
                    path,
                    size: meta.len(),
                    mtime,
                });
            }
        }
        out.sort_by_key(|b| std::cmp::Reverse(b.mtime));
        Ok(out)
    }

    /// Запускает `backup` и возвращает свежесозданный архив.
    /// Путь берётся из JSON-конверта v5.21.0 (`BackupOut.path`), а не
    /// угадывается как «новейший .tar.gz по mtime».
    pub async fn backup(&self) -> Result<BackupFile> {
        let (out, code) = run(&self.spec(), &["backup", "--json"]).await?;
        // Отказ инсталлера (с v6.3.13 — занятый путь архива; раньше — ошибки
        // mkdir/tar) приходит аварийным конвертом без `path`. Как BackupOut он
        // разбирается с пустым path, прежний код падал на stat и выдавал
        // «не удалось разобрать ответ» — причина гибла.
        if let Some(e) = envelope_failure("backup", &out) {
            return Err(e);
        }
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("backup: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_backup(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let path = std::path::PathBuf::from(&parsed.path);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| parsed.path.clone());
        let meta = std::fs::metadata(&path)
            .map_err(|e| crate::error::Error::Parse(format!("backup stat: {e}")))?;
        let size = parsed.size_bytes.unwrap_or(meta.len());
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Ok(BackupFile {
            name,
            path,
            size,
            mtime,
        })
    }

    /// Восстанавливает из архива инсталлера по пути. Содержимое архива уже
    /// проверил вызывающий (`backup::format`), здесь только конверт:
    /// `rolled_back:true → RestoreRolledBack` (с `rollback_complete:false`,
    /// инсталлер v5.37.1+, — `RestoreRollbackIncomplete`), `ok:false &&
    /// !rolled_back → ScriptFailed`. `AWG_STRICT_CONFIRM=1` + `--yes`.
    pub async fn restore_path(&self, path: &std::path::Path) -> Result<()> {
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: self.timeout_secs,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let path = path.to_string_lossy().into_owned();
        let (out, code) = run(&spec, &["restore", &path, "--json", "--yes"]).await?;
        // restore печатает {"rolled_back":true} при exit 1 — парсим всегда.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("restore: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_restore(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        if parsed.ok == Some(true) {
            Ok(())
        } else if parsed.rolled_back && parsed.rollback_complete == Some(false) {
            // Файлы из снимка вернулись не все: сказать «конфиг откачен» значило
            // бы отправить человека жить с неполным сервером, не заглянув в него.
            tracing::error!(
                error = ?parsed.error,
                "restore провалился, откат неполный"
            );
            Err(crate::error::Error::RestoreRollbackIncomplete)
        } else if parsed.rolled_back {
            Err(crate::error::Error::RestoreRolledBack)
        } else {
            tracing::error!(
                error = ?parsed.error,
                "restore провалился без отката"
            );
            Err(crate::error::Error::ScriptFailed {
                code: None,
                stderr: parsed.error.unwrap_or_else(|| "restore failed".into()),
            })
        }
    }

    /// Запускает `check --json` и возвращает структурированный отчёт v5.21.0.
    /// check печатает JSON в stdout даже при ok:false (обнаружены проблемы);
    /// run() возвращает stdout независимо от exit code — парсим конверт всегда
    /// (ok:false — это «проблемы найдены», а не ошибка выполнения).
    /// НО: при фатальной ошибке (die до check_server) инсталлер возвращает
    /// аварийный конверт {"ok":false,"error":"...","rc":N} без полей отчёта.
    /// Все блоки CheckReport имеют defaults → без этой проверки такой конверт
    /// десериализуется в фиктивный отчёт (неактивный сервис, ноль клиентов),
    /// и бот радостно покажет пользователю «всё сломано, но это норма».
    pub async fn check(&self) -> Result<wire::CheckReport> {
        let (out, _code) = run(&self.spec(), &["check", "--json"]).await?;
        if let Some(e) = envelope_failure("check", &out) {
            return Err(e);
        }
        wire::parse_check(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))
    }

    /// Запускает `diagnose` и возвращает stdout независимо от кода выхода
    /// (как `check`: ненулевой код — «найдены проблемы», а не ошибка).
    /// Пустой вывод — ошибка: диагностика всегда что-то печатает.
    pub async fn diagnose(&self) -> Result<String> {
        let (out, _code) = run(&self.spec(), &["diagnose"]).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::Parse("пустой вывод diagnose".into()));
        }
        Ok(out)
    }

    /// Запускает команду с JSON-конвертом и разбирает ответ в `T`. Аварийный
    /// конверт проверяется первым; пустой stdout — сбой скрипта.
    async fn run_json<T: serde::de::DeserializeOwned>(
        &self,
        timeout_secs: u64,
        command: &str,
        args: &[&str],
        name: Option<&str>,
    ) -> Result<T> {
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let (out, code) = run(&spec, args).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("{command}: пустой stdout (exit {code})"),
            });
        }
        if let Some(e) = refusal_failure(command, &out, name) {
            return Err(e);
        }
        serde_json::from_str(&out)
            .map_err(|e| crate::error::Error::Parse(format!("{command}: {e}")))
    }

    /// Переименовывает клиента (`rename <old> <new> --json --yes`).
    pub async fn rename(&self, old: &str, new: &str) -> Result<wire::RenameOut> {
        let old =
            validate::validate_name(old).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let new =
            validate::validate_name(new).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let args = ["rename", &old, &new, "--json", "--yes"];
        self.run_json(self.timeout_secs, "rename", &args, Some(&old))
            .await
    }

    /// Задаёт, продлевает или снимает срок клиента (`expiry <name> ... --json --yes`).
    pub async fn expiry(&self, name: &str, op: ExpiryOp) -> Result<wire::ExpiryOut> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let mut args: Vec<&str> = vec!["expiry", &name];
        match &op {
            ExpiryOp::Set(d) => args.extend(["set", d]),
            ExpiryOp::Extend(d) => args.extend(["extend", d]),
            ExpiryOp::Clear => args.push("clear"),
        }
        args.extend(["--json", "--yes"]);
        self.run_json(self.timeout_secs, "expiry", &args, Some(&name))
            .await
    }

    /// Состояние запрета российских адресов (`block-ru --json`, без `--yes`).
    pub async fn block_ru_status(&self) -> Result<wire::BlockRuOut> {
        self.run_json(self.timeout_secs, "block-ru", &["block-ru", "--json"], None)
            .await
    }

    /// Включает, выключает или обновляет запрет; все операции долгие: `on`/`update` качают список, `off` может ждать flock до 120 с.
    pub async fn block_ru(&self, op: BlockRuOp) -> Result<wire::BlockRuOut> {
        let sub = match op {
            BlockRuOp::On => "on",
            BlockRuOp::Update => "update",
            BlockRuOp::Off => "off",
        };
        let timeout = block_ru_timeout(op);
        let args = ["block-ru", sub, "--json", "--yes"];
        self.run_json(timeout, "block-ru", &args, None).await
    }

    /// Меняет порт сервера (`port <N> --json --yes`). Частичный успех
    /// (`ok:false` без `error`, порт сменён, `failed > 0`) — это `Ok`.
    pub async fn set_port(&self, port: u32) -> Result<wire::PortOut> {
        let p = port.to_string();
        let args = ["port", &p, "--json", "--yes"];
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: LONG_OP_TIMEOUT_SECS,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let (out, code) = run(&spec, &args).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("port: пустой stdout (exit {code})"),
            });
        }
        // Аварийный конверт не содержит old/new — в PortOut он не разберётся,
        // а частичный успех разберётся: пробуем PortOut первым.
        if let Ok(o) = serde_json::from_str::<wire::PortOut>(&out) {
            return Ok(o);
        }
        if let Some(e) = refusal_failure("port", &out, None) {
            return Err(e);
        }
        Err(crate::error::Error::Parse("port: неизвестный ответ".into()))
    }

    /// Задаёт адрес выхода клиентов (`exit-ip <addr|off> --json --yes`).
    pub async fn set_exit_ip(&self, ip: Option<std::net::Ipv4Addr>) -> Result<wire::ExitIpOut> {
        let value = ip.map_or_else(|| "off".to_string(), |a| a.to_string());
        let args = ["exit-ip", &value, "--json", "--yes"];
        self.run_json(LONG_OP_TIMEOUT_SECS, "exit-ip", &args, None)
            .await
    }

    /// `diagnose --carrier=<id>`: отчёт возвращается независимо от кода выхода.
    /// Идентификатор должен быть в списке, который инсталлер объявил в `--help`.
    pub async fn diagnose_carrier(&self, carrier: &str) -> Result<String> {
        if !self.caps().await.carriers.iter().any(|c| c == carrier) {
            return Err(crate::error::Error::Parse(
                "diagnose: неизвестный оператор".into(),
            ));
        }
        let flag = format!("--carrier={carrier}");
        let (out, _code) = run(&self.spec(), &["diagnose", &flag]).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::Parse("пустой вывод diagnose".into()));
        }
        Ok(out)
    }

    /// Меняет один параметр клиента (`modify <name> <param> <value> --json`).
    /// Имя и param валидируются локально; CLI-имя param даёт `modify_param_cli`.
    pub async fn modify(
        &self,
        name: &str,
        param: validate::ModifyParam,
        value: &str,
    ) -> Result<wire::ModifyOut> {
        let name =
            validate::validate_name(name).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        let param_cli = validate::modify_param_cli(param);
        let args = ["modify", &name, param_cli, value, "--json"];
        let (out, code) = run(&self.spec(), &args).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("modify: пустой stdout (exit {code})"),
            });
        }
        // Отказ приходит аварийным конвертом ok:false; без проверки он
        // разбирается в ModifyOut с пустыми полями и выглядит как успех.
        if let Some(e) = envelope_failure("modify", &out) {
            return Err(e);
        }
        wire::parse_modify(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))
    }

    /// Перезапускает юнит awg-quick (`restart --json --yes`). В v5.21.0 restart
    /// вызывает confirm_action — ставим AWG_STRICT_CONFIRM=1 и флаг --yes.
    pub async fn restart(&self) -> Result<wire::RestartOut> {
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: self.timeout_secs,
            extra_env: &[("AWG_STRICT_CONFIRM", "1")],
        };
        let (out, code) = run(&spec, &["restart", "--json", "--yes"]).await?;
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("restart: пустой stdout (exit {code})"),
            });
        }
        wire::parse_restart(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))
    }

    /// Чинит модуль ядра amneziawg (`repair-module --json`). Не деструктивно —
    /// без AWG_STRICT_CONFIRM. Возвращает код завершения ремонта (0 = чисто).
    /// P2.3: отдельный timeout 300с — DKMS rebuild + установка kernel headers
    /// заявлены инсталлером как операция до 5 минут (manage.sh: «может занять
    /// до 5 минут — DKMS rebuild»). Общий timeout 60с обрывал бы восстановление
    /// посреди apt-установки headers.
    ///
    /// Отказ до ремонта (инсталлер v5.37.1+: помощник модуля сломан, dpkg не
    /// отвечает, у ядра нет заголовков) приходит конвертом с `rc:null` и
    /// причиной в `error` — отдаём её как `ScriptFailed`, а не код «неизвестный
    /// результат». Общий `try_error_envelope` тут не подходит: он ждёт в `rc`
    /// число, а инсталлер шлёт `null`.
    pub async fn repair_module(&self) -> Result<i32> {
        let spec = RunSpec {
            script: &self.script,
            sudo_prefix: &self.sudo_prefix,
            timeout_secs: 300,
            extra_env: &[],
        };
        let (out, code) = run(&spec, &["repair-module", "--json"]).await?;
        // repair-module печатает JSON с rc:1/2 при exit 1 — парсим всегда.
        if out.trim().is_empty() {
            return Err(crate::error::Error::ScriptFailed {
                code: Some(code),
                stderr: format!("repair-module: пустой stdout (exit {code})"),
            });
        }
        let parsed =
            wire::parse_repair(&out).map_err(|e| crate::error::Error::Parse(e.to_string()))?;
        match parsed.rc {
            Some(rc) => Ok(rc),
            None => {
                let reason = parsed
                    .error
                    .unwrap_or_else(|| "repair-module failed".into());
                tracing::error!(error = %reason, code, "repair-module: отказ до ремонта");
                Err(crate::error::Error::ScriptFailed {
                    code: Some(code),
                    stderr: reason,
                })
            }
        }
    }
}

/// Читает содержимое `.vpnuri`-файла (готовую ссылку `vpn://…`) по пути из
/// JSON-конверта v5.21.0. Поле `vpnuri` в конверте — это ПУТЬ к файлу, а не
/// сама ссылка; `send_client_files` показывает `AddResult.uri` как ссылку,
/// поэтому без чтения файла пользователь получал серверный путь вместо vpn://.
/// Пустой путь / отсутствующий файл → пустая строка (qr/vpnuri опциональны).
fn read_vpnuri_content(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub struct BackupFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
}

/// Результат массового regen. Различает «нет клиентов» (no-op), полный успех
/// и частичный провал — UI показывает разные сообщения.
#[derive(Debug, Clone, PartialEq)]
pub enum RegenAllOutcome {
    /// Клиентов нет — скрипт завершился как empty no-op.
    NoClients,
    /// Все N клиентов перевыпущены успешно.
    Done(u32),
    /// Часть перевыпущена, часть провалилась (скрипт вернул ok:false).
    Partial { ok: u32, failed: u32 },
}

#[cfg(test)]
impl Vpn {
    /// Конструктор для тестов других модулей (collector): стаб-скрипт вместо
    /// инсталлера. Поля приватные — снаружи структуру не собрать.
    pub(crate) fn test_with_script(
        script: std::path::PathBuf,
        clients_dir: std::path::PathBuf,
    ) -> Vpn {
        Vpn {
            script,
            sudo_prefix: String::new(),
            timeout_secs: 5,
            clients_dir,
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    fn vpn_with_script(body: &str) -> (tempfile::TempDir, Vpn) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.sh");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(body.as_bytes()).unwrap();
        let mut perm = std::fs::metadata(&path).unwrap().permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(&path, perm).unwrap();
        let vpn = Vpn {
            script: path,
            sudo_prefix: String::new(),
            timeout_secs: 5,
            clients_dir: dir.path().to_path_buf(),
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        };
        (dir, vpn)
    }

    const CARRIERS: [&str; 7] = [
        "beeline_msk",
        "yota_msk",
        "tele2_msk",
        "tele2_krasnoyarsk",
        "tattelecom",
        "megafon_regions",
        "tmobile_us",
    ];

    fn help_v680(lang_ru: bool) -> String {
        let label = if lang_ru {
            "Доступные:"
        } else {
            "Available:"
        };
        format!(
            "Опции:\n  --yes                 Не спрашивать\n  --carrier=NAME        (diagnose)\n                        {label} beeline_msk yota_msk tele2_msk tele2_krasnoyarsk\n                                   tattelecom megafon_regions tmobile_us\n                        Exit code: 1\n  --yes                 Не спрашивать\nКоманды:\n  port <номер>                Сменить порт\n  exit-ip <IPv4|off>          Адрес\n  block-ru [on|off|update]    Закрыть\n  expiry <имя> [set|extend <срок>|clear]  Срок\n  rename <старое> <новое>     Переименовать\n"
        )
    }

    #[test]
    fn parse_help_caps_v680() {
        for ru in [true, false] {
            let c = parse_help_caps(&help_v680(ru));
            assert!(c.rename && c.expiry && c.block_ru && c.port && c.exit_ip);
            assert_eq!(c.carriers, CARRIERS);
        }
    }

    #[test]
    fn parse_help_caps_old() {
        let c = parse_help_caps(
            "AmneziaWG 2.0 (v5.21.0)\n  --yes  Не спрашивать\n  add <имя>  Добавить\n  modify <имя> <пар> <зн>\n",
        );
        assert_eq!(c, InstallerCaps::default());
    }

    #[test]
    fn parse_help_caps_list_stops_before_next_option() {
        let c = parse_help_caps("  Доступные: a_1 b2\n   c3\n  --yes  x\n");
        assert_eq!(c.carriers, ["a_1", "b2", "c3"]);
    }

    #[tokio::test]
    #[serial]
    async fn caps_cached_only_on_success() {
        let (d, vpn) = vpn_with_script("#!/bin/sh\n");
        let flag = d.path().join("ok");
        let count = d.path().join("count");
        let body = format!(
            "#!/bin/sh\necho x >> {count}\nif [ -f {flag} ]; then\n  echo '  rename <старое> <новое>'\nelse\n  exit 1\nfi\n",
            count = count.display(),
            flag = flag.display()
        );
        std::fs::write(&vpn.script, body).unwrap();
        assert_eq!(vpn.caps().await, InstallerCaps::default());
        // Отрицательный кэш: сразу после сбоя справка не читается заново.
        std::fs::write(&flag, "").unwrap();
        assert_eq!(vpn.caps().await, InstallerCaps::default());
        assert_eq!(std::fs::read_to_string(&count).unwrap().lines().count(), 1);
        // Окно истекло (имитируем, не засыпая на минуту).
        *vpn.caps_failed_at.lock().unwrap() = None;
        assert!(vpn.caps().await.rename);
        let before = std::fs::read_to_string(&count).unwrap();
        assert!(vpn.caps().await.rename);
        assert_eq!(std::fs::read_to_string(&count).unwrap(), before);
        assert_eq!(before.lines().count(), 2);
    }

    #[test]
    fn caps_probe_due_respects_window() {
        use std::time::{Duration, Instant};
        let w = Duration::from_secs(60);
        let t0 = Instant::now();
        assert!(caps_probe_due(None, t0, w));
        assert!(!caps_probe_due(Some(t0), t0 + Duration::from_secs(59), w));
        assert!(caps_probe_due(Some(t0), t0 + Duration::from_secs(60), w));
    }

    #[test]
    fn block_ru_all_ops_use_long_timeout() {
        assert_eq!(block_ru_timeout(BlockRuOp::On), LONG_OP_TIMEOUT_SECS);
        assert_eq!(block_ru_timeout(BlockRuOp::Update), LONG_OP_TIMEOUT_SECS);
        assert_eq!(block_ru_timeout(BlockRuOp::Off), LONG_OP_TIMEOUT_SECS);
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn list_parses_stub_output() {
        let (_d, vpn) = vpn_with_script(
            "#!/bin/sh\necho '[{\"name\":\"alice\",\"status_code\":\"active\"}]'\n",
        );
        let clients = vpn.list().await.unwrap();
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].name, "alice");
        assert_eq!(clients[0].status_code, "active");
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn exists_returns_true_for_existing_client() {
        let (_d, vpn) = vpn_with_script(
            "#!/bin/sh\necho '[{\"name\":\"alice\",\"status_code\":\"active\"}]'\n",
        );
        assert!(vpn.exists("alice").await.unwrap());
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn exists_returns_false_for_missing_client() {
        let (_d, vpn) = vpn_with_script(
            "#!/bin/sh\necho '[{\"name\":\"alice\",\"status_code\":\"active\"}]'\n",
        );
        assert!(!vpn.exists("bob").await.unwrap());
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn exists_rejects_bad_name() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\necho '[]'\n");
        assert!(vpn.exists("bad name;rm").await.is_err());
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn exists_propagates_script_failure() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 1\n");
        assert!(vpn.exists("alice").await.is_err());
    }

    // --- list_enriched: статус из list + handshake/трафик из stats. Регрессия
    // #27: экран списка переключили на stats, потеряв жёлтый статус для клиентов,
    // никогда не подключавшихся (stats → inactive 🔴, list → no_handshake 🟡). ---

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn list_enriched_never_connected_is_yellow_not_red() {
        // list маркирует «никогда не подключался» как no_handshake (🟡),
        // stats — как inactive (🔴). status_code обязан прийти из list.
        let stub = r#"#!/bin/sh
case "$1" in
  list)  echo '[{"name":"alice","status_code":"no_handshake"}]' ;;
  stats) echo '[{"name":"alice","status_code":"inactive","last_handshake":0,"rx":0,"tx":0}]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let clients = vpn.list_enriched().await.unwrap();
        assert_eq!(clients.len(), 1);
        // 🟡 (нет handshake), НЕ 🔴 (inactive из stats).
        assert_eq!(clients[0].mark(1_700_000_000), "🟡");
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn list_enriched_active_keeps_green_and_takes_handshake_from_stats() {
        // Активный клиент: status_code из list (🟢) + last_handshake/rx/tx из stats.
        let now: i64 = 1_700_000_000;
        let stub = format!(
            r#"#!/bin/sh
case "$1" in
  list)  echo '[{{"name":"alice","status_code":"active"}}]' ;;
  stats) echo '[{{"name":"alice","status_code":"active","last_handshake":{hs},"rx":100,"tx":200}}]' ;;
  *) exit 1 ;;
esac
"#,
            hs = now - 120,
        );
        let (_d, vpn) = vpn_with_script(&stub);
        let clients = vpn.list_enriched().await.unwrap();
        assert_eq!(clients[0].mark(now), "🟢");
        assert_eq!(clients[0].last_handshake, Some(now - 120));
        assert_eq!(clients[0].rx, 100);
        assert_eq!(clients[0].tx, 200);
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn list_enriched_fail_open_when_stats_errors() {
        // stats упал — список показывается по list (status_code корректен),
        // handshake отсутствует. Лучше, чем прятать список целиком.
        // Цвет теперь считается ботом из last_handshake (см. status_mark_at):
        // без данных handshake доверять status_code «active» и красить 🟢
        // нельзя (это и был баг) — корректный цвет здесь 🟡 «не подключался».
        let stub = r#"#!/bin/sh
case "$1" in
  list)  echo '[{"name":"alice","status_code":"active"}]' ;;
  stats) exit 1 ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let clients = vpn.list_enriched().await.unwrap();
        assert_eq!(clients[0].mark(1_700_000_000), "🟡");
        assert_eq!(clients[0].last_handshake, None);
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn list_enriched_propagates_list_error() {
        // list упал — показывать нечего, ошибка пробрасывается.
        let stub = r#"#!/bin/sh
case "$1" in
  list)  exit 1 ;;
  stats) echo '[]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        assert!(vpn.list_enriched().await.is_err());
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn add_rejects_bad_name_before_running() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\necho should-not-run 1>&2\nexit 1\n");
        let err = vpn.add("bad name;rm", None, false).await.unwrap_err();
        // Ошибка валидации, а не запуска скрипта.
        assert!(matches!(err, crate::error::Error::Parse(_)));
    }

    #[tokio::test]
    #[serial]
    async fn add_success_takes_paths_from_json() {
        // Stub эмитит add-конверт с путями — add() берёт их из JSON.
        // P2.1: vpnuri в конверте — ПУТЬ к файлу; add() читает его содержимое
        // (готовую ссылку vpn://…), а не отдаёт путь как ссылку.
        let dir = tempfile::tempdir().unwrap();
        let vpnuri_path = dir.path().join("alice.vpnuri");
        let vpnuri_str = vpnuri_path.to_string_lossy().to_string();
        std::fs::write(&vpnuri_path, "vpn://amnezia/x?k=secret\n").unwrap();
        let stub = format!(
            r#"#!/bin/sh
[ "$1" = add ] || exit 1
echo '{{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{{"name":"alice","status":"created","conf":"/tmp/zz/alice.conf","qr":"/tmp/zz/alice.png","vpnuri":"{vpnuri_str}","expires_at":null}}]}}'
"#,
        );
        let script_path = dir.path().join("stub.sh");
        std::fs::write(&script_path, &stub).unwrap();
        let mut perm = std::fs::metadata(&script_path).unwrap().permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(&script_path, perm).unwrap();
        let vpn = Vpn {
            script: script_path,
            sudo_prefix: String::new(),
            timeout_secs: 5,
            clients_dir: dir.path().to_path_buf(),
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        };
        let res = vpn.add("alice", None, false).await.unwrap();
        assert_eq!(res.conf_path, "/tmp/zz/alice.conf");
        assert_eq!(res.qr_path, "/tmp/zz/alice.png");
        // uri — СОДЕРЖИМОЕ .vpnuri-файла, а не путь к нему.
        assert_eq!(res.uri, "vpn://amnezia/x?k=secret");
    }

    #[tokio::test]
    #[serial]
    async fn add_uri_empty_when_vpnuri_file_missing() {
        // qr/vpnuri опциональны в конверте (qrencode может отсутствовать).
        // Если vpnuri-путь указан, но файла нет → uri = "" (не путь, не ошибка).
        let dir = tempfile::tempdir().unwrap();
        let stub = r#"#!/bin/sh
[ "$1" = add ] || exit 1
echo '{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"alice","status":"created","conf":"/tmp/zz/alice.conf","qr":null,"vpnuri":"/nonexistent/alice.vpnuri","expires_at":null}]}'
"#;
        let script_path = dir.path().join("stub.sh");
        std::fs::write(&script_path, stub).unwrap();
        let mut perm = std::fs::metadata(&script_path).unwrap().permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(&script_path, perm).unwrap();
        let vpn = Vpn {
            script: script_path,
            sudo_prefix: String::new(),
            timeout_secs: 5,
            clients_dir: dir.path().to_path_buf(),
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        };
        let res = vpn.add("alice", None, false).await.unwrap();
        assert_eq!(res.uri, "");
    }

    #[tokio::test]
    #[serial]
    async fn add_returns_client_exists_when_script_exits_nonzero() {
        // Реальный инсталлер v5.21.0 печатает {"status":"exists"} в stdout и
        // ЗАТЕМ выходит с rc=1 (_cmd_rc=1). add() должен распарсить JSON
        // независимо от exit code и вернуть Error::ClientExists.
        let stub = r#"#!/bin/sh
echo '{"command":"add","ok":true,"added":0,"failed":1,"applied":false,"results":[{"name":"alice","status":"exists"}]}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.add("alice", None, false).await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ClientExists(_)),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn add_error_envelope_becomes_parse_failure() {
        // ok:false с rc:1 — envelope означает ошибку создания; нет статуса exists,
        // нет пустого stdout → должна вернуть Parse (нет конкретной status-ветки).
        let stub = r#"#!/bin/sh
echo '{"command":"add","ok":false,"error":"boom","rc":1}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.add("alice", None, false).await.unwrap_err();
        // status:Unknown → Parse (не ScriptFailed: stdout есть, конверт распарсен).
        assert!(matches!(err, crate::error::Error::Parse(_)), "got {err:?}");
    }

    #[tokio::test]
    #[serial]
    async fn add_errors_when_script_prints_nothing_and_exits_nonzero() {
        // Скрипт упал ДО печати чего-либо (например, kill -9, OOM, либо
        // bash-ошибка до любого echo). run() возвращает пустой stdout →
        // защита от пустого stdout: ScriptFailed с diagnostic-контекстом.
        // (Если скрипт печатает в stderr, runner мержит его в out — тогда
        // сработает Parse, что тоже корректно: был вывод, но не JSON.)
        let stub = "#!/bin/sh\nexit 1\n";
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.add("alice", None, false).await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ScriptFailed { code: Some(1), .. }),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn add_passes_psk_and_expires_flags() {
        // argv: add <name> [--expires=..] [--psk] --json
        const STUB: &str = r#"#!/bin/sh
[ "$1" = add ] || exit 1
ok=1
for a in "$@"; do
  case "$a" in
    --psk) psk=1 ;;
    --expires=*) exp="$a" ;;
  esac
done
if [ -n "${psk:-}" ] && [ -n "${exp:-}" ]; then
  echo '{"ok":true,"results":[{"name":"a","status":"created"}]}'
elif [ -z "${psk:-}${exp:-}" ]; then
  echo '{"ok":true,"results":[{"name":"a","status":"created"}]}'
else
  exit 1
fi
"#;
        let (_d, vpn) = vpn_with_script(STUB);
        assert!(vpn.add("alice", Some("30d"), true).await.is_ok());
        assert!(vpn.add("alice", None, false).await.is_ok());
    }

    #[tokio::test]
    #[serial]
    async fn remove_returns_not_found_when_script_exits_nonzero() {
        // Реальный инсталлер: {"status":"not_found"} → exit 1.
        let stub = r#"#!/bin/sh
echo '{"command":"remove","ok":true,"removed":0,"failed":1,"results":[{"name":"ghost","status":"not_found"}]}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.remove("ghost").await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ClientNotFound(_)),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn remove_success() {
        let stub = r#"#!/bin/sh
echo '{"command":"remove","ok":true,"removed":1,"failed":0,"results":[{"name":"alice","status":"removed"}]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        vpn.remove("alice").await.unwrap();
    }

    #[tokio::test]
    #[serial]
    async fn regen_client_success_takes_paths_from_json() {
        let stub = r#"#!/bin/sh
[ "$1" = regen ] || exit 1
echo '{"command":"regen","ok":true,"regenerated":1,"failed":0,"results":[{"name":"alice","status":"regenerated","conf":"/x/alice.conf","qr":null,"vpnuri":null}]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let res = vpn.regen_client("alice").await.unwrap();
        assert_eq!(res.conf_path, "/x/alice.conf");
    }

    #[tokio::test]
    #[serial]
    async fn regen_client_not_found_becomes_client_not_found() {
        // Реальный инсталлер: {"status":"not_found"} → exit 1.
        let stub = r#"#!/bin/sh
echo '{"command":"regen","ok":true,"regenerated":0,"failed":1,"results":[{"name":"ghost","status":"not_found"}]}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.regen_client("ghost").await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ClientNotFound(_)),
            "got {err:?}"
        );
    }

    #[test]
    fn existing_files_returns_paths_when_conf_present() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(dir.path().join("alice.conf"), "conf").unwrap();
        let res = vpn.existing_files("alice").unwrap();
        assert!(res.conf_path.ends_with("alice.conf"));
        assert!(res.qr_path.ends_with("alice.png"));
        assert_eq!(res.uri, "");
    }

    #[test]
    fn existing_files_reads_optional_qr_and_uri_when_present() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(dir.path().join("alice.conf"), "conf").unwrap();
        std::fs::write(dir.path().join("alice.png"), "png").unwrap();
        std::fs::write(dir.path().join("alice.vpnuri"), "vpn://x\n").unwrap();
        let res = vpn.existing_files("alice").unwrap();
        assert!(res.qr_path.ends_with("alice.png"));
        assert_eq!(res.uri, "vpn://x");
    }

    #[test]
    fn existing_files_finds_clients_subdir() {
        // Инсталлер v6.6.0 с --clients-subdir кладёт файлы в clients/.
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        let sub = dir.path().join("clients");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("alice.conf"), "conf").unwrap();
        std::fs::write(sub.join("alice.vpnuri"), "vpn://sub\n").unwrap();
        let res = vpn.existing_files("alice").unwrap();
        assert_eq!(std::path::Path::new(&res.conf_path), sub.join("alice.conf"));
        assert_eq!(std::path::Path::new(&res.qr_path), sub.join("alice.png"));
        assert_eq!(res.uri, "vpn://sub");
    }

    #[test]
    fn existing_files_prefers_clients_subdir_like_installer() {
        // .conf в обеих папках: инсталлер (awg_client_dir) берёт clients/.
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        let sub = dir.path().join("clients");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(dir.path().join("alice.conf"), "old").unwrap();
        std::fs::write(sub.join("alice.conf"), "new").unwrap();
        let res = vpn.existing_files("alice").unwrap();
        assert_eq!(std::path::Path::new(&res.conf_path), sub.join("alice.conf"));
        // Без .conf в clients/ (там только остаток QR) — файлы в корне.
        std::fs::write(sub.join("bob.png"), "png").unwrap();
        std::fs::write(dir.path().join("bob.conf"), "conf").unwrap();
        let res = vpn.existing_files("bob").unwrap();
        assert_eq!(
            std::path::Path::new(&res.conf_path),
            dir.path().join("bob.conf")
        );
    }

    #[test]
    fn existing_files_errors_when_missing() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\n");
        assert!(matches!(
            vpn.existing_files("ghost"),
            Err(crate::error::Error::Parse(_))
        ));
    }

    #[test]
    fn client_expiry_reads_epoch_from_file() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::create_dir_all(dir.path().join("expiry")).unwrap();
        std::fs::write(dir.path().join("expiry").join("alice"), "1893456000").unwrap();
        assert_eq!(vpn.client_expiry("alice"), Some(1893456000));
    }

    #[test]
    fn client_expiry_none_when_file_missing() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\n");
        assert_eq!(vpn.client_expiry("bob"), None);
    }

    #[test]
    fn client_expiry_none_when_content_unparseable() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::create_dir_all(dir.path().join("expiry")).unwrap();
        std::fs::write(dir.path().join("expiry").join("carol"), "not-a-number").unwrap();
        assert_eq!(vpn.client_expiry("carol"), None);
    }

    #[test]
    fn client_expiry_rejects_traversal_name() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\n");
        assert_eq!(vpn.client_expiry("../etc/passwd"), None);
        assert_eq!(vpn.client_expiry("a/b"), None);
    }

    #[test]
    fn client_expiry_rejects_leading_zero_like_the_script() {
        // Скрипт с v5.32.0 считает такую метку нечитаемой и клиента не трогает;
        // бот не должен показывать по ней дату.
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::create_dir_all(dir.path().join("expiry")).unwrap();
        std::fs::write(dir.path().join("expiry").join("dave"), "01750000000").unwrap();
        assert_eq!(vpn.client_expiry("dave"), None);
    }

    fn client_from_json(json: &str) -> model::Client {
        model::parse_client_list(&format!("[{json}]"))
            .unwrap()
            .remove(0)
    }

    #[test]
    fn expiry_for_prefers_list_fields_over_file() {
        // Файл говорит одно, list --json — другое: побеждает ответ скрипта.
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::create_dir_all(dir.path().join("expiry")).unwrap();
        std::fs::write(dir.path().join("expiry").join("alice"), "1").unwrap();
        let at =
            client_from_json(r#"{"name":"alice","expires_at":1893456000,"expires_at_error":null}"#);
        assert_eq!(vpn.expiry_for(&at), model::Expiry::At(1893456000));
        let never =
            client_from_json(r#"{"name":"alice","expires_at":null,"expires_at_error":null}"#);
        assert_eq!(vpn.expiry_for(&never), model::Expiry::Never);
        let bad = client_from_json(
            r#"{"name":"alice","expires_at":null,"expires_at_error":"unreadable"}"#,
        );
        assert_eq!(vpn.expiry_for(&bad), model::Expiry::Unreadable);
    }

    #[test]
    fn expiry_for_falls_back_to_file_when_list_has_no_field() {
        // Инсталлер до v5.32.0: полей нет — читаем expiry/<имя>, как раньше.
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::create_dir_all(dir.path().join("expiry")).unwrap();
        std::fs::write(dir.path().join("expiry").join("alice"), "1893456000").unwrap();
        let old = client_from_json(r#"{"name":"alice","status_code":"active"}"#);
        assert_eq!(vpn.expiry_for(&old), model::Expiry::At(1893456000));
        let no_file = client_from_json(r#"{"name":"bob","status_code":"active"}"#);
        assert_eq!(vpn.expiry_for(&no_file), model::Expiry::Never);
    }

    #[tokio::test]
    #[serial]
    async fn backup_takes_path_from_json() {
        // Stub создаёт реальный файл по пути из JSON (BackupFile делает stat).
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("awg_backup_x.tar.gz");
        std::fs::write(&target, b"archive").unwrap();
        let target_str = target.to_string_lossy().to_string();
        let stub = format!(
            r#"#!/bin/sh
[ "$1" = backup ] || exit 1
echo '{{"command":"backup","ok":true,"path":"{}","size_bytes":7}}'
"#,
            target_str
        );
        let (dir2, vpn) = vpn_with_script(&stub);
        // BackupFile ищет файл по path из JSON; clients_dir тут dir2.path(),
        // но backup() использует путь из ответа, а не clients_dir.
        let _ = dir2;
        let bf = vpn.backup().await.unwrap();
        assert_eq!(bf.name, "awg_backup_x.tar.gz");
        assert_eq!(bf.size, 7);
        assert!(bf.path.ends_with("awg_backup_x.tar.gz"));
    }

    #[tokio::test]
    #[serial]
    async fn backup_error_envelope_is_script_failure() {
        // Инсталлер v6.3.13+: занятый путь архива — аварийный конверт без `path`.
        // BackupOut разбирает его с пустым path, и прежний код падал на stat,
        // выдавая «не удалось разобрать ответ» вместо причины.
        // Код выхода — как у настоящего инсталлера: аварийный конверт и exit 1.
        let stub = r#"#!/bin/sh
echo '{"command":"backup","ok":false,"error":"Путь бэкапа уже занят: /root/awg/backups/awg_backup_x.tar.gz. Уберите этот файл или повторите позже.","rc":1}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        match vpn.backup().await.unwrap_err() {
            crate::error::Error::ScriptFailed { code, stderr } => {
                assert_eq!(code, Some(1));
                assert!(stderr.contains("Путь бэкапа уже занят"), "{stderr}");
            }
            other => panic!("expected ScriptFailed, got {other:?}"),
        }
    }

    #[test]
    fn list_backups_sorted_and_filtered() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        let bdir = dir.path().join("backups");
        std::fs::create_dir_all(&bdir).unwrap();
        std::fs::write(bdir.join("awg_backup_a.tar.gz"), b"x").unwrap();
        std::fs::write(bdir.join("note.txt"), b"x").unwrap(); // должен быть отфильтрован
        let list = vpn.list_backups().unwrap();
        assert_eq!(list.len(), 1);
        assert!(list[0].name.ends_with(".tar.gz"));
    }

    #[tokio::test]
    #[serial]
    async fn check_returns_report_with_problems() {
        // check с ok:false (обнаружены проблемы) НЕ ошибка выполнения — возвращаем отчёт.
        let stub = r#"#!/bin/sh
echo '{"command":"check","ok":false,"service":{"unit":"awg-quick@awg0","active":false},"interface":{"name":"awg0","present":false},"port":{"number":0,"listening":false},"module":{"loaded":false},"clients":{"total":0},"firewall":{"ufw_active":false,"port_allowed":false}}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let report = vpn.check().await.unwrap();
        assert!(!report.ok);
        assert!(!report.service.active);
    }

    #[tokio::test]
    #[serial]
    async fn check_success_report() {
        let stub = r#"#!/bin/sh
echo '{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"mtu":1280,"addresses":["10.9.9.1/24"]},"port":{"number":39743,"listening":true},"module":{"loaded":true},"clients":{"total":5},"firewall":{"ufw_active":true,"port_allowed":true}}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let report = vpn.check().await.unwrap();
        assert!(report.ok);
        assert_eq!(report.clients.total, 5);
    }

    #[tokio::test]
    #[serial]
    async fn check_returns_error_on_fatal_envelope() {
        // P2.2: при фатальной ошибке (die до check_server) инсталлер возвращает
        // аварийный конверт {"ok":false,"error":...,"rc":N} без полей отчёта.
        // Без try_error_envelope он десериализуется в фиктивный отчёт (все defaults)
        // → бот показывает «сервис неактивен, 0 клиентов» как нормальный результат.
        let stub = r#"#!/bin/sh
echo '{"command":"check","ok":false,"error":"config not found","rc":1}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.check().await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ScriptFailed { code: Some(1), .. }),
            "expected ScriptFailed for fatal envelope, got {err:?}"
        );
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn diagnose_returns_output_even_on_problems() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\necho 'DIAG REPORT'\nexit 1\n");
        let out = vpn.diagnose().await.unwrap();
        assert!(out.contains("DIAG REPORT"));
    }

    #[tokio::test]
    #[serial] // гонка ETXTBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn diagnose_errors_on_empty_output() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 0\n");
        assert!(matches!(
            vpn.diagnose().await,
            Err(crate::error::Error::Parse(_))
        ));
    }

    #[tokio::test]
    #[serial] // гонка ETXBSY: параллельный fork удерживает write-fd чужого fake-скрипта до execve
    async fn regen_client_rejects_bad_name() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 0\n");
        assert!(vpn.regen_client("bad name;rm").await.is_err());
    }

    #[tokio::test]
    #[serial]
    async fn regen_all_no_clients_is_noop() {
        let stub = r#"#!/bin/sh
[ "$1" = regen ] || exit 1
echo '{"command":"regen","ok":true,"regenerated":0,"failed":0,"reset_routes":false,"results":[]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        // Теперь метод должен сигнализировать «нет клиентов» — см. изменение сигнатуры.
        let res = vpn.regen_all(false).await.unwrap();
        assert!(matches!(res, RegenAllOutcome::NoClients));
    }

    #[tokio::test]
    #[serial]
    async fn regen_all_success() {
        let stub = r#"#!/bin/sh
echo '{"command":"regen","ok":true,"regenerated":3,"failed":0,"reset_routes":false,"results":[{"name":"a","status":"regenerated"},{"name":"b","status":"regenerated"}]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let res = vpn.regen_all(false).await.unwrap();
        assert!(matches!(res, RegenAllOutcome::Done(n) if n == 3));
    }

    #[tokio::test]
    #[serial]
    async fn regen_all_partial_failure() {
        // Реальный инсталлер: partial (failed>0) → exit 1.
        let stub = r#"#!/bin/sh
echo '{"command":"regen","ok":false,"regenerated":1,"failed":1,"reset_routes":false,"results":[{"name":"a","status":"regenerated"},{"name":"b","status":"error"}]}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let res = vpn.regen_all(false).await.unwrap();
        assert!(matches!(res, RegenAllOutcome::Partial { ok: 1, failed: 1 }));
    }

    #[tokio::test]
    #[serial]
    async fn regen_all_success_via_json() {
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
echo '{"command":"regen","ok":true,"regenerated":2,"failed":0,"reset_routes":false,"results":[]}'
"#,
        );
        assert!(matches!(
            vpn.regen_all(false).await.unwrap(),
            RegenAllOutcome::Done(2)
        ));
    }

    #[tokio::test]
    #[serial]
    async fn regen_all_passes_reset_routes_flag() {
        const STUB2: &str = r#"#!/bin/sh
for a in "$@"; do
  if [ "$a" = "--reset-routes" ]; then
    echo '{"command":"regen","ok":true,"regenerated":1,"failed":0,"reset_routes":true,"results":[]}'
    exit 0
  fi
done
exit 1
"#;
        let (_d2, vpn2) = vpn_with_script(STUB2);
        assert!(matches!(
            vpn2.regen_all(true).await.unwrap(),
            RegenAllOutcome::Done(1)
        ));
    }

    #[tokio::test]
    #[serial]
    async fn restore_success() {
        let stub = r#"#!/bin/sh
echo '{"command":"restore","ok":true,"source":"/x.tar.gz","applied":true,"rolled_back":false,"restored":{"server_conf":true,"clients":3,"keys":true}}'
"#;
        let (dir, vpn) = vpn_with_script(stub);
        let bdir = dir.path().join("backups");
        std::fs::create_dir_all(&bdir).unwrap();
        let path = bdir.join("awg_backup_x.tar.gz");
        std::fs::write(&path, b"x").unwrap();
        vpn.restore_path(&path).await.unwrap();
    }

    #[tokio::test]
    #[serial]
    async fn restore_rolled_back_becomes_error() {
        // stub эмитит rolled_back=true → exit 1.
        let (dir, vpn) = vpn_with_script(
            r#"#!/bin/sh
echo '{"command":"restore","ok":false,"error":"boom","source":"/x.tar.gz","applied":false,"rolled_back":true}'
exit 1
"#,
        );
        let bdir = dir.path().join("backups");
        std::fs::create_dir_all(&bdir).unwrap();
        let path = bdir.join("awg_backup_x.tar.gz");
        std::fs::write(&path, b"x").unwrap();
        let err = vpn.restore_path(&path).await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::RestoreRolledBack),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn restore_incomplete_rollback_is_distinct_error() {
        // Инсталлер v5.37.1: rollback_complete:false — откат выполнен, но
        // часть файлов из снимка не вернулась; «конфиг откачен» было бы ложью.
        let (dir, vpn) = vpn_with_script(
            r#"#!/bin/sh
echo '{"command":"restore","ok":false,"error":"boom","source":"/x.tar.gz","applied":false,"rolled_back":true,"rollback_complete":false,"rc":1}'
exit 1
"#,
        );
        let bdir = dir.path().join("backups");
        std::fs::create_dir_all(&bdir).unwrap();
        let path = bdir.join("awg_backup_x.tar.gz");
        std::fs::write(&path, b"x").unwrap();
        let err = vpn.restore_path(&path).await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::RestoreRollbackIncomplete),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn restore_complete_rollback_stays_rolled_back() {
        // rollback_complete:true (v5.37.1) — прежний исход.
        let (dir, vpn) = vpn_with_script(
            r#"#!/bin/sh
echo '{"command":"restore","ok":false,"error":"boom","source":"/x.tar.gz","applied":false,"rolled_back":true,"rollback_complete":true,"rc":1}'
exit 1
"#,
        );
        let bdir = dir.path().join("backups");
        std::fs::create_dir_all(&bdir).unwrap();
        let path = bdir.join("awg_backup_x.tar.gz");
        std::fs::write(&path, b"x").unwrap();
        let err = vpn.restore_path(&path).await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::RestoreRolledBack),
            "got {err:?}"
        );
    }

    #[test]
    fn bot_backups_dir_is_awgram_subdir() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        assert_eq!(vpn.backups_dir(), dir.path().join("backups"));
        assert_eq!(
            vpn.bot_backups_dir(),
            dir.path().join("backups").join("awgram")
        );
    }

    #[test]
    fn list_backups_ignores_awgram_subdir() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        let sub = dir.path().join("backups").join("awgram");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("awgram_backup_t.tar.gz"), b"x").unwrap();
        std::fs::write(dir.path().join("backups").join("awg_backup_a.tar.gz"), b"x").unwrap();
        let names: Vec<_> = vpn
            .list_backups()
            .unwrap()
            .into_iter()
            .map(|b| b.name)
            .collect();
        assert_eq!(names, vec!["awg_backup_a.tar.gz"]);
    }

    #[tokio::test]
    #[serial]
    async fn modify_passes_param_and_value() {
        // Stub проверяет argv: modify <name> <param> <value> --json
        const STUB: &str = r#"#!/bin/sh
[ "$1" = modify ] || exit 1
[ "$2" = alice ] && [ "$3" = PersistentKeepalive ] && [ "$4" = 25 ] || exit 1
echo '{"command":"modify","ok":true,"name":"alice","param":"PersistentKeepalive","value":"25"}'
"#;
        let (_d, vpn) = vpn_with_script(STUB);
        let out = vpn
            .modify("alice", validate::ModifyParam::Keepalive, "25")
            .await
            .unwrap();
        assert_eq!(out.param, "PersistentKeepalive");
        assert_eq!(out.value, "25");
    }

    #[tokio::test]
    #[serial]
    async fn modify_returns_error_on_failure_envelope() {
        // Отказ modify (v5.35.0+: HPK против AWG_PROTOCOL, небезопасный I1–I5,
        // не удалось убрать .png/.vpnuri) приходит аварийным конвертом.
        // Без проверки он десериализуется в ModifyOut с пустыми полями,
        // и бот рапортует «готово», хотя .conf не изменён.
        let stub = r#"#!/bin/sh
echo '{"command":"modify","ok":false,"error":"HeaderProtectionKey mismatch","rc":1}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn
            .modify("alice", validate::ModifyParam::Dns, "1.1.1.1")
            .await
            .unwrap_err();
        match err {
            crate::error::Error::ScriptFailed { code, stderr } => {
                assert_eq!(code, Some(1));
                assert!(stderr.contains("HeaderProtectionKey"), "{stderr}");
            }
            other => panic!("expected ScriptFailed, got {other:?}"),
        }
    }

    #[tokio::test]
    #[serial]
    async fn modify_rejects_bad_name() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 1\n");
        assert!(vpn
            .modify("bad name;rm", validate::ModifyParam::Dns, "1.1.1.1")
            .await
            .is_err());
    }

    #[tokio::test]
    #[serial]
    async fn restart_returns_active_true() {
        let stub = r#"#!/bin/sh
[ "$1" = restart ] || exit 1
echo '{"command":"restart","ok":true,"unit":"awg-quick@awg0","active":true}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let out = vpn.restart().await.unwrap();
        assert!(out.active);
    }

    #[tokio::test]
    #[serial]
    async fn repair_module_returns_rc_code() {
        // Реальный инсталлер: rc=2 (требуется перезагрузка) → exit 1,
        // но JSON печатается в stdout и парсится независимо от exit code.
        let stub = r#"#!/bin/sh
[ "$1" = repair-module ] || exit 1
echo '{"command":"repair-module","ok":true,"module_loaded":true,"service_active":true,"rc":2}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let rc = vpn.repair_module().await.unwrap();
        assert_eq!(rc, 2);
    }

    #[tokio::test]
    #[serial]
    async fn repair_module_helper_path_module_down_is_rc_1() {
        // Инсталлер v5.37.1, путь через помощник: модуль не загрузился →
        // service_active:null (сервис не проверялся), rc:1, exit 1.
        let stub = r#"#!/bin/sh
[ "$1" = repair-module ] || exit 1
echo '{"command":"repair-module","ok":false,"module_loaded":false,"service_active":null,"rc":1,"helper":"current","path":"helper","repair_rc":1,"finish_rc":null,"status_complete":true,"packages":"empty","source":"base","fix_disabled":false,"kernels_without_module":[],"unfinished_without_module":[],"kernels_unknown":[],"running_module_on_disk":false,"running_headers":"ok"}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let rc = vpn.repair_module().await.unwrap();
        assert_eq!(rc, 1);
    }

    #[tokio::test]
    #[serial]
    async fn repair_module_refusal_envelope_surfaces_script_error() {
        // Инсталлер v5.37.1: отказ до ремонта — факты null, причина в error.
        let stub = r#"#!/bin/sh
[ "$1" = repair-module ] || exit 1
echo '{"command":"repair-module","ok":false,"module_loaded":null,"service_active":null,"rc":null,"helper":"broken","path":"refused","repair_rc":null,"finish_rc":null,"status_complete":null,"packages":null,"source":null,"fix_disabled":null,"kernels_without_module":null,"unfinished_without_module":null,"kernels_unknown":null,"running_module_on_disk":null,"running_headers":null,"error":"помощник модуля не отвечает как ожидалось"}'
exit 1
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let err = vpn.repair_module().await.unwrap_err();
        match err {
            crate::error::Error::ScriptFailed { stderr, .. } => {
                assert_eq!(stderr, "помощник модуля не отвечает как ожидалось");
            }
            other => panic!("got {other:?}"),
        }
    }

    #[tokio::test]
    #[serial]
    async fn capacity_free_is_total_minus_server_minus_clients() {
        // /24 → 254 usable; 3 клиента → free = 254 − 1 − 3 = 250
        let stub = r#"#!/bin/sh
case "$1" in
  check) echo '{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"mtu":1280,"addresses":["10.9.9.1/24","fd00::1/64"]},"port":{"number":39743,"listening":true},"module":{"loaded":true},"clients":{"total":3},"firewall":{"ufw_active":true,"port_allowed":true}}' ;;
  list)  echo '[{"name":"a","status_code":"active"},{"name":"b","status_code":"active"},{"name":"c","status_code":"active"}]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let cap = vpn.capacity().await.unwrap();
        assert_eq!(cap.total, 254);
        assert_eq!(cap.free, 250);
    }

    #[tokio::test]
    #[serial]
    async fn capacity_small_subnet_29() {
        // /29 → 6 usable; 1 клиент → free = 6 − 1 − 1 = 4
        let stub = r#"#!/bin/sh
case "$1" in
  check) echo '{"ok":true,"interface":{"name":"awg0","present":true,"addresses":["10.8.0.1/29"]},"service":{"active":true},"port":{"listening":true},"module":{"loaded":true},"clients":{"total":1},"firewall":{"ufw_active":true,"port_allowed":true}}' ;;
  list)  echo '[{"name":"a","status_code":"active"}]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let cap = vpn.capacity().await.unwrap();
        assert_eq!(cap.total, 6);
        assert_eq!(cap.free, 4);
    }

    #[tokio::test]
    #[serial]
    async fn capacity_uses_check_clients_total_without_calling_list() {
        // Кол-во существующих берётся из check.clients.total — отдельный вызов
        // list не нужен (и его отказ не должен ронять capacity).
        let stub = r#"#!/bin/sh
case "$1" in
  check) echo '{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"mtu":1280,"addresses":["10.9.9.1/24","fd00::1/64"]},"port":{"number":39743,"listening":true},"module":{"loaded":true},"clients":{"total":3},"firewall":{"ufw_active":true,"port_allowed":true}}' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let cap = vpn.capacity().await.unwrap();
        assert_eq!(cap.total, 254);
        assert_eq!(cap.free, 250);
    }

    #[tokio::test]
    #[serial]
    async fn capacity_errors_when_no_ipv4_address() {
        // только IPv6 → не можем посчитать v4-пул
        let stub = r#"#!/bin/sh
case "$1" in
  check) echo '{"ok":true,"interface":{"name":"awg0","present":true,"addresses":["fd00::1/64"]},"service":{"active":true},"port":{"listening":true},"module":{"loaded":true},"clients":{"total":0},"firewall":{"ufw_active":true,"port_allowed":true}}' ;;
  list)  echo '[]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        assert!(vpn.capacity().await.is_err());
    }

    #[tokio::test]
    #[serial]
    async fn capacity_errors_when_addresses_empty() {
        let stub = r#"#!/bin/sh
case "$1" in
  check) echo '{"ok":true,"interface":{"name":"awg0","present":false,"addresses":[]},"service":{"active":false},"port":{"listening":false},"module":{"loaded":false},"clients":{"total":0},"firewall":{"ufw_active":false,"port_allowed":false}}' ;;
  list)  echo '[]' ;;
  *) exit 1 ;;
esac
"#;
        let (_d, vpn) = vpn_with_script(stub);
        assert!(vpn.capacity().await.is_err());
    }

    #[tokio::test]
    #[serial]
    async fn add_many_collects_created_and_skipped() {
        // 3 имени: 2 created, 1 exists → BulkResult{created:2, skipped:1}
        let dir = tempfile::tempdir().unwrap();
        let vpnuri_path = dir.path().join("a.vpnuri");
        let vpnuri_str = vpnuri_path.to_string_lossy().to_string();
        std::fs::write(&vpnuri_path, "vpn://x\n").unwrap();
        let stub = format!(
            r#"#!/bin/sh
[ "$1" = add ] || exit 1
echo '{{"command":"add","ok":true,"added":2,"failed":1,"applied":true,"results":[{{"name":"a","status":"created","conf":"/tmp/a.conf","qr":null,"vpnuri":"{vpnuri_str}"}},{{"name":"b","status":"created","conf":"/tmp/b.conf","qr":null,"vpnuri":null}},{{"name":"c","status":"exists"}}]}}'
"#,
        );
        let script_path = dir.path().join("stub.sh");
        std::fs::write(&script_path, &stub).unwrap();
        let mut perm = std::fs::metadata(&script_path).unwrap().permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(&script_path, perm).unwrap();
        let vpn = Vpn {
            script: script_path,
            sudo_prefix: String::new(),
            timeout_secs: 5,
            clients_dir: dir.path().to_path_buf(),
            add_allowed_ips: AtomicU8::new(CAP_UNKNOWN),
            add_no_psk: AtomicU8::new(CAP_UNKNOWN),
            v6_sink: AtomicU8::new(CAP_UNKNOWN),
            caps: tokio::sync::OnceCell::new(),
            caps_failed_at: std::sync::Mutex::new(None),
            roster: tokio::sync::Mutex::new(()),
        };
        let res = vpn
            .add_many(
                &["a".to_string(), "b".to_string(), "c".to_string()],
                None,
                false,
            )
            .await
            .unwrap();
        assert_eq!(res.created.len(), 2);
        assert_eq!(res.created[0].name, "a");
        assert_eq!(res.created[0].uri, "vpn://x");
        assert_eq!(res.skipped.len(), 1);
        assert_eq!(res.skipped[0].name, "c");
        assert_eq!(res.skipped[0].reason, crate::vpn::model::SkipReason::Exists);
    }

    #[tokio::test]
    #[serial]
    async fn add_many_all_created_no_skipped() {
        let stub = r#"#!/bin/sh
[ "$1" = add ] || exit 1
echo '{"command":"add","ok":true,"added":2,"failed":0,"applied":true,"results":[{"name":"a","status":"created","conf":"/tmp/a.conf"},{"name":"b","status":"created","conf":"/tmp/b.conf"}]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        let res = vpn
            .add_many(&["a".to_string(), "b".to_string()], None, false)
            .await
            .unwrap();
        assert_eq!(res.created.len(), 2);
        assert!(res.skipped.is_empty());
    }

    #[tokio::test]
    #[serial]
    async fn add_many_passes_expires_and_psk_flags() {
        const STUB: &str = r#"#!/bin/sh
[ "$1" = add ] || exit 1
psk=0; exp=0
for a in "$@"; do
  case "$a" in --psk) psk=1 ;; --expires=*) exp=1 ;; esac
done
[ "$psk" = 1 ] && [ "$exp" = 1 ] || exit 1
echo '{"ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"a","status":"created","conf":"/tmp/a.conf"}]}'
"#;
        let (_d, vpn) = vpn_with_script(STUB);
        assert!(vpn
            .add_many(&["a".to_string()], Some("30d"), true)
            .await
            .is_ok());
    }

    #[tokio::test]
    #[serial]
    async fn add_many_rejects_bad_name_before_running() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\necho should-not-run 1>&2\nexit 1\n");
        let err = vpn
            .add_many(&["bad name;rm".to_string()], None, false)
            .await
            .unwrap_err();
        assert!(matches!(err, crate::error::Error::Parse(_)));
    }

    #[tokio::test]
    #[serial]
    async fn add_many_errors_on_empty_results() {
        let stub = r#"#!/bin/sh
[ "$1" = add ] || exit 1
echo '{"ok":true,"added":0,"failed":0,"applied":false,"results":[]}'
"#;
        let (_d, vpn) = vpn_with_script(stub);
        assert!(vpn.add_many(&["a".to_string()], None, false).await.is_err());
    }

    #[test]
    fn client_allowed_ips_reads_value_from_conf() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(
            dir.path().join("alice.conf"),
            "[Interface]\nPrivateKey = x\n\n[Peer]\nAllowedIPs = 10.0.0.0/8, 192.168.0.0/16\nEndpoint = h:1\n",
        )
        .unwrap();
        assert_eq!(
            vpn.client_allowed_ips("alice").unwrap(),
            "10.0.0.0/8, 192.168.0.0/16"
        );
    }

    #[test]
    fn client_endpoint_v4_reads_ipv4_from_conf() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(
            dir.path().join("alice.conf"),
            "[Interface]\nPrivateKey = x\n\n[Peer]\nAllowedIPs = 10.0.0.0/8\nEndpoint = 203.0.113.7:51820\n",
        )
        .unwrap();
        assert_eq!(
            vpn.client_endpoint_v4("alice"),
            Some(std::net::Ipv4Addr::new(203, 0, 113, 7))
        );
    }

    #[test]
    fn client_endpoint_v4_none_for_hostname_or_missing() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(
            dir.path().join("alice.conf"),
            "[Peer]\nEndpoint = vpn.example.com:51820\n",
        )
        .unwrap();
        assert!(vpn.client_endpoint_v4("alice").is_none());
        std::fs::write(
            dir.path().join("bob.conf"),
            "[Peer]\nAllowedIPs = 10.0.0.0/8\n",
        )
        .unwrap();
        assert!(vpn.client_endpoint_v4("bob").is_none());
        assert!(vpn.client_endpoint_v4("carol").is_none());
        assert!(vpn.client_endpoint_v4("../etc/passwd").is_none());
    }

    #[test]
    fn client_conf_values_read_from_clients_subdir() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        let sub = dir.path().join("clients");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(
            sub.join("alice.conf"),
            "[Peer]\nAllowedIPs = 10.0.0.0/8\nEndpoint = 203.0.113.7:51820\n",
        )
        .unwrap();
        assert_eq!(vpn.client_allowed_ips("alice").unwrap(), "10.0.0.0/8");
        assert_eq!(
            vpn.client_endpoint_v4("alice"),
            Some(std::net::Ipv4Addr::new(203, 0, 113, 7))
        );
    }

    #[test]
    fn client_allowed_ips_none_when_absent_or_empty() {
        let (dir, vpn) = vpn_with_script("#!/bin/sh\n");
        std::fs::write(dir.path().join("alice.conf"), "[Peer]\nEndpoint = h:1\n").unwrap();
        assert!(vpn.client_allowed_ips("alice").is_none());
        std::fs::write(dir.path().join("bob.conf"), "[Peer]\nAllowedIPs =\n").unwrap();
        assert!(vpn.client_allowed_ips("bob").is_none());
        // Файла нет вовсе.
        assert!(vpn.client_allowed_ips("carol").is_none());
        // Имя с обходом каталога не должно читать ничего постороннего.
        assert!(vpn.client_allowed_ips("../etc/passwd").is_none());
    }

    #[tokio::test]
    #[serial]
    async fn vpn_subnet_takes_network_of_interface_address() {
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
echo '{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"addresses":["10.9.9.1/24"]},"port":{"number":1,"proto":"udp","listening":true},"module":{"loaded":true},"clients":{"total":0},"firewall":{"ufw_active":false,"port_allowed":false}}'
"#,
        );
        assert_eq!(vpn.vpn_subnet().await.unwrap(), "10.9.9.0/24");
    }

    #[tokio::test]
    #[serial]
    async fn vpn_subnet_none_when_check_fails() {
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 1\n");
        assert!(vpn.vpn_subnet().await.is_none());
    }

    // --- add --allowed-ips (Issue #253 апстрима) и откат на старый путь ---

    /// Скрипт «нового» инсталлера: справка перечисляет --allowed-ips, add
    /// подтверждает получение флага в имени созданного клиента.
    fn new_installer_stub() -> String {
        r#"#!/bin/sh
case "$1" in
  --help) echo "  --psk                 сгенерировать PresharedKey"; echo "  --allowed-ips=СПИСОК  индивидуальные AllowedIPs клиента"; exit 0 ;;
esac
aip=""
for a in "$@"; do
  case "$a" in --allowed-ips=*) aip="${a#--allowed-ips=}" ;; esac
done
echo "{\"command\":\"add\",\"ok\":true,\"added\":1,\"failed\":0,\"applied\":true,\"results\":[{\"name\":\"alice\",\"status\":\"created\",\"conf\":\"/tmp/alice.conf\",\"qr\":null,\"vpnuri\":null,\"allowed_ips\":\"$aip, fddd:2c4:2c4:2c4::/64\"}]}"
"#
        .to_string()
    }

    /// Скрипт «старого» инсталлера: справки без флага, а на неизвестную опцию
    /// печатает аварийный конверт с command:"help" и НИЧЕГО не создаёт.
    fn old_installer_stub() -> String {
        r#"#!/bin/sh
case "$1" in
  --help) echo "  --psk                 сгенерировать PresharedKey"; exit 0 ;;
esac
for a in "$@"; do
  case "$a" in
    --allowed-ips=*) echo '{"command":"help","ok":false,"error":"invalid usage (unknown option or command)","rc":1}'; exit 1 ;;
  esac
done
echo '{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"alice","status":"created","conf":"/tmp/alice.conf","qr":null,"vpnuri":null}]}'
"#
        .to_string()
    }

    #[tokio::test]
    #[serial]
    async fn supports_add_allowed_ips_reads_script_help() {
        let (_d, vpn) = vpn_with_script(&new_installer_stub());
        assert!(vpn.supports_add_allowed_ips().await);
        let (_d2, old) = vpn_with_script(&old_installer_stub());
        assert!(!old.supports_add_allowed_ips().await);
    }

    #[test]
    fn parse_script_version_reads_help_header() {
        for (help, want) in [
            (
                "\nСкрипт управления AmneziaWG (v5.37.0)\n====",
                Some((5, 37, 0)),
            ),
            (
                "Скрипт управления AmneziaWG 2.0 (v5.21.0)",
                Some((5, 21, 0)),
            ),
            ("AmneziaWG management script (v5.36.2)", Some((5, 36, 2))),
            ("  --psk   сгенерировать PresharedKey", None),
        ] {
            assert_eq!(parse_script_version(help), want, "{help}");
        }
    }

    fn help_stub(version: &str) -> String {
        format!(
            "#!/bin/sh\n[ \"$1\" = --help ] || exit 1\necho 'Скрипт управления AmneziaWG (v{version})'\necho '  --allowed-ips=СПИСОК'\n"
        )
    }

    #[tokio::test]
    #[serial]
    async fn v6_route_is_sink_from_5_36_2() {
        use validate::V6Route;
        for (version, want) in [
            ("5.36.1", V6Route::All),
            ("5.36.2", V6Route::Sink),
            ("5.37.0", V6Route::Sink),
            ("6.0.0", V6Route::Sink),
        ] {
            let (_d, vpn) = vpn_with_script(&help_stub(version));
            assert_eq!(vpn.v6_route().await, want, "{version}");
        }
        // Справка без номера версии (или не прочиталась) — прежний ::/0.
        let (_d, vpn) = vpn_with_script(&old_installer_stub());
        assert_eq!(vpn.v6_route().await, V6Route::All);
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 1\n");
        assert_eq!(vpn.v6_route().await, V6Route::All);
    }

    #[tokio::test]
    #[serial]
    async fn probe_help_keeps_allowed_ips_downgrade() {
        // После отказа скрипта флаг сброшен в CAP_NO; вопрос о стоке снова
        // читает справку, но не должен вернуть флаг обратно.
        let (_d, vpn) = vpn_with_script(&help_stub("5.37.0"));
        vpn.add_allowed_ips.store(CAP_NO, Ordering::Relaxed);
        assert_eq!(vpn.v6_route().await, validate::V6Route::Sink);
        assert!(!vpn.supports_add_allowed_ips().await);
    }

    #[tokio::test]
    #[serial]
    async fn add_client_passes_allowed_ips_when_supported() {
        let (_d, vpn) = vpn_with_script(&new_installer_stub());
        let out = vpn
            .add_client("alice", None, false, Some("10.0.0.0/8, 192.168.0.0/16"))
            .await
            .unwrap();
        assert!(
            out.routes_applied,
            "флаг поддержан — маршруты ставит сам add"
        );
        assert_eq!(out.res.name, "alice");
    }

    #[tokio::test]
    #[serial]
    async fn add_client_returns_applied_allowed_ips_from_reply() {
        // Значение берётся из ответа скрипта, а не из нашего аргумента: на
        // dual-stack сервере инсталлер дописывает IPv6-часть.
        let (_d, vpn) = vpn_with_script(&new_installer_stub());
        let out = vpn
            .add_client("alice", None, false, Some("10.0.0.0/8"))
            .await
            .unwrap();
        assert_eq!(
            out.res.allowed_ips.as_deref(),
            Some("10.0.0.0/8, fddd:2c4:2c4:2c4::/64")
        );
    }

    #[tokio::test]
    #[serial]
    async fn add_client_falls_back_on_old_installer() {
        // Старый скрипт отвергает аргументы, клиента не создаёт — бот обязан
        // повторить обычным add и сказать, что маршруты ещё не применены.
        let (_d, vpn) = vpn_with_script(&old_installer_stub());
        let out = vpn
            .add_client("alice", None, false, Some("10.0.0.0/8"))
            .await
            .unwrap();
        assert!(!out.routes_applied);
        assert_eq!(out.res.name, "alice");
        assert_eq!(out.res.allowed_ips, None, "старый ответ без поля");
    }

    #[tokio::test]
    #[serial]
    async fn add_client_without_routes_never_probes_flag() {
        // Маршруты не заданы, PSK запрошен — справку спрашивать незачем,
        // лишний запуск скрипта на каждое создание не нужен. (Без PSK
        // справка нужна: от неё зависит `--no-psk`.)
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
case "$1" in
  --help) echo "справку спрашивать не должны" >&2; exit 1 ;;
esac
echo '{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"alice","status":"created","conf":"/tmp/alice.conf"}]}'
"#,
        );
        let out = vpn.add_client("alice", None, true, None).await.unwrap();
        assert!(!out.routes_applied);
        assert_eq!(
            vpn.add_allowed_ips.load(Ordering::Relaxed),
            CAP_UNKNOWN,
            "кэш возможности не должен трогаться"
        );
    }

    #[tokio::test]
    #[serial]
    async fn add_client_rejects_bad_allowed_ips_before_running() {
        let (_d, vpn) = vpn_with_script(&new_installer_stub());
        let err = vpn
            .add_client("alice", None, false, Some("10.0.0.0/8; rm -rf /"))
            .await
            .unwrap_err();
        assert!(matches!(err, crate::error::Error::Parse(_)), "{err:?}");
    }

    #[tokio::test]
    #[serial]
    async fn add_many_clients_passes_flag_and_falls_back() {
        let names = vec!["a".to_string(), "b".to_string()];
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
case "$1" in
  --help) echo "  --allowed-ips=СПИСОК  индивидуальные AllowedIPs"; exit 0 ;;
esac
echo '{"command":"add","ok":true,"added":2,"failed":0,"applied":true,"results":[{"name":"a","status":"created","conf":"/tmp/a.conf"},{"name":"b","status":"created","conf":"/tmp/b.conf"}]}'
"#,
        );
        let out = vpn
            .add_many_clients(&names, None, false, Some("10.0.0.0/8"))
            .await
            .unwrap();
        assert!(out.routes_applied);
        assert_eq!(out.res.created.len(), 2);
        assert_eq!(out.res.created[0].allowed_ips, None, "ответ без поля");

        let (_d2, old) = vpn_with_script(
            r#"#!/bin/sh
case "$1" in
  --help) echo "  --psk  PresharedKey"; exit 0 ;;
esac
echo '{"command":"add","ok":true,"added":2,"failed":0,"applied":true,"results":[{"name":"a","status":"created","conf":"/tmp/a.conf"},{"name":"b","status":"created","conf":"/tmp/b.conf"}]}'
"#,
        );
        let out = old
            .add_many_clients(&names, None, false, Some("10.0.0.0/8"))
            .await
            .unwrap();
        assert!(!out.routes_applied, "старый скрипт — маршруты не применены");
        assert_eq!(out.res.created.len(), 2);
    }

    #[tokio::test]
    #[serial]
    async fn add_many_returns_applied_allowed_ips_per_client() {
        let names = vec!["a".to_string(), "b".to_string()];
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
case "$1" in
  --help) echo "  --allowed-ips=СПИСОК  индивидуальные AllowedIPs"; exit 0 ;;
esac
echo '{"command":"add","ok":true,"added":2,"failed":0,"applied":true,"results":[{"name":"a","status":"created","conf":"/tmp/a.conf","allowed_ips":"10.0.0.0/8, ::/0"},{"name":"b","status":"created","conf":"/tmp/b.conf","allowed_ips":"10.0.0.0/8, ::/0"}]}'
"#,
        );
        let out = vpn
            .add_many_clients(&names, None, false, Some("10.0.0.0/8"))
            .await
            .unwrap();
        assert_eq!(
            out.res.created[1].allowed_ips.as_deref(),
            Some("10.0.0.0/8, ::/0")
        );
    }

    // --- add --no-psk (инсталлер v6.3.0+: PSK у нового клиента по умолчанию) ---

    /// Скрипт инсталлера v6.3.0+: справка перечисляет `--no-psk`, а `add`
    /// отвечает именем клиента, по которому видно, какой флаг PSK пришёл.
    /// `--psk` и `--no-psk` вместе — ошибка, как в апстриме.
    const PSK_DEFAULT_STUB: &str = r#"#!/bin/sh
case "$1" in
  --help) echo "  --psk                 (только для add) PresharedKey клиенту"; echo "  --no-psk              (только для add) создать клиента без PresharedKey"; exit 0 ;;
esac
psk=0; nopsk=0; n=0
for a in "$@"; do
  case "$a" in --psk) psk=1 ;; --no-psk) nopsk=1 ;; --*|add) ;; *) n=$((n+1)) ;; esac
done
[ "$psk$nopsk" = 11 ] && exit 1
res=""; i=0
while [ "$i" -lt "$n" ]; do
  [ -n "$res" ] && res="$res,"
  res="$res{\"name\":\"psk${psk}nopsk${nopsk}\",\"status\":\"created\",\"conf\":\"/tmp/c.conf\"}"
  i=$((i+1))
done
echo "{\"command\":\"add\",\"ok\":true,\"added\":$n,\"failed\":0,\"applied\":true,\"results\":[$res]}"
"#;

    #[tokio::test]
    #[serial]
    async fn add_without_psk_sends_no_psk_when_script_knows_it() {
        // С v6.3.0 `add` без флагов выдаёт PSK: выбор «без PSK» обязан уйти
        // явным `--no-psk`, иначе кнопка в боте ничего не значит.
        let (_d, vpn) = vpn_with_script(PSK_DEFAULT_STUB);
        let res = vpn.add("alice", None, false).await.unwrap();
        assert_eq!(res.name, "psk0nopsk1");
        // С PSK — как раньше, `--psk`; оба флага вместе скрипт отвергает.
        let res = vpn.add("alice", None, true).await.unwrap();
        assert_eq!(res.name, "psk1nopsk0");
    }

    #[tokio::test]
    #[serial]
    async fn add_many_without_psk_sends_no_psk_when_script_knows_it() {
        let names = vec!["a".to_string(), "b".to_string()];
        let (_d, vpn) = vpn_with_script(PSK_DEFAULT_STUB);
        let res = vpn.add_many(&names, None, false).await.unwrap();
        assert_eq!(res.created.len(), 2);
        assert_eq!(res.created[0].name, "psk0nopsk1");
        let res = vpn.add_many(&names, None, true).await.unwrap();
        assert_eq!(res.created[0].name, "psk1nopsk0");
    }

    #[tokio::test]
    #[serial]
    async fn add_without_psk_sends_no_flag_to_old_installer() {
        // До v6.3.0 флага `--no-psk` нет, а клиент без `--psk` и так без PSK:
        // неизвестная опция уронила бы создание.
        let (_d, vpn) = vpn_with_script(
            r#"#!/bin/sh
case "$1" in
  --help) echo "  --psk                 (только для add) сгенерировать PresharedKey для клиента"; exit 0 ;;
esac
for a in "$@"; do
  case "$a" in
    --no-psk) echo '{"command":"help","ok":false,"error":"invalid usage (unknown option or command)","rc":1}'; exit 1 ;;
  esac
done
echo '{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"alice","status":"created","conf":"/tmp/alice.conf"}]}'
"#,
        );
        assert_eq!(vpn.add("alice", None, false).await.unwrap().name, "alice");
        assert_eq!(vpn.add_no_psk.load(Ordering::Relaxed), CAP_NO);
    }

    #[tokio::test]
    #[serial]
    async fn add_retries_without_no_psk_when_script_rejects_it() {
        // Справка обещала `--no-psk`, а разбор аргументов его не принял:
        // клиента скрипт не создал, повтор без флага безопасен.
        const STUB: &str = r#"#!/bin/sh
case "$1" in
  --help) echo "  --no-psk              создать клиента без PresharedKey"; exit 0 ;;
esac
for a in "$@"; do
  case "$a" in
    --no-psk) echo '{"command":"help","ok":false,"error":"invalid usage (unknown option or command)","rc":1}'; exit 1 ;;
  esac
done
echo '{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"alice","status":"created","conf":"/tmp/alice.conf"}]}'
"#;
        let (_d, vpn) = vpn_with_script(STUB);
        assert_eq!(vpn.add("alice", None, false).await.unwrap().name, "alice");
        assert_eq!(
            vpn.add_no_psk.load(Ordering::Relaxed),
            CAP_NO,
            "отказ запоминается — второй раз флаг не шлём"
        );
        let (_d, vpn) = vpn_with_script(STUB);
        let res = vpn
            .add_many(&["alice".to_string()], None, false)
            .await
            .unwrap();
        assert_eq!(res.created.len(), 1);
    }

    #[tokio::test]
    #[serial]
    async fn capability_probe_failure_is_not_cached() {
        // Справка не запустилась — это временный сбой, а не приговор флагу.
        let (_d, vpn) = vpn_with_script("#!/bin/sh\nexit 127\n");
        assert!(!vpn.supports_add_allowed_ips().await);
        assert_eq!(
            vpn.add_allowed_ips.load(Ordering::Relaxed),
            CAP_UNKNOWN,
            "сбой запуска не должен попадать в кэш"
        );
    }

    /// Заглушка: пишет argv (по строке на вызов) в `argv.log` и печатает `json`.
    fn argv_stub(json: &str) -> String {
        format!(
            "#!/bin/sh\necho \"$*\" >> \"$(dirname \"$0\")/argv.log\"\ncat <<'EOF'\n{json}\nEOF\n"
        )
    }

    fn argv_log(d: &tempfile::TempDir) -> String {
        std::fs::read_to_string(d.path().join("argv.log")).unwrap_or_default()
    }

    #[test]
    fn classify_refusal_maps_known_errors() {
        use crate::error::Refusal as R;
        let cases = [
            ("client already exists", R::NameTaken),
            ("files of the new name already exist", R::NameTaken),
            ("client files are in both folders", R::BothFolders),
            ("client has no expiry", R::NoExpiry),
            ("expiry unreadable", R::ExpiryUnreadable),
            ("expiry written, cron not installed", R::CronMissing),
            ("config locked", R::ConfigBusy),
            ("config lock timeout", R::ConfigBusy),
            ("cannot open config lock", R::ConfigBusy),
            ("port busy", R::PortBusy),
            ("invalid port", R::PortInvalid),
            ("restart on the new port failed, rolled back", R::RolledBack),
            (
                "start with the new exit address failed, rollback incomplete",
                R::RollbackIncomplete,
            ),
            (
                "rename failed, rollback incomplete: /root/awg/bob.conf /root/awg/keys/bob.private",
                R::RollbackIncomplete,
            ),
            (
                "rename failed, rolled back: /root/awg/bob.conf",
                R::RolledBack,
            ),
            ("exit address not on an interface", R::ExitNotOnInterface),
            ("exit address equals entry address", R::ExitEqualsEntry),
            ("exit address with IPv6 tunnel", R::ExitWithIpv6),
            ("invalid exit address", R::ExitInvalid),
            (
                "list of Russian networks not downloaded",
                R::BlockRuNotDownloaded,
            ),
            ("block-ru is off", R::BlockRuOff),
            ("block-ru lock busy", R::BlockRuBusy),
            ("block-ru removed incompletely", R::BlockRuIncomplete),
        ];
        for (text, want) in cases {
            assert_eq!(classify_refusal(text), Some(want), "{text}");
        }
        assert_eq!(classify_refusal("rename failed, nothing changed"), None);
    }

    #[tokio::test]
    #[serial]
    async fn rename_passes_yes_and_json() {
        let stub = argv_stub(
            r#"{"command":"rename","ok":true,"old":"alice","new":"bob","conf":"/c/bob.conf","qr":null,"vpnuri":null,"expires_at":null,"expires_at_error":null}"#,
        );
        let (d, vpn) = vpn_with_script(&stub);
        let out = vpn.rename("alice", "bob").await.unwrap();
        assert_eq!(out.new, "bob");
        assert_eq!(argv_log(&d).trim(), "rename alice bob --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn rename_name_taken_is_refused() {
        let stub =
            argv_stub(r#"{"command":"rename","ok":false,"error":"client already exists","rc":1}"#);
        let (_d, vpn) = vpn_with_script(&stub);
        let err = vpn.rename("alice", "bob").await.unwrap_err();
        assert!(
            matches!(
                err,
                crate::error::Error::Refused(crate::error::Refusal::NameTaken)
            ),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn rename_client_not_found_names_old() {
        let stub =
            argv_stub(r#"{"command":"rename","ok":false,"error":"client not found","rc":1}"#);
        let (_d, vpn) = vpn_with_script(&stub);
        let err = vpn.rename("alice", "bob").await.unwrap_err();
        assert!(
            matches!(&err, crate::error::Error::ClientNotFound(n) if n == "alice"),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn unknown_error_stays_script_failed() {
        let stub = argv_stub(r#"{"command":"rename","ok":false,"error":"boom","rc":1}"#);
        let (_d, vpn) = vpn_with_script(&stub);
        let err = vpn.rename("alice", "bob").await.unwrap_err();
        assert!(
            matches!(err, crate::error::Error::ScriptFailed { code: Some(1), .. }),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn expiry_extend_args() {
        let stub = argv_stub(
            r#"{"command":"expiry","ok":true,"name":"alice","action":"extend","expires_at":1900000000,"expires_at_error":null,"previous":null,"changed":true}"#,
        );
        let (d, vpn) = vpn_with_script(&stub);
        let out = vpn
            .expiry("alice", ExpiryOp::Extend("30d".into()))
            .await
            .unwrap();
        assert_eq!(out.action, "extend");
        assert_eq!(argv_log(&d).trim(), "expiry alice extend 30d --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn expiry_clear_args() {
        let stub = argv_stub(
            r#"{"command":"expiry","ok":true,"name":"alice","action":"clear","expires_at":null,"expires_at_error":null,"previous":1900000000,"changed":true}"#,
        );
        let (d, vpn) = vpn_with_script(&stub);
        vpn.expiry("alice", ExpiryOp::Clear).await.unwrap();
        assert_eq!(argv_log(&d).trim(), "expiry alice clear --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn set_port_partial_is_ok_with_failed() {
        let stub = argv_stub(
            r#"{"command":"port","ok":false,"old":51820,"new":443,"changed":true,"regenerated":3,"failed":1}"#,
        );
        let (d, vpn) = vpn_with_script(&stub);
        let out = vpn.set_port(443).await.unwrap();
        assert_eq!(out.failed, Some(1));
        assert!(out.changed);
        assert_eq!(argv_log(&d).trim(), "port 443 --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn set_port_busy_is_refused() {
        let stub = argv_stub(r#"{"command":"port","ok":false,"error":"port busy","rc":1}"#);
        let (_d, vpn) = vpn_with_script(&stub);
        let err = vpn.set_port(443).await.unwrap_err();
        assert!(
            matches!(
                err,
                crate::error::Error::Refused(crate::error::Refusal::PortBusy)
            ),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn set_exit_ip_off_args() {
        let stub = argv_stub(r#"{"command":"exit-ip","ok":true,"exit_ip":"","changed":true}"#);
        let (d, vpn) = vpn_with_script(&stub);
        let out = vpn.set_exit_ip(None).await.unwrap();
        assert_eq!(out.exit_ip, "");
        assert_eq!(argv_log(&d).trim(), "exit-ip off --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn set_exit_ip_addr_args() {
        let stub =
            argv_stub(r#"{"command":"exit-ip","ok":true,"exit_ip":"203.0.113.9","changed":true}"#);
        let (d, vpn) = vpn_with_script(&stub);
        vpn.set_exit_ip(Some("203.0.113.9".parse().unwrap()))
            .await
            .unwrap();
        assert_eq!(argv_log(&d).trim(), "exit-ip 203.0.113.9 --json --yes");
    }

    #[tokio::test]
    #[serial]
    async fn block_ru_status_has_no_yes_and_ops_have() {
        let stub = argv_stub(
            r#"{"command":"block-ru","ok":true,"enabled":true,"in_force":true,"networks":10,"changed":false}"#,
        );
        let (d, vpn) = vpn_with_script(&stub);
        let st = vpn.block_ru_status().await.unwrap();
        assert!(st.state.enabled);
        vpn.block_ru(BlockRuOp::Off).await.unwrap();
        vpn.block_ru(BlockRuOp::Update).await.unwrap();
        assert_eq!(
            argv_log(&d).trim(),
            "block-ru --json\nblock-ru off --json --yes\nblock-ru update --json --yes"
        );
    }

    #[tokio::test]
    #[serial]
    async fn block_ru_off_is_refused() {
        let stub =
            argv_stub(r#"{"command":"block-ru","ok":false,"error":"block-ru is off","rc":1}"#);
        let (_d, vpn) = vpn_with_script(&stub);
        let err = vpn.block_ru(BlockRuOp::Update).await.unwrap_err();
        assert!(
            matches!(
                err,
                crate::error::Error::Refused(crate::error::Refusal::BlockRuOff)
            ),
            "got {err:?}"
        );
    }

    #[tokio::test]
    #[serial]
    async fn diagnose_carrier_rejects_unknown() {
        let stub = format!(
            "#!/bin/sh\necho \"$*\" >> \"$(dirname \"$0\")/argv.log\"\ncase \"$1\" in --help) cat <<'EOF'\n{}\nEOF\n;; *) echo DIAG;; esac\n",
            help_v680(true)
        );
        let (d, vpn) = vpn_with_script(&stub);
        let err = vpn.diagnose_carrier("evil;rm").await.unwrap_err();
        assert!(matches!(err, crate::error::Error::Parse(_)), "got {err:?}");
        // скрипт мог вызываться только ради --help, но не ради diagnose
        assert!(!argv_log(&d).contains("diagnose"), "{}", argv_log(&d));
    }

    #[tokio::test]
    #[serial]
    async fn diagnose_carrier_known_passes_flag() {
        let stub = format!(
            "#!/bin/sh\necho \"$*\" >> \"$(dirname \"$0\")/argv.log\"\ncase \"$1\" in --help) cat <<'EOF'\n{}\nEOF\n;; *) echo DIAG; exit 1;; esac\n",
            help_v680(true)
        );
        let (d, vpn) = vpn_with_script(&stub);
        let out = vpn.diagnose_carrier("tele2_msk").await.unwrap();
        assert!(out.contains("DIAG"));
        assert!(argv_log(&d).contains("diagnose --carrier=tele2_msk"));
    }
}
