use teloxide::types::{
    ButtonRequest, InlineKeyboardButton, InlineKeyboardMarkup, KeyboardButton,
    KeyboardButtonRequestUsers, KeyboardMarkup, RequestId,
};

use crate::backup::Key;
use crate::i18n::{self, Lang};
use crate::store::{BackupRow, BackupSchedule};
use crate::texts::LangMode;
use crate::vpn::model::{format_handshake_compact, Client, ClientFilter, Expiry};
use crate::vpn::validate::{NetPreset, RouteKey, RouteMode, RouteSelection};
use crate::vpn::BackupFile;

fn cb(text: &str, data: &str) -> InlineKeyboardButton {
    InlineKeyboardButton::callback(text.to_string(), data.to_string())
}

/// Главное меню владельца. «🌐 Сеть» — если инсталлер знает хоть одну из
/// команд раздела (`block-ru`, `port`, `exit-ip`).
pub fn main_menu(lang: Lang, caps: &crate::vpn::InstallerCaps) -> InlineKeyboardMarkup {
    let mut rows = vec![
        vec![cb(&i18n::btn_clients(lang), "list")],
        vec![cb(&i18n::btn_add(lang), "add")],
        vec![cb(&i18n::btn_bulk(lang), "addbulk")],
        vec![cb(&i18n::btn_stats(lang), "stats")],
        vec![cb(&i18n::btn_backup(lang), "backup")],
        vec![
            cb(&i18n::btn_check(lang), "check"),
            cb(&i18n::btn_diagnose(lang), "diagnose"),
        ],
        vec![
            cb(&i18n::btn_restart(lang), "restart"),
            cb(&i18n::btn_repair(lang), "repair"),
        ],
    ];
    if caps.block_ru || caps.port || caps.exit_ip {
        rows.push(vec![cb(&i18n::btn_network(lang), "net")]);
    }
    rows.push(vec![cb(&i18n::btn_users(lang), "users")]);
    rows.push(vec![cb(&i18n::btn_groups(lang), "groups")]);
    rows.push(vec![cb(&i18n::btn_settings(lang), "settings")]);
    InlineKeyboardMarkup::new(rows)
}

/// Порог метки ⏳ в списке пользователей: осталось не больше трёх дней.
const USER_SOON_SECS: i64 = 3 * 86_400;

/// Раздел «Пользователи»: `rows` — уже вырезанная страница (пользователь,
/// занято, лимит). ⛔ — доступ истёк, ⏳ — осталось ≤ 3 дней.
/// `invites_active` показывает «Отозвать все ссылки», `hold` — «Возобновить
/// сроки».
pub fn users_menu(
    lang: Lang,
    rows: &[(crate::store::UserRow, i64, i64)],
    page: usize,
    pages: usize,
    invites_active: bool,
    hold: bool,
) -> InlineKeyboardMarkup {
    let now = crate::bot::handlers::now_epoch();
    let mut kb: Vec<Vec<InlineKeyboardButton>> = rows
        .iter()
        .map(|(u, used, limit)| {
            let mark = match u.expires_at {
                Some(e) if e <= now => "⛔ ",
                Some(e) if e - now <= USER_SOON_SECS => "⏳ ",
                _ => "",
            };
            vec![cb(
                &format!("{mark}{} · {used}/{limit}", i18n::user_label(u)),
                &format!("u:card:{}", u.user_id),
            )]
        })
        .collect();
    let mut nav = Vec::new();
    if page > 0 {
        nav.push(cb("◀️", &format!("users:p:{}", page - 1)));
    }
    if page + 1 < pages {
        nav.push(cb("▶️", &format!("users:p:{}", page + 1)));
    }
    if !nav.is_empty() {
        kb.push(nav);
    }
    kb.push(vec![cb(&i18n::btn_user_add(lang), "u:add")]);
    kb.push(vec![cb(&i18n::btn_user_invite(lang), "u:inv")]);
    if invites_active {
        kb.push(vec![cb(&i18n::btn_user_invites_revoke(lang), "u:invrev")]);
    }
    if hold {
        kb.push(vec![cb(&i18n::btn_users_resume(lang), "u:resume")]);
    }
    kb.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(kb)
}

/// Reply-клавиатура выбора людей из Telegram (до 10, без ботов) и «Отмена».
pub fn user_pick_keyboard(lang: Lang) -> KeyboardMarkup {
    let request =
        KeyboardButtonRequestUsers::new(RequestId(crate::bot::users::USER_PICK_REQUEST_ID))
            .user_is_bot(false)
            .max_quantity(10)
            .request_name()
            .request_username();
    KeyboardMarkup::new(vec![
        vec![KeyboardButton::new(i18n::btn_pick_users(lang))
            .request(ButtonRequest::RequestUsers(request))],
        vec![KeyboardButton::new(i18n::btn_pick_cancel(lang))],
    ])
    .resize_keyboard()
    .one_time_keyboard()
}

/// Ссылка-приглашение пользователя: отозвать все или назад в список.
pub fn user_invite_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_user_invites_revoke(lang), "u:invrev")],
        vec![cb(&i18n::btn_history_back(lang), "users")],
    ])
}

/// Под уведомлением владельцу о новом пользователе по ссылке.
pub fn user_joined_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(
        &i18n::btn_user_open_card(lang),
        &format!("u:card:{uid}"),
    )]])
}

pub fn user_card_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_user_configs(lang), &format!("u:cfg:{uid}"))],
        vec![
            cb(&i18n::btn_user_limit(lang), &format!("u:lim:{uid}")),
            cb(&i18n::btn_user_expiry(lang), &format!("u:exp:{uid}")),
        ],
        vec![cb(&i18n::btn_user_delete(lang), &format!("u:del:{uid}"))],
        vec![cb(&i18n::btn_history_back(lang), "users")],
    ])
}

/// Конфиги пользователя: каждый открывает обычную карточку клиента.
pub fn user_configs_menu(lang: Lang, uid: i64, names: &[String]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = names
        .iter()
        .map(|n| vec![cb(&format!("📱 {n}"), &format!("client:{n}"))])
        .collect();
    rows.push(vec![cb(
        &i18n::btn_history_back(lang),
        &format!("u:card:{uid}"),
    )]);
    InlineKeyboardMarkup::new(rows)
}

/// Запрос личного лимита: «По умолчанию» сбрасывает его.
pub fn user_limit_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_user_limit_default(lang),
            &format!("u:limdef:{uid}"),
        )],
        vec![cb(&i18n::btn_history_back(lang), &format!("u:card:{uid}"))],
    ])
}

pub fn user_expiry_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb(
                &i18n::btn_user_exp_add(lang, 30),
                &format!("u:expadd:30:{uid}"),
            ),
            cb(
                &i18n::btn_user_exp_add(lang, 90),
                &format!("u:expadd:90:{uid}"),
            ),
            cb(
                &i18n::btn_user_exp_add(lang, 365),
                &format!("u:expadd:365:{uid}"),
            ),
        ],
        vec![cb(
            &i18n::btn_user_exp_custom(lang),
            &format!("u:expc:{uid}"),
        )],
        vec![cb(
            &i18n::btn_user_exp_never(lang),
            &format!("u:expclr:{uid}"),
        )],
        vec![cb(&i18n::btn_history_back(lang), &format!("u:card:{uid}"))],
    ])
}

pub fn user_delete_choice_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_user_delete_keep(lang),
            &format!("u:delkeep:{uid}"),
        )],
        vec![cb(
            &i18n::btn_delete_with_clients(lang),
            &format!("u:delall:{uid}"),
        )],
        vec![cb(&i18n::btn_history_back(lang), &format!("u:card:{uid}"))],
    ])
}

pub fn confirm_user_delete_all_menu(lang: Lang, uid: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_delete_with_clients(lang),
            &format!("u:delallyes:{uid}"),
        )],
        vec![cb(&i18n::btn_history_back(lang), &format!("u:card:{uid}"))],
    ])
}

/// Кнопки экрана «Сеть» — только поддержанные инсталлером действия.
/// `block_ru: None` — состояние не прочиталось: видны и «Включить», и
/// «Выключить» (как адрес выхода на старых инсталлерах).
pub fn network_menu(
    lang: Lang,
    caps: &crate::vpn::InstallerCaps,
    block_ru: Option<&crate::vpn::wire::BlockRuState>,
    exit: &crate::bot::network::ExitIpView,
) -> InlineKeyboardMarkup {
    use crate::bot::network::ExitIpView;
    let mut rows = Vec::new();
    if caps.block_ru {
        let enabled = block_ru.map(|s| s.enabled);
        if enabled != Some(true) {
            rows.push(vec![cb(&i18n::btn_net_block_ru_on(lang), "net:br:on")]);
        }
        if enabled != Some(false) {
            rows.push(vec![cb(&i18n::btn_net_block_ru_off(lang), "net:br:off")]);
        }
        if enabled == Some(true) {
            rows.push(vec![cb(&i18n::btn_net_block_ru_update(lang), "net:br:upd")]);
        }
    }
    if caps.port {
        rows.push(vec![cb(&i18n::btn_net_port(lang), "net:port")]);
    }
    if caps.exit_ip {
        rows.push(vec![cb(&i18n::btn_net_exit(lang), "net:exit")]);
        if *exit != ExitIpView::Off {
            rows.push(vec![cb(&i18n::btn_net_exit_off(lang), "net:exit:off")]);
        }
    }
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

/// Подтверждение действия раздела «Сеть»: «Да» несёт значение в callback
/// (`net:port:go:443`), «Назад» — на экран раздела.
pub fn net_confirm_menu(lang: Lang, go: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_net_yes(lang), go)],
        vec![cb(&i18n::btn_net_back(lang), "net")],
    ])
}

/// Одна кнопка возврата на экран «Сеть»: шаги ввода, отказы, итоги, когда
/// состояние раздела не перечиталось.
pub fn net_back_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_net_back(lang), "net")]])
}

/// Итог смены порта, когда часть клиентов не перевыпущена.
pub fn net_port_partial_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_regen_all(lang), "regen_all")],
        vec![cb(&i18n::btn_net_back(lang), "net")],
    ])
}

/// Выбор профиля оператора для диагностики: «Без оператора», затем по кнопке
/// на оператора из справки инсталлера, «Назад».
pub fn diagnose_carrier_menu(lang: Lang, carriers: &[String]) -> InlineKeyboardMarkup {
    let mut rows = vec![vec![cb(&i18n::btn_diag_none(lang), "diag:none")]];
    rows.extend(carriers.iter().map(|c| vec![cb(c, &format!("diag:{c}"))]));
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

/// Раздел «Группы» — только для владельцев (handlers не показывают его другим).
pub fn groups_menu(lang: Lang, groups: &[(crate::store::GroupRow, i64)]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = groups
        .iter()
        .map(|(g, n)| {
            vec![cb(
                &format!("🗂 {} ({n})", g.name),
                &format!("g:card:{}", g.id),
            )]
        })
        .collect();
    rows.push(vec![cb(&i18n::btn_group_create(lang), "g:new")]);
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

pub fn group_card_menu(lang: Lang, id: i64, has_invite: bool) -> InlineKeyboardMarkup {
    let invite_btn = if has_invite {
        cb(&i18n::btn_invite_revoke(lang), &format!("g:invrev:{id}"))
    } else {
        cb(&i18n::btn_group_invite(lang), &format!("g:inv:{id}"))
    };
    InlineKeyboardMarkup::new(vec![
        // «Клиенты группы» (#20) — существующий скоуп-фильтр списка: тот же
        // callback, что и на экране выбора группового фильтра (gscope:{id}),
        // устанавливает липкий фильтр владельца и рендерит список группы.
        vec![cb(&i18n::btn_group_clients(lang), &format!("gscope:{id}"))],
        vec![
            cb(&i18n::btn_group_rename(lang), &format!("g:ren:{id}")),
            cb(&i18n::btn_group_quota(lang), &format!("g:quota:{id}")),
        ],
        vec![cb(&i18n::btn_group_admins(lang), &format!("g:adm:{id}"))],
        vec![
            invite_btn,
            cb(&i18n::btn_admin_by_id(lang), &format!("g:admid:{id}")),
        ],
        vec![cb(&i18n::btn_group_regen(lang), &format!("g:regen:{id}"))],
        vec![cb(&i18n::btn_group_delete(lang), &format!("g:del:{id}"))],
        vec![cb(&i18n::btn_back(lang), "groups")],
    ])
}

pub fn group_admins_menu(lang: Lang, id: i64, admins: &[i64]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = admins
        .iter()
        .map(|uid| vec![cb(&format!("❌ {uid}"), &format!("g:admdel:{id}:{uid}"))])
        .collect();
    rows.push(vec![cb(&i18n::btn_back(lang), &format!("g:card:{id}"))]);
    InlineKeyboardMarkup::new(rows)
}

pub fn group_delete_choice_menu(lang: Lang, id: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_delete_detach(lang),
            &format!("g:deldetach:{id}"),
        )],
        vec![cb(
            &i18n::btn_delete_with_clients(lang),
            &format!("g:delall:{id}"),
        )],
        vec![cb(&i18n::btn_back(lang), &format!("g:card:{id}"))],
    ])
}

pub fn confirm_group_delete_clients_menu(lang: Lang, id: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_delete_with_clients(lang),
            &format!("g:delallyes:{id}"),
        )],
        vec![cb(&i18n::btn_back(lang), &format!("g:card:{id}"))],
    ])
}

pub fn confirm_group_regen_menu(lang: Lang, id: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_group_regen(lang), &format!("g:regengo:{id}"))],
        vec![cb(&i18n::btn_back(lang), &format!("g:card:{id}"))],
    ])
}

pub fn group_select_menu(lang: Lang, groups: &[crate::store::GroupRow]) -> InlineKeyboardMarkup {
    let rows: Vec<Vec<InlineKeyboardButton>> = groups
        .iter()
        .map(|g| vec![cb(&format!("🗂 {}", g.name), &format!("g:sel:{}", g.id))])
        .collect();
    let _ = lang; // подписи — имена групп, локализация не нужна
    InlineKeyboardMarkup::new(rows)
}

/// Меню группового админа: список/добавить/статистика группы; смена группы —
/// только если групп несколько; «Мои конфиги» — если он ещё и пользователь.
/// `help` — кнопка «Помощь» (задан слот `help` или `support`).
pub fn ga_main_menu(lang: Lang, multi: bool, is_user: bool, help: bool) -> InlineKeyboardMarkup {
    let mut rows = vec![
        vec![cb(&i18n::btn_clients(lang), "list")],
        vec![cb(&i18n::btn_add(lang), "add")],
        vec![cb(&i18n::btn_stats(lang), "stats")],
    ];
    if multi {
        rows.push(vec![cb(&i18n::btn_switch_group(lang), "g:selmenu")]);
    }
    if is_user {
        rows.push(vec![cb(&i18n::btn_my_configs(lang), "my")]);
    }
    if help {
        rows.push(vec![cb(&i18n::btn_help(lang), "help")]);
    }
    InlineKeyboardMarkup::new(rows)
}

/// Экран помощи: одна кнопка «Назад» на домашний экран зрителя (`menu`
/// сама выбирает «Мои конфиги» или меню группового админа).
pub fn help_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_back(lang), "menu")]])
}

/// Клавиатура-«домой» пользователя для мест, где нужна просто клавиатура:
/// его домашний экран — «Мои конфиги».
pub fn user_home_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_my_configs(lang), "my")]])
}

/// Экран «Мои конфиги»: по кнопке на конфиг, «Выпустить» — только когда
/// выпуск разрешён, выбор языка; «Назад» в меню — групповому админу (`ga`),
/// у пользователя этот экран и есть домашний. `help` — кнопка «Помощь»; вызывающий
/// даёт её только пользователю без прав админа (админу она в его меню).
pub fn my_configs_menu(
    lang: Lang,
    names: &[String],
    can_issue: bool,
    ga: bool,
    mode: LangMode,
    help: bool,
) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = names
        .iter()
        .map(|n| vec![cb(&format!("📱 {n}"), &format!("my:c:{n}"))])
        .collect();
    if can_issue {
        rows.push(vec![cb(&i18n::btn_my_issue(lang), "my:new")]);
    }
    // В принудительном режиме язык один на всех — кнопки выбора нет.
    if mode.forced().is_none() {
        rows.push(vec![cb(&i18n::btn_language(lang), "lang:pick")]);
    }
    if help {
        rows.push(vec![cb(&i18n::btn_help(lang), "help")]);
    }
    if ga {
        rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    }
    InlineKeyboardMarkup::new(rows)
}

/// Экран истёкшего доступа: кнопок нет, групповому админу — «Назад» в меню.
pub fn my_expired_menu(lang: Lang, ga: bool) -> InlineKeyboardMarkup {
    let rows = if ga {
        vec![vec![cb(&i18n::btn_back(lang), "menu")]]
    } else {
        Vec::new()
    };
    InlineKeyboardMarkup::new(rows)
}

/// Карточка своего конфига: перевыпуск и удаление (оба — с подтверждением).
pub fn my_config_card_menu(lang: Lang, name: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb(&i18n::btn_regen(lang), &format!("my:r:{name}")),
            cb(&i18n::btn_my_delete(lang), &format!("my:d:{name}")),
        ],
        vec![cb(&i18n::btn_history_back(lang), "my")],
    ])
}

/// Подтверждение действия над своим конфигом.
pub fn my_confirm_menu(lang: Lang, yes_cb: &str, back_cb: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_my_yes(lang), yes_cb)],
        vec![cb(&i18n::btn_history_back(lang), back_cb)],
    ])
}

/// Одна кнопка «Назад» к «Моим конфигам» (ввод метки, ошибки).
pub fn my_back_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_history_back(lang), "my")]])
}

pub fn move_client_menu(
    lang: Lang,
    name: &str,
    groups: &[crate::store::GroupRow],
) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = groups
        .iter()
        .map(|g| {
            vec![cb(
                &format!("🗂 {}", g.name),
                &format!("gmoveto:{}:{name}", g.id),
            )]
        })
        .collect();
    rows.push(vec![cb(
        &i18n::no_group_label(lang),
        &format!("gmoveto:none:{name}"),
    )]);
    rows.push(vec![cb(&i18n::btn_back(lang), &format!("client:{name}"))]);
    InlineKeyboardMarkup::new(rows)
}

/// Экран выбора группового фильтра списка (владелец): все / без группы / группа.
/// Текущий скоуп помечен ✅ — как активный статус-фильтр в `filter_row`.
pub fn group_scope_menu(
    lang: Lang,
    groups: &[crate::store::GroupRow],
    current: crate::store::ListScope,
) -> InlineKeyboardMarkup {
    use crate::store::ListScope;
    let mark = |s: ListScope| if s == current { "✅ " } else { "" };
    let mut rows = vec![
        vec![cb(
            &format!("{}{}", mark(ListScope::All), i18n::btn_scope_all(lang)),
            "gscope:all",
        )],
        vec![cb(
            &format!("{}{}", mark(ListScope::NoGroup), i18n::no_group_label(lang)),
            "gscope:none",
        )],
    ];
    rows.extend(groups.iter().map(|g| {
        vec![cb(
            &format!("{}🗂 {}", mark(ListScope::Group(g.id)), g.name),
            &format!("gscope:{}", g.id),
        )]
    }));
    rows.push(vec![cb(&i18n::btn_back(lang), "list")]);
    InlineKeyboardMarkup::new(rows)
}

pub fn slug_recommend_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_slug_enable(lang), "set:slug:on")]])
}

/// Экран выбора языка при первом запуске — показывает оба варианта
/// одновременно (ещё не знаем предпочтение пользователя), без опоры на `lang`.
pub fn language_select() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![
        cb("🇷🇺 Русский", "lang:ru"),
        cb("🇬🇧 English", "lang:en"),
    ]])
}

#[allow(clippy::too_many_arguments)]
pub fn settings_menu(
    lang: Lang,
    psk_default: bool,
    name_slug: bool,
    deliver_conf: bool,
    deliver_qr: bool,
    deliver_link: bool,
    user_limit: i64,
    mode: LangMode,
) -> InlineKeyboardMarkup {
    let mut rows = Vec::new();
    // В принудительном режиме язык один на всех — выбор языка не нужен.
    if mode.forced().is_none() {
        rows.push(vec![
            cb(&i18n::btn_lang_ru(lang), "set:lang:ru"),
            cb(&i18n::btn_lang_en(lang), "set:lang:en"),
        ]);
    }
    rows.push(vec![cb(&i18n::btn_lang_mode(lang, mode), "set:langmode")]);
    rows.extend(vec![
        vec![cb(
            &i18n::btn_psk_toggle(lang, psk_default),
            if psk_default {
                "set:psk:off"
            } else {
                "set:psk:on"
            },
        )],
        vec![cb(
            &i18n::btn_slug_toggle(lang, name_slug),
            if name_slug {
                "set:slug:off"
            } else {
                "set:slug:on"
            },
        )],
        vec![cb(
            &i18n::btn_conf_toggle(lang, deliver_conf),
            if deliver_conf {
                "set:conf:off"
            } else {
                "set:conf:on"
            },
        )],
        vec![cb(
            &i18n::btn_qr_toggle(lang, deliver_qr),
            if deliver_qr {
                "set:qr:off"
            } else {
                "set:qr:on"
            },
        )],
        vec![cb(
            &i18n::btn_link_toggle(lang, deliver_link),
            if deliver_link {
                "set:link:off"
            } else {
                "set:link:on"
            },
        )],
        vec![cb(
            &i18n::btn_user_default_limit(lang, user_limit),
            "set:ulimit",
        )],
        vec![cb(&i18n::btn_texts(lang), "tx")],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ]);
    InlineKeyboardMarkup::new(rows)
}

// Подписи пресетов срока действия не входят в каталог `i18n` (см. brief задачи
// 5) — локализуются здесь напрямую, без изменения `i18n.rs`.
fn day_label(lang: Lang, days: u32) -> String {
    match lang {
        Lang::Ru => format!("{days}д"),
        Lang::En => format!("{days}d"),
    }
}

/// Допустимые пресеты дней для правки срока (`xpe:`/`xps:`).
pub const EXPIRY_PRESET_DAYS: [u32; 4] = [7, 30, 90, 180];

pub fn expiry_menu(lang: Lang) -> InlineKeyboardMarkup {
    let none_txt = match lang {
        Lang::Ru => "Без срока",
        Lang::En => "No expiry",
    };
    let custom_txt = match lang {
        Lang::Ru => "✏️ Свой",
        Lang::En => "✏️ Custom",
    };
    InlineKeyboardMarkup::new(vec![
        vec![cb(none_txt, "exp:none")],
        vec![
            cb(&day_label(lang, 1), "exp:1d"),
            cb(&day_label(lang, 7), "exp:7d"),
            cb(&day_label(lang, 14), "exp:14d"),
        ],
        vec![
            cb(&day_label(lang, 30), "exp:30d"),
            cb(&day_label(lang, 90), "exp:90d"),
            cb(&day_label(lang, 180), "exp:180d"),
        ],
        vec![
            cb(&day_label(lang, 365), "exp:365d"),
            cb(custom_txt, "exp:custom"),
        ],
    ])
}

/// Экран правки срока существующего клиента. «Продлить» (`xpe:`) имеет смысл
/// только при заданном сроке; «Без срока» (`xpn:`) — когда есть что снимать
/// (срок или нечитаемая метка). Пресеты дней — `EXPIRY_PRESET_DAYS`.
pub fn expiry_edit_menu(lang: Lang, name: &str, current: &Expiry) -> InlineKeyboardMarkup {
    let mut rows = Vec::new();
    if matches!(current, Expiry::At(_)) {
        rows.push(
            EXPIRY_PRESET_DAYS
                .iter()
                .map(|d| {
                    cb(
                        &i18n::btn_expiry_extend(lang, &day_label(lang, *d)),
                        &format!("xpe:{d}:{name}"),
                    )
                })
                .collect(),
        );
    }
    rows.push(
        EXPIRY_PRESET_DAYS
            .iter()
            .map(|d| cb(&day_label(lang, *d), &format!("xps:{d}:{name}")))
            .collect(),
    );
    let custom_txt = match lang {
        Lang::Ru => "✏️ Свой",
        Lang::En => "✏️ Custom",
    };
    rows.push(vec![cb(custom_txt, &format!("xpc:{name}"))]);
    if !matches!(current, Expiry::Never) {
        rows.push(vec![cb(
            &i18n::btn_expiry_clear(lang),
            &format!("xpn:{name}"),
        )]);
    }
    rows.push(vec![cb(&i18n::btn_back(lang), &format!("client:{name}"))]);
    InlineKeyboardMarkup::new(rows)
}

/// Экран выбора количества для массовой генерации: пресеты 1/3/5/10 (cap=10 —
/// лимит альбома Telegram). Callback `bulk:N`.
pub fn bulk_count_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb("1", "bulk:1"),
            cb("3", "bulk:3"),
            cb("5", "bulk:5"),
            cb("10", "bulk:10"),
        ],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

/// Экран выбора срока для массовой генерации. Копия `expiry_menu`, но с
/// `bulkexp:` префиксами (чтобы bulk- и одиночный-потоки шли через разные
/// Action без условной логики в общем обработчике `Expiry`).
pub fn bulk_expiry_menu(lang: Lang) -> InlineKeyboardMarkup {
    let none_txt = match lang {
        Lang::Ru => "Без срока",
        Lang::En => "No expiry",
    };
    let custom_txt = match lang {
        Lang::Ru => "✏️ Свой",
        Lang::En => "✏️ Custom",
    };
    InlineKeyboardMarkup::new(vec![
        vec![cb(none_txt, "bulkexp:none")],
        vec![
            cb(&day_label(lang, 1), "bulkexp:1d"),
            cb(&day_label(lang, 7), "bulkexp:7d"),
            cb(&day_label(lang, 14), "bulkexp:14d"),
        ],
        vec![
            cb(&day_label(lang, 30), "bulkexp:30d"),
            cb(&day_label(lang, 90), "bulkexp:90d"),
            cb(&day_label(lang, 180), "bulkexp:180d"),
        ],
        vec![
            cb(&day_label(lang, 365), "bulkexp:365d"),
            cb(custom_txt, "bulkexp:custom"),
        ],
    ])
}

/// Шаг выбора PSK в диалоге `add` — дефолтная опция (по настройке
/// `settings.psk_default()`) идёт первой кнопкой.
pub fn psk_step(lang: Lang, default_on: bool) -> InlineKeyboardMarkup {
    let (first, second) = if default_on {
        (
            cb(&i18n::btn_create_with_psk(lang), "add:psk:on"),
            cb(&i18n::btn_create_no_psk(lang), "add:psk:off"),
        )
    } else {
        (
            cb(&i18n::btn_create_no_psk(lang), "add:psk:off"),
            cb(&i18n::btn_create_with_psk(lang), "add:psk:on"),
        )
    };
    InlineKeyboardMarkup::new(vec![
        vec![first, second],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

/// Шаг выбора PSK в bulk-диалоге — как `psk_step`, но с `bulkadd:psk:` callback'ами
/// (чтобы попасть в Action::AddBulkPsk, а не в одиночный Action::AddPsk).
pub fn bulk_psk_step(lang: Lang, default_on: bool) -> InlineKeyboardMarkup {
    let (first, second) = if default_on {
        (
            cb(&i18n::btn_create_with_psk(lang), "bulkadd:psk:on"),
            cb(&i18n::btn_create_no_psk(lang), "bulkadd:psk:off"),
        )
    } else {
        (
            cb(&i18n::btn_create_no_psk(lang), "bulkadd:psk:off"),
            cb(&i18n::btn_create_with_psk(lang), "bulkadd:psk:on"),
        )
    };
    InlineKeyboardMarkup::new(vec![
        vec![first, second],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

/// Ряд фильтра списка: [Все] [🟢 Онлайн] [🔴 Оффлайн] [🟡 Никогда].
/// Активный фильтр помечается ✅-префиксом. Подписи локализуются здесь
/// (как day_label), не входят в каталог i18n. Callback `listfilter:{as_str}`.
fn filter_label(lang: Lang, f: ClientFilter) -> String {
    let mark = f.mark();
    let name = match (lang, f) {
        (Lang::Ru, ClientFilter::All) => "Все",
        (Lang::En, ClientFilter::All) => "All",
        (Lang::Ru, ClientFilter::Online) => "Онлайн",
        (Lang::En, ClientFilter::Online) => "Online",
        (Lang::Ru, ClientFilter::Offline) => "Оффлайн",
        (Lang::En, ClientFilter::Offline) => "Offline",
        (Lang::Ru, ClientFilter::Never) => "Никогда",
        (Lang::En, ClientFilter::Never) => "Never",
    };
    format!("{mark} {name}")
}

fn filter_row(lang: Lang, current: ClientFilter) -> Vec<InlineKeyboardButton> {
    [
        ClientFilter::All,
        ClientFilter::Online,
        ClientFilter::Offline,
        ClientFilter::Never,
    ]
    .iter()
    .map(|&f| {
        // Активный фильтр помечается ✅ — кнопка-переключатель, неубираемый
        // индикатор текущего режима просмотра списка.
        let prefix = if f == current { "✅ " } else { "" };
        cb(
            &format!("{prefix}{}", filter_label(lang, f)),
            &format!("listfilter:{}", f.as_str()),
        )
    })
    .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn clients_list(
    lang: Lang,
    clients: &[Client],
    expiries: &[Expiry],
    now: i64,
    page: usize,
    per_page: usize,
    current_filter: ClientFilter,
    is_owner: bool,
    scope_label: Option<&str>,
    user_owned: &std::collections::HashSet<String>,
) -> InlineKeyboardMarkup {
    if per_page == 0 {
        return InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_back(lang), "menu")]]);
    }

    let start = page * per_page;
    let mut rows: Vec<Vec<InlineKeyboardButton>> = clients
        .iter()
        .enumerate()
        .skip(start)
        .take(per_page)
        .map(|(i, c)| {
            let mark = c.mark(now);
            // Компактный handshake («2 мин», «никогда») — требуется stats()
            // (last_handshake есть только в stats --json, не в list --json).
            let hs = format_handshake_compact(lang, now, c.last_handshake.unwrap_or(0));
            let exp = expiries.get(i).copied().unwrap_or(Expiry::Never);
            // 👤 — конфиг принадлежит пользователю, а не самому владельцу.
            let who = if user_owned.contains(&c.name) {
                "👤 "
            } else {
                ""
            };
            let label = match crate::vpn::model::format_expiry_badge(lang, now, exp) {
                Some(badge) => format!("{who}{mark} {} · {hs} {badge}", c.name),
                None => format!("{who}{mark} {} · {hs}", c.name),
            };
            vec![cb(&label, &format!("client:{}", c.name))]
        })
        .collect();

    let total_pages = clients.len().div_ceil(per_page).max(1);
    // 🔄 всегда в nav-ряду: перерисовывает ТЕКУЩУЮ страницу со свежими данными.
    // Callback `page:{page}` → Action::Page (он заново зовёт vpn.list_enriched() —
    // список берёт status_code из list и last_handshake/rx/tx из stats), поэтому
    // refresh сохраняет страницу, а не сбрасывает на 0. На одностраничном списке
    // это единственная кнопка ряда; на многостраничном встаёт между пагинацией:
    // [◀️] [🔄] [▶️].
    let mut nav = Vec::new();
    if page > 0 {
        nav.push(cb("◀️", &format!("page:{}", page - 1)));
    }
    nav.push(cb(&i18n::btn_refresh(lang), &format!("page:{page}")));
    if page + 1 < total_pages {
        nav.push(cb("▶️", &format!("page:{}", page + 1)));
    }
    rows.push(nav);
    let mut filter_btns = filter_row(lang, current_filter);
    // Кнопка «🗂» — фильтр списка по группе; видна только владельцу
    // (групповому админу скоуп и так задаёт его текущая группа). Несёт имя
    // текущего скоупа — липкий фильтр по группе не должен быть невидимым.
    if is_owner {
        filter_btns.push(cb(&i18n::btn_scope(lang, scope_label), "gscope"));
    }
    rows.push(filter_btns);
    // «Перевыпустить всех» — глобальное действие, групповому админу не
    // показываем (Action::RegenAll всё равно owner-only).
    if is_owner {
        rows.push(vec![cb(&i18n::btn_regen_all(lang), "regen_all")]);
    }
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

/// Клавиатура пустой выборки списка: клиенты на сервере есть, но липкий
/// статус-фильтр/групповой скоуп ничего не пропустил. Обязана оставлять
/// кнопки смены фильтра и (владельцу) скоупа — иначе «Без группы» при
/// полностью распределённых клиентах запирает раздел клиентов (#20).
pub fn clients_empty_menu(
    lang: Lang,
    current_filter: ClientFilter,
    is_owner: bool,
    scope_label: Option<&str>,
) -> InlineKeyboardMarkup {
    let mut filter_btns = filter_row(lang, current_filter);
    if is_owner {
        filter_btns.push(cb(&i18n::btn_scope(lang, scope_label), "gscope"));
    }
    InlineKeyboardMarkup::new(vec![filter_btns, vec![cb(&i18n::btn_back(lang), "menu")]])
}

/// Единственная кнопка «◀️ Назад» под запросом текстового ввода. Ведёт на
/// `menu` — тот сбрасывает диалог в Idle, поэтому отменённый ввод не съедает
/// следующее сообщение пользователя как ответ на вопрос.
pub fn cancel_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_back(lang), "menu")]])
}

fn route_toggle(
    lang: Lang,
    sel: RouteSelection,
    key: RouteKey,
    label: &str,
) -> InlineKeyboardButton {
    let mark = if sel.get(key) { "✅" } else { "⬜" };
    let _ = lang;
    cb(
        &format!("{mark} {label}"),
        &format!("aip:t:{}", key.as_str()),
    )
}

/// Экран выбора AllowedIPs: переключатель режима, тумблеры пресетов + ручной
/// ввод. Один и тот же для создания и правки, различия — две кнопки:
/// «⏭ Как на сервере» есть только при создании (пропустить шаг),
/// «▶️ Применить» — только когда что-то выбрано (иначе применять нечего, и
/// мёртвая кнопка вводила бы в заблуждение). Кнопка подсети VPN появляется,
/// только если `check` её отдал; в режиме исключений её и «Весь трафик» нет —
/// туда они не вписываются (VPN-подсеть возвращается в список сама).
pub fn allowed_ips_menu(
    lang: Lang,
    sel: RouteSelection,
    vpn_subnet: Option<&str>,
    creating: bool,
) -> InlineKeyboardMarkup {
    let net = |p: NetPreset| route_toggle(lang, sel, RouteKey::Net(p), p.cidr());
    let mut rows = vec![
        vec![cb(&i18n::btn_route_mode(lang, sel.mode), "aip:mode")],
        vec![
            net(NetPreset::Net10),
            net(NetPreset::Net172),
            net(NetPreset::Net192),
        ],
        vec![
            net(NetPreset::Net10_0),
            net(NetPreset::Net10_1),
            net(NetPreset::Net192_0),
        ],
        vec![
            net(NetPreset::Net192_1),
            net(NetPreset::Net192_10),
            net(NetPreset::Net192_100),
        ],
    ];
    let mut group = vec![route_toggle(
        lang,
        sel,
        RouteKey::Local,
        &i18n::btn_route_local(lang),
    )];
    if sel.mode == RouteMode::Include {
        if let Some(subnet) = vpn_subnet {
            group.push(route_toggle(
                lang,
                sel,
                RouteKey::Vpn,
                &i18n::btn_route_vpn(lang, subnet),
            ));
        }
        group.push(route_toggle(
            lang,
            sel,
            RouteKey::All,
            &i18n::btn_route_all(lang),
        ));
    }
    rows.push(group);
    let mut manual = vec![cb(&i18n::btn_route_custom(lang), "aip:custom")];
    if creating {
        manual.push(cb(&i18n::btn_route_skip(lang), "aip:skip"));
    }
    rows.push(manual);
    if !sel.is_empty() {
        rows.push(vec![cb(&i18n::btn_route_apply(lang), "aip:apply")]);
    }
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

/// Чей конфиг: ничей, в группе или у пользователя. От этого зависят кнопки
/// «Передать пользователю» / «Забрать» / «Группа» на карточке владельца.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardOwnership {
    Free,
    InGroup,
    User,
}

pub fn client_card(
    lang: Lang,
    name: &str,
    is_owner: bool,
    ownership: CardOwnership,
    caps: &crate::vpn::InstallerCaps,
) -> InlineKeyboardMarkup {
    let conf_txt = match lang {
        Lang::Ru => "📄 Конфиг",
        Lang::En => "📄 Config",
    };
    let del_txt = match lang {
        Lang::Ru => "🗑 Удалить",
        Lang::En => "🗑 Delete",
    };
    let mut rows = vec![
        vec![
            cb(conf_txt, &format!("conf:{name}")),
            cb(&i18n::btn_card_qr(lang), &format!("qr:{name}")),
        ],
        vec![
            cb(&i18n::btn_card_link(lang), &format!("uri:{name}")),
            cb(&i18n::btn_card_all(lang), &format!("all:{name}")),
        ],
        vec![
            cb(&i18n::btn_regen(lang), &format!("regen:{name}")),
            cb(del_txt, &format!("del:{name}")),
        ],
    ];
    // «Изменить» и «Перенести» — owner-only (их Action'ы гейтятся ролью,
    // групповому админу мёртвые кнопки не показываем); «История» и
    // «Переименовать» — всем, кто видит карточку.
    let mut util_row = Vec::new();
    if is_owner {
        util_row.push(cb(&i18n::btn_modify(lang), &format!("mod:{name}")));
    }
    util_row.push(cb(&i18n::btn_history(lang), &format!("history:{name}")));
    // «Переименовать» — владельцу и групповому админу (клиент в его скоупе,
    // иначе карточку он не увидел бы), только если инсталлер знает `rename`.
    if caps.rename {
        util_row.push(cb(&i18n::btn_rename(lang), &format!("ren:{name}")));
    }
    // «Срок» — тем же ролям, только если инсталлер знает `expiry`.
    if caps.expiry {
        util_row.push(cb(&i18n::btn_expiry_edit(lang), &format!("xp:{name}")));
    }
    rows.push(util_row);
    // Конфиг пользователя в группу не переносится: у него уже есть хозяин.
    if is_owner && ownership != CardOwnership::User {
        rows.push(vec![cb(
            &i18n::btn_client_move(lang),
            &format!("gmove:{name}"),
        )]);
    }
    if is_owner {
        match ownership {
            CardOwnership::Free => {
                rows.push(vec![cb(&i18n::btn_assign(lang), &format!("ua:{name}"))])
            }
            CardOwnership::User => {
                rows.push(vec![cb(&i18n::btn_unassign(lang), &format!("uun:{name}"))])
            }
            CardOwnership::InGroup => {}
        }
    }
    rows.push(vec![cb(&i18n::btn_back(lang), "menu")]);
    InlineKeyboardMarkup::new(rows)
}

/// Выбор пользователя для передачи конфига `name` (`uat:{id}:{name}`).
pub fn assign_pick_menu(
    lang: Lang,
    name: &str,
    users: &[crate::store::UserRow],
) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<InlineKeyboardButton>> = users
        .iter()
        .map(|u| {
            vec![cb(
                &format!("👤 {}", i18n::user_label(u)),
                &format!("uat:{}:{name}", u.user_id),
            )]
        })
        .collect();
    rows.push(vec![cb(&i18n::btn_back(lang), &format!("client:{name}"))]);
    InlineKeyboardMarkup::new(rows)
}

/// Клавиатура экрана «История»: одна кнопка возврата к карточке клиента
/// (не к главному меню — история открывается из карточки).
pub fn client_history(lang: Lang, name: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(
        &i18n::btn_history_back(lang),
        &format!("client:{name}"),
    )]])
}

pub fn confirm_delete(lang: Lang, name: &str) -> InlineKeyboardMarkup {
    let yes_txt = match lang {
        Lang::Ru => "✅ Да, удалить",
        Lang::En => "✅ Yes, delete",
    };
    InlineKeyboardMarkup::new(vec![vec![
        cb(yes_txt, &format!("delyes:{name}")),
        cb(&i18n::btn_back(lang), "menu"),
    ]])
}

pub fn confirm_recreate(lang: Lang, name: &str) -> InlineKeyboardMarkup {
    let yes_txt = match lang {
        Lang::Ru => "♻️ Пересоздать",
        Lang::En => "♻️ Recreate",
    };
    InlineKeyboardMarkup::new(vec![vec![
        cb(yes_txt, &format!("recreate:{name}")),
        cb(&i18n::btn_back(lang), "menu"),
    ]])
}

pub fn confirm_regen_all(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_regen_all_go(lang), "regen_all_go")],
        vec![cb(&i18n::btn_regen_all_routes(lang), "regen_all_routes")],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

pub fn modify_param_menu(lang: Lang, name: &str) -> InlineKeyboardMarkup {
    use crate::vpn::validate::ModifyParam;
    InlineKeyboardMarkup::new(vec![
        vec![
            cb(
                &i18n::modify_param_label(lang, ModifyParam::Keepalive),
                &format!("modparam:{name}:keepalive"),
            ),
            cb(
                &i18n::modify_param_label(lang, ModifyParam::Dns),
                &format!("modparam:{name}:dns"),
            ),
        ],
        vec![
            cb(
                &i18n::modify_param_label(lang, ModifyParam::AllowedIps),
                &format!("modparam:{name}:allowedips"),
            ),
            cb(
                &i18n::modify_param_label(lang, ModifyParam::Endpoint),
                &format!("modparam:{name}:endpoint"),
            ),
        ],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

pub fn confirm_restart_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_restart_go(lang), "restart_go")],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

pub fn backup_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_backup_new(lang), "bk:new")],
        vec![cb(&i18n::btn_backup_list(lang), "bk:list")],
        vec![cb(&i18n::btn_backup_upload(lang), "bk:upload")],
        vec![cb(&i18n::btn_backup_sched(lang), "bk:sched")],
        vec![cb(&i18n::btn_back(lang), "menu")],
    ])
}

/// Бандлы бота (по ключу `<ts>`), затем снапшоты инсталлера (`i:<ts>`).
/// Строки, ts которых не разбирается обратно в `Key`, пропускаются: их
/// `bk:card:<ts>` либо не влезет в 64 байта лимита callback'а Telegram, либо
/// не распарсится на приёме — кнопка была бы мёртвой, а с ней и весь экран.
pub fn backups_list(lang: Lang, rows: &[BackupRow], snaps: &[BackupFile]) -> InlineKeyboardMarkup {
    let mut out: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    for r in rows {
        if let Some(ts) = crate::backup::format::ts_from_bundle_name(&r.name) {
            if Key::parse(ts).is_none() {
                continue;
            }
            out.push(vec![cb(
                &i18n::backup_list_row(lang, r),
                &format!("bk:card:{}", Key::Bundle(ts.into()).encode()),
            )]);
        }
    }
    for s in snaps {
        if let Some(ts) = crate::backup::format::ts_from_awg_name(&s.name) {
            if Key::parse(ts).is_none() {
                continue;
            }
            out.push(vec![cb(
                &i18n::snapshot_row(lang, s),
                &format!("bk:card:{}", Key::Installer(ts.into()).encode()),
            )]);
        }
    }
    out.push(vec![cb(&i18n::btn_back(lang), "backup")]);
    InlineKeyboardMarkup::new(out)
}

pub fn backup_card(lang: Lang, ts: &str, pinned: bool) -> InlineKeyboardMarkup {
    let k = Key::Bundle(ts.into()).encode();
    let mut rows = vec![
        vec![cb(&i18n::btn_restore(lang), &format!("bk:restore:{k}"))],
        vec![cb(&i18n::btn_comment(lang), &format!("bk:comment:{ts}")), {
            let label = if pinned {
                i18n::btn_unpin(lang)
            } else {
                i18n::btn_pin(lang)
            };
            cb(
                &label,
                &format!("bk:pin:{ts}:{}", if pinned { "off" } else { "on" }),
            )
        }],
        vec![cb(&i18n::btn_verify(lang), &format!("bk:verify:{ts}"))],
        vec![
            cb(&i18n::btn_download_bundle(lang), &format!("bk:dl:{k}")),
            cb(&i18n::btn_download_awg(lang), &format!("bk:dlawg:{k}")),
        ],
    ];
    if !pinned {
        rows.push(vec![cb(
            &i18n::btn_delete_backup(lang),
            &format!("bk:del:{k}"),
        )]);
    }
    rows.push(vec![cb(&i18n::btn_to_backups(lang), "bk:list")]);
    InlineKeyboardMarkup::new(rows)
}

pub fn installer_card(lang: Lang, ts: &str) -> InlineKeyboardMarkup {
    let k = Key::Installer(ts.into()).encode();
    InlineKeyboardMarkup::new(vec![
        vec![cb(&i18n::btn_restore(lang), &format!("bk:restore:{k}"))],
        vec![cb(&i18n::btn_download(lang), &format!("bk:dl:{k}"))],
        vec![cb(&i18n::btn_delete_backup(lang), &format!("bk:del:{k}"))],
        vec![cb(&i18n::btn_to_backups(lang), "bk:list")],
    ])
}

pub fn confirm_restore(lang: Lang, key: &Key, has_db: bool) -> InlineKeyboardMarkup {
    let k = key.encode();
    let mut rows = Vec::new();
    if has_db {
        rows.push(vec![cb(
            &i18n::btn_restore_with_db(lang),
            &format!("bk:restore_yes:{k}:db"),
        )]);
    }
    rows.push(vec![cb(
        &i18n::btn_restore_awg_only(lang),
        &format!("bk:restore_yes:{k}:awg"),
    )]);
    rows.push(vec![cb(&i18n::btn_back(lang), &format!("bk:card:{k}"))]);
    InlineKeyboardMarkup::new(rows)
}

pub fn confirm_backup_delete(lang: Lang, key: &Key) -> InlineKeyboardMarkup {
    let k = key.encode();
    InlineKeyboardMarkup::new(vec![vec![
        cb(&i18n::btn_confirm(lang), &format!("bk:del_yes:{k}")),
        cb(&i18n::btn_back(lang), &format!("bk:card:{k}")),
    ]])
}

pub fn backup_comment_menu(lang: Lang, editing: bool) -> InlineKeyboardMarkup {
    let first = if editing {
        cb(&i18n::btn_clear_comment(lang), "bk:comment_clear")
    } else {
        cb(&i18n::btn_skip_comment(lang), "bk:new_skip")
    };
    InlineKeyboardMarkup::new(vec![vec![first], vec![cb(&i18n::btn_back(lang), "backup")]])
}

pub fn backup_upload_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb(&i18n::btn_back(lang), "backup")]])
}

pub fn backup_sched_menu(lang: Lang, s: &BackupSchedule) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            &i18n::btn_sched_period(lang, s.period),
            "bk:sched:period",
        )],
        vec![cb(
            &i18n::btn_sched_time(lang, s.hour, s.minute),
            "bk:sched:time",
        )],
        vec![cb(&i18n::btn_sched_keep(lang, s.keep), "bk:sched:keep")],
        vec![cb(
            &i18n::btn_sched_notify(lang, s.notify_ok),
            "bk:sched:notify",
        )],
        vec![cb(&i18n::btn_sched_db(lang, s.include_db), "bk:sched:db")],
        vec![cb(&i18n::btn_back(lang), "backup")],
    ])
}

/// Клавиатура под уведомлением планировщика: к списку бэкапов или к
/// настройкам автобэкапа.
pub fn backup_notice_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![
        cb(&i18n::btn_backup_list(lang), "bk:list"),
        cb(&i18n::btn_backup_sched(lang), "bk:sched"),
    ]])
}

#[cfg(test)]
mod tests {
    #[test]
    fn client_card_ownership_buttons() {
        let caps = no_caps();
        let d = |owner: bool, o: CardOwnership| {
            all_callback_data(&client_card(Lang::Ru, "x", owner, o, &caps))
        };
        let has = |v: &[String], k: &str| v.contains(&k.to_string());
        let free = d(true, CardOwnership::Free);
        assert!(has(&free, "ua:x") && has(&free, "gmove:x") && !has(&free, "uun:x"));
        let user = d(true, CardOwnership::User);
        assert!(has(&user, "uun:x") && !has(&user, "ua:x") && !has(&user, "gmove:x"));
        let grp = d(true, CardOwnership::InGroup);
        assert!(!has(&grp, "ua:x") && !has(&grp, "uun:x") && has(&grp, "gmove:x"));
        for o in [
            CardOwnership::Free,
            CardOwnership::InGroup,
            CardOwnership::User,
        ] {
            let v = d(false, o);
            assert!(!has(&v, "ua:x") && !has(&v, "uun:x"));
        }
    }

    #[test]
    fn clients_list_marks_user_configs() {
        let c = |n: &str| Client {
            name: n.into(),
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
        let owned: std::collections::HashSet<String> = ["u".to_string()].into();
        let texts = all_button_texts(&clients_list(
            Lang::Ru,
            &[c("u"), c("m")],
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            None,
            &owned,
        ));
        assert!(texts
            .iter()
            .any(|t| t.starts_with("👤 ") && t.contains(" u ")));
        assert!(!texts
            .iter()
            .any(|t| t.starts_with("👤 ") && t.contains(" m ")));
    }

    use super::*;

    /// Инсталлер без новых команд (`rename`, `expiry` …).
    fn no_caps() -> crate::vpn::InstallerCaps {
        crate::vpn::InstallerCaps::default()
    }

    /// Есть ли в строке клавиатуры кнопка с данным callback.
    fn row_has(row: &[InlineKeyboardButton], data: &str) -> bool {
        row.iter().any(|b| {
            matches!(&b.kind,
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == data)
        })
    }

    fn all_callback_data(kb: &InlineKeyboardMarkup) -> Vec<String> {
        kb.inline_keyboard
            .iter()
            .flatten()
            .filter_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.clone()),
                _ => None,
            })
            .collect()
    }

    /// Подпись кнопки с данным callback (первое совпадение).
    fn label_of(kb: &InlineKeyboardMarkup, data: &str) -> Option<String> {
        kb.inline_keyboard
            .iter()
            .flatten()
            .find_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == data => {
                    Some(b.text.clone())
                }
                _ => None,
            })
    }

    #[test]
    fn main_menu_has_expected_actions() {
        let data = all_callback_data(&main_menu(Lang::Ru, &no_caps()));
        for expected in [
            "list", "add", "addbulk", "stats", "backup", "check", "diagnose", "restart", "repair",
            "settings",
        ] {
            assert!(data.contains(&expected.to_string()), "missing {expected}");
        }
    }

    #[test]
    fn bulk_psk_step_emits_bulkadd_callbacks() {
        let data = all_callback_data(&bulk_psk_step(Lang::Ru, true));
        assert!(data.contains(&"bulkadd:psk:on".to_string()));
        assert!(!data.iter().any(|d| d.starts_with("add:psk:")));
    }

    #[test]
    fn main_menu_has_restart_and_repair() {
        let data = all_callback_data(&main_menu(Lang::Ru, &no_caps()));
        assert!(data.contains(&"restart".to_string()));
        assert!(data.contains(&"repair".to_string()));
    }

    #[test]
    fn client_card_has_modify_button() {
        let data = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(data.contains(&"mod:alice".to_string()));
    }

    #[test]
    fn modify_param_menu_has_four_params_and_back() {
        let data = all_callback_data(&modify_param_menu(Lang::Ru, "alice"));
        assert!(data.contains(&"modparam:alice:keepalive".to_string()));
        assert!(data.contains(&"modparam:alice:dns".to_string()));
        assert!(data.contains(&"modparam:alice:allowedips".to_string()));
        assert!(data.contains(&"modparam:alice:endpoint".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn confirm_restart_menu_has_go_and_back() {
        let data = all_callback_data(&confirm_restart_menu(Lang::Ru));
        assert!(data.contains(&"restart_go".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn expiry_menu_has_custom_and_presets() {
        let data = all_callback_data(&expiry_menu(Lang::Ru));
        assert!(data.contains(&"exp:none".to_string()));
        assert!(data.contains(&"exp:30d".to_string()));
        assert!(data.contains(&"exp:custom".to_string()));
    }

    #[test]
    fn client_card_encodes_name() {
        let data = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            false,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(data.contains(&"conf:alice".to_string()));
        assert!(data.contains(&"regen:alice".to_string()));
    }

    #[test]
    fn confirm_delete_encodes_name() {
        let data = all_callback_data(&confirm_delete(Lang::Ru, "bob"));
        assert!(data.contains(&"delyes:bob".to_string()));
    }

    #[test]
    fn confirm_recreate_encodes_name() {
        let data = all_callback_data(&confirm_recreate(Lang::Ru, "bob"));
        assert!(data.contains(&"recreate:bob".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn clients_list_has_regen_all_button() {
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let data = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            None,
            &Default::default(),
        ));
        assert!(data.contains(&"regen_all".to_string()));
    }

    #[test]
    fn clients_list_has_refresh_button() {
        // 🔄 «Обновить» эмитит `page:{page}` (Action::Page → edit-in-place с сохранением
        // текущей страницы). На странице 0 это `page:0`. Кнопка должна быть всегда —
        // даже на одностраничном списке (иначе обновить статусы нельзя).
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let data = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(
            data.contains(&"page:0".to_string()),
            "refresh button (page:0) missing: {data:?}"
        );
    }

    #[test]
    fn clients_list_refresh_between_pagination() {
        // На многостраничном списке nav-ряд выглядит [◀️] [🔄] [▶️]:
        let clients: Vec<Client> = (0..20)
            .map(|i| Client {
                name: format!("c{i}"),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            })
            .collect();
        let kb = clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            8,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        );
        // nav-ряд — первый после клиентских (8 клиентов на странице → ряд с индексом 8).
        let nav_row = &kb.inline_keyboard[8];
        let data: Vec<&str> = nav_row
            .iter()
            .filter_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.as_str()),
                _ => None,
            })
            .collect();
        // [🔄 page:0] [▶️ page:1] — refresh на странице 0 сохраняет её:
        assert_eq!(data, vec!["page:0", "page:1"]);
    }

    #[test]
    fn clients_list_refresh_preserves_page() {
        // 🔄 на странице N эмитит `page:N` — обновляет данные, не сбрасывая на 0.
        // 24 клиента / 8 на странице → 3 страницы; на странице 2 nav-ряд:
        // [◀️ page:1] [🔄 page:2] (▶️ нет, т.к. последняя страница).
        let clients: Vec<Client> = (0..24)
            .map(|i| Client {
                name: format!("c{i}"),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            })
            .collect();
        let kb = clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            2,
            8,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        );
        // Страница 2: клиентские ряды 16..23 (8 шт.) → nav-ряд с индексом 8.
        let nav_row = &kb.inline_keyboard[8];
        let data: Vec<&str> = nav_row
            .iter()
            .filter_map(|b| match &b.kind {
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => Some(d.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(data, vec!["page:1", "page:2"]);
    }

    #[test]
    fn confirm_regen_all_has_three_actions() {
        let data = all_callback_data(&confirm_regen_all(Lang::Ru));
        assert!(data.contains(&"regen_all_go".to_string()));
        assert!(data.contains(&"regen_all_routes".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    fn all_button_texts(kb: &InlineKeyboardMarkup) -> Vec<String> {
        kb.inline_keyboard
            .iter()
            .flatten()
            .map(|b| b.text.clone())
            .collect()
    }

    #[test]
    fn clients_list_one_button_per_client() {
        let clients = vec![
            Client {
                name: "a".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "b".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "inactive".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
        ];
        let data = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(data.contains(&"client:a".to_string()));
        assert!(data.contains(&"client:b".to_string()));
    }

    #[test]
    fn clients_list_zero_per_page_no_panic() {
        // Test with empty clients
        let empty_clients: Vec<Client> = vec![];
        let kb_empty = clients_list(
            Lang::Ru,
            &empty_clients,
            &[],
            0,
            0,
            0,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        );
        let data_empty = all_callback_data(&kb_empty);
        assert_eq!(
            data_empty,
            vec!["menu"],
            "empty clients with per_page=0 should have only menu callback"
        );

        // Test with non-empty clients
        let clients = vec![
            Client {
                name: "a".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "b".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "inactive".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
        ];
        let kb_filled = clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            0,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        );
        let data_filled = all_callback_data(&kb_filled);
        assert_eq!(
            data_filled,
            vec!["menu"],
            "non-empty clients with per_page=0 should have only menu callback"
        );
    }

    #[test]
    fn clients_list_shows_expiry_badge() {
        let clients = vec![
            Client {
                name: "temp".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "perm".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
        ];
        let now = 1_700_000_000;
        let expiries = vec![Expiry::At(now + 6 * 86400), Expiry::Never];
        let texts = all_button_texts(&clients_list(
            Lang::Ru,
            &clients,
            &expiries,
            now,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(
            texts
                .iter()
                .any(|t| t.contains("temp") && t.contains("⏳ 6д")),
            "temp должен иметь метку: {texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|t| t.contains("perm") && !t.contains("⏳")),
            "perm должен быть без метки: {texts:?}"
        );
    }

    #[test]
    fn clients_list_three_color_marks_by_handshake() {
        // 🟢 недавний handshake / 🟡 никогда не подключался / 🔴 handshake давно —
        // трёхцветная индикация, цвет считает бот из last_handshake (см. model::mark).
        let now = 1_700_000_000;
        let clients = vec![
            Client {
                name: "online".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: Some(now - 30), // недавно — онлайн
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "never".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "no_handshake".into(),
                rx: 0,
                tx: 0,
                last_handshake: None,
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "gone".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "inactive".into(),
                rx: 0,
                tx: 0,
                last_handshake: Some(now - 6 * 3600), // был, но давно
                expires_at: None,
                expires_at_error: None,
            },
        ];
        let texts = all_button_texts(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            now,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(
            texts.iter().any(|t| t.starts_with("🟢 online")),
            "active должен быть зелёным: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t.starts_with("🟡 never")),
            "no_handshake должен быть жёлтым: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t.starts_with("🔴 gone")),
            "inactive должен быть красным: {texts:?}"
        );
    }

    #[test]
    fn clients_list_shows_compact_handshake() {
        // handshake в кнопке — компактно («10 мин», «никогда»); last_handshake
        // приходит из stats --json (экран списка переключён на stats).
        let now = 1_700_000_000;
        let clients = vec![
            Client {
                name: "recent".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "active".into(),
                rx: 0,
                tx: 0,
                last_handshake: Some(now - 600),
                expires_at: None,
                expires_at_error: None,
            },
            Client {
                name: "fresh".into(),
                ip: String::new(),
                client_ipv6: String::new(),
                status: String::new(),
                status_code: "no_handshake".into(),
                rx: 0,
                tx: 0,
                last_handshake: Some(0),
                expires_at: None,
                expires_at_error: None,
            },
        ];
        let texts = all_button_texts(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            now,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(
            texts
                .iter()
                .any(|t| t.contains("recent") && t.contains("10 мин")),
            "recent должен показывать handshake: {texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|t| t.contains("fresh") && t.contains("никогда")),
            "fresh (last_handshake=0) должен показывать «никогда»: {texts:?}"
        );
    }

    #[test]
    fn clients_list_has_filter_row_with_four_buttons() {
        // Ряд фильтра: [Все] [🟢 Онлайн] [🔴 Оффлайн] [🟡 Никогда] —
        // четыре callback `listfilter:*`.
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let data = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(data.contains(&"listfilter:all".to_string()));
        assert!(data.contains(&"listfilter:online".to_string()));
        assert!(data.contains(&"listfilter:offline".to_string()));
        assert!(data.contains(&"listfilter:never".to_string()));
    }

    #[test]
    fn clients_list_marks_active_filter_with_checkmark() {
        // Активный фильтр помечается ✅-префиксом в подписи кнопки.
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let texts_online = all_button_texts(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::Online,
            false,
            None,
            &Default::default(),
        ));
        assert!(
            texts_online
                .iter()
                .any(|t| t.contains("✅") && t.contains("Онлайн")),
            "активный фильтр Online должен иметь ✅: {texts_online:?}"
        );
        // Все остальные фильтры — без ✅
        assert!(
            texts_online
                .iter()
                .filter(|t| t.contains("Оффлайн"))
                .all(|t| !t.contains("✅")),
            "неактивные фильтры не должны иметь ✅: {texts_online:?}"
        );
    }

    #[test]
    fn clients_list_scope_button_gated_by_can_scope() {
        // Кнопка «🗂» (gscope) — только для владельца (can_scope=true);
        // групповому админу (can_scope=false) она не показывается.
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let with_scope = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            None,
            &Default::default(),
        ));
        assert!(with_scope.contains(&"gscope".to_string()));
        let without_scope = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(!without_scope.contains(&"gscope".to_string()));
    }

    #[test]
    fn clients_list_regen_all_only_for_owner() {
        // «♻️ Перевыпустить всех» — глобальное owner-only действие; групповому
        // админу кнопка не показывается (тап всё равно блокирует handler).
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let owner = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            None,
            &Default::default(),
        ));
        assert!(owner.contains(&"regen_all".to_string()));
        let ga = all_callback_data(&clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            false,
            None,
            &Default::default(),
        ));
        assert!(!ga.contains(&"regen_all".to_string()));
    }

    #[test]
    fn client_card_shows_rename_when_supported() {
        // «Переименовать» — только если инсталлер знает `rename`; видна и
        // групповому админу (права на клиента проверяет authorize).
        let caps = crate::vpn::InstallerCaps {
            rename: true,
            ..Default::default()
        };
        let owner = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &caps,
        ));
        assert!(owner.contains(&"ren:alice".to_string()));
        let ga = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            false,
            CardOwnership::Free,
            &caps,
        ));
        assert!(ga.contains(&"ren:alice".to_string()));
        let old = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(!old.contains(&"ren:alice".to_string()));
        // Кнопка — в строке «Истории», а не отдельной строкой.
        let kb = client_card(Lang::Ru, "alice", false, CardOwnership::Free, &caps);
        let row = kb
            .inline_keyboard
            .iter()
            .find(|r| row_has(r, "history:alice"))
            .expect("строка «Истории»");
        assert!(row_has(row, "ren:alice"));
    }

    #[test]
    fn client_card_shows_expiry_when_supported() {
        let caps = crate::vpn::InstallerCaps {
            expiry: true,
            ..Default::default()
        };
        let owner = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &caps,
        ));
        assert!(owner.contains(&"xp:alice".to_string()));
        let ga = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            false,
            CardOwnership::Free,
            &caps,
        ));
        assert!(ga.contains(&"xp:alice".to_string()));
        let old = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(!old.contains(&"xp:alice".to_string()));
    }

    #[test]
    fn expiry_edit_menu_extend_only_with_expiry() {
        let never = all_callback_data(&expiry_edit_menu(Lang::Ru, "alice", &Expiry::Never));
        assert!(!never.iter().any(|d| d.starts_with("xpe:")));
        assert!(!never.contains(&"xpn:alice".to_string()));
        assert!(never.contains(&"xps:30:alice".to_string()));
        assert!(never.contains(&"xpc:alice".to_string()));
        assert!(never.contains(&"client:alice".to_string()));
        let at = all_callback_data(&expiry_edit_menu(Lang::Ru, "alice", &Expiry::At(10)));
        for d in [7, 30, 90, 180] {
            assert!(at.contains(&format!("xpe:{d}:alice")));
            assert!(at.contains(&format!("xps:{d}:alice")));
        }
        assert!(at.contains(&"xpn:alice".to_string()));
        // Нечитаемая метка: продлевать нечего, но снять можно.
        let bad = all_callback_data(&expiry_edit_menu(Lang::Ru, "alice", &Expiry::Unreadable));
        assert!(!bad.iter().any(|d| d.starts_with("xpe:")));
        assert!(bad.contains(&"xpn:alice".to_string()));
    }

    #[test]
    fn client_card_modify_and_move_only_for_owner() {
        // «Изменить» и «Перенести» — owner-only: групповому админу обе кнопки
        // не показываются (их Action'ы и так гейтятся ролью).
        let owner = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            true,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(owner.contains(&"mod:alice".to_string()));
        assert!(owner.contains(&"gmove:alice".to_string()));
        let ga = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            false,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(!ga.contains(&"mod:alice".to_string()));
        assert!(!ga.contains(&"gmove:alice".to_string()));
    }

    #[test]
    fn group_scope_menu_encodes_all_none_and_groups() {
        let g = crate::store::GroupRow {
            id: 5,
            name: "family".into(),
            max_clients: None,
            created_at: 0,
        };
        let data = all_callback_data(&group_scope_menu(
            Lang::Ru,
            &[g],
            crate::store::ListScope::All,
        ));
        assert!(data.contains(&"gscope:all".to_string()));
        assert!(data.contains(&"gscope:none".to_string()));
        assert!(data.contains(&"gscope:5".to_string()));
        assert!(data.contains(&"list".to_string()));
    }

    #[test]
    fn group_scope_menu_marks_current_scope() {
        use crate::store::ListScope;
        // Текущий скоуп помечен ✅ — как активный фильтр в filter_row; иначе
        // липкий скоуп невидим и владелец не понимает, почему клиентов «мало».
        let g = crate::store::GroupRow {
            id: 5,
            name: "family".into(),
            max_clients: None,
            created_at: 0,
        };
        let kb = group_scope_menu(Lang::Ru, std::slice::from_ref(&g), ListScope::Group(5));
        assert!(label_of(&kb, "gscope:5").unwrap().starts_with("✅ "));
        assert!(!label_of(&kb, "gscope:all").unwrap().starts_with("✅ "));
        assert!(!label_of(&kb, "gscope:none").unwrap().starts_with("✅ "));
        let kb = group_scope_menu(Lang::Ru, std::slice::from_ref(&g), ListScope::NoGroup);
        assert!(label_of(&kb, "gscope:none").unwrap().starts_with("✅ "));
        let kb = group_scope_menu(Lang::Ru, std::slice::from_ref(&g), ListScope::All);
        assert!(label_of(&kb, "gscope:all").unwrap().starts_with("✅ "));
    }

    #[test]
    fn clients_list_scope_button_shows_current_scope() {
        // Кнопка «🗂» несёт имя текущего скоупа; без скоупа — голая «🗂».
        let clients = vec![Client {
            name: "a".into(),
            ip: String::new(),
            client_ipv6: String::new(),
            status: String::new(),
            status_code: "active".into(),
            rx: 0,
            tx: 0,
            last_handshake: None,
            expires_at: None,
            expires_at_error: None,
        }];
        let kb = clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            Some("family"),
            &Default::default(),
        );
        assert_eq!(label_of(&kb, "gscope").unwrap(), "🗂 family");
        let kb = clients_list(
            Lang::Ru,
            &clients,
            &[],
            0,
            0,
            10,
            ClientFilter::All,
            true,
            None,
            &Default::default(),
        );
        assert_eq!(label_of(&kb, "gscope").unwrap(), "🗂");
        // Пустая выборка — та же индикация.
        let kb = clients_empty_menu(Lang::Ru, ClientFilter::All, true, Some("family"));
        assert_eq!(label_of(&kb, "gscope").unwrap(), "🗂 family");
    }

    #[test]
    fn language_select_has_both_langs() {
        let data = all_callback_data(&language_select());
        assert!(data.contains(&"lang:ru".to_string()));
        assert!(data.contains(&"lang:en".to_string()));
    }

    #[test]
    fn settings_menu_toggles_psk_data_by_current_value() {
        let data_off = all_callback_data(&settings_menu(
            Lang::Ru,
            false,
            false,
            true,
            true,
            true,
            2,
            LangMode::Both,
        ));
        assert!(data_off.contains(&"set:psk:on".to_string()));
        assert!(!data_off.contains(&"set:psk:off".to_string()));
        let data_on = all_callback_data(&settings_menu(
            Lang::Ru,
            true,
            false,
            true,
            true,
            true,
            2,
            LangMode::Both,
        ));
        assert!(data_on.contains(&"set:psk:off".to_string()));
        assert!(data_on.contains(&"set:lang:ru".to_string()));
        assert!(data_on.contains(&"set:lang:en".to_string()));
        assert!(data_on.contains(&"menu".to_string()));
    }

    #[test]
    fn settings_menu_hides_language_buttons_in_single_mode() {
        let both = all_callback_data(&settings_menu(
            Lang::Ru,
            false,
            false,
            true,
            true,
            true,
            2,
            LangMode::Both,
        ));
        assert!(both.contains(&"set:lang:ru".to_string()));
        assert!(both.contains(&"set:lang:en".to_string()));
        assert!(both.contains(&"set:langmode".to_string()));
        for mode in [LangMode::Ru, LangMode::En] {
            let single = all_callback_data(&settings_menu(
                Lang::Ru,
                false,
                false,
                true,
                true,
                true,
                2,
                mode,
            ));
            assert!(!single.contains(&"set:lang:ru".to_string()));
            assert!(!single.contains(&"set:lang:en".to_string()));
            assert!(single.contains(&"set:langmode".to_string()));
        }
    }

    #[test]
    fn settings_menu_toggles_slug_data_by_current_value() {
        let data_off = all_callback_data(&settings_menu(
            Lang::Ru,
            false,
            false,
            true,
            true,
            true,
            2,
            LangMode::Both,
        ));
        assert!(data_off.contains(&"set:slug:on".to_string()));
        let data_on = all_callback_data(&settings_menu(
            Lang::Ru,
            false,
            true,
            true,
            true,
            true,
            2,
            LangMode::Both,
        ));
        assert!(data_on.contains(&"set:slug:off".to_string()));
    }

    #[test]
    fn client_card_has_four_artifact_buttons() {
        let data = all_callback_data(&client_card(
            Lang::Ru,
            "alice",
            false,
            CardOwnership::Free,
            &no_caps(),
        ));
        assert!(data.contains(&"conf:alice".to_string()));
        assert!(data.contains(&"qr:alice".to_string()));
        assert!(data.contains(&"uri:alice".to_string()));
        assert!(data.contains(&"all:alice".to_string()));
        assert!(data.contains(&"del:alice".to_string()));
    }

    #[test]
    fn bulk_count_menu_has_presets_and_back() {
        let data = all_callback_data(&bulk_count_menu(Lang::Ru));
        // пресеты 1/3/5/10 — кодируем как bulk:N
        assert!(data.contains(&"bulk:1".to_string()));
        assert!(data.contains(&"bulk:3".to_string()));
        assert!(data.contains(&"bulk:5".to_string()));
        assert!(data.contains(&"bulk:10".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn settings_menu_has_deliver_toggles() {
        let data = all_callback_data(&settings_menu(
            Lang::Ru,
            true,
            false,
            true,
            false,
            true,
            2,
            LangMode::Both,
        ));
        assert!(data.contains(&"set:conf:off".to_string())); // on → эмитит off
        assert!(!data.contains(&"set:conf:on".to_string()));
        assert!(data.contains(&"set:qr:on".to_string())); // off → эмитит on
        assert!(data.contains(&"set:link:off".to_string())); // on → эмитит off
    }

    #[test]
    fn psk_step_has_both_options_and_back() {
        let data = all_callback_data(&psk_step(Lang::Ru, false));
        assert!(data.contains(&"add:psk:on".to_string()));
        assert!(data.contains(&"add:psk:off".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn bulk_expiry_menu_uses_bulkexp_prefix() {
        // Копия expiry_menu, но все callback'и под `bulkexp:` — bulk-поток идёт
        // через отдельный Action без условной логики в общем обработчике Expiry.
        let data = all_callback_data(&bulk_expiry_menu(Lang::Ru));
        assert!(data.contains(&"bulkexp:none".to_string()));
        assert!(data.contains(&"bulkexp:1d".to_string()));
        assert!(data.contains(&"bulkexp:30d".to_string()));
        assert!(data.contains(&"bulkexp:365d".to_string()));
        assert!(data.contains(&"bulkexp:custom".to_string()));
        // Подтверждаем, что bulk-экран НЕ пересекается с одиночным потоком:
        assert!(!data.iter().any(|d| d.starts_with("exp:")));
    }

    #[test]
    fn backup_menu_has_new_list_upload_sched_back() {
        let data = all_callback_data(&backup_menu(Lang::Ru));
        assert_eq!(
            data,
            vec!["bk:new", "bk:list", "bk:upload", "bk:sched", "menu"]
        );
    }

    #[test]
    fn backup_notice_menu_links_list_and_schedule() {
        let data = all_callback_data(&backup_notice_menu(Lang::Ru));
        assert_eq!(data, vec!["bk:list", "bk:sched"]);
    }

    #[test]
    fn backups_list_rows_by_key_then_snapshots() {
        let row = |name: &str| crate::store::BackupRow {
            name: name.into(),
            created_at: 1,
            kind: crate::store::BackupKind::Auto,
            actor: None,
            comment: Some("перед обновлением сервера и ещё длинный текст".into()),
            pinned: false,
            size: 2_400_000,
            sha256: None,
            has_db: false,
            clients: Some(3),
            groups: None,
        };
        let snap = BackupFile {
            name: "awg_backup_S.tar.gz".into(),
            path: "p".into(),
            size: 1,
            mtime: 1,
        };
        let kb = backups_list(
            Lang::Ru,
            &[row("awgram_backup_A.tar.gz"), row("awgram_backup_B.tar.gz")],
            &[snap],
        );
        let data = all_callback_data(&kb);
        assert_eq!(
            data,
            vec!["bk:card:A", "bk:card:B", "bk:card:i:S", "backup"]
        );
        for t in all_button_texts(&kb) {
            assert!(t.chars().count() <= 64, "{t}");
        }

        // ts, который не разбирается обратно в Key (длиннее лимита), в
        // клавиатуру не попадает: callback не влез бы в 64 байта Telegram.
        let long = "z".repeat(70);
        let kb2 = backups_list(
            Lang::Ru,
            &[row(&format!("awgram_backup_{long}.tar.gz"))],
            &[BackupFile {
                name: format!("awg_backup_{long}.tar.gz"),
                path: "p".into(),
                size: 1,
                mtime: 1,
            }],
        );
        assert_eq!(all_callback_data(&kb2), vec!["backup"]);
        for d in all_callback_data(&kb) {
            assert!(d.len() <= 64, "callback длиннее лимита Telegram: {d}");
        }
    }

    #[test]
    fn backup_card_buttons_depend_on_pin() {
        let pinned = all_callback_data(&backup_card(Lang::Ru, "T", true));
        assert!(pinned.contains(&"bk:restore:T".to_string()));
        assert!(pinned.contains(&"bk:pin:T:off".to_string()));
        assert!(!pinned.iter().any(|d| d.starts_with("bk:del:")));
        let plain = all_callback_data(&backup_card(Lang::Ru, "T", false));
        assert!(plain.contains(&"bk:pin:T:on".to_string()));
        assert!(plain.contains(&"bk:del:T".to_string()));
        for d in [
            "bk:comment:T",
            "bk:verify:T",
            "bk:dl:T",
            "bk:dlawg:T",
            "bk:list",
        ] {
            assert!(plain.contains(&d.to_string()), "{d}");
        }
        let snap = all_callback_data(&installer_card(Lang::Ru, "S"));
        assert_eq!(
            snap,
            vec!["bk:restore:i:S", "bk:dl:i:S", "bk:del:i:S", "bk:list"]
        );
    }

    #[test]
    fn confirm_restore_offers_db_choice_only_when_present() {
        use crate::backup::Key;
        let with = all_callback_data(&confirm_restore(Lang::Ru, &Key::Bundle("T".into()), true));
        assert_eq!(
            with,
            vec!["bk:restore_yes:T:db", "bk:restore_yes:T:awg", "bk:card:T"]
        );
        let without = all_callback_data(&confirm_restore(
            Lang::Ru,
            &Key::Installer("S".into()),
            false,
        ));
        assert_eq!(without, vec!["bk:restore_yes:i:S:awg", "bk:card:i:S"]);
        let del = all_callback_data(&confirm_backup_delete(Lang::Ru, &Key::Bundle("T".into())));
        assert_eq!(del, vec!["bk:del_yes:T", "bk:card:T"]);
    }

    #[test]
    fn backup_sched_menu_has_all_fields() {
        let data = all_callback_data(&backup_sched_menu(
            Lang::Ru,
            &crate::store::BackupSchedule::default(),
        ));
        assert_eq!(
            data,
            vec![
                "bk:sched:period",
                "bk:sched:time",
                "bk:sched:keep",
                "bk:sched:notify",
                "bk:sched:db",
                "backup"
            ]
        );
        let c = all_callback_data(&backup_comment_menu(Lang::Ru, false));
        assert_eq!(c, vec!["bk:new_skip", "backup"]);
        let e = all_callback_data(&backup_comment_menu(Lang::Ru, true));
        assert_eq!(e, vec!["bk:comment_clear", "backup"]);
        assert_eq!(
            all_callback_data(&backup_upload_menu(Lang::Ru)),
            vec!["backup"]
        );
    }

    fn g(id: i64, name: &str) -> crate::store::GroupRow {
        crate::store::GroupRow {
            id,
            name: name.into(),
            max_clients: None,
            created_at: 0,
        }
    }

    #[test]
    fn group_keyboards_emit_expected_callbacks() {
        let kb = groups_menu(Lang::Ru, &[(g(1, "family"), 3)]);
        let data = all_callback_data(&kb);
        assert!(data.contains(&"g:card:1".to_string()));
        assert!(data.contains(&"g:new".to_string()));

        let card = group_card_menu(Lang::Ru, 7, true);
        let card_data = all_callback_data(&card);
        for expected in [
            "g:ren:7",
            "g:quota:7",
            "g:adm:7",
            "g:invrev:7",
            "g:del:7",
            "g:regen:7",
        ] {
            assert!(card_data.contains(&expected.to_string()), "нет {expected}");
        }
        // has_invite=false → вместо отзыва кнопка создания
        let card2 = group_card_menu(Lang::Ru, 7, false);
        let d2 = format!("{card2:?}");
        assert!(d2.contains("g:inv:7"));

        let mv = move_client_menu(Lang::Ru, "alice", &[g(1, "family")]);
        let mv_dbg = format!("{mv:?}");
        assert!(mv_dbg.contains("gmoveto:1:alice"));
        assert!(mv_dbg.contains("gmoveto:none:alice"));
    }

    #[test]
    fn main_menu_has_groups_button() {
        let dbg = format!("{:?}", main_menu(Lang::Ru, &no_caps()));
        assert!(dbg.contains("\"groups\""));
    }

    #[test]
    fn ga_menu_switch_only_when_multi() {
        assert!(format!("{:?}", ga_main_menu(Lang::Ru, true, false, false)).contains("g:selmenu"));
        assert!(
            !format!("{:?}", ga_main_menu(Lang::Ru, false, false, false)).contains("g:selmenu")
        );
    }

    #[test]
    fn my_configs_menu_hides_language_button_in_single_mode() {
        let names = vec!["k7q-phone".to_string()];
        let both = all_callback_data(&my_configs_menu(
            Lang::Ru,
            &names,
            true,
            false,
            LangMode::Both,
            false,
        ));
        assert!(both.contains(&"lang:pick".to_string()));
        for mode in [LangMode::Ru, LangMode::En] {
            let single =
                all_callback_data(&my_configs_menu(Lang::Ru, &names, true, false, mode, false));
            assert!(!single.contains(&"lang:pick".to_string()));
        }
    }

    #[test]
    fn help_button_only_when_help_or_support_set() {
        let names = vec!["k7q-phone".to_string()];
        let user = |help| {
            all_callback_data(&my_configs_menu(
                Lang::Ru,
                &names,
                true,
                false,
                LangMode::Both,
                help,
            ))
        };
        assert!(!user(false).contains(&"help".to_string()));
        assert!(user(true).contains(&"help".to_string()));
        let ga = |help| all_callback_data(&ga_main_menu(Lang::Ru, false, false, help));
        assert!(!ga(false).contains(&"help".to_string()));
        assert!(ga(true).contains(&"help".to_string()));
        // владелец: ни при каких слотах
        let caps = crate::vpn::InstallerCaps::default();
        assert!(!all_callback_data(&main_menu(Lang::Ru, &caps)).contains(&"help".to_string()));
        assert_eq!(all_callback_data(&help_menu(Lang::Ru)), vec!["menu"]);
    }

    #[test]
    fn my_configs_menu_hides_issue_when_blocked() {
        let names = vec!["k7q-phone".to_string()];
        let blocked = all_callback_data(&my_configs_menu(
            Lang::Ru,
            &names,
            false,
            false,
            LangMode::Both,
            false,
        ));
        assert!(!blocked.contains(&"my:new".to_string()), "{blocked:?}");
        assert!(
            blocked.contains(&"my:c:k7q-phone".to_string()),
            "{blocked:?}"
        );
        // пользователю «Назад» не нужен: это его домашний экран
        assert!(!blocked.contains(&"menu".to_string()), "{blocked:?}");
        let open = all_callback_data(&my_configs_menu(
            Lang::Ru,
            &names,
            true,
            true,
            LangMode::Both,
            false,
        ));
        assert!(open.contains(&"my:new".to_string()), "{open:?}");
        // групповой админ возвращается в своё меню
        assert!(open.contains(&"menu".to_string()), "{open:?}");
    }

    #[test]
    fn ga_menu_shows_my_configs_only_for_users() {
        for multi in [false, true] {
            assert!(
                all_callback_data(&ga_main_menu(Lang::Ru, multi, true, false))
                    .contains(&"my".to_string())
            );
            assert!(
                !all_callback_data(&ga_main_menu(Lang::Ru, multi, false, false))
                    .contains(&"my".to_string())
            );
        }
    }

    #[test]
    fn my_card_and_confirm_menus() {
        let card = all_callback_data(&my_config_card_menu(Lang::En, "k7q-phone"));
        assert_eq!(card, vec!["my:r:k7q-phone", "my:d:k7q-phone", "my"]);
        let c = all_callback_data(&my_confirm_menu(
            Lang::Ru,
            "my:rg:k7q-phone",
            "my:c:k7q-phone",
        ));
        assert_eq!(c, vec!["my:rg:k7q-phone", "my:c:k7q-phone"]);
        assert_eq!(all_callback_data(&user_home_menu(Lang::Ru)), vec!["my"]);
    }

    #[test]
    fn psk_step_default_option_listed_first() {
        let kb_off = psk_step(Lang::Ru, false);
        let first_row_off = &kb_off.inline_keyboard[0];
        match &first_row_off[0].kind {
            teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => {
                assert_eq!(d, "add:psk:off")
            }
            _ => panic!("expected callback data"),
        }

        let kb_on = psk_step(Lang::Ru, true);
        let first_row_on = &kb_on.inline_keyboard[0];
        match &first_row_on[0].kind {
            teloxide::types::InlineKeyboardButtonKind::CallbackData(d) => {
                assert_eq!(d, "add:psk:on")
            }
            _ => panic!("expected callback data"),
        }
    }

    #[test]
    fn clients_empty_menu_keeps_filter_and_scope_controls() {
        // Тупик #20: пустая выборка при липком фильтре/скоупе обязана
        // оставлять кнопки смены статус-фильтра и группового фильтра —
        // иначе «Без группы» без клиентов запирает раздел клиентов.
        let data = all_callback_data(&clients_empty_menu(Lang::Ru, ClientFilter::All, true, None));
        assert!(data.contains(&"gscope".to_string()));
        assert!(data.contains(&"listfilter:all".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn clients_empty_menu_hides_scope_for_group_admin() {
        let data = all_callback_data(&clients_empty_menu(
            Lang::Ru,
            ClientFilter::All,
            false,
            None,
        ));
        assert!(!data.contains(&"gscope".to_string()));
        assert!(data.contains(&"listfilter:all".to_string()));
    }

    #[test]
    fn group_card_menu_has_group_clients_button() {
        // «Клиенты группы» (#20): открывает список клиентов с фильтром группы.
        let data = all_callback_data(&group_card_menu(Lang::Ru, 7, false));
        assert!(data.contains(&"gscope:7".to_string()));
    }

    #[test]
    fn allowed_ips_menu_has_all_toggles_and_apply_when_selected() {
        let sel = RouteSelection::with_nets(RouteMode::Include, &[NetPreset::Net10]);
        let kb = allowed_ips_menu(Lang::Ru, sel, Some("10.9.9.0/24"), true);
        let data = all_callback_data(&kb);
        for k in ["10", "172", "192", "vpn", "local", "all"] {
            assert!(data.contains(&format!("aip:t:{k}")), "нет тумблера {k}");
        }
        for p in NetPreset::ALL {
            assert!(
                data.contains(&format!("aip:t:{}", p.key())),
                "нет тумблера {}",
                p.cidr()
            );
        }
        assert!(data.contains(&"aip:mode".to_string()));
        assert!(data.contains(&"aip:custom".to_string()));
        assert!(data.contains(&"aip:skip".to_string()));
        assert!(data.contains(&"aip:apply".to_string()));
        assert!(data.contains(&"menu".to_string()));
    }

    #[test]
    fn allowed_ips_menu_exclude_mode_hides_all_and_vpn_keeps_presets() {
        let sel = RouteSelection::with_nets(RouteMode::Exclude, &[NetPreset::Net10]);
        let kb = allowed_ips_menu(Lang::Ru, sel, Some("10.9.9.0/24"), true);
        let data = all_callback_data(&kb);
        assert!(!data.contains(&"aip:t:all".to_string()));
        assert!(!data.contains(&"aip:t:vpn".to_string()));
        for p in NetPreset::ALL {
            assert!(data.contains(&format!("aip:t:{}", p.key())));
        }
        assert!(data.contains(&"aip:t:local".to_string()));
        assert!(data.contains(&"aip:mode".to_string()));
        assert!(data.contains(&"aip:apply".to_string()));
    }

    #[test]
    fn allowed_ips_menu_mode_button_reflects_mode() {
        let text_of = |sel: RouteSelection| {
            allowed_ips_menu(Lang::Ru, sel, None, true)
                .inline_keyboard
                .iter()
                .flatten()
                .find(|b| {
                    matches!(&b.kind,
                    teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == "aip:mode")
                })
                .unwrap()
                .text
                .clone()
        };
        let inc = text_of(RouteSelection::default());
        let exc = text_of(RouteSelection::with_nets(RouteMode::Exclude, &[]));
        assert_ne!(inc, exc);
        assert_eq!(inc, i18n::btn_route_mode(Lang::Ru, RouteMode::Include));
        assert_eq!(exc, i18n::btn_route_mode(Lang::Ru, RouteMode::Exclude));
    }

    #[test]
    fn allowed_ips_menu_hides_apply_when_nothing_selected() {
        let kb = allowed_ips_menu(Lang::Ru, RouteSelection::default(), None, true);
        assert!(!all_callback_data(&kb).contains(&"aip:apply".to_string()));
    }

    #[test]
    fn allowed_ips_menu_hides_skip_when_editing_and_vpn_without_subnet() {
        let kb = allowed_ips_menu(Lang::Ru, RouteSelection::default(), None, false);
        let data = all_callback_data(&kb);
        assert!(!data.contains(&"aip:skip".to_string()));
        assert!(!data.contains(&"aip:t:vpn".to_string()));
    }

    #[test]
    fn allowed_ips_menu_marks_selected_toggles() {
        let sel = RouteSelection::all_traffic();
        let kb = allowed_ips_menu(Lang::Ru, sel, None, false);
        let on = kb
            .inline_keyboard
            .iter()
            .flatten()
            .find(|b| {
                matches!(&b.kind,
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == "aip:t:all")
            })
            .unwrap();
        assert!(
            on.text.starts_with("✅"),
            "активный тумблер без метки: {}",
            on.text
        );
        let off = kb
            .inline_keyboard
            .iter()
            .flatten()
            .find(|b| {
                matches!(&b.kind,
                teloxide::types::InlineKeyboardButtonKind::CallbackData(d) if d == "aip:t:10")
            })
            .unwrap();
        assert!(off.text.starts_with("⬜"));
    }

    #[test]
    fn cancel_menu_returns_to_main_menu() {
        assert_eq!(all_callback_data(&cancel_menu(Lang::Ru)), vec!["menu"]);
    }

    fn net_caps(block_ru: bool, port: bool, exit_ip: bool) -> crate::vpn::InstallerCaps {
        crate::vpn::InstallerCaps {
            block_ru,
            port,
            exit_ip,
            ..crate::vpn::InstallerCaps::default()
        }
    }

    #[test]
    fn main_menu_net_button_only_with_caps() {
        let has_net = |c: &crate::vpn::InstallerCaps| {
            all_callback_data(&main_menu(Lang::Ru, c)).contains(&"net".to_string())
        };
        assert!(!has_net(&no_caps()));
        assert!(has_net(&net_caps(true, false, false)));
        assert!(has_net(&net_caps(false, true, false)));
        assert!(has_net(&net_caps(false, false, true)));
        // У группового админа своё меню — без «Сети» при любых caps.
        assert!(
            !all_callback_data(&ga_main_menu(Lang::Ru, true, true, false))
                .contains(&"net".to_string())
        );
    }

    #[test]
    fn network_menu_shows_only_supported_buttons() {
        use crate::bot::network::ExitIpView;
        use crate::vpn::wire::BlockRuState;
        let on = BlockRuState {
            enabled: true,
            ..BlockRuState::default()
        };
        let off = BlockRuState::default();
        fn net(
            c: crate::vpn::InstallerCaps,
            b: Option<&BlockRuState>,
            e: &ExitIpView,
        ) -> Vec<String> {
            all_callback_data(&network_menu(Lang::Ru, &c, b, e))
        }

        // Только block-ru.
        let d = net(net_caps(true, false, false), Some(&off), &ExitIpView::Off);
        assert!(d.contains(&"net:br:on".to_string()));
        assert!(!d.contains(&"net:br:off".to_string()));
        assert!(
            !d.contains(&"net:br:upd".to_string()),
            "обновить — только при enabled"
        );
        assert!(!d
            .iter()
            .any(|x| x.starts_with("net:port") || x.starts_with("net:exit")));
        assert!(d.contains(&"menu".to_string()));
        let d = net(net_caps(true, false, false), Some(&on), &ExitIpView::Off);
        assert!(!d.contains(&"net:br:on".to_string()));
        assert!(d.contains(&"net:br:off".to_string()));
        assert!(d.contains(&"net:br:upd".to_string()));
        // Состояние не прочиталось — обе кнопки, без «Обновить».
        let d = net(net_caps(true, false, false), None, &ExitIpView::Off);
        assert!(d.contains(&"net:br:on".to_string()));
        assert!(d.contains(&"net:br:off".to_string()));
        assert!(!d.contains(&"net:br:upd".to_string()));

        // Только порт.
        let d = net(net_caps(false, true, false), None, &ExitIpView::Off);
        assert!(d.contains(&"net:port".to_string()));
        assert!(!d
            .iter()
            .any(|x| x.starts_with("net:br") || x.starts_with("net:exit")));

        // Только адрес выхода.
        let d = net(net_caps(false, false, true), None, &ExitIpView::Off);
        assert!(d.contains(&"net:exit".to_string()));
        assert!(!d.contains(&"net:exit:off".to_string()), "выключать нечего");
        assert!(!d
            .iter()
            .any(|x| x.starts_with("net:br") || x.starts_with("net:port")));
        let d = net(
            net_caps(false, false, true),
            None,
            &ExitIpView::On("198.51.100.2".into()),
        );
        assert!(d.contains(&"net:exit:off".to_string()));
        let d = net(net_caps(false, false, true), None, &ExitIpView::Unknown);
        assert!(d.contains(&"net:exit".to_string()));
        assert!(
            d.contains(&"net:exit:off".to_string()),
            "неизвестен — обе кнопки"
        );
    }

    #[test]
    fn net_confirm_carries_value_and_back() {
        let d = all_callback_data(&net_confirm_menu(Lang::Ru, "net:port:go:443"));
        assert_eq!(d, vec!["net:port:go:443".to_string(), "net".to_string()]);
    }

    #[test]
    fn port_partial_menu_offers_regen_all() {
        let d = all_callback_data(&net_port_partial_menu(Lang::Ru));
        assert!(d.contains(&"regen_all".to_string()));
        assert!(d.contains(&"net".to_string()));
    }

    fn test_user(id: i64, name: &str, expires_at: Option<i64>) -> crate::store::UserRow {
        crate::store::UserRow {
            user_id: id,
            name: name.to_string(),
            username: None,
            prefix: "u".to_string(),
            max_configs: None,
            expires_at,
            warn_stage: 0,
            expired_done: false,
            added_at: 0,
            added_by: 1,
        }
    }

    fn label_texts(kb: &InlineKeyboardMarkup) -> Vec<String> {
        kb.inline_keyboard
            .iter()
            .flatten()
            .map(|b| b.text.clone())
            .collect()
    }

    #[test]
    fn users_menu_paginates_and_marks_expiry() {
        let now = crate::bot::handlers::now_epoch();
        let rows: Vec<_> = (0..8)
            .map(|i| match i {
                0 => (test_user(i, "Старый", Some(now - 10)), 1, 2),
                1 => (test_user(i, "Скоро", Some(now + 86_400)), 0, 2),
                2 => (test_user(i, "", None), 0, 2),
                _ => (test_user(i, &format!("u{i}"), None), 0, 2),
            })
            .collect();
        let kb = users_menu(Lang::Ru, &rows, 0, 2, false, false);
        let data = all_callback_data(&kb);
        assert!(data.contains(&"users:p:1".to_string()));
        assert!(!data.contains(&"users:p:-1".to_string()));
        assert!(data.contains(&"u:card:0".to_string()));
        let labels = label_texts(&kb);
        assert!(labels[0].starts_with('⛔'), "{labels:?}");
        assert!(labels[0].ends_with("1/2"));
        assert!(labels[1].starts_with('⏳'), "{labels:?}");
        assert_eq!(labels[2], "ID 2 · 0/2");
        // Вторая страница: «назад» есть, «вперёд» нет.
        let last = all_callback_data(&users_menu(Lang::Ru, &rows, 1, 2, false, false));
        assert!(last.contains(&"users:p:0".to_string()));
        assert!(!last.contains(&"users:p:2".to_string()));
    }

    #[test]
    fn users_menu_optional_buttons() {
        let none = all_callback_data(&users_menu(Lang::Ru, &[], 0, 1, false, false));
        assert!(none.contains(&"u:add".to_string()));
        assert!(none.contains(&"u:inv".to_string()));
        assert!(!none.contains(&"u:invrev".to_string()));
        assert!(!none.contains(&"u:resume".to_string()));
        let all = all_callback_data(&users_menu(Lang::Ru, &[], 0, 1, true, true));
        assert!(all.contains(&"u:invrev".to_string()));
        assert!(all.contains(&"u:resume".to_string()));
    }

    #[test]
    fn pick_keyboard_requests_up_to_ten_non_bots() {
        let kb = user_pick_keyboard(Lang::Ru);
        let json = serde_json::to_value(&kb).unwrap();
        let req = &json["keyboard"][0][0]["request_users"];
        assert_eq!(
            req["request_id"],
            crate::bot::users::USER_PICK_REQUEST_ID,
            "{json}"
        );
        assert_eq!(req["max_quantity"], 10, "{json}");
        assert_eq!(req["user_is_bot"], false, "{json}");
        assert_eq!(req["request_name"], true, "{json}");
        assert_eq!(req["request_username"], true, "{json}");
        assert_eq!(
            json["keyboard"][1][0]["text"],
            i18n::btn_pick_cancel(Lang::Ru)
        );
        assert_eq!(json["resize_keyboard"], true);
        assert_eq!(json["one_time_keyboard"], true);
    }

    #[test]
    fn user_joined_menu_opens_card() {
        let data = all_callback_data(&user_joined_menu(Lang::Ru, 77));
        assert_eq!(data, vec!["u:card:77"]);
    }

    #[test]
    fn user_card_menu_has_all_actions() {
        let data = all_callback_data(&user_card_menu(Lang::Ru, 77));
        for d in ["u:cfg:77", "u:lim:77", "u:exp:77", "u:del:77", "users"] {
            assert!(data.contains(&d.to_string()), "missing {d}");
        }
    }

    #[test]
    fn user_expiry_and_delete_menus_carry_id() {
        let data = all_callback_data(&user_expiry_menu(Lang::Ru, 5));
        for d in [
            "u:expadd:30:5",
            "u:expadd:90:5",
            "u:expadd:365:5",
            "u:expc:5",
            "u:expclr:5",
            "u:card:5",
        ] {
            assert!(data.contains(&d.to_string()), "missing {d}");
        }
        let data = all_callback_data(&user_delete_choice_menu(Lang::Ru, 5));
        for d in ["u:delkeep:5", "u:delall:5", "u:card:5"] {
            assert!(data.contains(&d.to_string()), "missing {d}");
        }
        let data = all_callback_data(&confirm_user_delete_all_menu(Lang::Ru, 5));
        assert!(data.contains(&"u:delallyes:5".to_string()));
        let data = all_callback_data(&user_limit_menu(Lang::Ru, 5));
        assert!(data.contains(&"u:limdef:5".to_string()));
    }

    #[test]
    fn user_configs_menu_opens_client_cards() {
        let names = vec!["u1-phone".to_string()];
        let data = all_callback_data(&user_configs_menu(Lang::Ru, 9, &names));
        assert!(data.contains(&"client:u1-phone".to_string()));
        assert!(data.contains(&"u:card:9".to_string()));
    }

    #[test]
    fn main_menu_has_users_button() {
        let data = all_callback_data(&main_menu(Lang::Ru, &no_caps()));
        let users = data.iter().position(|d| d == "users").expect("users");
        let groups = data.iter().position(|d| d == "groups").expect("groups");
        assert!(users < groups);
    }

    #[test]
    fn settings_menu_has_default_limit_button() {
        let kb = settings_menu(Lang::Ru, false, false, true, true, true, 3, LangMode::Both);
        assert!(all_callback_data(&kb).contains(&"set:ulimit".to_string()));
        assert!(label_of(&kb, "set:ulimit").unwrap().contains('3'));
    }

    #[test]
    fn settings_menu_has_texts_button() {
        for mode in [LangMode::Both, LangMode::En] {
            let kb = settings_menu(Lang::Ru, false, false, true, true, true, 3, mode);
            assert_eq!(label_of(&kb, "tx").as_deref(), Some("✏️ Тексты"));
        }
    }
}
