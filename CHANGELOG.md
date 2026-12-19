# Changelog

Формат — [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/), версионирование — [SemVer](https://semver.org/lang/ru/).
Format — [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning — [SemVer](https://semver.org/).

## [0.16.0] — 2026-12-19

### 🇷🇺 Русский

> Версия 0.15.0 отдельным релизом не выходила, её изменения входят в этот
> релиз: пользователи с самообслуживанием, сроки доступа и передача конфигов.
> При обновлении с 0.14.0 схема БД бота обновится сама (v3 → v4). Подробности —
> в разделе [0.15.0](https://github.com/ekuraev/awgram/blob/v0.16.0/CHANGELOG.md#0150--2026-12-19).

#### ✨ Добавлено

- **Свои тексты** — «⚙️ Настройки → ✏️ Тексты» у владельца. Восемь
  слотов на двух языках: «🏷 Название» (вместо AmneziaWG в заголовках),
  «👋 Приветствие» новому пользователю, «📢 Объявление», «📄 Инструкция к
  конфигу» (приходит вместе с выданным конфигом), «🆘 Поддержка», «⏳ Как
  продлить» (приписка к предупреждению о сроке), «ℹ️ Помощь» и «⛔ Ответ
  посторонним». Текст присылается обычным сообщением с оформлением Telegram,
  перед сохранением показывается предпросмотр с примерными значениями.
  Подстановки `{service}`, `{support}`, `{name}`, `{limit}`, `{date}`
  (в каждом слоте — свой набор); лимиты длины считаются по худшему случаю
  подстановок. Если на языке человека текст не задан, показывается другой
  язык.
- **Объявление**: аудитория («все», «пользователи», «групповые админы»),
  срок показа (`3d`, `12h`, `2w`) и «📣 Разослать сейчас» — рассылка
  одним сообщением каждому получателю с отчётом инициатору. Получатели —
  пользователи и групповые админы; владельцы и пользователи с истёкшим
  сроком не получают.
- **Режим языков** на экране «Настройки»: «🌐 Языки»: оба → только ru → только en.
  В режиме одного языка бот у всех говорит на нём, выбор языка нигде не
  предлагается, а редактор показывает только этот язык; сохранённые
  выборы людей возвращаются при возврате в «оба».
- **Выгрузка и загрузка текстов файлом**: «📤 Выгрузить» присылает
  `awgram-texts.toml` со всеми слотами и аудиторией объявления, «📥 Загрузить»
  принимает такой файл, проверяет его целиком, показывает сводку и
  применяет одной транзакцией. Отсутствующий ключ ничего не меняет, пустая
  строка очищает язык.

#### 🔧 Изменено

- Текст «⛔ Ответ посторонним» заменяет ответ на любое сообщение человека
  без доступа, не только на `/start`.
- Подставляемые значения экранируются и по `"`; имена тегов в тексте
  нечувствительны к регистру и хранятся строчными.
- Новый пользователь, у которого язык ещё не сохранён, сначала видит выбор
  языка, затем приветствие; `/start` тоже доставляет не дошедшее
  приветствие.
- В режиме одного языка у пользователя скрыта кнопка «🌐 Язык».
- Тексты, срок и аудитория объявления и режим языков хранятся в БД бота
  и входят в её бэкап. Новой миграции БД нет (схема та же, что в 0.15.0),
  изменений в `config.toml` и `install.sh` нет.
- Документация: отдельное руководство [docs/texts.md](docs/texts.md) —
  слоты, подстановки, разметка и лимиты, объявление с рассылкой, формат
  файла и режим языков; краткий раздел в README.

#### 🐛 Исправлено

- Пользователь, добавленный без сохранённого языка, больше не остаётся без
  приветствия: оно приходит сразу после выбора языка.

### 🇬🇧 English

> Version 0.15.0 was not published as a separate release; its changes are part
> of this one: self-service users, access deadlines and config hand-over.
> When updating from 0.14.0 the bot DB schema upgrades itself (v3 → v4). Details
> are in the [0.15.0](https://github.com/ekuraev/awgram/blob/v0.16.0/CHANGELOG.md#0150--2026-12-19) section.

#### ✨ Added

- **Custom texts** — «⚙️ Settings → ✏️ Texts» for the owner. Eight slots in
  two languages: «🏷 Service name» (instead of AmneziaWG in headers), «👋
  Welcome» for a new user, «📢 Announcement», «📄 Config instructions» (sent
  along with an issued config), «🆘 Support», «⏳ How to renew» (added to the
  deadline warning), «ℹ️ Help» and «⛔ Reply to strangers». The text is sent
  as an ordinary message with Telegram formatting, and a preview with
  sample values is shown before saving. Placeholders `{service}`,
  `{support}`, `{name}`, `{limit}`, `{date}` (each slot has its own set);
  length limits are counted for the worst case of the substitutions. If a
  person's language has no text, the other language is shown.
- **Announcement**: audience («everyone», «users», «group admins»), display
  period (`3d`, `12h`, `2w`) and «📣 Send to everyone now» — a broadcast of
  one message to each recipient with a report to the initiator. Recipients
  are users and group admins; owners and users with an expired deadline do
  not get it.
- **Language mode** on the Settings screen: «🌐 Languages»: both → ru only → en only.
  In single-language mode the bot speaks that language to everyone, a
  language choice is offered nowhere, and the editor shows only that
  language; people's saved choices return when switching back to «both».
- **Exporting and importing texts as a file**: «📤 Export» sends
  `awgram-texts.toml` with every slot and the announcement audience, «📥
  Import» accepts such a file, checks it as a whole, shows a summary and
  applies it in one transaction. A missing key changes nothing, an empty
  string clears the language.

#### 🔧 Changed

- The «⛔ Reply to strangers» text replaces the reply to any message from a
  person without access, not only to `/start`.
- Substituted values are also escaped for `"`; tag names in a text are
  case-insensitive and stored in lowercase.
- A new user with no saved language first sees the language picker, then the
  welcome; `/start` also delivers a welcome that did not arrive.
- In single-language mode the user's «🌐 Language» button is hidden.
- Texts, the announcement's period and audience, and the language mode are
  stored in the bot DB and travel with its backup. No new DB migration (the
  schema is the same as in 0.15.0), and no changes to `config.toml` or
  `install.sh`.
- Documentation: a separate guide, [docs/texts.en.md](docs/texts.en.md) —
  slots, placeholders, markup and limits, the announcement and its
  broadcast, the file format and the language mode; a short section in the
  README.

#### 🐛 Fixed

- A user added with no saved language no longer ends up without a welcome:
  it arrives right after the language is chosen.

## [0.15.0] — 2026-12-19

### 🇷🇺 Русский

#### ✨ Добавлено

- **Пользователи с самообслуживанием** — третья роль после владельца и
  группового админа. Владелец добавляет человека один раз, а тот сам
  выпускает, перевыпускает и удаляет свои конфиги («🔑 Мои конфиги») в
  пределах личного лимита и срока доступа. Чужих конфигов и экранов
  владельца пользователь не видит; с группами пользователи не связаны.
  Имя конфига — метка пользователя с коротким префиксом от бота
  (`k7q-phone`), не длиннее 15 символов.
- **Раздел «👥 Пользователи»** у владельца: список с занятыми местами и
  отметкой срока, карточка пользователя (конфиги, «🔢 Лимит», «⏳ Срок»,
  удаление вместе с конфигами или с сохранением их как обычных клиентов).
- **Два способа добавить**: выбор людей из Telegram (до 10 за раз) и
  одноразовая ссылка-приглашение на 24 часа с отзывом всех ссылок.
- **Лимит конфигов** 0–50 на пользователя; значение по умолчанию (изначально
  2) задаётся на экране «Настройки». Удалённый конфиг, в том числе удалённый
  владельцем, сразу освобождает место. Выпуск проверяет лимит атомарно —
  гонкой его не обойти.
- **Срок доступа**, который ведёт бот: предупреждения пользователю и
  владельцам за 3 дня и за 1 день, по истечении конфиги пользователя
  удаляются; после продления он выпускает их заново. При остановленном боте
  удаление откладывается до запуска.
- **Пауза сроков после восстановления БД бота**: если в снимке есть
  пользователи, сроки приостанавливаются (в том числе на время самого
  восстановления; если в снимке пользователей нет, пауза снимается сразу
  после него). Владелец, запустивший восстановление, видит строку «⏸ Сроки
  пользователей приостановлены — проверьте раздел «Пользователи».» в его
  результате, остальные владельцы получают её отдельным сообщением, а раздел
  «Пользователи» показывает баннер паузы с кнопкой «▶️ Возобновить сроки». Если паузу записать не
  удалось, результат восстановления говорит об этом прямо (остальным
  владельцам — отдельным сообщением).
- **Передача существующего конфига** пользователю («👤 Передать
  пользователю») и обратно («↩️ Забрать у пользователя»): имя не меняется,
  конфиг занимает место в лимите, передать можно и сверх лимита. Конфиг из
  группы и истёкшему пользователю передать нельзя.
- Конфиги пользователей помечены 👤 в общем списке, в карточке указан
  владелец конфига. Групповой админ может быть ещё и пользователем.

#### 🔧 Изменено

- Массовый «Перевыпустить всех» меняет ключи и у конфигов пользователей;
  бот предупреждает об этом в подтверждении, пользователям придётся
  перевыпустить конфиги самим.
- Миграция БД бота v3 → v4 выполняется сама при первом запуске; бэкап БД
  теперь содержит и пользователей. Изменений в `config.toml` и `install.sh`
  не требуется.
- Документация (README, [docs/operations.md](docs/operations.md)): раздел
  «Пользователи», сроки, пауза после восстановления.

### 🇬🇧 English

#### ✨ Added

- **Self-service users** — a third role after the owner and the group admin.
  The owner adds a person once, and they issue, reissue and delete their own
  configs («🔑 My configs») within a personal limit and access deadline. A
  user never sees other people's configs or the owner's screens; users are
  not tied to groups. A config name is the user's label with a short
  bot-chosen prefix (`k7q-phone`), at most 15 characters.
- **«👥 Users» section** for the owner: a list with used slots and a
  deadline mark, a user card (configs, «🔢 Limit», «⏳ Deadline», deletion
  together with the configs or keeping them as ordinary clients).
- **Two ways to add**: pick people from Telegram (up to 10 at a time) and a
  one-time invite link valid for 24 hours, with revoke-all.
- **Config limit** 0–50 per user; the default (initially 2) is set on the
  Settings screen. A deleted config, including one deleted by the owner,
  frees its slot at once. Issuing checks the limit atomically, so a race
  cannot get around it.
- **Access deadline** kept by the bot: warnings to the user and the owners 3
  days and 1 day ahead, and at expiry the user's configs are deleted; after
  an extension they issue configs again. While the bot is stopped, deletion
  is postponed until it starts.
- **Deadlines pause after a bot-DB restore**: when the snapshot contains
  users, deadlines are paused (also during the restore itself; if the
  snapshot has no users, the pause is lifted right after it). The owner who
  ran the restore sees the line «⏸ User deadlines are paused — check the
  «Users» section.» in its result, the other owners get it as a separate
  message, and the «Users» section shows a pause banner with the «▶️ Resume
  deadlines» button. If the pause could not be saved, the restore result says so
  explicitly (the other owners get it as a separate message).
- **Handing over an existing config** to a user («👤 Hand to a user») and
  taking it back («↩️ Take back from user»): the name stays, the config takes
  a slot in the limit, handing over above the limit is allowed. A config in
  a group, or for an expired user, cannot be handed over.
- Users' configs are marked 👤 in the common list, and the card shows who
  owns the config. A group admin can also be a user.

#### 🔧 Changed

- The bulk «Regenerate all» changes the keys of users' configs too; the bot
  warns about it in the confirmation, and users have to reissue their
  configs themselves.
- The bot DB migrates itself v3 → v4 on first start; the DB backup now
  contains users too. No changes to `config.toml` or `install.sh` are
  required.
- Documentation (README, [docs/operations.en.md](docs/operations.en.md)): a
  «Users» section, deadlines, the pause after a restore.

## [0.14.0] — 2026-12-18

### 🇷🇺 Русский

#### ✨ Добавлено

- **Переименование клиента** (`manage rename`, инсталлер v6.5.0+). Кнопка
  «✏️ Переименовать» в карточке клиента — у владельца и у группового админа
  для клиентов своей группы. Имя проходит те же правила, что при создании
  (при включённом слаге добавляется новый). Трафик, группа и «История»
  переходят к новому имени. Если в базе бота осталась запись удалённого
  клиента с тем же именем, она уходит в архив `имя#id` и к переименованному
  не прилипает. Переименование и сборщик статистики не пересекаются: на это
  время они держат общую блокировку.
- **Срок существующего клиента** (`manage expiry`, v6.4.0+). Кнопка
  «⏳ Срок» в карточке: продлить, задать от сегодня (7/30/90/180 дней), свой
  срок, снять. Ключи не меняются, конфиг заново импортировать не нужно.
  Права те же, что у переименования.
- **Раздел «🌐 Сеть»** (только владелец): запрет выхода клиентов на
  российские адреса (`block-ru on|off|update`, v6.3.10+), смена порта
  сервера (`port`) и адрес выхода (`exit-ip`). Каждое действие — с
  подтверждением; перед сменой порта бот предупреждает, что все клиенты
  будут перевыпущены и новый порт нужно открыть в файрволе провайдера.
  Долгие операции идут в фоне (до 20 минут), одновременно — одна; если при
  смене порта часть клиентов не перевыпустилась, бот предлагает
  «Перевыпустить всех».
- **Проверка сервера** показывает адрес входа, адрес выхода (инсталлер
  v6.5.0+) и состояние запрета РФ (v6.7.0+).
- **Диагностика с профилем оператора** (`diagnose --carrier`): список
  операторов берётся из справки скрипта.
- При имени клиента длиннее 15 символов бот предупреждает, что приложение
  AmneziaWG на Android такой файл не импортирует — при создании и
  переименовании.

#### 🔧 Изменено

- Каждая новая кнопка появляется, только если команду знает установленный
  `manage_amneziawg.sh` (проверка по его `--help`); минимальная версия
  инсталлера по-прежнему v5.21.0. Возможности читаются один раз за жизнь
  процесса: **после обновления инсталлера перезапустите бота**
  (`systemctl restart awgram`), чтобы появились новые кнопки.
- Отказы скрипта (занятое имя, занятый порт, неполный откат, файлы клиента
  в двух папках и другие) показываются понятными фразами вместо общей
  «Операция не удалась».
- Документация ([docs/compat.md](docs/compat.md), README): какие команды
  бот вызывает и с какой версии инсталлера.

### 🇬🇧 English

#### ✨ Added

- **Client rename** (`manage rename`, installer v6.5.0+). A «✏️ Rename»
  button on the client card — for the owner and for a group admin on their
  group's clients. The name follows the same rules as at creation (a new
  slug when the slug setting is on). Traffic, group and History move to the
  new name. A leftover bot-DB row of a removed client with the same name is
  archived as `name#id` and does not stick to the renamed client. Renaming
  and the stats collector share a lock, so they never interleave.
- **Expiry of an existing client** (`manage expiry`, v6.4.0+). A «⏳ Expiry»
  button on the card: extend, set from today (7/30/90/180 days), custom,
  clear. Keys stay the same, the config does not have to be re-imported.
  Same rights as rename.
- **«🌐 Network» section** (owner only): blocking clients from Russian
  addresses (`block-ru on|off|update`, v6.3.10+), server port change
  (`port`) and exit address (`exit-ip`). Every action asks for confirmation;
  before a port change the bot warns that every client is regenerated and
  that the new port has to be opened in the provider's firewall. Long
  operations run in the background (up to 20 minutes), one at a time; when
  a port change leaves some clients unregenerated, the bot offers
  «Regenerate all».
- **Server check** shows the entry address, the exit address (installer
  v6.5.0+) and the block-ru state (v6.7.0+).
- **Diagnostics with an operator profile** (`diagnose --carrier`): the
  operator list is taken from the script's help.
- For a client name longer than 15 characters the bot warns that the
  AmneziaWG app on Android will not import such a file — on creation and on
  rename.

#### 🔧 Changed

- Each new button appears only when the installed `manage_amneziawg.sh`
  knows the command (checked through its `--help`); the minimum installer
  is still v5.21.0. Capabilities are read once per process: **after
  upgrading the installer, restart the bot** (`systemctl restart awgram`)
  to see the new buttons.
- Script refusals (name taken, port busy, incomplete rollback, client files
  in both folders and others) are shown as clear messages instead of the
  generic "Operation failed".
- Documentation ([docs/compat.en.md](docs/compat.en.md), README): which
  commands the bot calls and since which installer version.

## [0.13.7] — 2026-12-18

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Файлы клиентов на сервере с `--clients-subdir`** (инсталлер v6.6.0). Инсталлер
  с этим флагом кладёт `.conf`, `.png` и `.vpnuri` в `clients_dir/clients`, а
  бот искал их только в `clients_dir`: кнопки конфига, QR и ссылки отвечали
  «файлы клиента не найдены», экран маршрутов не видел текущих AllowedIPs.
  Теперь бот выбирает папку как `awg_client_dir` инсталлера: ту, где лежит
  `.conf`, `clients/` раньше корня.
- **`awgram-setup` находит manage-скрипт на сервере с `--conf-dir`**
  (инсталлер v6.8.0, [bivlked/amneziawg-installer#268](https://github.com/bivlked/amneziawg-installer/issues/268)).
  Путь по умолчанию (вопрос установщика и `--yes` без `--script-path`)
  берётся из `/etc/amneziawg-installer.dir` с теми же проверками, что у
  самого manage; без указателя — прежний `/root/awg/manage_amneziawg.sh`.
- **Зависимости**: serde_json 1.0.157 закрывает RUSTSEC-2026-0649,
  RUSTSEC-2026-0650 и RUSTSEC-2026-0659; serde, serde_derive и
  pin-project-lite обновлены с отозванных версий. Аудит `cargo-deny` снова
  проходит.

#### ✨ Добавлено

- **Карточка проверки называет клиентов, чьи файлы лежат в двух папках**
  (`clients.in_both_folders` в `check --json`, инсталлер v6.6.0): для них
  `regen`, правка и бэкап инсталлера отказывают, пока не останется одна
  копия, а бот показывал только общую ошибку операции.
- **В hardened-режиме `awgram-setup` предупреждает об инсталлере старше
  v6.4.1**: до него бот не читает файлы клиентов, созданных или
  перевыпущенных после настройки ACL
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0) (сверен `--json`-контракт обоих скриптов
  для v6.4.1–v6.8.0: конверты используемых команд те же; аддитивные поля в
  `check --json` и `list --json`; команда `rename`, которую бот не вызывает;
  `remove` при неполученной блокировке — `status:"removed"` с кодом 1;
  подробности в [docs/compat.md](docs/compat.md)); минимальная — по-прежнему
  v5.21.0.
- **Документация hardened-режима** ([docs/operations.md](docs/operations.md)):
  с инсталлера v6.4.1 бот читает файлы новых клиентов без ручного `setfacl`
  — ограничение из v0.13.6 снято; права заново нужны после переустановки
  AmneziaWG с `--uninstall`, а на инсталлере старше v6.4.1 — и после
  `manage restore`.
- rusqlite 0.44.0, tokio 1.54.2, chrono 0.4.46, sha2 0.11.3.

### 🇬🇧 English

#### 🐛 Fixed

- **Client files on a server with `--clients-subdir`** (installer v6.6.0).
  With this flag the installer puts `.conf`, `.png` and `.vpnuri` into
  `clients_dir/clients`, while the bot looked only in `clients_dir`: the
  config, QR and link buttons answered "client files not found" and the
  routes screen did not see the current AllowedIPs. Now the bot picks the
  folder like the installer's `awg_client_dir`: the one holding the
  `.conf`, `clients/` before the top level.
- **`awgram-setup` finds the manage script on a server with `--conf-dir`**
  (installer v6.8.0, [bivlked/amneziawg-installer#268](https://github.com/bivlked/amneziawg-installer/issues/268)).
  The default path (the setup prompt and `--yes` without `--script-path`) is
  taken from `/etc/amneziawg-installer.dir` with the same checks manage
  itself applies; without the pointer — the former
  `/root/awg/manage_amneziawg.sh`.
- **Dependencies**: serde_json 1.0.157 fixes RUSTSEC-2026-0649,
  RUSTSEC-2026-0650 and RUSTSEC-2026-0659; serde, serde_derive and
  pin-project-lite are moved off yanked versions. The `cargo-deny` audit
  passes again.

#### ✨ Added

- **The check card names the clients whose files are in both folders**
  (`clients.in_both_folders` in `check --json`, installer v6.6.0): the
  installer's `regen`, edits and backup refuse for them until only one copy
  is left, and the bot used to show only a generic operation error.
- **In hardened mode `awgram-setup` warns when the installer is older than
  v6.4.1**: before it the bot cannot read the files of clients created or
  regenerated after the ACL setup
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### 🔧 Changed

- **Installer compatibility**: supported version is
  [v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0) (the `--json` contract of both scripts is
  verified for v6.4.1–v6.8.0: the envelopes of the commands in use are the
  same; additive fields in `check --json` and `list --json`; the `rename`
  command, which the bot does not call; `remove` without the lock —
  `status:"removed"` with exit code 1; details in
  [docs/compat.en.md](docs/compat.en.md)); the minimum is still v5.21.0.
- **Hardened-mode documentation** ([docs/operations.en.md](docs/operations.en.md)):
  since installer v6.4.1 the bot reads the files of new clients without a
  manual `setfacl` — the v0.13.6 limitation is gone; the permissions have to
  be set again after reinstalling AmneziaWG with `--uninstall`, and on an
  installer older than v6.4.1 also after `manage restore`.
- rusqlite 0.44.0, tokio 1.54.2, chrono 0.4.46, sha2 0.11.3.

## [0.13.6] — 2026-11-30

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Бэкапы работают в hardened-режиме без ручного `setfacl`** — на инсталлере
  v6.3.13 и новее
  ([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).
  Инсталлер с v6.3.13 создаёт архив сразу с нужными правами и больше не
  делает `chmod` после, поэтому архив читает тот, кому это разрешает default
  ACL на `backups/`. Прежняя настройка hardened-режима такой ACL не давала:
  проход по родительским каталогам (`/root` с режимом 700) не открывался,
  default ACL на `backups/` терялся, если каталога ещё не было, а `install -d
  -m 700` на существующих каталогах при каждом запуске гасил маску — тот же
  `chmod`, от которого ушёл инсталлер. Теперь `awgram-setup` выставляет
  набор, проверенный мейнтейнером инсталлера: `u:awgram:x` на каждом
  непроходимом каталоге выше `clients_dir`, `rwx` и default `r`/`g::-`/`o::-`
  на `backups/`, `rwx` и default `rwx` на `backups/awgram/`; режим 700 —
  только при создании каталога. **После обновления до этой версии выполните
  `sudo awgram-setup install --mode hardened`**: `awgram-setup update`
  заменяет бинарник и скрипт, но права не выставляет. В hardened-режиме
  установщик предупреждает, если инсталлер старше v6.3.13 (его архивы
  остаются `600`), а при отсутствующем каталоге клиентов советует повторить
  установку.
- **Отказ `manage backup` больше не выглядит как «Не удалось разобрать ответ
  сервера».** Инсталлер отвечает на отказ аварийным конвертом без `path` (с
  v6.3.13 так приходит, например, занятый путь архива); прежде бот падал на
  `stat` по пустому пути. Теперь `check()`, `modify()` и `backup()` разбирают
  аварийный конверт одним помощником: отказ — ошибка операции, причина — в
  журнале.
- **Срок с ведущим нулём (`07d`, `010d`) бот отвергает сам.** Инсталлер с
  v6.4.0 принимает `--expires` числом без ведущего нуля, а до v6.4.0 читал
  его как восьмеричное (`010d` — 8 дней). Прежде на v6.4.0 клиент с таким
  сроком не создавался — аварийным конвертом. Подсказка о формате называет
  правило и диапазон: число от 1 до 9999.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.4.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.4.0) (сверен `--json`-контракт обоих скриптов
  для v6.3.11–v6.4.0: конверты используемых команд те же, что в v6.0.0, с
  аддитивными `script_version` и `common_version` в `check --json`, которые
  бот не читает; отказ `backup` приходит аварийным конвертом без `path`;
  команда `expiry`, которую бот не вызывает, и строгий `--expires` —
  см. исправления выше; подробности в
  [docs/compat.md](docs/compat.md)); минимальная — по-прежнему v5.21.0.
- **Документация hardened-режима** ([docs/operations.md](docs/operations.md)):
  что именно выставляет `awgram-setup`, когда права нужно выставить заново
  (после `awgram-setup update`, переустановки AmneziaWG и `manage restore`)
  и известное ограничение — файлы клиентов, созданных после настройки ACL,
  бот в hardened-режиме не читает
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

### 🇬🇧 English

#### 🐛 Fixed

- **Backups work in hardened mode without manual `setfacl`** — on installer
  v6.3.13 and newer
  ([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).
  Since v6.3.13 the installer creates the archive with the right mode at
  once and no longer runs `chmod` afterwards, so the archive is read by
  whoever the default ACL on `backups/` allows. The previous hardened setup
  did not provide that ACL: traversal of the parent directories (`/root`,
  mode 700) was never granted, the default ACL on `backups/` was lost when
  the directory did not exist yet, and `install -d -m 700` on the existing
  directories recalculated the mask on every run — the same `chmod` the
  installer moved away from. Now `awgram-setup` sets the combination the
  installer's maintainer verified: `u:awgram:x` on every directory above
  `clients_dir` the service cannot traverse, `rwx` and default
  `r`/`g::-`/`o::-` on `backups/`, `rwx` and default `rwx` on
  `backups/awgram/`; mode 700 only when a directory is created. **After
  upgrading to this version run `sudo awgram-setup install --mode
  hardened`**: `awgram-setup update` replaces the binary and the script but
  does not set the permissions. In hardened mode the installer warns when
  the installer is older than v6.3.13 (its archives stay `600`), and when
  the clients directory is missing it advises to rerun the setup.
- **A refused `manage backup` is no longer shown as "Failed to parse server
  response".** The installer answers a refusal with an emergency envelope
  without `path` (since v6.3.13 an occupied archive path comes this way, for
  one); the bot used to fail on `stat` of the empty path. Now `check()`,
  `modify()` and `backup()` parse the emergency envelope with one shared
  helper: a refusal is an operation error, the reason goes to the log.
- **A duration with a leading zero (`07d`, `010d`) is rejected by the bot
  itself.** Since v6.4.0 the installer takes `--expires` as a number without
  a leading zero, and before v6.4.0 it read it as octal (`010d` — 8 days).
  Previously on v6.4.0 the client with such a duration was not created —
  the installer answered with an emergency envelope. The duration format
  hint names the rule and the range: a number from 1 to 9999.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.4.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.4.0) (the
  `--json` contract of both scripts is verified for v6.3.11–v6.4.0: the
  envelopes of the commands in use are the same as in v6.0.0 with the
  additive `script_version` and `common_version` in `check --json`, which
  the bot does not read; a refused `backup` comes as an emergency envelope
  without `path`; the `expiry` command, which the bot does not call, and
  the strict `--expires` — see the fixes above; details in
  [docs/compat.en.md](docs/compat.en.md)); the minimum is still v5.21.0.
- **Hardened-mode documentation** ([docs/operations.en.md](docs/operations.en.md)):
  what exactly `awgram-setup` sets, when the permissions have to be set
  again (after `awgram-setup update`, reinstalling AmneziaWG and `manage
  restore`), and the known limitation — the bot in hardened mode cannot read
  the files of clients created after the ACL setup
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

## [0.13.5] — 2026-11-26

### 🇷🇺 Русский

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.3.10](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.10) (сверен `--json`-контракт обоих скриптов
  для v6.3.2–v6.3.10: конверты используемых команд те же, что в v6.0.0, с
  одним дополнением — у порта в `check --json` появились аддитивные поля
  `source` и `init_mismatch`; коды выхода и `ok` меняются только в случаях
  с портом: `check` теперь сверяет `ListenPort` живого `awg0.conf`, а не
  порт из init, а `diagnose` (его отчёт бот показывает как есть)
  предупреждает о расхождении; `regen` на 2.0 удаляет прежние QR и `vpn://`
  до перезаписи `.conf`, не собранный файл приходит как `null`; команда
  `block-ru`, которую бот не вызывает; подробности в
  [docs/compat.md](docs/compat.md)); минимальная — по-прежнему v5.21.0.
  Правок кода бота не потребовалось.
- **Зависимости**: url 2.5.9 (dependabot #93) — закрывает
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592),
  переполнение стека в `Url::origin()` на вложенных `blob:`-адресах (бот
  этот метод не вызывает: `url` разбирает только адреса прокси из
  конфига); rusqlite 0.43.0 (dependabot #91) — встроенный SQLite 3.54.1 и
  API `Backup` не менялись, исправления use-after-free и утечек приходятся
  на фичи `session`, `column_metadata`, `vtab` и `functions`, которые бот
  не включает, пустой или из одних комментариев SQL теперь ошибка (у бота
  таких запросов нет); toml 1.2.3 (вместо 1.2.2 из dependabot #90) —
  парсер отдаёт ошибку вместо переполнения стека на неверном TOML и на
  множестве точечных ключей (бот читает им `config.toml`); regex 1.13.2
  (dependabot #89) — исправлены паники в запасных движках
  `BoundedBacktracker` и PikeVM и смещения совпадений у чередований с общим
  повторяющимся префиксом (паттерны бота это не задевает); rand 0.10.4
  (dependabot #92) — исправлена возможная паника при выборке
  десериализованного `Uniform<Duration>` (бот использует только
  `random_range`).
- **`cargo deny`**: в cargo-deny 0.22 умолчание `advisories.unmaintained`
  сменилось с `all` на `workspace` — unmaintained-крейты проверяются только
  среди прямых зависимостей, и транзитивный `proc-macro-error2`
  ([RUSTSEC-2026-0173](https://rustsec.org/advisories/RUSTSEC-2026-0173))
  выпал из проверки. В `deny.toml` область задана явно, `unmaintained =
  "all"`: проверяется весь граф, как раньше.

### 🇬🇧 English

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.3.10](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.10) (the
  `--json` contract of both scripts is verified for v6.3.2–v6.3.10: the
  envelopes of the commands in use are the same as in v6.0.0 with one
  addition — the additive `source` and `init_mismatch` fields of the port
  in `check --json`; exit codes and `ok` change only in the port cases:
  `check` now verifies the `ListenPort` of the live `awg0.conf` rather than
  the port from the init, and `diagnose` (whose report the bot shows as is)
  warns about a mismatch; `regen` on 2.0 deletes the old QR and `vpn://`
  before rewriting `.conf` so that a file which failed to build comes as
  `null`; and the `block-ru` command, which the bot does not call; details
  in [docs/compat.en.md](docs/compat.en.md)); the minimum is still v5.21.0.
  No changes to the bot code were needed.
- **Dependencies**: url 2.5.9 (dependabot #93) — closes
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592),
  a stack overflow in `Url::origin()` on nested `blob:` URLs (the bot
  never calls the method: `url` only parses the proxy addresses from the
  config); rusqlite 0.43.0 (dependabot #91) — the bundled SQLite 3.54.1 and
  the `Backup` API are unchanged, the use-after-free and leak fixes concern
  the `session`, `column_metadata`, `vtab` and `functions` features the bot
  does not enable, and empty or comment-only SQL is now an error (the bot
  has no such statements); toml 1.2.3 (instead of 1.2.2 from dependabot
  #90) — the parser returns an error instead of a stack overflow on invalid
  TOML and on many dotted keys (the bot reads `config.toml` with it); regex
  1.13.2 (dependabot #89) — fixes panics in the fallback
  `BoundedBacktracker` and PikeVM engines and the match offsets of
  alternations whose branches start with the same repetition (the bot's
  patterns do not hit these); rand 0.10.4 (dependabot #92) — fixes a
  possible panic when sampling a deserialized `Uniform<Duration>` (the bot
  only uses `random_range`).
- **`cargo deny`**: cargo-deny 0.22 changed the default of
  `advisories.unmaintained` from `all` to `workspace` — unmaintained crates
  are only checked among direct dependencies, so the transitive
  `proc-macro-error2`
  ([RUSTSEC-2026-0173](https://rustsec.org/advisories/RUSTSEC-2026-0173))
  dropped out of the check. `deny.toml` now sets the scope explicitly,
  `unmaintained = "all"`: the whole graph is checked, as before.

## [0.13.4] — 2026-11-17

### 🇷🇺 Русский

#### 🐛 Исправлено

- **«Без PSK» снова создаёт клиента без PresharedKey на инсталлере v6.3.0
  и новее.** С v6.3.0 `manage add` без флагов выдаёт новому клиенту PSK, и
  выбор «Без PSK» в боте (одиночное и массовое создание) перестал что-либо
  значить: клиент всё равно получал ключ. Теперь выбор уходит явным
  `add --no-psk`; наличие флага бот определяет по справке скрипта
  (`--help`), как у `--allowed-ips`, а на инсталлере до v6.3.0 флаг не
  шлёт — там клиент без `--psk` и так без PSK. Клиенты, созданные раньше,
  не меняются; подробности в [docs/compat.md](docs/compat.md).
- **Установщик: смена режима root → hardened не обрывается, пока бот ни
  разу не стартовал.** Если `awgram.db` ещё не создана (например, сервис
  падал из-за неверного токена), `awgram-setup install --mode hardened`
  молча завершался после записи бинарника и конфига — без unit-файла,
  `setup.conf` и запуска сервиса.
- **Установщик: `--help` рядом с командой больше её не запускает.**
  `awgram-setup --help uninstall` выполнял удаление; теперь справка
  побеждает команду в любом порядке аргументов.

#### ✨ Добавлено

- **Справка по командам установщика**
  ([#86](https://github.com/ekuraev/awgram/issues/86)):
  `awgram-setup help install | update | config | status | uninstall` и
  `awgram-setup <команда> --help` — что команда делает, её флаги и примеры.
  Раньше `help [cmd]` был заявлен, но тему игнорировал. Справка выводится
  на языке установки (или `--lang`), на неизвестную тему отвечает ошибкой.
- **Описание удаления бота**
  ([#86](https://github.com/ekuraev/awgram/issues/86)): раздел
  [«Удаление»](docs/operations.md#удаление) — что удаляет
  `awgram-setup uninstall` и что остаётся (AmneziaWG, клиенты, бэкапы бота,
  ACL), что происходит с конфигом и данными при `--purge` и `--yes`, запуск
  без терминала и без `awgram-setup`, ручная очистка остатков.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.3.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.1) (сверен `--json`-контракт обоих скриптов
  для v6.3.0–v6.3.1: конверты, коды выхода и `ok` используемых команд те
  же, что в v6.0.0; новое — PresharedKey по умолчанию и `add --no-psk`, см.
  выше, команды `port` и `exit-ip`, которые бот не вызывает, проверка
  адреса выхода в `check`: пропавший адрес даёт `ok:false` без отдельного
  поля, причину называет `manage check` на сервере; подробности в
  [docs/compat.md](docs/compat.md)); минимальная — по-прежнему v5.21.0.
- **Зависимости**: toml 1.2.1 (dependabot #83) — бот только читает им
  `config.toml`; flate2 1.1.11 (dependabot #84) — исправления чтения
  gzip-заголовка при ошибках ввода и сброса буфера при записи (бандлы
  бэкапов).
- **`cargo deny`**: [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543)
  (chrono помечен как неподдерживаемый; уязвимости и исправленной версии
  нет) добавлен в исключения с причиной: крейт нужен `teloxide-core`, и до
  перехода teloxide на другой крейт убрать его из дерева нельзя.

### 🇬🇧 English

#### 🐛 Fixed

- **"No PSK" creates a client without a PresharedKey again on installer
  v6.3.0 and newer.** Since v6.3.0 a plain `manage add` gives the new client
  a PSK, so the "No PSK" choice in the bot (single and bulk creation) stopped
  meaning anything: the client got a key anyway. The choice is now passed as
  an explicit `add --no-psk`; the bot detects the flag from the script's help
  (`--help`), as it does for `--allowed-ips`, and does not send it to an
  installer older than v6.3.0 — a client without `--psk` has no PSK there
  anyway. Clients created earlier do not change; details in
  [docs/compat.en.md](docs/compat.en.md).
- **Installer: switching root → hardened no longer aborts while the bot has
  never started.** If `awgram.db` did not exist yet (the service kept
  failing on an invalid token, for example), `awgram-setup install --mode
  hardened` exited silently after writing the binary and the config — with
  no unit file, no `setup.conf` and no service start.
- **Installer: `--help` next to a command no longer runs it.**
  `awgram-setup --help uninstall` performed the removal; help now wins over
  the command in any argument order.

#### ✨ Added

- **Per-command help in the installer**
  ([#86](https://github.com/ekuraev/awgram/issues/86)):
  `awgram-setup help install | update | config | status | uninstall` and
  `awgram-setup <command> --help` — what the command does, its flags and
  examples. `help [cmd]` used to be advertised but ignored the topic. The
  help is printed in the install language (or `--lang`), and an unknown
  topic is an error.
- **Uninstall documented**
  ([#86](https://github.com/ekuraev/awgram/issues/86)): the
  ["Uninstall"](docs/operations.en.md#uninstall) section — what
  `awgram-setup uninstall` removes and what it keeps (AmneziaWG, the
  clients, the bot's backups, ACLs), what happens to the config and data
  with `--purge` and `--yes`, running without a terminal and without
  `awgram-setup`, cleaning up the leftovers by hand.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.3.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.1) (the
  `--json` contract of both scripts is verified for v6.3.0–v6.3.1:
  envelopes, exit codes and `ok` of the commands in use are the same as in
  v6.0.0; new are the PresharedKey default and `add --no-psk`, see above,
  the `port` and `exit-ip` commands, which the bot does not call, and the
  exit-address check in `check`: a missing address yields `ok:false` with no
  field of its own, and `manage check` on the server names the reason;
  details in [docs/compat.en.md](docs/compat.en.md)); the minimum is still
  v5.21.0.
- **Dependencies**: toml 1.2.1 (dependabot #83) — the bot only reads
  `config.toml` with it; flate2 1.1.11 (dependabot #84) — fixes for reading
  the gzip header on input errors and for draining the buffer on writes
  (backup bundles).
- **`cargo deny`**: [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543)
  (chrono marked unmaintained; no vulnerability and no fixed version) is
  added to the ignore list with a reason: `teloxide-core` requires the
  crate, and it cannot leave the tree until teloxide moves to another one.

## [0.13.3] — 2026-11-10

### 🇷🇺 Русский

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.2.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.2.2) (сверен `--json`-контракт обоих скриптов
  для v6.2.0–v6.2.2: конверты, коды выхода и `ok` те же, что в v6.0.0;
  новое — AmneziaWG 3.1 на новых установках ARM64 и подсказки для сервера
  на готовом ARM-пакете модуля после смены ядра в `check` и
  `repair-module`, целиком в stderr; `restore` бэкапа 3.1 на arm64 больше
  не отказывает; подробности в [docs/compat.md](docs/compat.md));
  минимальная — по-прежнему v5.21.0.
- **Зависимости**: rusqlite 0.41.1 (dependabot #80) — исправлены паника
  детерминированной скалярной функции без аргументов и проверка имени
  `PRAGMA` со SQLCipher (бот не использует ни то, ни другое); встроенный
  SQLite и API `Backup` не менялись.

### 🇬🇧 English

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.2.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.2.2) (the
  `--json` contract of both scripts is verified for v6.2.0–v6.2.2:
  envelopes, exit codes and `ok` are the same as in v6.0.0; new are
  AmneziaWG 3.1 on new ARM64 installs and the hints for a server on the
  prebuilt ARM module package after a kernel change in `check` and
  `repair-module`, entirely on stderr; `restore` of a 3.1 backup on arm64
  no longer refuses; details in [docs/compat.en.md](docs/compat.en.md));
  the minimum is still v5.21.0.
- **Dependencies**: rusqlite 0.41.1 (dependabot #80) — fixes a panic with
  a zero-argument deterministic scalar function and the `PRAGMA` name check
  with SQLCipher (the bot uses neither); the bundled SQLite and the
  `Backup` API are unchanged.

## [0.13.2] — 2026-11-03

### 🇷🇺 Русский

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.1.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.2) (сверен `--json`-контракт обоих скриптов:
  конверты, коды выхода и `ok` те же, что в v6.0.0; новое — отчёт в `check`
  о защите от уязвимости ядра CVE-2026-98432, целиком в stderr, вердикт не
  меняется, и команда `qr` для QR-кода в терминале, которую бот не
  использует; подробности в [docs/compat.md](docs/compat.md)); минимальная —
  по-прежнему v5.21.0.
- **Зависимости**: rusqlite 0.41.0 (dependabot #80) — встроенный SQLite
  обновлён с 3.53.2 до 3.54.1 (libsqlite3-sys 0.39.1), закрыт use-after-free
  из безопасного кода в `trace_v2`/`busy_handler` (бот их не вызывает); API
  `Backup`, которым бот делает снимок и восстановление БД, не менялся;
  tokio 1.54.1 — минорный выпуск без advisory, влит в `main` отдельно
  (dependabot #77).

### 🇬🇧 English

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.1.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.2) (the
  `--json` contract of both scripts is verified: envelopes, exit codes and
  `ok` are the same as in v6.0.0; new are the `check` report on the
  CVE-2026-98432 kernel vulnerability guard, entirely on stderr with the
  verdict unchanged, and the `qr` command for a QR code in the terminal,
  which the bot does not use; details in
  [docs/compat.en.md](docs/compat.en.md)); the minimum is still v5.21.0.
- **Dependencies**: rusqlite 0.41.0 (dependabot #80) — bundled SQLite goes
  from 3.53.2 to 3.54.1 (libsqlite3-sys 0.39.1), a use-after-free from safe
  code in `trace_v2`/`busy_handler` is fixed (the bot calls neither); the
  `Backup` API the bot uses for database snapshots and restores is
  unchanged; tokio 1.54.1 — a minor release with no advisory, merged into
  `main` separately (dependabot #77).

## [0.13.1] — 2026-10-27

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Закрыты три advisory в зависимостях.**
  [RUSTSEC-2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381) —
  `webpki-roots` 1.0.11: из набора корневых сертификатов убран
  `emSign ECC Root CA - G3`, через который проходили цепочки с
  недоверенными промежуточными сертификатами emSign (их закрытые ключи
  стали известны);
  [RUSTSEC-2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382) —
  `rustls-webpki` 0.103.16: проверка сертификата отвергает цепочки с теми
  же ключами;
  [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386) —
  `tokio` 1.53.3: безопасные конструкторы `AsyncFd` принимали любой
  дескриптор и нарушали I/O-safety (unsound; бот `AsyncFd` не использует).
  `webpki-roots` и `rustls-webpki` приходят транзитивно через
  `reqwest`/`teloxide` и проверяют сертификат Telegram API.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.1.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.1) (сверен `--json`-контракт обоих скриптов
  v6.0.1–v6.1.1: конверты, коды выхода и `ok` те же, что в v6.0.0; новое —
  предупреждения о `Jc` за пределом пачки amneziawg-go в `check`,
  `add`/`regen` и `modify`, все в stderr, и флаг установки `--i1`;
  подробности в [docs/compat.md](docs/compat.md)); минимальная —
  по-прежнему v5.21.0.
- **Зависимости**: sha2 0.11.1 — патчевое исправление без изменения API
  (dependabot #76); tokio 1.53.3 — см. выше (dependabot #77).

### 🇬🇧 English

#### 🐛 Fixed

- **Three dependency advisories closed.**
  [RUSTSEC-2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381) —
  `webpki-roots` 1.0.11: `emSign ECC Root CA - G3`, which let certificate
  paths run through distrusted emSign intermediates (their private keys are
  now known), is removed from the bundled roots;
  [RUSTSEC-2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382) —
  `rustls-webpki` 0.103.16: certificate verification rejects paths with
  those keys;
  [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386) —
  `tokio` 1.53.3: the safe `AsyncFd` constructors accepted any descriptor
  and violated I/O safety (unsound; the bot does not use `AsyncFd`).
  `webpki-roots` and `rustls-webpki` come in transitively via
  `reqwest`/`teloxide` and verify the Telegram API certificate.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.1.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.1) (the
  `--json` contract of both scripts is verified for v6.0.1–v6.1.1:
  envelopes, exit codes and `ok` are the same as in v6.0.0; new are the
  warnings about `Jc` beyond the amneziawg-go batch in `check`,
  `add`/`regen` and `modify`, all on stderr, and the `--i1` install flag;
  details in [docs/compat.en.md](docs/compat.en.md)); the minimum is still
  v5.21.0.
- **Dependencies**: sha2 0.11.1 — a patch fix with no API changes
  (dependabot #76); tokio 1.53.3 — see above (dependabot #77).

## [0.13.0] — 2026-10-15

### 🇷🇺 Русский

#### ✨ Добавлено

- **Карточка «Проверка сервера» показывает поколение AmneziaWG.** Строка
  «🔐 Поколение AmneziaWG: 3.1» (или 2.0) берётся из поля `protocol` ответа
  `check --json` (инсталлер v5.36.0+); если маркер поколения не прочитан —
  предупреждение. Инсталлер v6.0.0 по умолчанию ставит 3.1, а клиент без
  поддержки 3.1 к такому серверу не подключится, поэтому поколение сервера
  должно быть видно из бота. На инсталлере без поля строки нет.

#### 🐛 Исправлено

- **Экран маршрутов на инсталлере v6.0.0 снова узнаёт пресеты.** `add` и
  `regen` теперь вырезают из AllowedIPs клиента IPv4-адрес сервера
  (исправление для Linux-клиентов на `awg-quick`), и список с такой дырой
  бот показывал как «задано вручную» с пустыми тумблерами — у каждого
  клиента режима «исключать из VPN» и у старых клиентов после `regen`.
  Сверка с пресетом терпит дыру у адреса из `Endpoint` конфига клиента;
  дыра у другого адреса по-прежнему считается чужой настройкой.
- **«Применить» на экране маршрутов не возвращает адрес сервера в туннель.**
  `modify` инсталлера пишет список как есть, поэтому правка через бота
  стирала дыру до следующего `regen`. Теперь бот вырезает адрес сервера сам,
  по правилу инсталлера: конфиг после правки совпадает с тем, что выдал бы
  `add`/`regen`.
- **rustls обновлён до 0.23.46** — закрыты четыре уязвимости клиента TLS:
  [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346)
  (`Debug` сессии раскрывал секреты),
  [RUSTSEC-2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347)
  (буфер данных уходил внешнему серверу после отказа ECH),
  [RUSTSEC-2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348)
  (распаковка сертификата Brotli до 1 ГиБ до аутентификации),
  [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349)
  (неаутентифицированный ServerHello понижал обмен ключами). Крейт приходит
  транзитивно через `reqwest`/`teloxide` и шифрует соединение с Telegram API.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v6.0.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.0.0) (сверен `--json`-контракт обоих скриптов: поля, коды
  выхода и `ok` те же, что в v5.37.1; новое — вырез адреса сервера из
  AllowedIPs в `add`/`regen` и отказ списка, где из IPv4 остаётся только он,
  см. выше; у сервера по-прежнему одно поколение и один интерфейс `awg0`,
  поэтому выбор поколения на клиента ([#51](https://github.com/ekuraev/awgram/issues/51)) в боте не появляется;
  подробности в [docs/compat.md](docs/compat.md)); минимальная — по-прежнему
  v5.21.0.
- **Зависимости**: toml 1.1.8, serde_json 1.0.154 — патчевые исправления без
  изменения API (dependabot #73, #74).

### 🇬🇧 English

#### ✨ Added

- **The "Server check" card shows the AmneziaWG generation.** The line
  "🔐 AmneziaWG generation: 3.1" (or 2.0) comes from the `protocol` field of
  `check --json` (installer v5.36.0+); an unreadable generation marker is a
  warning. Installer v6.0.0 sets up 3.1 by default, and a client without 3.1
  support cannot connect to such a server, so the server's generation has to
  be visible from the bot. On an installer without the field there is no
  line.

#### 🐛 Fixed

- **The routes screen recognises presets again on installer v6.0.0.** `add`
  and `regen` now carve the server's IPv4 address out of the client's
  AllowedIPs (a fix for Linux clients on `awg-quick`), and the bot showed a
  list with such a hole as "set manually" with empty toggles — for every
  client in the "exclude from VPN" mode and for older clients after `regen`.
  The preset check now tolerates a hole at the address from the client's
  `Endpoint`; a hole at any other address still counts as a manual list.
- **"Apply" on the routes screen no longer routes the server address back
  into the tunnel.** The installer's `modify` writes the list as given, so an
  edit through the bot erased the hole until the next `regen`. The bot now
  carves the server address itself, by the installer's rule: the config
  after an edit matches what `add`/`regen` would issue.
- **rustls bumped to 0.23.46** — fixes four TLS client vulnerabilities:
  [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346)
  (`Debug` of session values exposed secrets),
  [RUSTSEC-2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347)
  (buffered data sent to the outer server after an ECH rejection),
  [RUSTSEC-2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348)
  (Brotli certificate decompression up to 1 GiB before authentication),
  [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349)
  (an unauthenticated ServerHello downgraded the key exchange). The crate
  comes in transitively via `reqwest`/`teloxide` and secures the connection
  to the Telegram API.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v6.0.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.0.0) (the
  `--json` contract of both scripts is verified: fields, exit codes and `ok`
  are the same as in v5.37.1; new are the server-address carve in
  `add`/`regen` and the refusal of a list whose only IPv4 route is that
  address, see above; a server still has one generation and one `awg0`
  interface, so a per-client generation choice ([#51](https://github.com/ekuraev/awgram/issues/51)) does not appear in
  the bot; details in [docs/compat.en.md](docs/compat.en.md)); the minimum
  is still v5.21.0.
- **Dependencies**: toml 1.1.8, serde_json 1.0.154 — patch fixes with no API
  changes (dependabot #73, #74).

## [0.12.3] — 2026-10-09

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Кнопка «починить модуль» на инсталлере v5.37.1 больше не отвечает «не
  удалось разобрать ответ сервера».** Новый `repair-module --json` ставит
  `null` вместо `false` там, где факта нет: при отказе до ремонта (сломан
  помощник модуля, не отвечает dpkg, у текущего ядра нет заголовков) — во
  всех полях, а на пути через помощник — в `service_active`, если модуль не
  загрузился. Бот ждал там `bool`/число и ронял разбор. Теперь отказ
  приходит как ошибка операции с причиной в журнале бота, а незагруженный
  модуль — прежним «модуль не поднялся».
- **Неполный откат восстановления больше не выдаётся за «конфиг откачен».**
  Инсталлер v5.37.1 помечает такой откат `rollback_complete:false` — часть
  файлов из снимка не вернулась. Бот показывает отдельное предупреждение:
  недостающее лежит в снимке в `backups/`, причина — в
  `manage_amneziawg.log`.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.37.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.1) (сверен `--json`-контракт: `restore` проверяет бэкап до
  остановки сервиса и получил аддитивное `rollback_complete`, у
  `repair-module` — поля помощника модуля и `null` вместо `false`, см. выше;
  при флаге установки `--client-ipv6-direct` режим «исключать из VPN»
  по-прежнему шлёт `2000::/3` — индивидуальные маршруты инсталлер не трогает;
  `--jc=0`, `sbin` в PATH и бэкапы поколения 3.1 бота не касаются, подробности
  в [docs/compat.md](docs/compat.md)); минимальная — по-прежнему v5.21.0.
- **Зависимости**: tokio 1.53.2, rand 0.10.3, thiserror 2.0.21 — патчевые
  исправления без изменения API (dependabot #69, #70, #71).

### 🇬🇧 English

#### 🐛 Fixed

- **The "repair module" button on installer v5.37.1 no longer answers
  "failed to parse server response".** The new `repair-module --json` puts
  `null` instead of `false` where there is no fact: in every field when the
  repair is refused up front (broken module helper, dpkg not answering, no
  headers for the running kernel), and in `service_active` on the helper
  path when the module did not load. The bot expected a `bool`/number there
  and failed to parse. A refusal now comes as an operation error with the
  reason in the bot log, and an unloaded module as the usual "module failed
  to load".
- **An incomplete restore rollback is no longer reported as "configuration
  was rolled back".** Installer v5.37.1 marks such a rollback with
  `rollback_complete:false` — some files from the snapshot were not put
  back. The bot shows a separate warning: the missing files are in the
  snapshot under `backups/`, the reason is in `manage_amneziawg.log`.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v5.37.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.1) (the
  `--json` contract is verified: `restore` checks the backup before stopping
  the service and gained an additive `rollback_complete`, `repair-module`
  gained module-helper fields and `null` instead of `false`, see above; with
  the `--client-ipv6-direct` install flag the "exclude from VPN" mode still
  sends `2000::/3` — the installer leaves per-client routes alone; `--jc=0`,
  `sbin` in PATH and generation 3.1 backups do not affect the bot, details in
  [docs/compat.en.md](docs/compat.en.md)); the minimum is still v5.21.0.
- **Dependencies**: tokio 1.53.2, rand 0.10.3, thiserror 2.0.21 — patch
  fixes with no API changes (dependabot #69, #70, #71).

## [0.12.2] — 2026-09-29

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Режим «исключать из VPN» больше не отрезает локальную сеть на Windows.**
  IPv6-часть списка была `::/0`, а с ним клиент AmneziaWG для Windows
  включает kill-switch. На инсталлере v5.36.2+ бот шлёт `2000::/3`, а адрес
  «стока» IPv6 дописывает сам инсталлер; на более старом остаётся `::/0`.
  Версию бот берёт из справки скрипта.
- **Список исключений не рвёт туннель на iOS и не ломает поиск устройств в
  LAN.** Он начинался с `0.0.0.0/5` (upstream issue #42) и отправлял в
  туннель мультикаст `224.0.0.0/3` (mDNS/SSDP). Оба диапазона теперь
  исключены, как в режиме 2 инсталлера; прежние списки применятся заново
  при следующем сохранении экрана маршрутов.
- **Экран маршрутов узнаёт серверный список режима 2** (маршруты клиентов
  по умолчанию) как «исключить все локальные», а не «задано вручную», если
  IPv6-часть — `::/0` или `2000::/3`. На сервере с IPv6-туннелем без
  нативного IPv6 (там в списке туннельная подсеть) он по-прежнему показывается
  как заданный вручную.

### 🇬🇧 English

#### 🐛 Fixed

- **"Exclude from VPN" no longer cuts off the LAN on Windows.** The IPv6
  part of the list was `::/0`, which makes the AmneziaWG Windows client turn
  on its kill-switch. On installer v5.36.2+ the bot sends `2000::/3` and the
  installer adds the IPv6 "sink" address itself; older installers keep
  `::/0`. The bot reads the version from the script's help.
- **The exclusion list no longer breaks the tunnel on iOS or LAN device
  discovery.** It started with `0.0.0.0/5` (upstream issue #42) and sent
  multicast `224.0.0.0/3` (mDNS/SSDP) into the tunnel. Both ranges are now
  left out, as in the installer's mode 2; existing lists are rebuilt the
  next time the routes screen is saved.
- **The routes screen recognises the server's mode 2 list** (the default
  client routes) as "exclude all local" instead of "set manually" when its
  IPv6 part is `::/0` or `2000::/3`. On a server with an IPv6 tunnel but no
  native IPv6 (the list then carries the tunnel subnet) it still shows as set
  manually.

## [0.12.1] — 2026-09-29

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Неудачная правка клиента больше не выдаётся за успех.** Если `modify`
  отказывал (с инсталлера v5.35.0 это и рассинхрон `HeaderProtectionKey` с
  поколением протокола, и небезопасные `I1`–`I5` в `.conf`, и сбой
  пересборки QR/`vpn://`), бот показывал «готово» с пустым значением, хотя
  конфиг не менялся. Теперь выводится ошибка скрипта.

#### 🔧 Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.37.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.0) (сверен `--json`-контракт v5.33.0–v5.37.0: конверты не
  изменились, новые поля аддитивные — `qr`/`vpnuri` в ответе `modify`,
  `protocol`/`protocol_error` в `check --json`; новые отказы `modify` бот
  теперь показывает как ошибку, см. выше); минимальная — по-прежнему v5.21.0.

#### 🔒 Безопасность

- **rustls обновлён до 0.23.45** — закрыта уязвимость
  [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285)
  (TLS 1.3 принимал сообщения рукопожатия не на своём уровне шифрования).
  Крейт приходит транзитивно через `reqwest`/`teloxide` и шифрует соединение
  с Telegram API. Заодно `toml` 1.1.6.

### 🇬🇧 English

#### 🐛 Fixed

- **A failed client edit is no longer reported as success.** When `modify`
  refused (since installer v5.35.0 that includes a `HeaderProtectionKey` /
  protocol generation mismatch, unsafe `I1`–`I5` in the `.conf` and a failed
  QR/`vpn://` rebuild), the bot showed "done" with an empty value although
  the config was untouched. The script error is shown now.

#### 🔧 Changed

- **Installer compatibility**: supported version is [v5.37.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.0) (the
  `--json` contract of v5.33.0–v5.37.0 is verified: envelopes are unchanged,
  new fields are additive — `qr`/`vpnuri` in the `modify` reply,
  `protocol`/`protocol_error` in `check --json`; the new `modify` refusals
  are now shown as errors, see above); the minimum is still v5.21.0.

#### 🔒 Security

- **rustls bumped to 0.23.45** — fixes
  [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285)
  (TLS 1.3 accepted handshake messages at the wrong encryption level). The
  crate comes in transitively via `reqwest`/`teloxide` and secures the
  connection to the Telegram API. Also `toml` 1.1.6.

## [0.12.0] — 2026-09-10

### 🇷🇺 Русский

#### ✨ Добавлено

- **Экран «Готово» показывает применённые маршруты.** Строка
  «🛣 Маршруты: …» берётся из ответа `add` инсталлера v5.32.0+ — это то, что
  реально записано в `.conf`, а на сервере с IPv6 оно шире выбранного: скрипт
  дописывает подсеть VPN или `::/0`. На старом инсталлере (путь `add`, затем
  `modify`) показывается отправленное значение. У массовой генерации — одна
  строка на всю пачку.

#### 🔧 Изменено

- **Срок действия читается из `list --json`, а не с диска.** Инсталлер
  v5.32.0 отдаёт `expires_at` в каждой записи, и бот берёт его оттуда — в
  списке и в карточке клиента. Сломанная метка (`expires_at_error`) больше не
  выглядит как «бессрочно»: в карточке «⚠️ метка срока не читается», в списке
  бейдж «⚠️ срок?». На инсталлере без этих полей бот по-прежнему читает
  `expiry/<имя>`, но теперь в той же канонической форме, что и скрипт:
  метка с ведущим нулём, мусором или длиннее 15 знаков считается
  неопределённой, а не датой.
- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.32.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.32.0)
  (сверен `--json`-контракт: `add --allowed-ips`, который бот с v0.10.0
  определяет по справке скрипта, вышел в релизе — клиент создаётся с
  маршрутами одним вызовом, а запись `created` в ответе получила аддитивное
  поле `allowed_ips`; `list --json` отдаёт `expires_at`/`expires_at_error`;
  метка срока с ведущим нулём больше не удаляет клиента молча; `restore`
  предупреждает в stderr о расхождении поколения протокола `AWG_PROTOCOL`.
  Конверты не изменились, новые поля аддитивные); минимальная —
  по-прежнему v5.21.0.

### 🇬🇧 English

#### ✨ Added

- **The "Done" screen shows the applied routes.** The "🛣 Routes: …" line
  comes from the `add` reply of installer v5.32.0+ — what was actually written
  to the `.conf`, which on an IPv6-enabled server is wider than the selection:
  the script appends the VPN subnet or `::/0`. On an older installer (the
  `add` then `modify` path) the value that was sent is shown. Bulk creation
  gets one line for the whole batch.

#### 🔧 Changed

- **Expiry is read from `list --json` instead of the disk.** Installer
  v5.32.0 reports `expires_at` in every record and the bot takes it from
  there — in the list and on the client card. A broken marker
  (`expires_at_error`) no longer looks like "no expiry": the card says
  "⚠️ expiry marker unreadable", the list shows a "⚠️ expiry?" badge. On an
  installer without these fields the bot still reads `expiry/<name>`, but now
  in the same canonical form as the script: a marker with a leading zero,
  junk or more than 15 digits counts as undetermined rather than a date.
- **Installer compatibility**: the supported version is now
  [v5.32.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.32.0)
  (`--json` contract verified: `add --allowed-ips`, which the bot has detected
  from the script's help since v0.10.0, is in a release — the client is created
  with its routes in one call, and the `created` entry gains an additive
  `allowed_ips` field; `list --json` reports `expires_at`/`expires_at_error`;
  an expiry marker with a leading zero no longer deletes the client silently;
  `restore` warns on stderr when the `AWG_PROTOCOL` generation differs. The
  envelopes are unchanged and the new fields are additive); the minimum is
  still v5.21.0.

## [0.11.1] — 2026-09-05

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Групповой фильтр списка клиентов больше не невидим.** Кнопка «🗂» и
  «👥 Клиенты группы» в карточке группы ставят владельцу липкий фильтр по
  группе, а список при этом выглядел как обычный: заголовок «Клиенты:»,
  фильтр «✅ Все» — и один клиент из четырёх без объяснений. Теперь заголовок
  показывает группу и счётчик («Клиенты — 🗂 family (1 из 4)»), кнопка «🗂»
  несёт имя группы, на экране «Показывать клиентов» текущий пункт отмечен ✅.
  Фильтр на удалённую группу сбрасывается на «Все группы», а не прячет всех
  клиентов насовсем.

### 🇬🇧 English

#### 🐛 Fixed

- **The group filter of the client list is no longer invisible.** The «🗂»
  button and «👥 Group clients» on a group card set a sticky per-group filter
  for the owner, yet the list looked ordinary: the «Clients:» title, the
  «✅ All» filter — and one client out of four with no explanation. The title
  now shows the group and a counter («Clients — 🗂 family (1 of 4)»), the «🗂»
  button carries the group name, and the current choice is marked ✅ on the
  «Show clients» screen. A filter pointing at a deleted group falls back to
  «All groups» instead of hiding every client for good.

## [0.11.0] — 2026-09-05

### 🇷🇺 Русский

#### ✨ Добавлено

- **Режим «исключать из VPN» на экране AllowedIPs.** Переключатель режима
  меняет смысл тумблеров: весь трафик идёт в туннель, а отмеченные сети —
  мимо него, так что клиент остаётся доступен в своей локальной сети.
  WireGuard не знает исключений, поэтому бот сам считает дополнение
  `0.0.0.0/0` минус выбранные сети и всегда возвращает в список подсеть VPN
  (иначе исключение `10.0.0.0/8` отрезало бы сам туннель). В заголовке
  показывается сводка «всё, кроме …», при правке такое значение распознаётся
  и предзаполняет тумблеры.
- **Узкие пресеты локальных сетей**: к трём диапазонам RFC 1918 добавлены
  типовые /24 домашних роутеров — `10.0.0.0/24`, `10.0.1.0/24`,
  `192.168.0.0/24`, `192.168.1.0/24`, `192.168.10.0/24`, `192.168.100.0/24`.
  Работают в обоих режимах.

### 🇬🇧 English

#### ✨ Added

- **"Exclude from VPN" mode on the AllowedIPs screen.** The mode switch flips
  the meaning of the toggles: all traffic goes through the tunnel and the
  marked networks bypass it, so the client stays reachable on its LAN.
  WireGuard has no notion of exclusions, so the bot computes the complement
  `0.0.0.0/0` minus the selected networks itself and always puts the VPN
  subnet back (otherwise excluding `10.0.0.0/8` would cut the tunnel itself).
  The title shows an "all except …" summary; when editing, such a value is
  recognised and pre-fills the toggles.
- **Narrow local-network presets**: besides the three RFC 1918 ranges, the
  typical home-router /24s — `10.0.0.0/24`, `10.0.1.0/24`, `192.168.0.0/24`,
  `192.168.1.0/24`, `192.168.10.0/24`, `192.168.100.0/24`. Available in both
  modes.

## [0.10.1] — 2026-09-04

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Ширина инлайн-кнопок больше не «плавает» между экранами.** Клиент Telegram
  подгоняет клавиатуру под ширину пузыря сообщения: короткий заголовок давал
  широкое меню, а многострочный текст (статистика, карточка) — узкое, с
  обрезанными подписями вроде «Поч…модуля». Теперь к тексту каждого экрана с
  клавиатурой добавляется невидимая строка-распорка, и пузырь с кнопками везде
  одной ширины.

### 🇬🇧 English

#### 🐛 Fixed

- **Inline button width no longer drifts between screens.** Telegram clients
  size the keyboard to the message bubble: a short title produced a wide menu,
  while multi-line text (stats, client card) squeezed it and truncated labels.
  Every screen with a keyboard now carries an invisible spacer line, so the
  bubble and buttons have the same width everywhere.

## [0.10.0] — 2026-09-03

### 🇷🇺 Русский

#### ✨ Добавлено

- **AllowedIPs при создании и правке клиента**: новый шаг диалога с готовыми
  пресетами — три диапазона RFC 1918 по отдельности или разом, подсеть VPN
  (берётся из `check`), полный туннель `0.0.0.0/0, ::/0` и ручной ввод CIDR.
  Кнопка «⏭ Как на сервере» оставляет глобальный режим маршрутизации
  инсталлера, как было раньше. «Изменить → AllowedIPs» открывает тот же экран
  с тумблерами, предзаполненными текущим значением клиента. При пересоздании
  тумблеры тоже предзаполняются: раньше `remove` + `add` молча сбрасывал
  индивидуальные маршруты к серверным.
- **Маршруты у массовой генерации**: тот же экран после выбора PSK, значение
  применяется ко всей пачке.
- **Одна команда вместо двух, если инсталлер это умеет.** Бот спрашивает у
  скрипта его справку и, увидев `add --allowed-ips`, создаёт клиента сразу с
  нужными маршрутами. Тогда не бывает промежуточного состояния «клиент есть,
  маршруты ещё нет», а `.conf`, QR и ссылка сразу верные. Инсталлер без флага
  обслуживается прежним путём: `add`, затем `modify` до выдачи файлов.
  Развилка идёт по ответу скрипта, а не по номеру версии: неизвестную опцию
  он отвергает, ничего не создавая, поэтому откат безопасен. У массовой
  генерации отката нет — там `modify` пришлось бы звать на каждого клиента,
  поэтому на старом инсталлере шага маршрутов просто нет.
- **Умные бэкапы** (#35, #53): автобэкап по расписанию (ежедневно / еженедельно /
  ежемесячно, время из пресетов), ротация «хранить N» с закреплением важных копий,
  отчёты владельцам об успехе и сбое; при сбое бот повторяет попытки с
  нарастающим интервалом (до суток) и напоминает не чаще раза в 6 часов, пока
  бэкап не пройдёт. Список с датой, размером и комментарием, карточка с
  проверкой целостности по SHA-256, удаление, восстановление из карточки,
  загрузка бэкапа файлом через Telegram.
- **Бандл с БД бота**: бот хранит бэкапы в `backups/awgram/` как
  `awgram_backup_<ts>.tar.gz` — архив инсталлера байт в байт, `meta.json` и, если
  включено в настройках, снимок БД бота (группы, инвайты, статистика). При
  восстановлении можно выбрать «AWG и БД бота» или «только AWG». Чистые архивы
  инсталлера принимаются и оборачиваются в бандл.
- **Комментарии к бэкапам** (#53): опциональный вопрос при создании, правка и
  очистка с карточки, показ в списке.

#### 🔧 Изменено

- **Чат больше не копит сообщения**: ответы на нажатия кнопок редактируют
  сообщение-источник, а не добавляют новое. Это касается подтверждений
  (удаление, перевыпуск, рестарт, восстановление), результатов проверок
  `check`/`diagnose`, операций с группами и бэкапами. Индикаторы «⏳» больше
  не отдельные сообщения: они рисуются на месте нажатой кнопки. Итог операций
  с файлами уходит вниз, под выданные `.conf`/QR, взамен удалённого
  индикатора — клавиатура остаётся под файлами, а число сообщений не растёт.
  Вопросы с текстовым вводом (имя клиента, свой срок, имя/лимит группы, ID
  админа, свой CIDR) тоже занимают место меню и получают кнопку «◀️ Назад»;
  ответ бота перерисовывает сам вопрос.

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.31.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.31.0)
  (сверен `--json`-контракт: v5.27.1 нормализует списки `AllowedIPs`/`DNS`
  в `modify`/`regen` к виду «a, b, c» и чинит `regen`, схлопывавший эти
  списки; v5.28.0–v5.29.0 меняют только установщик, подписи релизов и
  документацию; v5.30.0 ограничил обращения к интерфейсу таймаутом и при
  неудачном чтении оставляет клиентам `no_data` вместо «нет handshake» —
  бот этот статус уже понимает и красит жёлтым, а пустой
  `interface.addresses` в `check --json` просто прячет пресет подсети VPN;
  v5.31.0 определяет полный туннель покрытием маршрутов и предупреждает,
  когда `modify` получает полный туннель без `::/0` — пресет «весь трафик»
  шлёт `0.0.0.0/0, ::/0`, так что предупреждение не срабатывает. Конверты
  `--json` не изменились, новые сообщения уходят в stderr); минимальная —
  по-прежнему v5.21.0.
- **Старые архивы в `backups/`** показываются как «снапшоты инсталлера»:
  восстановить и удалить можно, комментария и пина у них нет.
- **Hardened-режим**: `install.sh` выдаёт пользователю `awgram` права на
  `backups/`; архивы самого инсталлера (`chmod 600`) для него нечитаемы,
  см. README.

### 🇬🇧 English

#### ✨ Added

- **AllowedIPs at client creation and edit**: a new dialog step with ready-made
  presets — the three RFC 1918 ranges separately or all at once, the VPN subnet
  (taken from `check`), the full tunnel `0.0.0.0/0, ::/0`, and manual CIDR
  entry. The "⏭ Server default" button keeps the installer's global routing
  mode, exactly as before. "Modify → AllowedIPs" opens the same screen with the
  toggles prefilled from the client's current value. Recreating a client
  prefills them too: `remove` + `add` used to reset individual routes to the
  server defaults silently.
- **Routes for bulk creation**: the same screen after the PSK step, applied to
  the whole batch.
- **One command instead of two where the installer supports it.** The bot reads
  the script's own help and, seeing `add --allowed-ips`, creates the client
  with the right routes in a single call. There is then no in-between state
  where the client exists but its routes do not, and the `.conf`, QR and link
  are correct from the start. An installer without the flag is served the old
  way: `add`, then `modify` before delivery. The fork follows the script's
  answer rather than a version number: an unknown option is rejected without
  creating anything, which makes the fallback safe. Bulk creation has no
  fallback, because `modify` would have to run once per client, so on an older
  installer the routes step is simply not offered.
- **Smart backups** (#35, #53): scheduled auto-backup (daily / weekly /
  monthly, time from presets), "keep N" rotation with pinning for important
  copies, owner reports on success and failure; on failure the bot retries
  with increasing intervals (up to a day) and reminds at most every 6 hours
  until a backup succeeds. A list with date, size and comment, a card with
  SHA-256 integrity verification, deletion, restore from the card, backup
  download as a file via Telegram.
- **Bundle with the bot's database**: the bot stores backups in
  `backups/awgram/` as `awgram_backup_<ts>.tar.gz` — the installer's archive
  byte for byte, a `meta.json`, and, if enabled in settings, a snapshot of the
  bot's own database (groups, invites, stats). Restore offers a choice of
  "AWG and the bot's DB" or "AWG only". Plain installer archives are accepted
  and wrapped into a bundle.
- **Comments on backups** (#53): an optional prompt at creation time, editing
  and clearing from the card, shown in the list.

#### 🔧 Changed

- **The chat no longer piles up messages**: replies to button presses edit the
  source message instead of adding a new one. This covers confirmations
  (delete, re-issue, restart, restore), `check`/`diagnose` reports, and group
  and backup operations. "⏳" indicators are no longer separate messages: they
  are drawn in place of the pressed button. The result of file-producing
  operations goes below the delivered `.conf`/QR files, replacing the removed
  indicator — the keyboard stays under the files and the message count does not
  grow. Text prompts (client name, custom expiry, group name/quota, admin ID,
  custom CIDR) also take over the menu message and carry a "◀️ Back" button;
  the bot's reply redraws the prompt itself.

- **Installer compatibility**: the supported version is now
  [v5.31.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.31.0)
  (`--json` contract verified: v5.27.1 normalizes the `AllowedIPs`/`DNS`
  lists in `modify`/`regen` to the canonical "a, b, c" form and fixes
  `regen` collapsing those lists; v5.28.0–v5.29.0 only touch the installer,
  release signing and docs; v5.30.0 bounds interface calls by a timeout and
  on a failed read leaves clients at `no_data` instead of "no handshake" —
  the bot already understands that status and marks it yellow, and an empty
  `interface.addresses` in `check --json` simply hides the VPN subnet
  preset; v5.31.0 decides a full tunnel by route coverage and warns when
  `modify` is handed a full tunnel without `::/0` — the "all traffic" preset
  sends `0.0.0.0/0, ::/0`, so that warning never fires. The `--json`
  envelopes are unchanged and new messages go to stderr); the minimum is
  still v5.21.0.
- **Old archives in `backups/`** are shown as "installer snapshots": they can
  be restored and deleted, but have no comment or pin.
- **Hardened mode**: `install.sh` grants the `awgram` user access to
  `backups/`; the installer's own archives (`chmod 600`) remain unreadable to
  it, see the README.

## [0.9.0] — 2026-08-21

### 🇷🇺 Русский

#### ✨ Добавлено

- **Прокси до Telegram Bot API**: приоритетный список `telegram_proxies`
  в конфиге (`socks5`/`socks5h`/`http`/`https`, авторизация в URL).
  При старте бот выбирает первый живой прокси probe-запросом `getMe`;
  умерший в рантайме прокси лечится автоперезапуском через systemd с
  повторным выбором. Креды прокси не попадают в логи. Настройка и
  альтернатива через маршрутизацию — в [docs/proxy.md](docs/proxy.md)
  ([#48](https://github.com/ekuraev/awgram/issues/48)).

#### 🔧 Изменено

- **rusqlite 0.32 → 0.40** (bundled SQLite 3.53); для сборки из исходников
  теперь нужен Rust не ниже 1.95 — MSRV зафиксирован в `Cargo.toml`
  ([#44](https://github.com/ekuraev/awgram/pull/44)).
- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.27.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.27.0)
  (сверен `--json`-контракт: `manage_amneziawg.sh` в v5.26.0/v5.27.0 не
  менялся — v5.26.0 трогает только каскадный скрипт маршрутизации и
  диагностический отчёт, v5.27.0 — только установщик); минимальная —
  по-прежнему v5.21.0.

### 🇬🇧 English

#### ✨ Added

- **Proxy to the Telegram Bot API**: a `telegram_proxies` priority list in
  the config (`socks5`/`socks5h`/`http`/`https`, credentials in the URL).
  At startup the bot picks the first live proxy via a `getMe` probe; a
  proxy dying at runtime is handled by an automatic systemd restart with
  re-selection. Proxy credentials never reach the logs. Setup and the
  routing-based alternative are covered in
  [docs/proxy.en.md](docs/proxy.en.md)
  ([#48](https://github.com/ekuraev/awgram/issues/48)).

#### 🔧 Changed

- **rusqlite 0.32 → 0.40** (bundled SQLite 3.53); building from source now
  requires Rust 1.95 or newer — the MSRV is pinned in `Cargo.toml`
  ([#44](https://github.com/ekuraev/awgram/pull/44)).
- **Installer compatibility**: the supported version is now
  [v5.27.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.27.0)
  (`--json` contract verified: `manage_amneziawg.sh` is unchanged in
  v5.26.0/v5.27.0 — v5.26.0 only touches the cascade routing script and
  the diagnostic report, v5.27.0 only the installer); the minimum is
  still v5.21.0.

## [0.8.2] — 2026-08-03

### 🇷🇺 Русский

#### ✨ Добавлено

- **Кнопка «Клиенты группы»** в карточке группы: открывает список клиентов
  с фильтром по этой группе
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### 🐛 Исправлено

- **Тупик фильтра «Без группы»**: когда все клиенты распределены по группам
  (или под липкий статус-фильтр никто не попал), раздел «Клиенты» больше не
  запирается на «клиентов нет» — экран пустой выборки сохраняет кнопки смены
  статус-фильтра и группового фильтра, а текст различает «клиентов нет
  вообще» и «под фильтр никто не попал»
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### ♻️ Изменено

- **Совместимость с инсталлером**: поддерживаемая версия —
  [v5.23.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.23.0)
  (сверен `--json`-контракт: v5.22.0 добавил предупреждение о рассинхроне
  `awgsetup_cfg.init` только в stderr, v5.23.0 меняет только установщики);
  минимальная — по-прежнему v5.21.0.

### 🇬🇧 English

#### ✨ Added

- **"Group clients" button** on the group card: opens the client list
  filtered to that group
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### 🐛 Fixed

- **"No group" filter dead end**: when every client is assigned to a group
  (or the sticky status filter matches nobody), the "Clients" section no
  longer locks up on "no clients" — the empty-selection screen keeps the
  status-filter and group-filter buttons, and the text distinguishes
  "no clients at all" from "nothing matches the filter"
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### ♻️ Changed

- **Installer compatibility**: the supported version is now
  [v5.23.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.23.0)
  (`--json` contract verified: v5.22.0 adds an `awgsetup_cfg.init` drift
  warning to stderr only, v5.23.0 only changes the installers); the minimum
  stays v5.21.0.

## [0.8.1] — 2026-07-31

### 🇷🇺 Русский

#### 🐛 Исправлено

- **Гонка квоты группы**: при двух одновременных созданиях/переносах
  клиентов в одну группу квота могла быть превышена — проверка и привязка
  теперь атомарны; создание, проигравшее гонку, откатывается с сообщением
  «квота исчерпана» ([#20](https://github.com/ekuraev/awgram/issues/20)).
- **«Готово» после ошибки создания**: провал добавления клиента больше не
  завершается сообщением «Готово» — после ошибки бот возвращает главное
  меню ([#40](https://github.com/ekuraev/awgram/issues/40)).
- **Устойчивость к «Text file busy»**: запуск manage-скрипта теперь
  переживает короткое окно, когда файл открыт на запись (например,
  `awgram-setup update` переписывает скрипт под работающим ботом) —
  spawn ретраится до 200 мс вместо немедленной ошибки.

#### ♻️ Изменено

- **Централизованная авторизация кнопок**: все callback-действия проходят
  через единую таблицу доступа (владелец / групповой админ) — забытая
  проверка в новом действии теперь невозможна by construction.

### 🇬🇧 English

#### 🐛 Fixed

- **Group quota race**: two concurrent client creations/moves into the
  same group could exceed the quota — the check and the binding are now
  atomic; a creation that loses the race is rolled back with a
  "quota reached" message ([#20](https://github.com/ekuraev/awgram/issues/20)).
- **"Done" after a failed add**: a failed client creation no longer ends
  with a "Done" message — on error the bot now returns the main menu
  ([#40](https://github.com/ekuraev/awgram/issues/40)).
- **Resilience to "Text file busy"**: launching the manage script now
  survives a brief window when the file is open for writing (e.g.
  `awgram-setup update` rewriting the script under a running bot) — the
  spawn retries for up to 200 ms instead of failing immediately.

#### ♻️ Changed

- **Centralized button authorization**: every callback action now passes
  through a single access table (owner / group admin) — a forgotten check
  in a new action is impossible by construction.

## [0.8.0] — 2026-07-31

### 🇷🇺 Русский

#### ✨ Добавлено

- **Собственное SQLite-хранилище** (`rusqlite`, bundled): настройки,
  статистика трафика, история подключений и операций — вместо/поверх
  `state.json`, путь настраивается через `db_path` в конфиге.
- **Фоновый сборщик статистики**: тик раз в 60 с опрашивает `stats --json`,
  сохраняет сэмплы трафика и события online/offline, каждые 5 мин сворачивает
  сэмплы в часовые/дневные агрегаты с ретенцией.
- **Экран «Статистика»**: трафик за сегодня/7д/30д, тренд, среднее, топ
  клиентов по трафику — данные переживают ребут сервера.
- **Экран «История»** по каждому клиенту: подключения/отключения и операции
  (добавление, изменение, перевыпуск, удаление) с таймстампами.
- **Группы клиентов и делегирование**: групповые админы с доступом только к
  своей группе, одноразовые инвайт-ссылки (TTL 24 ч), квоты на группу,
  перенос клиентов между группами, массовый перевыпуск группы
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### 🐛 Исправлено

- **Честный онлайн-статус**: клиент с хэндшейком старше 5 минут больше не
  показывается онлайн (ранее порог ошибочно достигал суток).
- **Цвет статуса клиентов в списке**: клиенты, никогда не подключавшиеся или
  давно отключившиеся, снова корректно показываются как 🟡, а не 🔴. Экран
  списка (#27) был переключён на `stats --json`, который не различает «никогда
  не подключался» и «был, но давно» — обоим он ставит `inactive` (🔴). Теперь
  `status_code` берётся из `list --json` (детальная классификация), а
  `last_handshake`/трафик — из `stats --json`.

#### ♻️ Изменено

- **Миграция `state.json` → SQLite** выполняется автоматически и один раз при
  первом запуске новой версии; старый файл не удаляется.
- **Каналы обновлений сокращены до `stable|rc`** — beta/alpha упразднены,
  не успев использоваться: `--channel beta|alpha` теперь отклоняется с
  ошибкой, а старое значение `CHANNEL=beta|alpha` в `setup.conf` молча
  трактуется как `stable`. В README и `awgram-setup help` зафиксировано,
  что каналы доступны начиная с v0.7.0, и добавлена инструкция обновления
  для серверов со скриптом старше v0.7.0.

### 🇬🇧 English

#### ✨ Added

- **Dedicated SQLite store** (`rusqlite`, bundled): settings, traffic
  statistics, connection and operation history — replacing/augmenting
  `state.json`; the path is configurable via `db_path` in the config.
- **Background stats collector**: a 60s tick polls `stats --json`, saves
  traffic samples and online/offline events, and every 5 min rolls samples
  up into hourly/daily aggregates with retention.
- **"Stats" screen**: traffic for today/7d/30d, trend, average, top clients
  by traffic — data survives server reboots.
- **Per-client "History" screen**: connections/disconnections and operations
  (add, modify, re-issue, delete) with timestamps.
- **Groups & delegation**: per-group admins scoped to their own group,
  one-time invite links (24 h TTL), per-group client quotas, moving clients
  between groups, group-wide regen
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### 🐛 Fixed

- **Honest online status**: a client with a handshake older than 5 minutes
  is no longer shown as online (the threshold used to erroneously reach
  a full day).
- **Client status color in the list**: clients that never connected or
  disconnected long ago are correctly shown as 🟡 again, not 🔴. The list
  screen (#27) was switched to `stats --json`, which does not distinguish
  "never connected" from "was connected long ago" — both get `inactive` (🔴).
  Now `status_code` is taken from `list --json` (detailed classification),
  while `last_handshake`/traffic come from `stats --json`.

#### ♻️ Changed

- **`state.json` → SQLite migration** runs automatically, once, on first
  startup of the new version; the old file is not deleted.
- **Update channels narrowed to `stable|rc`** — beta/alpha removed before
  ever being used: `--channel beta|alpha` is now rejected with an error,
  and a legacy `CHANNEL=beta|alpha` value in `setup.conf` is silently
  treated as `stable`. README and `awgram-setup help` now state that
  channels are available since v0.7.0 and include upgrade instructions
  for servers running a pre-v0.7.0 script.

## [0.7.0] — 2026-07-29

### 🇷🇺 Русский

#### ✨ Добавлено

- **Каналы обновлений**: `awgram-setup update --channel stable|rc|beta|alpha` —
  установка предрелизных сборок на своём сервере. Канал запоминается;
  prerelease-каналы видят и стабильные релизы. Теги с суффиксом
  (например `v0.7.0-rc.1`) публикуются как GitHub prerelease и невидимы
  для обычного `update` на существующих установках.

### 🇬🇧 English

#### ✨ Added

- **Update channels**: `awgram-setup update --channel stable|rc|beta|alpha` —
  install pre-release builds on your own server. The channel is sticky;
  pre-release channels also see stable releases. Suffixed tags
  (e.g. `v0.7.0-rc.1`) are published as GitHub prereleases and stay
  invisible to plain `update` on existing installs.

## [0.6.0] — 2026-07-29

### 🇷🇺 Русский

#### ✨ Добавлено

- **Массовая генерация клиентов**: префикс + количество (1/3/5/10, cap 10 —
  лимит альбома Telegram). Один вызов инсталлера, выдача альбомом `.conf`.
  Превентивная проверка свободных адресов подсети и коллизий имён
  ([#22](https://github.com/ekuraev/awgram/issues/22)).
- **Фильтр выдачи после создания**: тумблеры `.conf` / QR / ссылка в
  настройках. Действует на одиночное и массовое добавление.
- **Карточка клиента**: отдельные кнопки для конфига, QR, ссылки и «всё»
  (раньше — одна кнопка «всё»).
- **Трёхцветная индикация статуса**: 🟢 активен/недавно, 🟡 нет handshake
  (никогда не подключался), 🔴 оффлайн/ошибка ключа — вместо прежнего
  бинарного «зелёный/красный». Время последнего handshake теперь прямо в
  кнопке списка клиентов; карточка перерисована в иконочном формате
  ([#21](https://github.com/ekuraev/awgram/issues/21)).
- **Фильтр и сортировка списка клиентов**: кнопки фильтра по статусу
  (Все / 🟢 Онлайн / 🔴 Оффлайн / 🟡 Никогда) и сортировка «онлайн вперёд»
  (🟢 → 🔴 → 🟡, внутри группы — по имени). Выбранный фильтр сохраняется
  между сессиями и отображается в заголовке списка
  ([#28](https://github.com/ekuraev/awgram/issues/28)).

### 🇬🇧 English

#### ✨ Added

- **Bulk client generation**: prefix + count (1/3/5/10, cap 10 — Telegram
  album limit). A single installer call, with configs delivered as an album
  of `.conf` files. Pre-emptive check of free subnet addresses and name
  collisions ([#22](https://github.com/ekuraev/awgram/issues/22)).
- **Post-creation delivery filter**: `.conf` / QR / link toggles in settings.
  Applies to both single and bulk addition.
- **Client card**: separate buttons for config, QR, link and "all"
  (previously a single "all" button).
- **Three-color status indicators**: 🟢 active/recent, 🟡 no handshake
  (never connected), 🔴 offline/key error — replacing the former binary
  "green/red". Last handshake time now shown directly in the client list
  button; the card was restyled to an icon-based layout
  ([#21](https://github.com/ekuraev/awgram/issues/21)).
- **Client list filter and sort**: status filter buttons
  (All / 🟢 Online / 🔴 Offline / 🟡 Never) and "online-first" sorting
  (🟢 → 🔴 → 🟡, by name within a group). The selected filter persists
  across sessions and is shown in the list title
  ([#28](https://github.com/ekuraev/awgram/issues/28)).

## [0.5.0] — 2026-07-28

### 🇷🇺 Русский

#### ✨ Добавлено

- Механика in-place-навигации (`editMessageText`) расширена на **все**
  экраны-меню: настройки и тумблеры, карточка клиента, статистика,
  бэкапы (меню/список/карточка), подтверждения (удаление/рестарт/рестор/
  перевыпуск) и выбор языка. Чат больше не плодит дубли ни при каком
  переходе по кнопкам — каждое меню живёт в одном сообщении
  (продолжение [#16](https://github.com/ekuraev/awgram/issues/16)).

### 🇬🇧 English

#### ✨ Added

- The in-place navigation (`editMessageText`) now covers **all** menu
  screens: settings and toggles, client card, stats, backups
  (menu/list/card), confirmations (delete/restart/restore/regen) and
  language selection. No transition through a button clutters the chat
  with duplicates anymore — every menu lives in a single message
  (follow-up to [#16](https://github.com/ekuraev/awgram/issues/16)).

## [0.4.0] — 2026-07-28

### 🇷🇺 Русский

#### ✨ Добавлено

- Навигация по меню/списку клиентов (меню ↔ список ↔ страницы) теперь
  обновляет сообщение на месте через `editMessageText`, а не отправляет
  новое — чат больше не захламляется копиями
  ([#16](https://github.com/ekuraev/awgram/issues/16)). Если исходное
  сообщение нельзя отредактировать (удалено и т.п.) — бот отправляет новое
  и снимает клавиатуру со старого, чтобы не висели две активные.
- Кнопка 🔄 «Обновить» в списке клиентов: перерисовывает актуальные статусы
  и метки срока действия в том же сообщении, сохраняя текущую страницу
  (актуально для списков длиннее одной страницы).

#### ♻️ Изменено

- Поддержка инсталлера расширена до
  [v5.21.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.2)
  (минимум остался [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0)).
  JSON-контракт не изменился — v5.21.1/v5.21.2 это багфиксы валидации
  (нормализация порта в `check`, числовые счётчики в `stats --json`),
  которые бот переваривает как есть.
- Обновление зависимостей: `rand` 0.9 → 0.10 (переход на свободную функцию
  `rand::random_range`), а также минорные бампы `regex`, `thiserror`,
  `tokio`, `serde`.

### 🇬🇧 English

#### ✨ Added

- Menu/clients navigation (menu ↔ list ↔ pages) now updates the message
  in place via `editMessageText` instead of sending a new one — the chat
  no longer gets cluttered with duplicate copies
  ([#16](https://github.com/ekuraev/awgram/issues/16)). If the source
  message can't be edited (deleted, etc.), the bot sends a new one and
  clears the old keyboard so two active ones never sit side by side.
- 🔄 "Refresh" button in the clients list: redraws current statuses and
  expiry badges in the same message, keeping the current page (relevant
  for lists longer than a single page).

#### ♻️ Changed

- Installer support extended to
  [v5.21.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.2)
  (minimum remains [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0)).
  The JSON contract is unchanged — v5.21.1/v5.21.2 are validation bugfixes
  (port normalisation in `check`, numeric counters in `stats --json`) that
  the bot handles as-is.
- Dependency updates: `rand` 0.9 → 0.10 (moved to the `rand::random_range`
  free function), plus minor bumps of `regex`, `thiserror`, `tokio`, `serde`.

## [0.3.0] — 2026-07-20

### 🇷🇺 Русский

#### ⚠️ Breaking

- Минимальная версия инсталлера поднята до
  [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0).
  Бот переведён на расширенный `--json`-интерфейс команд управления
  (`add`/`remove`/`regen`/`modify`/`backup`/`restore`/`check`/`restart`/
  `repair-module`), которого нет в v5.20.x. На действующем VPS обновите
  инсталлер: `awgram-setup update` (или `bash install_amneziawg.sh --force`).

#### Добавлено

- 🛠 **Изменение параметров клиента** (`modify`): Keepalive, DNS, AllowedIPs,
  Endpoint — кнопка «⚙️ Изменить» в карточке клиента.
- 🔁 **Перезапуск сервиса** (`restart`) и 🛠 **починка модуля** (`repair-module`)
  — новый ряд обслуживания в главном меню.
- 🩺 **Структурированная карточка проверки**: статус сервиса, интерфейса,
  порта, модуля, клиентов и фаервола — вместо сырого `<pre>` с текстом.
- Точные сообщения об ошибках: «клиент не найден», «восстановление откачено».

#### Изменено

- Убраны хрупкие эвристики: fingerprint `.conf` для обнаружения «тихого
  пропуска» при `add`, поиск новейшего бэкапа по mtime, угадывание путей
  `.conf`/`.png`/`.vpnuri` по имени — теперь всё из JSON-ответа скрипта.
- Деструктивные команды (`remove`/`restore`/`restart`) запускаются с
  `AWG_STRICT_CONFIRM=1` + `--yes` (рекомендация маинтейнера инсталлера).

#### Исправлено (багфиксы code review)

- **P1.1**: `run()` отбрасывал stdout при ненулевом exit code, но инсталлер
  v5.21.0 печатает JSON и ЗАТЕМ выходит с кодом 1 для `exists`/`not_found`/
  `partial`/`rolled_back`/`repair rc=1/2`. Все status-ветки были недостижимы
  в проде (стабы `exit 0` маскировали баг). `run()` теперь всегда возвращает
  `(stdout, exit_code)`, методы парсят JSON независимо от кода выхода.
- **P1.2**: `restored.keys` десериализовался как `u32`, но инсталлер
  возвращает `"keys": true|false` (наличие `*.private`). Успешный restore
  падал на парсинге → бот сообщал о провале.
- **P2.1**: `vpnuri` в JSON-конверте — ПУТЬ к файлу, а не ссылка `vpn://`.
  `add`/`regen_client` теперь читают содержимое файла, иначе пользователь
  получал серверный путь вместо импорт-ссылки.
- **P2.2**: аварийный конверт `{"ok":false,"error":...}` при фатальной ошибке
  `check` десериализовался в фиктивный отчёт (все defaults). Теперь
  `try_error_envelope` ловит его → `ScriptFailed`.
- **P2.3**: `repair-module` использует отдельный timeout 300с (общий 60с
  обрывал DKMS rebuild + apt-установку kernel headers — заявлено до 5 минут).
- **P2.4**: endpoint-валидатор принимает порт 1..=65535 и требует парные
  скобки `[IPv6]:port` (ранее пропускал `host:0`, `host:99999`, `[host:port`).

### 🇬🇧 English

#### ⚠️ Breaking

- Minimum installer version bumped to
  [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0).
  The bot now uses the extended `--json` interface for management commands
  (`add`/`remove`/`regen`/`modify`/`backup`/`restore`/`check`/`restart`/
  `repair-module`), unavailable in v5.20.x. On a running VPS, update the
  installer: `awgram-setup update` (or `bash install_amneziawg.sh --force`).

#### Added

- 🛠 **Modify client parameters** (`modify`): Keepalive, DNS, AllowedIPs,
  Endpoint — "⚙️ Modify" button in the client card.
- 🔁 **Restart service** (`restart`) and 🛠 **repair module** (`repair-module`)
  — new maintenance row in the main menu.
- 🩺 **Structured check card**: service, interface, port, module, clients and
  firewall status — instead of raw `<pre>` text.
- Precise error messages: "client not found", "restore rolled back".

#### Changed

- Removed fragile heuristics: `.conf` fingerprinting for silent-skip detection
  on `add`, newest-backup-by-mtime lookup, path guessing for
  `.conf`/`.png`/`.vpnuri` — now all from JSON response.
- Destructive commands (`remove`/`restore`/`restart`) run with
  `AWG_STRICT_CONFIRM=1` + `--yes` (recommended by the installer maintainer).

#### Fixed (code review bugfixes)

- **P1.1**: `run()` discarded stdout on non-zero exit code, but installer
  v5.21.0 prints JSON THEN exits with code 1 for `exists`/`not_found`/
  `partial`/`rolled_back`/`repair rc=1/2`. All status branches were
  unreachable in production (stubs `exit 0` masked the bug). `run()` now
  always returns `(stdout, exit_code)`; methods parse JSON regardless of
  exit code.
- **P1.2**: `restored.keys` deserialized as `u32`, but the installer returns
  `"keys": true|false` (presence of `*.private`). A successful restore failed
  to parse → bot reported failure.
- **P2.1**: `vpnuri` in the JSON envelope is a file PATH, not a `vpn://`
  link. `add`/`regen_client` now read the file contents — otherwise the user
  got a server path instead of an import link.
- **P2.2**: an error envelope `{"ok":false,"error":...}` on a fatal `check`
  failure deserialized into a fake report (all defaults). Now
  `try_error_envelope` catches it → `ScriptFailed`.
- **P2.3**: `repair-module` uses a dedicated 300s timeout (the common 60s
  cut off DKMS rebuild + apt kernel headers install — up to 5 minutes).
- **P2.4**: endpoint validator accepts port 1..=65535 and requires paired
  `[IPv6]:port` brackets (previously allowed `host:0`, `host:99999`,
  `[host:port`).
- **P2.5**: keepalive range widened from 0..=600 to 0..=65535 to match the
  installer (`manage.sh:1024`).

## [0.2.0] — 2026-07-15

### 🇷🇺 Русский

#### Добавлено

- Автозамена пробелов на «-» в имени клиента при добавлении; промпт явно
  предупреждает об этом.
- Опциональный уникальный ID-префикс имён (5 символов a-z0-9, например
  `k3x9f-alice`): глобальный тумблер «ID-префикс» в настройках бота,
  по умолчанию выключен.

### 🇬🇧 English

#### Added

- Spaces in a new client name are automatically replaced with "-";
  the name prompt says so explicitly.
- Optional unique name ID prefix (5 chars a-z0-9, e.g. `k3x9f-alice`):
  global "ID prefix" toggle in bot settings, off by default.

## [0.1.0] — 2026-07-15

### 🇷🇺 Русский

#### ⚠️ Переименование awg-bot → awgram (миграция действующего деплоя)

Проект переименован; бинарник, юнит, env-переменные и пути конфига изменились.
На работающем VPS выполните разово:

1. `systemctl disable --now awg-bot` — остановить старый юнит.
2. `mv /etc/awg-bot /etc/awgram` — каталог конфига (config.toml, env, state.json).
3. В `/etc/awgram/env` переименуйте переменную `AWG_BOT_TOKEN` → `AWGRAM_TOKEN`;
   если в `config.toml` задан `state_file` — поправьте путь на `/etc/awgram/state.json`.
4. Установите новый бинарник `/usr/local/bin/awgram` и юнит `deploy/awgram.service`,
   затем `systemctl daemon-reload && systemctl enable --now awgram`.
5. Удалите старые `/usr/local/bin/awg-bot` и `/etc/systemd/system/awg-bot.service`;
   в hardened-режиме также обновите `/etc/sudoers.d/awg-bot` (пользователь теперь `awgram`).

#### Добавлено

- Telegram-бот для управления клиентами AmneziaWG через `manage_amneziawg.sh`
  (`--json`): добавление/удаление/список/трафик, QR и `.conf` клиентов.
- Установщик `install.sh` / `awgram-setup`: установка одной командой
  (интерактивно или флагами `--yes`), режимы root/hardened, RU/EN,
  команды update/config/status/uninstall, sha256-проверка релиза.
- Релизные статические бинарники **amd64 + arm64** (`awgram-linux-{amd64,arm64}`):
  сборка через [cross](https://github.com/cross-rs/cross) по тегу `v*`;
  `scripts/build-musl.sh` принимает `amd64|arm64|all`.
- Перевыпуск конфигов: одного клиента и массовый (`--reset-routes`).
- Диагностика окружения (кнопка 🔬), метка ⏳ срока действия клиентов.
- Локализация RU/EN, PSK-дефолт, backup/restore, персистентное состояние.

### 🇬🇧 English

#### ⚠️ Rename awg-bot → awgram (migrating an existing deployment)

The project has been renamed; the binary, unit, environment variables and
config paths have changed. On a running VPS, perform once:

1. `systemctl disable --now awg-bot` — stop the old unit.
2. `mv /etc/awg-bot /etc/awgram` — the config directory (config.toml, env, state.json).
3. In `/etc/awgram/env` rename the variable `AWG_BOT_TOKEN` → `AWGRAM_TOKEN`;
   if `state_file` is set in `config.toml`, update the path to `/etc/awgram/state.json`.
4. Install the new binary `/usr/local/bin/awgram` and the `deploy/awgram.service` unit,
   then `systemctl daemon-reload && systemctl enable --now awgram`.
5. Remove the old `/usr/local/bin/awg-bot` and `/etc/systemd/system/awg-bot.service`;
   in hardened mode also update `/etc/sudoers.d/awg-bot` (the user is now `awgram`).

#### Added

- Telegram bot for managing AmneziaWG clients via `manage_amneziawg.sh`
  (`--json`): add/remove/list/traffic, client QR codes and `.conf` files.
- Installer `install.sh` / `awgram-setup`: one-command install
  (interactive or via `--yes` flags), root/hardened modes, RU/EN,
  update/config/status/uninstall commands, sha256 release verification.
- Release static binaries **amd64 + arm64** (`awgram-linux-{amd64,arm64}`):
  built via [cross](https://github.com/cross-rs/cross) on `v*` tags;
  `scripts/build-musl.sh` accepts `amd64|arm64|all`.
- Config regeneration: single client and bulk (`--reset-routes`).
- Environment diagnostics (🔬 button), ⏳ client expiry badges.
- RU/EN localization, PSK default, backup/restore, persistent state.

[0.16.0]: https://github.com/ekuraev/awgram/compare/v0.14.0...v0.16.0
[0.15.0]: https://github.com/ekuraev/awgram/compare/v0.14.0...15527ae
[0.14.0]: https://github.com/ekuraev/awgram/compare/v0.13.7...v0.14.0
[0.13.7]: https://github.com/ekuraev/awgram/compare/v0.13.6...v0.13.7
[0.13.6]: https://github.com/ekuraev/awgram/compare/v0.13.5...v0.13.6
[0.13.5]: https://github.com/ekuraev/awgram/compare/v0.13.4...v0.13.5
[0.13.4]: https://github.com/ekuraev/awgram/compare/v0.13.3...v0.13.4
[0.13.3]: https://github.com/ekuraev/awgram/compare/v0.13.2...v0.13.3
[0.13.2]: https://github.com/ekuraev/awgram/compare/v0.13.1...v0.13.2
[0.13.1]: https://github.com/ekuraev/awgram/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/ekuraev/awgram/compare/v0.12.3...v0.13.0
[0.12.3]: https://github.com/ekuraev/awgram/compare/v0.12.2...v0.12.3
[0.12.2]: https://github.com/ekuraev/awgram/compare/v0.12.1...v0.12.2
[0.12.1]: https://github.com/ekuraev/awgram/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/ekuraev/awgram/compare/v0.11.1...v0.12.0
[0.11.1]: https://github.com/ekuraev/awgram/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/ekuraev/awgram/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/ekuraev/awgram/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/ekuraev/awgram/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/ekuraev/awgram/compare/v0.8.2...v0.9.0
[0.8.2]: https://github.com/ekuraev/awgram/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/ekuraev/awgram/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/ekuraev/awgram/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ekuraev/awgram/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ekuraev/awgram/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ekuraev/awgram/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ekuraev/awgram/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ekuraev/awgram/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ekuraev/awgram/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ekuraev/awgram/releases/tag/v0.1.0
