pub mod handlers;
pub mod menu;
pub mod network;
pub mod render;
pub mod texts;
pub mod users;

use teloxide::types::MessageId;

use crate::i18n::Lang;
use crate::texts::Slot;
use crate::vpn::validate::{ModifyParam, RouteSelection};

/// Куда применить выбранные маршруты: в создаваемого клиента (со всеми уже
/// собранными параметрами диалога) или в существующего. Один экран обслуживает
/// оба сценария, различие живёт здесь, а не в дублирующихся State.
#[derive(Clone)]
pub enum RouteCtx {
    Create {
        name: String,
        expires: Option<String>,
        recreate: bool,
        psk: bool,
    },
    Edit {
        name: String,
    },
    /// Массовая генерация: маршруты ставятся одним `--allowed-ips` на весь
    /// вызов, поэтому пачка обслуживается тем же экраном, что и одиночное
    /// создание.
    Bulk {
        prefix: String,
        count: usize,
        expires: Option<String>,
        psk: bool,
    },
}

impl RouteCtx {
    /// Что показать в заголовке экрана: имя клиента, а для пачки — её префикс.
    pub fn name(&self) -> &str {
        match self {
            RouteCtx::Create { name, .. } | RouteCtx::Edit { name } => name,
            RouteCtx::Bulk { prefix, .. } => prefix,
        }
    }

    /// Идёт создание, а не правка: только тогда есть что «оставить как на
    /// сервере», и только тогда экран показывает кнопку пропуска.
    pub fn is_creating(&self) -> bool {
        !matches!(self, RouteCtx::Edit { .. })
    }
}

/// `prompt` в состояниях текстового ввода — id сообщения с заданным вопросом.
/// Ответ бота редактирует именно его, а не добавляет новое: диалог живёт в
/// одном сообщении, и в чате не копятся мёртвые экраны с кнопками.
#[derive(Clone, Default)]
pub enum State {
    #[default]
    Idle,
    AwaitingName {
        prompt: MessageId,
    },
    AwaitingExpiry {
        name: String,
        recreate: bool,
    },
    AwaitingCustomExpiry {
        name: String,
        recreate: bool,
        prompt: MessageId,
    },
    AwaitingPsk {
        name: String,
        expires: Option<String>,
        recreate: bool,
    },
    // --- маршруты клиента (AllowedIPs): экран пресетов и ручной ввод ---
    AwaitingRoutes {
        ctx: RouteCtx,
        sel: RouteSelection,
        subnet: Option<String>,
        current: Option<String>,
    },
    AwaitingRoutesCustom {
        ctx: RouteCtx,
        prompt: MessageId,
    },
    AwaitingModifyParam {
        name: String,
        prompt: MessageId,
    },
    AwaitingModifyValue {
        name: String,
        param: ModifyParam,
        prompt: MessageId,
    },
    /// Новое имя для клиента `old` (кнопка «✏️ Переименовать»).
    AwaitingRenameName {
        old: String,
        prompt: MessageId,
    },
    /// Свой срок для существующего клиента (кнопка «✏️ Свой» экрана срока).
    AwaitingClientExpiry {
        name: String,
        prompt: MessageId,
    },
    // --- массовая генерация (отдельные state, не перегружают одиночные) ---
    AwaitingBulkPrefix {
        prompt: MessageId,
    },
    AwaitingBulkCount {
        prefix: String,
    },
    AwaitingBulkExpiry {
        prefix: String,
        count: usize,
    },
    AwaitingBulkCustomExpiry {
        prefix: String,
        count: usize,
        prompt: MessageId,
    },
    AwaitingBulkPsk {
        prefix: String,
        count: usize,
        expires: Option<String>,
    },
    // --- группы (#20): диалоги владельца ---
    AwaitingGroupName {
        prompt: MessageId,
    },
    AwaitingGroupRename {
        id: i64,
        prompt: MessageId,
    },
    AwaitingGroupQuota {
        id: i64,
        prompt: MessageId,
    },
    AwaitingGroupAdminId {
        id: i64,
        prompt: MessageId,
    },
    // --- бэкапы (#35, #53) ---
    /// Комментарий: при создании `target == None` (после ответа стартует
    /// бэкап), при правке — `Some(ts)` бандла.
    AwaitingBackupComment {
        target: Option<String>,
        prompt: MessageId,
    },
    AwaitingBackupUpload {
        prompt: MessageId,
    },
    // --- раздел «🌐 Сеть» (только владелец) ---
    /// Новый порт; `current` — только для текста вопроса: при применении
    /// «не текущий» сверяется со свежим `check`.
    AwaitingPort {
        current: u32,
        prompt: MessageId,
    },
    AwaitingExitIp {
        prompt: MessageId,
    },
    // --- самообслуживание и пользователи ---
    /// Подпись нового конфига пользователя.
    AwaitingMyLabel {
        prompt: MessageId,
    },
    AwaitingUserLimit {
        uid: i64,
        prompt: MessageId,
    },
    AwaitingUserExpiry {
        uid: i64,
        prompt: MessageId,
    },
    AwaitingUserDefaultLimit {
        prompt: MessageId,
    },
    AwaitingUserPick {
        prompt: MessageId,
    },
    // --- редактор своих текстов (только владелец) ---
    /// Ждём текст слота на языке `lang`.
    AwaitingText {
        slot: Slot,
        lang: Lang,
        prompt: MessageId,
    },
    /// Предпросмотр показан; `html` сохраняется только по кнопке «Сохранить»
    /// именно этого предпросмотра (`preview` — id его сообщения).
    ConfirmText {
        slot: Slot,
        lang: Lang,
        html: String,
        preview: MessageId,
    },
    /// Срок объявления («3d», «12h»…).
    AwaitingMotdExpiry {
        prompt: MessageId,
    },
    /// Ждём файл текстов (`awgram-texts.toml`).
    AwaitingTextsFile {
        prompt: MessageId,
    },
    /// Сводка загрузки показана; `import` применяется только по кнопке
    /// «Применить» именно этой сводки (`summary` — id её сообщения).
    ConfirmTextsImport {
        import: crate::texts::Import,
        summary: MessageId,
    },
}

#[cfg(test)]
mod tests {
    use super::{RouteCtx, State};
    use teloxide::types::MessageId;

    #[test]
    fn bulk_state_variants_exist() {
        let _ = State::AwaitingBulkPrefix {
            prompt: MessageId(1),
        };
        let _ = State::AwaitingBulkCount {
            prefix: "user".into(),
        };
        let _ = State::AwaitingBulkExpiry {
            prefix: "user".into(),
            count: 10,
        };
        let _ = State::AwaitingBulkCustomExpiry {
            prefix: "user".into(),
            count: 10,
            prompt: MessageId(1),
        };
        let _ = State::AwaitingBulkPsk {
            prefix: "user".into(),
            count: 10,
            expires: None,
        };
    }

    #[test]
    fn backup_states_exist() {
        let _ = State::AwaitingBackupComment {
            target: None,
            prompt: MessageId(1),
        };
        let _ = State::AwaitingBackupComment {
            target: Some("T".into()),
            prompt: MessageId(1),
        };
        let _ = State::AwaitingBackupUpload {
            prompt: MessageId(1),
        };
    }

    #[test]
    fn network_states_exist() {
        let _ = State::AwaitingPort {
            current: 51820,
            prompt: MessageId(1),
        };
        let _ = State::AwaitingExitIp {
            prompt: MessageId(1),
        };
    }

    #[test]
    fn user_states_exist() {
        let p = MessageId(1);
        let _ = State::AwaitingMyLabel { prompt: p };
        let _ = State::AwaitingUserLimit { uid: 1, prompt: p };
        let _ = State::AwaitingUserExpiry { uid: 1, prompt: p };
        let _ = State::AwaitingUserDefaultLimit { prompt: p };
        let _ = State::AwaitingUserPick { prompt: p };
    }

    #[test]
    fn text_states_exist() {
        use crate::i18n::Lang;
        use crate::texts::Slot;
        let p = MessageId(1);
        let _ = State::AwaitingText {
            slot: Slot::Help,
            lang: Lang::En,
            prompt: p,
        };
        let _ = State::ConfirmText {
            slot: Slot::Help,
            lang: Lang::Ru,
            html: "x".into(),
            preview: p,
        };
        let _ = State::AwaitingMotdExpiry { prompt: p };
        let _ = State::AwaitingTextsFile { prompt: p };
        let _ = State::ConfirmTextsImport {
            import: crate::texts::Import::default(),
            summary: p,
        };
    }

    #[test]
    fn route_ctx_exposes_name_and_mode() {
        let create = RouteCtx::Create {
            name: "alice".into(),
            expires: None,
            recreate: false,
            psk: true,
        };
        assert_eq!(create.name(), "alice");
        assert!(create.is_creating());
        let edit = RouteCtx::Edit { name: "bob".into() };
        assert_eq!(edit.name(), "bob");
        assert!(!edit.is_creating());
        let bulk = RouteCtx::Bulk {
            prefix: "user".into(),
            count: 5,
            expires: None,
            psk: false,
        };
        assert_eq!(bulk.name(), "user");
        assert!(
            bulk.is_creating(),
            "пачка тоже создаётся — пропуск доступен"
        );
    }
}
