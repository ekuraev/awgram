//! Типы и парсеры JSON-конвертов manage_amneziawg.sh v5.21.0.
//! Контракт аддитивный: все опциональные поля имеют #[serde(default)],
//! чтобы новые поля в будущих версиях не ломали десериализацию.

use serde::Deserialize;

// --- Общий аварийный конверт (ok=false — любая команда при провале) ---
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ErrorEnvelope {
    pub command: String,
    pub ok: bool,
    pub error: String,
    #[serde(default)]
    pub rc: i32,
}

/// Если stdout — аварийный конверт (ok=false), возвращает его. Иначе None.
/// Нужен методам Vpn для единообразного маппинга провалов любой команды.
pub fn try_error_envelope(s: &str) -> Option<ErrorEnvelope> {
    // Десериализуем в Value сначала, чтобы не падать на командо-специфичных схемах.
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    if v.get("ok").and_then(|o| o.as_bool()) == Some(false) {
        serde_json::from_value(v).ok()
    } else {
        None
    }
}

// --- add / remove / regen: общая форма «команда над списком имён» ---
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct AddOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub added: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub applied: bool,
    #[serde(default)]
    pub results: Vec<AddEntry>,
}
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct AddEntry {
    pub name: String,
    pub status: AddStatus,
    #[serde(default)]
    pub conf: Option<String>,
    #[serde(default)]
    pub qr: Option<String>,
    #[serde(default)]
    pub vpnuri: Option<String>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    /// Применённые AllowedIPs из созданного `.conf` (инсталлер v5.32.0+);
    /// могут отличаться от переданных `--allowed-ips` — на dual-stack сервере
    /// скрипт дописывает IPv6-часть. У старых версий поля нет.
    #[serde(default)]
    pub allowed_ips: Option<String>,
}
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AddStatus {
    Created,
    Exists,
    InvalidName,
    Error,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RemoveOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub removed: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub applied: bool,
    #[serde(default)]
    pub results: Vec<RemoveEntry>,
}
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RemoveEntry {
    pub name: String,
    pub status: RemoveStatus,
}
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RemoveStatus {
    Removed,
    NotFound,
    InvalidName,
    Error,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RegenOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub regenerated: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub reset_routes: bool,
    #[serde(default)]
    pub results: Vec<RegenEntry>,
}
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RegenEntry {
    pub name: String,
    pub status: RegenStatus,
    #[serde(default)]
    pub conf: Option<String>,
    #[serde(default)]
    pub qr: Option<String>,
    #[serde(default)]
    pub vpnuri: Option<String>,
}
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RegenStatus {
    Regenerated,
    NotFound,
    InvalidName,
    Error,
    #[serde(other)]
    Unknown,
}

// --- modify ---
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ModifyOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub param: String,
    #[serde(default)]
    pub value: String,
}

// --- backup ---
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct BackupOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub size_bytes: Option<u64>,
}

// --- restore (конверт есть и на провале) ---
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct RestoreCounts {
    #[serde(default)]
    pub server_conf: bool,
    #[serde(default)]
    pub clients: u32,
    /// v5.21.0: "keys": true|false (наличие *.private в KEYS_DIR), НЕ количество.
    #[serde(default)]
    pub keys: bool,
}
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RestoreOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub applied: bool,
    #[serde(default)]
    pub rolled_back: bool,
    /// v5.37.1+: при `rolled_back:true` — вернулись ли все файлы из снимка.
    /// `false` — откат неполный, недостающее лежит в снимке в `backups/`.
    /// У старых версий поля нет: откат считается полным, как и раньше.
    #[serde(default)]
    pub rollback_complete: Option<bool>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub restored: RestoreCounts,
}

// --- check: детальный отчёт ---
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct ServiceBlock {
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub active: bool,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct InterfaceBlock {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub present: bool,
    #[serde(default)]
    pub mtu: Option<u32>,
    #[serde(default)]
    pub addresses: Vec<String>,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct PortBlock {
    #[serde(default)]
    pub number: u32,
    #[serde(default)]
    pub proto: String,
    #[serde(default)]
    pub listening: bool,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct ModuleBlock {
    #[serde(default)]
    pub loaded: bool,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct ClientsBlock {
    #[serde(default)]
    pub total: u32,
    /// Клиенты, чьи файлы лежат и в `clients_dir`, и в `clients_dir/clients`
    /// (инсталлер v6.6.0+): `regen`, `modify`, `rename` и `backup` для них
    /// отказывают, пока не останется одна копия. У старых инсталлеров поля нет.
    #[serde(default)]
    pub in_both_folders: Vec<String>,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct FirewallBlock {
    #[serde(default)]
    pub ufw_active: bool,
    #[serde(default)]
    pub port_allowed: bool,
}
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct CheckReport {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub service: ServiceBlock,
    #[serde(default)]
    pub interface: InterfaceBlock,
    #[serde(default)]
    pub port: PortBlock,
    #[serde(default)]
    pub module: ModuleBlock,
    #[serde(default)]
    pub clients: ClientsBlock,
    #[serde(default)]
    pub firewall: FirewallBlock,
    /// Поколение AmneziaWG по маркеру `AWG_PROTOCOL` (инсталлер v5.36.0+):
    /// `"2.0"` или `"3.1"`. `null` — маркер не прочитан, причина в
    /// `protocol_error`; у старых инсталлеров поля нет вовсе — поколение
    /// неизвестно. Явный `null` `serde(default)` не покрывает — `Option`.
    #[serde(default)]
    pub protocol: Option<String>,
    /// `"unreadable"`, когда `protocol` — `null` из-за нечитаемого маркера.
    #[serde(default)]
    pub protocol_error: Option<String>,
    /// Адрес входа, который инсталлер отдаёт клиентам (v6.8.0+); `null` — не определён.
    #[serde(default)]
    pub endpoint: Option<String>,
    /// Заданный адрес выхода (`exit-ip`); `null` — выход через адрес по умолчанию.
    #[serde(default)]
    pub exit_ip: Option<String>,
    /// Состояние запрета выхода на российские адреса; у старых инсталлеров блока нет.
    #[serde(default)]
    pub block_ru: Option<BlockRuState>,
}

/// Состояние block-ru: общий кусок `check --json` и `block-ru --json`.
/// `in_force`/`leftover` — `null`, когда проверить не удалось (причина в
/// `unverified`); до v6.8.0 `leftover`/`unverified` нет вовсе.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct BlockRuState {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub in_force: Option<bool>,
    #[serde(default)]
    pub networks: Option<u32>,
    #[serde(default)]
    pub leftover: Option<bool>,
    #[serde(default)]
    pub unverified: Option<String>,
}

/// `block-ru [on|off|update] --json`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct BlockRuOut {
    #[serde(flatten)]
    pub state: BlockRuState,
    #[serde(default)]
    pub changed: Option<bool>,
}

/// `rename <old> <new> --json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct RenameOut {
    #[serde(default)]
    pub ok: Option<bool>,
    pub old: String,
    pub new: String,
    #[serde(default)]
    pub conf: Option<String>,
    #[serde(default)]
    pub qr: Option<String>,
    #[serde(default)]
    pub vpnuri: Option<String>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub expires_at_error: Option<String>,
}

/// `expiry <name> set|extend|clear --json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ExpiryOut {
    #[serde(default)]
    pub ok: Option<bool>,
    pub name: String,
    pub action: String,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub expires_at_error: Option<String>,
    #[serde(default)]
    pub previous: Option<i64>,
    #[serde(default)]
    pub changed: bool,
}

/// `port <N> --json`. `ok:false` без `error` — частичный успех: порт сменён,
/// но часть клиентов не перевыпущена (`failed > 0`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PortOut {
    #[serde(default)]
    pub ok: Option<bool>,
    pub old: u32,
    pub new: u32,
    #[serde(default)]
    pub changed: bool,
    #[serde(default)]
    pub regenerated: Option<u32>,
    #[serde(default)]
    pub failed: Option<u32>,
}

/// `exit-ip <addr|off> --json`; пустая строка — выход по умолчанию.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ExitIpOut {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub exit_ip: String,
    #[serde(default)]
    pub changed: bool,
}

// --- restart / repair-module ---
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct RestartOut {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub active: bool,
}
/// `repair-module --json`. С v5.37.1 факт, которого нет, приходит как `null`,
/// а не `false`: на пути через помощник `service_active:null`, когда модуль
/// не загрузился и сервис не проверялся; при отказе до ремонта (помощник
/// сломан, dpkg не отвечает, нет заголовков ядра) `null` во всех трёх полях и
/// причина в `error`. `serde(default)` явный `null` не покрывает — поэтому
/// `Option`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct RepairOut {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub module_loaded: Option<bool>,
    #[serde(default)]
    pub service_active: Option<bool>,
    /// Код ремонта (0/1/2); `None` — ремонт не начинался, см. `error`.
    #[serde(default)]
    pub rc: Option<i32>,
    #[serde(default)]
    pub error: Option<String>,
}

pub fn parse_add(s: &str) -> Result<AddOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_remove(s: &str) -> Result<RemoveOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_regen(s: &str) -> Result<RegenOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_modify(s: &str) -> Result<ModifyOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_backup(s: &str) -> Result<BackupOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_restore(s: &str) -> Result<RestoreOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_check(s: &str) -> Result<CheckReport, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_restart(s: &str) -> Result<RestartOut, serde_json::Error> {
    serde_json::from_str(s)
}
pub fn parse_repair(s: &str) -> Result<RepairOut, serde_json::Error> {
    serde_json::from_str(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADD_OK: &str = r#"{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"phone","status":"created","conf":"/root/awg/phone.conf","qr":"/root/awg/phone.png","vpnuri":"/root/awg/phone.vpnuri","expires_at":null}]}"#;
    const ADD_EXISTS: &str = r#"{"command":"add","ok":true,"added":0,"failed":1,"applied":false,"results":[{"name":"phone","status":"exists"}]}"#;
    const ERR: &str = r#"{"command":"remove","ok":false,"error":"confirmation denied","rc":1}"#;

    #[test]
    fn parse_add_success() {
        let o = parse_add(ADD_OK).unwrap();
        assert_eq!(o.ok, Some(true));
        assert_eq!(o.added, 1);
        assert!(o.applied);
        assert_eq!(o.results.len(), 1);
        let e = &o.results[0];
        assert_eq!(e.name, "phone");
        assert_eq!(e.status, AddStatus::Created);
        assert_eq!(e.conf.as_deref(), Some("/root/awg/phone.conf"));
        assert_eq!(e.qr.as_deref(), Some("/root/awg/phone.png"));
        assert_eq!(e.vpnuri.as_deref(), Some("/root/awg/phone.vpnuri"));
        assert_eq!(e.expires_at, None);
        assert_eq!(e.allowed_ips, None, "поля нет у инсталлеров до v5.32.0");
    }

    #[test]
    fn parse_add_reads_applied_allowed_ips() {
        // v5.32.0: применённые маршруты из созданного .conf, с дописанным IPv6.
        let s = r#"{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"phone","status":"created","conf":"/root/awg/phone.conf","qr":null,"vpnuri":null,"expires_at":null,"allowed_ips":"10.0.0.0/8, fddd:2c4:2c4:2c4::/64"}]}"#;
        let o = parse_add(s).unwrap();
        assert_eq!(
            o.results[0].allowed_ips.as_deref(),
            Some("10.0.0.0/8, fddd:2c4:2c4:2c4::/64")
        );
        let s = r#"{"command":"add","ok":true,"added":1,"failed":0,"applied":true,"results":[{"name":"phone","status":"created","conf":"/root/awg/phone.conf","allowed_ips":null}]}"#;
        assert_eq!(parse_add(s).unwrap().results[0].allowed_ips, None);
    }

    #[test]
    fn parse_add_status_exists() {
        let o = parse_add(ADD_EXISTS).unwrap();
        assert_eq!(o.results[0].status, AddStatus::Exists);
        assert_eq!(o.results[0].conf, None); // qr/conf/vpnuri опциональны
    }

    #[test]
    fn parse_add_unknown_status_not_panic() {
        let s = r#"{"ok":true,"results":[{"name":"x","status":"totally_new_status"}]}"#;
        let o = parse_add(s).unwrap();
        assert_eq!(o.results[0].status, AddStatus::Unknown);
    }

    #[test]
    fn parse_add_missing_optional_fields() {
        // Контракт аддитивный — новые поля могут отсутствовать.
        let s = r#"{"results":[{"name":"x","status":"created"}]}"#;
        let o = parse_add(s).unwrap();
        assert_eq!(o.ok, None);
        assert_eq!(o.added, 0);
        assert!(!o.applied);
        assert_eq!(o.results[0].conf, None);
    }

    #[test]
    fn try_error_envelope_detects_failure() {
        let e = try_error_envelope(ERR).unwrap();
        assert!(!e.ok);
        assert_eq!(e.command, "remove");
        assert_eq!(e.error, "confirmation denied");
        assert_eq!(e.rc, 1);
    }

    #[test]
    fn try_error_envelope_none_for_success() {
        assert!(try_error_envelope(ADD_OK).is_none());
    }

    #[test]
    fn parse_remove_not_found() {
        let s =
            r#"{"ok":true,"removed":0,"failed":1,"results":[{"name":"x","status":"not_found"}]}"#;
        let o = parse_remove(s).unwrap();
        assert_eq!(o.results[0].status, RemoveStatus::NotFound);
    }

    #[test]
    fn parse_regen_regenerated_with_paths() {
        let s = r#"{"ok":true,"regenerated":1,"failed":0,"reset_routes":false,"results":[{"name":"x","status":"regenerated","conf":"/a.conf","qr":null,"vpnuri":null}]}"#;
        let o = parse_regen(s).unwrap();
        assert_eq!(o.regenerated, 1);
        assert!(o.results[0].qr.is_none()); // JSON null → None
        assert_eq!(o.results[0].status, RegenStatus::Regenerated);
    }

    #[test]
    fn parse_backup_with_size() {
        let s = r#"{"ok":true,"path":"/root/awg/backups/x.tar.gz","size_bytes":123}"#;
        let o = parse_backup(s).unwrap();
        assert_eq!(o.path, "/root/awg/backups/x.tar.gz");
        assert_eq!(o.size_bytes, Some(123));
    }

    #[test]
    fn parse_backup_size_null_when_missing() {
        let s = r#"{"ok":true,"path":"/x.tar.gz","size_bytes":null}"#;
        let o = parse_backup(s).unwrap();
        assert_eq!(o.size_bytes, None);
    }

    #[test]
    fn parse_restore_success() {
        // v5.21.0: restored.keys — boolean (наличие *.private), НЕ количество.
        let s = r#"{"ok":true,"source":"/x.tar.gz","applied":true,"rolled_back":false,"restored":{"server_conf":true,"clients":3,"keys":true}}"#;
        let o = parse_restore(s).unwrap();
        assert!(o.applied);
        assert!(!o.rolled_back);
        assert_eq!(o.restored.clients, 3);
        assert!(o.restored.keys);
    }

    #[test]
    fn parse_restore_keys_defaults_false_when_missing() {
        // Аддитивный контракт: keys может отсутствовать → default false.
        let s = r#"{"ok":true,"source":"/x","restored":{"server_conf":true,"clients":0}}"#;
        let o = parse_restore(s).unwrap();
        assert!(!o.restored.keys);
    }

    #[test]
    fn parse_restore_failure_with_rollback() {
        let s = r#"{"ok":false,"error":"boom","source":"/x.tar.gz","applied":false,"rolled_back":true}"#;
        let o = parse_restore(s).unwrap();
        assert!(o.rolled_back);
        assert_eq!(o.error.as_deref(), Some("boom"));
        // До v5.37.1 поля rollback_complete нет — откат считается полным.
        assert_eq!(o.rollback_complete, None);
    }

    #[test]
    fn parse_restore_rollback_incomplete_flag() {
        // v5.37.1: при rolled_back:true приходит rollback_complete; false —
        // часть файлов из снимка не вернулась.
        let s = r#"{"command":"restore","ok":false,"error":"boom","source":"/x.tar.gz","applied":false,"rolled_back":true,"rollback_complete":false,"rc":1}"#;
        let o = parse_restore(s).unwrap();
        assert!(o.rolled_back);
        assert_eq!(o.rollback_complete, Some(false));
    }

    #[test]
    fn parse_check_full_report() {
        let s = r#"{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"mtu":1280,"addresses":["10.9.9.1/24"]},"port":{"number":39743,"proto":"udp","listening":true},"module":{"loaded":true},"clients":{"total":5},"firewall":{"ufw_active":true,"port_allowed":true}}"#;
        let r = parse_check(s).unwrap();
        assert!(r.ok);
        assert!(r.service.active);
        assert_eq!(r.service.unit, "awg-quick@awg0");
        assert!(r.interface.present);
        assert_eq!(r.interface.mtu, Some(1280));
        assert_eq!(r.interface.addresses, vec!["10.9.9.1/24"]);
        assert_eq!(r.port.number, 39743);
        assert!(r.port.listening);
        assert!(r.module.loaded);
        assert_eq!(r.clients.total, 5);
        assert!(r.firewall.ufw_active);
        assert!(r.firewall.port_allowed);
    }

    #[test]
    fn parse_check_missing_optional_fields_defaults() {
        let s = r#"{"ok":false}"#;
        let r = parse_check(s).unwrap();
        assert!(!r.ok);
        assert!(!r.service.active); // default
        assert_eq!(r.interface.mtu, None);
        assert_eq!(r.port.number, 0);
    }

    #[test]
    fn parse_check_reads_protocol_generation() {
        // v5.36.0+: поколение по маркеру AWG_PROTOCOL — строка "2.0"/"3.1",
        // null с protocol_error:"unreadable", если маркер не читается.
        let s = r#"{"command":"check","ok":true,"protocol":"3.1","protocol_error":null}"#;
        let r = parse_check(s).unwrap();
        assert_eq!(r.protocol.as_deref(), Some("3.1"));
        assert_eq!(r.protocol_error, None);
        let s = r#"{"command":"check","ok":true,"protocol":null,"protocol_error":"unreadable"}"#;
        let r = parse_check(s).unwrap();
        assert_eq!(r.protocol, None);
        assert_eq!(r.protocol_error.as_deref(), Some("unreadable"));
    }

    #[test]
    fn parse_check_protocol_absent_on_old_installer() {
        // До v5.36.0 полей нет: поколение неизвестно, не «нечитаемо».
        let r = parse_check(r#"{"command":"check","ok":true}"#).unwrap();
        assert_eq!(r.protocol, None);
        assert_eq!(r.protocol_error, None);
    }

    #[test]
    fn parse_rename_ok() {
        let s = r#"{"command":"rename","ok":true,"old":"alice","new":"bob","conf":"/c/bob.conf","qr":null,"vpnuri":"/c/bob.vpnuri","expires_at":1900000000,"expires_at_error":null}"#;
        let o: RenameOut = serde_json::from_str(s).unwrap();
        assert_eq!((o.old.as_str(), o.new.as_str()), ("alice", "bob"));
        assert_eq!(o.conf.as_deref(), Some("/c/bob.conf"));
        assert!(o.qr.is_none());
        assert_eq!(o.expires_at, Some(1_900_000_000));
    }

    #[test]
    fn parse_expiry_ok() {
        let s = r#"{"command":"expiry","ok":true,"name":"alice","action":"set","expires_at":1900000000,"expires_at_error":null,"previous":null,"changed":true,"extra":1}"#;
        let o: ExpiryOut = serde_json::from_str(s).unwrap();
        assert_eq!(o.action, "set");
        assert_eq!(o.previous, None);
        assert_eq!(o.expires_at, Some(1_900_000_000));
        assert!(o.changed);
    }

    #[test]
    fn parse_block_ru_v680() {
        let s = r#"{"command":"block-ru","ok":true,"enabled":true,"in_force":null,"active":true,"rule":true,"rule_first":true,"networks":1234,"leftover":false,"unverified":"xtables-lock","changed":false}"#;
        let o: BlockRuOut = serde_json::from_str(s).unwrap();
        assert!(o.state.enabled);
        assert_eq!(o.state.in_force, None);
        assert_eq!(o.state.networks, Some(1234));
        assert_eq!(o.state.leftover, Some(false));
        assert_eq!(o.state.unverified.as_deref(), Some("xtables-lock"));
        assert_eq!(o.changed, Some(false));
    }

    #[test]
    fn parse_block_ru_v6310() {
        let s = r#"{"command":"block-ru","ok":true,"enabled":false,"in_force":false,"networks":0,"changed":true}"#;
        let o: BlockRuOut = serde_json::from_str(s).unwrap();
        assert!(!o.state.enabled);
        assert_eq!(o.state.in_force, Some(false));
        assert_eq!(o.state.networks, Some(0));
        assert_eq!(o.state.leftover, None);
        assert_eq!(o.state.unverified, None);
        assert_eq!(o.changed, Some(true));
    }

    #[test]
    fn parse_port_changed_partial() {
        let s = r#"{"command":"port","ok":false,"old":51820,"new":443,"changed":true,"regenerated":3,"failed":1}"#;
        let o: PortOut = serde_json::from_str(s).unwrap();
        assert_eq!(o.ok, Some(false));
        assert_eq!((o.old, o.new), (51820, 443));
        assert!(o.changed);
        assert_eq!((o.regenerated, o.failed), (Some(3), Some(1)));
    }

    #[test]
    fn parse_port_unchanged_init_synced() {
        let s = r#"{"command":"port","ok":true,"old":443,"new":443,"changed":false,"init_synced":true}"#;
        let o: PortOut = serde_json::from_str(s).unwrap();
        assert!(!o.changed);
        assert_eq!(o.regenerated, None);
        assert_eq!(o.failed, None);
    }

    #[test]
    fn parse_exit_ip_off() {
        let s = r#"{"command":"exit-ip","ok":true,"exit_ip":"","changed":true}"#;
        let o: ExitIpOut = serde_json::from_str(s).unwrap();
        assert_eq!(o.exit_ip, "");
        assert!(o.changed);
    }

    #[test]
    fn parse_check_v680_extras() {
        let s = r#"{"command":"check","ok":true,"endpoint":"203.0.113.7","exit_ip":null,"block_ru":{"enabled":true,"in_force":null,"networks":null,"leftover":false,"unverified":"xtables-lock"}}"#;
        let r = parse_check(s).unwrap();
        assert_eq!(r.endpoint.as_deref(), Some("203.0.113.7"));
        assert_eq!(r.exit_ip, None);
        let b = r.block_ru.unwrap();
        assert!(b.enabled);
        assert_eq!(b.in_force, None);
        assert_eq!(b.networks, None);
        assert_eq!(b.unverified.as_deref(), Some("xtables-lock"));
        // Старый инсталлер: блока нет.
        assert!(parse_check(r#"{"ok":true}"#).unwrap().block_ru.is_none());
    }

    #[test]
    fn parse_check_v680_envelope() {
        // Конверт v6.8.0 целиком: аддитивные поля v6.4.0–v6.8.0 (версии,
        // endpoint/exit_ip — null, block_ru с непроверенным in_force:null,
        // clients.in_both_folders) разбор не ломают.
        let s = r#"{"command":"check","ok":true,"service":{"unit":"awg-quick@awg0","active":true},"interface":{"name":"awg0","present":true,"mtu":1280,"addresses":["10.9.9.1/24"]},"port":{"number":39743,"proto":"udp","listening":true,"source":"conf","init_mismatch":false},"module":{"loaded":true,"version":"1.0"},"clients":{"total":3,"in_both_folders":["alice"]},"firewall":{"ufw_active":true,"port_allowed":true},"protocol":"3.1","protocol_error":null,"script_version":"6.8.0","common_version":"6.8.0","endpoint":null,"exit_ip":null,"block_ru":{"enabled":true,"in_force":null,"networks":null,"leftover":false,"unverified":"xtables-lock"}}"#;
        let r = parse_check(s).unwrap();
        assert_eq!(r.clients.total, 3);
        assert_eq!(r.clients.in_both_folders, vec!["alice".to_string()]);
        assert_eq!(r.protocol.as_deref(), Some("3.1"));
        // Без поля (инсталлер старше v6.6.0) — пустой список.
        let old = parse_check(r#"{"command":"check","ok":true,"clients":{"total":1}}"#).unwrap();
        assert!(old.clients.in_both_folders.is_empty());
    }

    #[test]
    fn parse_list_v670_dir_field_is_ignored() {
        // v6.7.0 добавила в каждую запись list --json поле dir; бот находит
        // папку файлов сам (как awg_client_dir), поле разбор не ломает.
        let s = r#"[{"name":"alice","ip":"10.9.9.2","client_ipv6":"","status":"active","status_code":"active","expires_at":null,"expires_at_error":null,"dir":"/root/awg/clients"}]"#;
        let list = crate::vpn::model::parse_client_list(s).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "alice");
    }

    #[test]
    fn parse_modify_ok() {
        let s = r#"{"ok":true,"name":"phone","param":"PersistentKeepalive","value":"25"}"#;
        let o = parse_modify(s).unwrap();
        assert_eq!(o.name, "phone");
        assert_eq!(o.param, "PersistentKeepalive");
        assert_eq!(o.value, "25");
    }

    #[test]
    fn parse_restart_active() {
        let s = r#"{"ok":true,"unit":"awg-quick@awg0","active":true}"#;
        let o = parse_restart(s).unwrap();
        assert!(o.active);
    }

    #[test]
    fn parse_repair_codes() {
        let ok = parse_repair(r#"{"ok":true,"module_loaded":true,"service_active":true,"rc":0}"#)
            .unwrap();
        assert_eq!(ok.rc, Some(0));
        let svc_down =
            parse_repair(r#"{"ok":false,"module_loaded":true,"service_active":false,"rc":2}"#)
                .unwrap();
        assert_eq!(svc_down.rc, Some(2));
        assert_eq!(svc_down.service_active, Some(false));
    }

    #[test]
    fn parse_repair_helper_path_null_service_when_module_down() {
        // v5.37.1, путь через помощник: модуль не загрузился → service_active:null,
        // rc:1, поля error нет — это не отказ, а итог ремонта.
        let s = r#"{"command":"repair-module","ok":false,"module_loaded":false,"service_active":null,"rc":1,"helper":"current","path":"helper","repair_rc":1,"finish_rc":null,"status_complete":true,"packages":"empty","source":"base","fix_disabled":false,"kernels_without_module":[],"unfinished_without_module":[],"kernels_unknown":[],"running_module_on_disk":false,"running_headers":"ok"}"#;
        let o = parse_repair(s).unwrap();
        assert!(!o.ok);
        assert_eq!(o.module_loaded, Some(false));
        assert_eq!(o.service_active, None);
        assert_eq!(o.rc, Some(1));
        assert_eq!(o.error, None);
    }

    #[test]
    fn parse_repair_refusal_has_null_rc_and_error() {
        // v5.37.1: отказ до ремонта (помощник сломан, dpkg не отвечает, нет
        // заголовков) — все факты null, причина в error.
        let s = r#"{"command":"repair-module","ok":false,"module_loaded":null,"service_active":null,"rc":null,"helper":"broken","path":"refused","repair_rc":null,"finish_rc":null,"status_complete":null,"packages":null,"source":null,"fix_disabled":null,"kernels_without_module":null,"unfinished_without_module":null,"kernels_unknown":null,"running_module_on_disk":null,"running_headers":null,"error":"помощник модуля не отвечает как ожидалось"}"#;
        let o = parse_repair(s).unwrap();
        assert!(!o.ok);
        assert_eq!(o.rc, None);
        assert_eq!(
            o.error.as_deref(),
            Some("помощник модуля не отвечает как ожидалось")
        );
    }
}
