//! Раздел «🌐 Сеть» (только владелец): запрет выхода на российские адреса
//! (block-ru), порт сервера и адрес выхода. Здесь — состояние экрана, его
//! текст и фоновый запуск длинных операций; диспатч кнопок — в `handlers`.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardMarkup, MessageId};

use crate::bot::handlers::{edit_or_send, now_epoch, progress};
use crate::bot::menu;
use crate::i18n::{self, Lang};
use crate::store::{EventKind, Store};
use crate::vpn::wire::BlockRuState;
use crate::vpn::{BlockRuOp, InstallerCaps, Vpn};

/// Одна длинная операция на процесс: `block-ru on|update`, `port`, `exit-ip`
/// идут до 20 минут в фоне, и второй такой запуск поверх первого скрипт
/// встретил бы посреди транзакции. Флаг поднимает `try_start`, снимает
/// `Drop` тикета — тикет переезжает в фоновую задачу и живёт ровно до её
/// конца, в том числе при панике.
#[derive(Default)]
pub struct LongOpGuard {
    busy: Arc<AtomicBool>,
}

/// Право на запуск длинной операции; пока жив — другие `try_start` получают `None`.
pub struct LongOpTicket {
    busy: Arc<AtomicBool>,
}

impl LongOpGuard {
    pub fn new() -> LongOpGuard {
        LongOpGuard::default()
    }

    /// Тикет, если сейчас ничего не выполняется; иначе `None`.
    pub fn try_start(&self) -> Option<LongOpTicket> {
        self.busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| LongOpTicket {
                busy: Arc::clone(&self.busy),
            })
    }
}

impl Drop for LongOpTicket {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::Release);
    }
}

/// Что известно об адресе выхода.
#[derive(Debug, Clone, PartialEq)]
pub enum ExitIpView {
    /// Выход через адрес по умолчанию.
    Off,
    On(String),
    /// Инсталлер старше v6.5.0 не сообщает адрес выхода в `check --json`.
    Unknown,
}

/// Адрес выхода из `check --json`. Поле `exit_ip` есть с v6.5.0, а `null`
/// там значит «выключен»; у старых инсталлеров поля нет — и `Option` его не
/// отличит от `null`. Признак v6.5.0+ — команда `rename` из той же версии
/// (`exit-ip` появилась раньше, в v6.3.0).
pub fn exit_ip_view(report: &crate::vpn::wire::CheckReport, caps: &InstallerCaps) -> ExitIpView {
    match report.exit_ip.as_deref() {
        Some(ip) if !ip.is_empty() => ExitIpView::On(ip.to_string()),
        _ if caps.rename => ExitIpView::Off,
        _ => ExitIpView::Unknown,
    }
}

/// Текст экрана «Сеть»: порт, адрес выхода и block-ru — строки последних
/// двух только при поддержке инсталлером.
pub fn network_screen(
    lang: Lang,
    port: u32,
    exit_ip: ExitIpView,
    block_ru: Option<&BlockRuState>,
    caps: &InstallerCaps,
) -> String {
    let mut lines = vec![
        i18n::net_title(lang),
        String::new(),
        i18n::net_port_line(lang, port),
    ];
    if caps.exit_ip {
        lines.push(match &exit_ip {
            ExitIpView::On(ip) => i18n::net_exit_on_line(lang, ip),
            ExitIpView::Off => i18n::net_exit_off_line(lang),
            ExitIpView::Unknown => i18n::net_exit_unknown_line(lang),
        });
    }
    if caps.block_ru {
        lines.push(match block_ru {
            Some(s) => {
                i18n::block_ru_line(lang, s).unwrap_or_else(|| i18n::net_block_ru_off_line(lang))
            }
            None => i18n::net_block_ru_unreadable_line(lang),
        });
    }
    lines.join("\n")
}

/// Состояние раздела, прочитанное для экрана и его клавиатуры.
pub struct NetState {
    pub caps: InstallerCaps,
    pub port: u32,
    pub exit: ExitIpView,
    /// `None` — инсталлер не знает `block-ru` или состояние не прочиталось.
    pub block_ru: Option<BlockRuState>,
}

impl NetState {
    /// Порт и адрес выхода — из `check --json` (без него экрана нет); block-ru
    /// — из отдельного `block-ru --json` (только чтение, есть с v6.3.10).
    pub async fn fetch(vpn: &Vpn) -> crate::error::Result<NetState> {
        let caps = vpn.caps().await;
        let report = vpn.check().await?;
        let block_ru = if caps.block_ru {
            match vpn.block_ru_status().await {
                Ok(out) => Some(out.state),
                Err(e) => {
                    tracing::warn!(error = %e, "block-ru: состояние не прочиталось");
                    None
                }
            }
        } else {
            None
        };
        Ok(NetState {
            port: report.port.number,
            exit: exit_ip_view(&report, &caps),
            caps,
            block_ru,
        })
    }

    pub fn screen(&self, lang: Lang) -> String {
        network_screen(
            lang,
            self.port,
            self.exit.clone(),
            self.block_ru.as_ref(),
            &self.caps,
        )
    }

    pub fn keyboard(&self, lang: Lang) -> InlineKeyboardMarkup {
        menu::network_menu(lang, &self.caps, self.block_ru.as_ref(), &self.exit)
    }
}

/// Экран «Сеть» на месте нажатой кнопки.
pub async fn show(bot: &Bot, chat: ChatId, msg_id: MessageId, lang: Lang, vpn: &Vpn) {
    let pid = progress(bot, chat, msg_id, i18n::net_loading(lang)).await;
    match NetState::fetch(vpn).await {
        Ok(st) => edit_or_send(bot, chat, pid, st.screen(lang), st.keyboard(lang)).await,
        Err(e) => {
            tracing::error!(error = %e, "экран «Сеть»: check провалился");
            edit_or_send(
                bot,
                chat,
                pid,
                i18n::error_text(lang, &e),
                menu::cancel_menu(lang),
            )
            .await;
        }
    }
}

/// Длинная операция раздела.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NetOp {
    BlockRu(BlockRuOp),
    Port(u32),
    /// `None` — выключить адрес выхода.
    ExitIp(Option<Ipv4Addr>),
}

/// Всё, что фоновой задаче нужно после ответа обработчика.
pub struct OpCtx {
    pub bot: Bot,
    pub vpn: Arc<Vpn>,
    pub store: Arc<Store>,
    pub chat: ChatId,
    pub lang: Lang,
    pub uid: i64,
    pub clients_dir: PathBuf,
}

/// Запуск длинной операции по кнопке подтверждения: занят — отказ на месте
/// кнопки; иначе «⏳ Выполняется» и фоновая задача, а обработчик сразу
/// возвращается. Итог задача пишет правкой того же сообщения.
pub async fn start(ctx: OpCtx, msg_id: MessageId, guard: &LongOpGuard, op: NetOp) {
    let Some(ticket) = guard.try_start() else {
        edit_or_send(
            &ctx.bot,
            ctx.chat,
            msg_id,
            i18n::long_op_busy(ctx.lang),
            menu::net_back_menu(ctx.lang),
        )
        .await;
        return;
    };
    let pid = progress(&ctx.bot, ctx.chat, msg_id, i18n::long_op_running(ctx.lang)).await;
    tokio::spawn(async move {
        // Тикет живёт до конца задачи: флаг снимается и после паники.
        let _ticket = ticket;
        run_op(&ctx, pid, op).await;
    });
}

async fn run_op(ctx: &OpCtx, pid: MessageId, op: NetOp) {
    let lang = ctx.lang;
    // (текст итога, событие для журнала, частичный успех смены порта)
    let (text, event, partial) = match op {
        NetOp::BlockRu(sub) => match ctx.vpn.block_ru(sub).await {
            Ok(out) => {
                let extra = ctx.clients_dir.join("block-ru.extra");
                let text = i18n::block_ru_result(lang, sub, &out, &extra.to_string_lossy());
                let details = match sub {
                    BlockRuOp::On => "on",
                    BlockRuOp::Off => "off",
                    BlockRuOp::Update => "update",
                };
                let event =
                    (out.changed != Some(false)).then(|| (EventKind::BlockRu, details.to_string()));
                (text, event, false)
            }
            Err(e) => {
                tracing::error!(error = %e, "block-ru провалился");
                (i18n::error_text(lang, &e), None, false)
            }
        },
        NetOp::Port(port) => match ctx.vpn.set_port(port).await {
            Ok(out) => {
                let failed = out.failed.unwrap_or(0);
                let event = out.changed.then(|| {
                    let details = format!(
                        "{} -> {}, regenerated={}, failed={failed}",
                        out.old,
                        out.new,
                        out.regenerated.unwrap_or(0)
                    );
                    (EventKind::Port, details)
                });
                (
                    i18n::port_result(lang, &out),
                    event,
                    out.changed && failed > 0,
                )
            }
            Err(e) => {
                tracing::error!(error = %e, "port провалился");
                (i18n::error_text(lang, &e), None, false)
            }
        },
        NetOp::ExitIp(ip) => match ctx.vpn.set_exit_ip(ip).await {
            Ok(out) => {
                let details = if out.exit_ip.is_empty() {
                    "off".to_string()
                } else {
                    out.exit_ip.clone()
                };
                let event = out.changed.then_some((EventKind::ExitIp, details));
                (i18n::exit_ip_result(lang, &out), event, false)
            }
            Err(e) => {
                tracing::error!(error = %e, "exit-ip провалился");
                (i18n::error_text(lang, &e), None, false)
            }
        },
    };
    if let Some((kind, details)) = event {
        ctx.store
            .log_event(now_epoch(), kind, None, Some(ctx.uid), Some(&details));
    }
    let kb = if partial {
        menu::net_port_partial_menu(lang)
    } else {
        // Клавиатура — по свежему состоянию: кнопки block-ru и адреса выхода
        // зависят от только что сделанного.
        match NetState::fetch(&ctx.vpn).await {
            Ok(st) => st.keyboard(lang),
            Err(e) => {
                tracing::warn!(error = %e, "состояние сети после операции не прочиталось");
                menu::cancel_menu(lang)
            }
        }
    };
    edit_or_send(&ctx.bot, ctx.chat, pid, text, kb).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_caps() -> InstallerCaps {
        InstallerCaps {
            block_ru: true,
            port: true,
            exit_ip: true,
            ..InstallerCaps::default()
        }
    }

    #[test]
    fn long_op_guard_rejects_second() {
        let g = LongOpGuard::new();
        let t = g.try_start();
        assert!(t.is_some());
        assert!(g.try_start().is_none(), "второй запуск при живом тикете");
        drop(t);
        assert!(g.try_start().is_some(), "после drop тикета флаг снят");
    }

    #[test]
    fn long_op_ticket_moves_into_task() {
        let g = Arc::new(LongOpGuard::new());
        let t = g.try_start().unwrap();
        let h = std::thread::spawn(move || drop(t));
        h.join().unwrap();
        assert!(g.try_start().is_some());
    }

    #[test]
    fn network_screen_exit_unknown_on_old_installer() {
        let ru = network_screen(Lang::Ru, 51820, ExitIpView::Unknown, None, &all_caps());
        assert!(ru.contains("неизвестен"), "{ru}");
        let en = network_screen(Lang::En, 51820, ExitIpView::Unknown, None, &all_caps());
        assert!(en.contains("unknown"), "{en}");
    }

    #[test]
    fn network_screen_shows_port_exit_and_block_ru() {
        let s = BlockRuState {
            enabled: true,
            in_force: Some(true),
            networks: Some(9000),
            ..BlockRuState::default()
        };
        let ru = network_screen(
            Lang::Ru,
            443,
            ExitIpView::On("198.51.100.2<b>".into()),
            Some(&s),
            &all_caps(),
        );
        assert!(ru.contains("443"), "{ru}");
        assert!(ru.contains("198.51.100.2&lt;b&gt;"), "экранирование: {ru}");
        assert!(ru.contains("9000"), "{ru}");
        let off = network_screen(
            Lang::Ru,
            443,
            ExitIpView::Off,
            Some(&BlockRuState::default()),
            &all_caps(),
        );
        assert!(off.contains("по умолчанию"), "{off}");
        assert!(off.contains("выключен"), "block-ru выключен: {off}");
    }

    #[test]
    fn network_screen_hides_unsupported_lines() {
        let caps = InstallerCaps {
            port: true,
            ..InstallerCaps::default()
        };
        let ru = network_screen(Lang::Ru, 443, ExitIpView::Unknown, None, &caps);
        assert!(ru.contains("443"), "{ru}");
        assert!(!ru.contains("неизвестен"), "без exit-ip строки нет: {ru}");
        assert!(!ru.contains("РФ"), "без block-ru строки нет: {ru}");
    }

    #[test]
    fn exit_ip_view_from_check() {
        let r = |e: Option<&str>| crate::vpn::wire::CheckReport {
            exit_ip: e.map(String::from),
            ..Default::default()
        };
        let new = InstallerCaps {
            rename: true,
            ..all_caps()
        };
        assert_eq!(
            exit_ip_view(&r(Some("198.51.100.2")), &new),
            ExitIpView::On("198.51.100.2".into())
        );
        assert_eq!(exit_ip_view(&r(None), &new), ExitIpView::Off);
        assert_eq!(exit_ip_view(&r(Some("")), &new), ExitIpView::Off);
        // До v6.5.0 (нет `rename`) поля в check нет — `null` ничего не значит.
        assert_eq!(exit_ip_view(&r(None), &all_caps()), ExitIpView::Unknown);
        assert_eq!(
            exit_ip_view(&r(Some("198.51.100.2")), &all_caps()),
            ExitIpView::On("198.51.100.2".into())
        );
    }
}
