# Changelog

Формат: [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/), версии по [SemVer](https://semver.org/lang/ru/).
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/).

## [0.16.0] - 2026-12-19

### Русский

> При обновлении с 0.14.0 или старше вы получите и всё из
> [0.15.0](https://github.com/ekuraev/awgram/releases/tag/v0.15.0). Схема
> БД бота обновится сама (v3 → v4).

#### Добавлено

- Свои тексты в «Настройки → Тексты» у владельца: восемь слотов на двух
  языках с оформлением Telegram, подстановками (`{service}`, `{support}`,
  `{name}`, `{limit}`, `{date}`) и предпросмотром перед сохранением.
- Объявление с аудиторией, сроком показа (`3d`, `12h`, `2w`) и рассылкой
  «Разослать сейчас» пользователям и групповым админам.
- Режим языков на экране «Настройки»: оба, только ru или только en.
- Выгрузка и загрузка текстов файлом `awgram-texts.toml`.

#### Изменено

- Текст «Ответ посторонним» заменяет ответ на любое сообщение человека без
  доступа, включая `/start`.
- Тексты, параметры объявления и режим языков хранятся в БД бота и входят в
  её бэкап. Миграции БД нет, `config.toml` и `install.sh` не менялись.
- Новое руководство [docs/texts.md](docs/texts.md).

#### Исправлено

- Пользователь, добавленный без сохранённого языка, получает приветствие
  сразу после выбора языка. Раньше оно не приходило.

### English

> If you update from 0.14.0 or older, you also get everything from
> [0.15.0](https://github.com/ekuraev/awgram/releases/tag/v0.15.0). The bot
> DB schema upgrades itself (v3 → v4).

#### Added

- Custom texts under "Settings → Texts" for the owner: eight slots in two
  languages with Telegram formatting, placeholders (`{service}`,
  `{support}`, `{name}`, `{limit}`, `{date}`) and a preview before saving.
- An announcement with an audience, a display period (`3d`, `12h`, `2w`)
  and a "Send to everyone now" broadcast to users and group admins.
- A language mode on the Settings screen: both, ru only or en only.
- Export and import of texts as an `awgram-texts.toml` file.

#### Changed

- The "Reply to strangers" text replaces the reply to any message from a
  person without access, including `/start`.
- Texts, announcement settings and the language mode are stored in the bot
  DB and included in its backup. There is no DB migration, and `config.toml`
  and `install.sh` are unchanged.
- A new guide, [docs/texts.en.md](docs/texts.en.md).

#### Fixed

- A user added with no saved language gets the welcome right after choosing
  a language. Before, it never arrived.

## [0.15.0] - 2026-12-19

### Русский

#### Добавлено

- Пользователи с самообслуживанием: третья роль, которая сама выпускает,
  перевыпускает и удаляет свои конфиги в «Мои конфиги». Чужих конфигов
  пользователь не видит и с группами не связан.
- Раздел «Пользователи» у владельца. Людей добавляют выбором из Telegram (до
  10 за раз) или одноразовой ссылкой-приглашением на 24 часа.
- Лимит конфигов от 0 до 50 на пользователя, по умолчанию 2.
- Срок доступа: бот предупреждает за 3 дня и за 1 день, по истечении удаляет
  конфиги пользователя.
- После восстановления БД бота сроки ставятся на паузу, пока владелец не
  нажмёт «Возобновить сроки».
- Передача существующего конфига пользователю и обратно из карточки клиента.

#### Изменено

- «Перевыпустить всех» меняет ключи и у конфигов пользователей, они
  перевыпускают их сами.
- БД бота сама мигрирует с v3 на v4 при первом запуске. `config.toml` и
  `install.sh` не менялись.

### English

#### Added

- Self-service users: a third role that issues, reissues and deletes its own
  configs in "My configs". A user does not see other people's configs and is
  not tied to groups.
- A "Users" section for the owner. People are added by picking them from
  Telegram (up to 10 at a time) or with a one-time invite link valid for 24
  hours.
- A config limit from 0 to 50 per user, 2 by default.
- An access deadline: the bot warns 3 days and 1 day ahead, and at expiry it
  deletes the user's configs.
- After a bot DB restore, deadlines stay paused until the owner presses
  "Resume deadlines".
- Handing an existing config over to a user and back, from the client card.

#### Changed

- "Regenerate all" changes the keys of users' configs too, and users reissue
  them themselves.
- The bot DB migrates itself from v3 to v4 on first start. `config.toml` and
  `install.sh` are unchanged.

## [0.14.0] - 2026-12-18

### Русский

#### Добавлено

- Переименование клиента кнопкой «Переименовать» (инсталлер v6.5.0+).
  Трафик, группа и история сохраняются.
- Правка срока клиента кнопкой «Срок» без смены ключей (инсталлер v6.4.0+).
- Раздел «Сеть» у владельца: запрет российских адресов (`block-ru`,
  v6.3.10+), смена порта и адрес выхода. Смена порта перевыпускает всех
  клиентов, новый порт нужно открыть в файрволе провайдера.
- Проверка сервера показывает адреса входа и выхода (v6.5.0+) и состояние
  запрета РФ (v6.7.0+).
- Диагностика с профилем оператора (`diagnose --carrier`).
- Бот предупреждает, что клиента с именем длиннее 15 символов приложение
  AmneziaWG на Android не импортирует.

#### Изменено

- Новые кнопки видны, только если команду знает установленный
  `manage_amneziawg.sh`. После обновления инсталлера перезапустите бота:
  `systemctl restart awgram`. Минимальная версия инсталлера остаётся
  v5.21.0.
- Отказы скрипта показываются отдельными сообщениями вместо общей «Операция
  не удалась».

### English

#### Added

- Client rename with the "Rename" button (installer v6.5.0+). Traffic, group
  and history are kept.
- Editing a client's expiry with the "Expiry" button, without changing the
  keys (installer v6.4.0+).
- A "Network" section for the owner: blocking Russian addresses (`block-ru`,
  v6.3.10+), port change and exit address. A port change regenerates every
  client, and the new port has to be opened in the provider's firewall.
- The server check shows the entry and exit addresses (v6.5.0+) and the
  state of the Russia block (v6.7.0+).
- Diagnostics with an operator profile (`diagnose --carrier`).
- The bot warns that the AmneziaWG app on Android will not import a client
  whose name is longer than 15 characters.

#### Changed

- New buttons are shown only when the installed `manage_amneziawg.sh` knows
  the command. After upgrading the installer, restart the bot:
  `systemctl restart awgram`. The minimum installer version is still
  v5.21.0.
- Script refusals are shown as separate messages in place of the generic
  "Operation failed".

## [0.13.7] - 2026-12-18

### Русский

#### Добавлено

- Карточка проверки называет клиентов, чьи файлы лежат в двух папках
  (инсталлер v6.6.0).
- В hardened-режиме `awgram-setup` предупреждает об инсталлере старше
  v6.4.1, на котором бот не читает файлы новых клиентов
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### Изменено

- Поддерживаемая версия инсталлера
  [v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0),
  минимальная v5.21.0.
- С инсталлера v6.4.1 бот в hardened-режиме читает файлы новых клиентов без
  ручного `setfacl`. Когда права нужно выставить заново, описано в
  [docs/operations.md](docs/operations.md).

#### Исправлено

- Бот находит файлы клиентов на сервере с `--clients-subdir` (инсталлер
  v6.6.0).
- `awgram-setup` находит manage-скрипт на сервере с `--conf-dir` (инсталлер
  v6.8.0,
  [bivlked/amneziawg-installer#268](https://github.com/bivlked/amneziawg-installer/issues/268)).
- serde_json 1.0.157 закрывает RUSTSEC-2026-0649, RUSTSEC-2026-0650 и
  RUSTSEC-2026-0659.

### English

#### Added

- The check card names the clients whose files are in two folders (installer
  v6.6.0).
- In hardened mode `awgram-setup` warns about an installer older than
  v6.4.1, on which the bot cannot read the files of new clients
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### Changed

- The supported installer version is
  [v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0),
  the minimum is v5.21.0.
- Since installer v6.4.1 the bot in hardened mode reads the files of new
  clients without a manual `setfacl`. When the permissions have to be set
  again is described in [docs/operations.en.md](docs/operations.en.md).

#### Fixed

- The bot finds client files on a server with `--clients-subdir` (installer
  v6.6.0).
- `awgram-setup` finds the manage script on a server with `--conf-dir`
  (installer v6.8.0,
  [bivlked/amneziawg-installer#268](https://github.com/bivlked/amneziawg-installer/issues/268)).
- serde_json 1.0.157 fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and
  RUSTSEC-2026-0659.

## [0.13.6] - 2026-11-30

### Русский

#### Изменено

- Поддерживаемая версия инсталлера
  [v6.4.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.4.0),
  минимальная v5.21.0.
- Известное ограничение: в hardened-режиме бот не читает файлы клиентов,
  созданных после настройки ACL
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### Исправлено

- Бэкапы в hardened-режиме работают без ручного `setfacl` на инсталлере
  v6.3.13 и новее
  ([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).
  Права выставляет `awgram-setup`, подробности в
  [docs/operations.md](docs/operations.md).
- После обновления до этой версии выполните
  `sudo awgram-setup install --mode hardened`: `awgram-setup update` права
  не выставляет.
- Отказ `manage backup` показывается как ошибка операции. Раньше бот отвечал
  «Не удалось разобрать ответ сервера».
- Срок с ведущим нулём (`07d`, `010d`) бот отвергает: инсталлер до v6.4.0
  читал его как восьмеричное число. Допустимо число от 1 до 9999.

### English

#### Changed

- The supported installer version is
  [v6.4.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.4.0),
  the minimum is v5.21.0.
- Known limitation: in hardened mode the bot cannot read the files of
  clients created after the ACL setup
  ([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

#### Fixed

- Backups in hardened mode work without a manual `setfacl` on installer
  v6.3.13 and newer
  ([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).
  `awgram-setup` sets the permissions, see
  [docs/operations.en.md](docs/operations.en.md) for details.
- After upgrading to this version run
  `sudo awgram-setup install --mode hardened`: `awgram-setup update` does
  not set the permissions.
- A refused `manage backup` is shown as an operation error. Before, the bot
  answered "Failed to parse server response".
- The bot rejects a duration with a leading zero (`07d`, `010d`): installers
  before v6.4.0 read it as an octal number. A number from 1 to 9999 is
  allowed.

## [0.13.5] - 2026-11-26

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.3.10](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.10),
  минимальная по-прежнему v5.21.0. Код бота не менялся, подробности в
  [docs/compat.md](docs/compat.md).
- Зависимость url обновлена до 2.5.9, это закрывает
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592).
  Бот уязвимый метод не вызывает.

### English

#### Changed

- Supported installer version:
  [v6.3.10](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.10),
  and the minimum is still v5.21.0. The bot code is unchanged; details are
  in [docs/compat.en.md](docs/compat.en.md).
- The url dependency is updated to 2.5.9, which closes
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592).
  The bot never calls the vulnerable method.

## [0.13.4] - 2026-11-17

### Русский

#### Добавлено

- Справка по командам установщика
  ([#86](https://github.com/ekuraev/awgram/issues/86)):
  `awgram-setup help <команда>` и `awgram-setup <команда> --help`. В
  документации появился раздел [«Удаление»](docs/operations.md#удаление).

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.3.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.1),
  минимальная по-прежнему v5.21.0. Подробности в
  [docs/compat.md](docs/compat.md).

#### Исправлено

- Выбор «Без PSK» снова создаёт клиента без PresharedKey на инсталлере
  v6.3.0 и новее: бот передаёт `add --no-psk`. Клиенты, созданные раньше,
  не меняются.
- `awgram-setup install --mode hardened` доводит смену режима с root до
  конца, даже если бот ещё ни разу не стартовал и `awgram.db` не создана.
- `--help` рядом с командой установщика больше её не запускает. Раньше
  `awgram-setup --help uninstall` выполнял удаление.

### English

#### Added

- Per-command help in the installer
  ([#86](https://github.com/ekuraev/awgram/issues/86)):
  `awgram-setup help <command>` and `awgram-setup <command> --help`. The
  docs have a new ["Uninstall"](docs/operations.en.md#uninstall) section.

#### Changed

- Supported installer version:
  [v6.3.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.3.1),
  and the minimum is still v5.21.0. Details are in
  [docs/compat.en.md](docs/compat.en.md).

#### Fixed

- The "No PSK" choice creates a client without a PresharedKey again on
  installer v6.3.0 and newer: the bot passes `add --no-psk`. Clients created
  earlier do not change.
- `awgram-setup install --mode hardened` completes the switch from root
  even if the bot has never started and `awgram.db` does not exist yet.
- `--help` next to an installer command no longer runs the command. Before,
  `awgram-setup --help uninstall` performed the removal.

## [0.13.3] - 2026-11-10

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.2.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.2.2),
  минимальная по-прежнему v5.21.0. Инсталлер ставит AmneziaWG 3.1 на новых
  установках ARM64. Подробности в [docs/compat.md](docs/compat.md).

### English

#### Changed

- Supported installer version:
  [v6.2.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.2.2),
  and the minimum is still v5.21.0. The installer sets up AmneziaWG 3.1 on
  new ARM64 installs. Details are in [docs/compat.en.md](docs/compat.en.md).

## [0.13.2] - 2026-11-03

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.1.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.2),
  минимальная по-прежнему v5.21.0. Подробности в
  [docs/compat.md](docs/compat.md).
- Встроенный SQLite обновлён с 3.53.2 до 3.54.1 (rusqlite 0.41.0).

### English

#### Changed

- Supported installer version:
  [v6.1.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.2),
  and the minimum is still v5.21.0. Details are in
  [docs/compat.en.md](docs/compat.en.md).
- The bundled SQLite is updated from 3.53.2 to 3.54.1 (rusqlite 0.41.0).

## [0.13.1] - 2026-10-27

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.1.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.1),
  минимальная по-прежнему v5.21.0. Подробности в
  [docs/compat.md](docs/compat.md).

#### Исправлено

- Закрыты три advisory в зависимостях, два из них касаются проверки
  сертификата Telegram API:
  [RUSTSEC-2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381),
  [RUSTSEC-2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382),
  [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386).

### English

#### Changed

- Supported installer version:
  [v6.1.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.1.1),
  and the minimum is still v5.21.0. Details are in
  [docs/compat.en.md](docs/compat.en.md).

#### Fixed

- Three dependency advisories are closed, two of which concern verification
  of the Telegram API certificate:
  [RUSTSEC-2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381),
  [RUSTSEC-2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382),
  [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386).

## [0.13.0] - 2026-10-15

### Русский

#### Добавлено

- Карточка «Проверка сервера» показывает поколение AmneziaWG (3.1 или 2.0).
  Нужен инсталлер v5.36.0 или новее. Инсталлер v6.0.0 по умолчанию ставит
  3.1, и клиент без поддержки 3.1 к такому серверу не подключится.

#### Изменено

- Поддерживаемая версия инсталлера:
  [v6.0.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.0.0),
  минимальная по-прежнему v5.21.0. Выбора поколения на клиента
  ([#51](https://github.com/ekuraev/awgram/issues/51)) в боте нет: у
  сервера одно поколение. Подробности в [docs/compat.md](docs/compat.md).

#### Исправлено

- Экран маршрутов снова узнаёт пресеты на инсталлере v6.0.0, который
  вырезает из AllowedIPs клиента IPv4-адрес сервера.
- «Применить» на экране маршрутов больше не возвращает адрес сервера в
  туннель.
- rustls обновлён до 0.23.46, закрыты четыре уязвимости клиента TLS:
  [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346),
  [RUSTSEC-2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347),
  [RUSTSEC-2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348),
  [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349).

### English

#### Added

- The "Server check" card shows the AmneziaWG generation (3.1 or 2.0). It
  needs installer v5.36.0 or newer. Installer v6.0.0 sets up 3.1 by default,
  and a client without 3.1 support cannot connect to such a server.

#### Changed

- Supported installer version:
  [v6.0.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.0.0),
  and the minimum is still v5.21.0. The bot has no per-client generation
  choice ([#51](https://github.com/ekuraev/awgram/issues/51)): a server has
  one generation. Details are in [docs/compat.en.md](docs/compat.en.md).

#### Fixed

- The routes screen recognises presets again on installer v6.0.0, which
  carves the server's IPv4 address out of the client's AllowedIPs.
- "Apply" on the routes screen no longer routes the server address back
  into the tunnel.
- rustls is updated to 0.23.46, which closes four TLS client
  vulnerabilities:
  [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346),
  [RUSTSEC-2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347),
  [RUSTSEC-2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348),
  [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349).

## [0.12.3] - 2026-10-09

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v5.37.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.1),
  минимальная по-прежнему v5.21.0. Подробности в
  [docs/compat.md](docs/compat.md).

#### Исправлено

- Кнопка «Починить модуль» на инсталлере v5.37.1 больше не отвечает «не
  удалось разобрать ответ сервера»: отказ в ремонте приходит как ошибка
  операции.
- Неполный откат восстановления больше не выдаётся за «конфиг откачен». Бот
  показывает отдельное предупреждение: недостающие файлы лежат в снимке в
  `backups/`, причина записана в `manage_amneziawg.log`.

### English

#### Changed

- Supported installer version:
  [v5.37.1](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.1),
  and the minimum is still v5.21.0. Details are in
  [docs/compat.en.md](docs/compat.en.md).

#### Fixed

- The "Repair module" button on installer v5.37.1 no longer answers "failed
  to parse server response": a refused repair comes as an operation error.
- An incomplete restore rollback is no longer reported as "configuration
  was rolled back". The bot shows a separate warning: the missing files are
  in the snapshot under `backups/`, and the reason is in
  `manage_amneziawg.log`.

## [0.12.2] - 2026-09-29

### Русский

#### Исправлено

- Режим «исключать из VPN» больше не отрезает локальную сеть на Windows: на
  инсталлере v5.36.2 и новее бот шлёт `2000::/3` вместо `::/0`.
- Список исключений больше не рвёт туннель на iOS и не ломает поиск
  устройств в локальной сети: из него убраны `0.0.0.0/5` и `224.0.0.0/3`.
  Прежние списки обновятся при следующем сохранении экрана маршрутов.

### English

#### Fixed

- "Exclude from VPN" mode no longer cuts off the LAN on Windows: on
  installer v5.36.2 and newer the bot sends `2000::/3` instead of `::/0`.
- The exclusion list no longer breaks the tunnel on iOS or device discovery
  on the LAN: `0.0.0.0/5` and `224.0.0.0/3` are left out of it. Existing
  lists are updated the next time the routes screen is saved.

## [0.12.1] - 2026-09-29

### Русский

#### Изменено

- Поддерживаемая версия инсталлера:
  [v5.37.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.0),
  минимальная по-прежнему v5.21.0.

#### Исправлено

- Неудачная правка клиента больше не выдаётся за успех: если `modify`
  отказывает, бот показывает ошибку скрипта.

#### Безопасность

- rustls обновлён до 0.23.45, закрыта уязвимость
  [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285).

### English

#### Changed

- Supported installer version:
  [v5.37.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.37.0);
  the minimum is still v5.21.0.

#### Fixed

- A failed client edit is no longer reported as success: when `modify`
  refuses, the bot shows the script error.

#### Security

- rustls is updated to 0.23.45, which fixes
  [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285).

## [0.12.0] - 2026-09-10

### Русский

#### Добавлено

- Экран «Готово» показывает применённые маршруты. На инсталлере v5.32.0 и
  новее они берутся из ответа `add`, на старом показывается отправленное
  значение.

#### Изменено

- Срок действия клиента читается из `list --json` (инсталлер v5.32.0).
  Нечитаемая метка срока больше не выглядит как «бессрочно»: список
  показывает бейдж «⚠️ срок?».
- Поддерживаемая версия инсталлера:
  [v5.32.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.32.0),
  минимальная по-прежнему v5.21.0. С `add --allowed-ips` из этой версии
  клиент создаётся с маршрутами одним вызовом.

### English

#### Added

- The "Done" screen shows the applied routes. On installer v5.32.0 and newer
  they come from the `add` reply; on an older one the value that was sent is
  shown.

#### Changed

- A client's expiry is read from `list --json` (installer v5.32.0). An
  unreadable expiry marker no longer looks like "no expiry": the list shows
  a "⚠️ expiry?" badge.
- Supported installer version:
  [v5.32.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.32.0);
  the minimum is still v5.21.0. With `add --allowed-ips` from this version a
  client is created with its routes in one call.

## [0.11.1] - 2026-09-05

### Русский

#### Исправлено

- Групповой фильтр списка клиентов теперь виден: заголовок показывает
  группу и счётчик, кнопка фильтра несёт имя группы.
- Фильтр по удалённой группе сбрасывается на «Все группы».

### English

#### Fixed

- The group filter of the client list is now visible: the title shows the
  group and a counter, and the filter button carries the group name.
- A filter that points at a deleted group falls back to "All groups".

## [0.11.0] - 2026-09-05

### Русский

#### Добавлено

- Режим «исключать из VPN» на экране AllowedIPs: весь трафик идёт в
  туннель, кроме отмеченных сетей, и клиент остаётся доступен в своей
  локальной сети.
- Пресеты типовых /24 домашних роутеров: `10.0.0.0/24`, `10.0.1.0/24`,
  `192.168.0.0/24`, `192.168.1.0/24`, `192.168.10.0/24`, `192.168.100.0/24`.

### English

#### Added

- An "exclude from VPN" mode on the AllowedIPs screen: all traffic goes
  through the tunnel except the marked networks, and the client stays
  reachable on its LAN.
- Presets for typical home-router /24s: `10.0.0.0/24`, `10.0.1.0/24`,
  `192.168.0.0/24`, `192.168.1.0/24`, `192.168.10.0/24`, `192.168.100.0/24`.

## [0.10.1] - 2026-09-04

### Русский

#### Исправлено

- Ширина инлайн-кнопок одинакова на всех экранах, подписи больше не
  обрезаются.

### English

#### Fixed

- Inline buttons have the same width on every screen, and their labels are
  no longer truncated.

## [0.10.0] - 2026-09-03

### Русский

#### Добавлено

- Выбор AllowedIPs при создании, правке и массовой генерации клиентов:
  диапазоны RFC 1918, подсеть VPN, полный туннель, свой список CIDR или
  режим сервера. При правке и пересоздании экран предзаполняется текущими
  маршрутами.
- Если инсталлер поддерживает `add --allowed-ips`, клиент создаётся с
  маршрутами одной командой, иначе бот вызывает `add`, затем `modify`.
  Массовой генерации для выбора маршрутов нужен этот флаг.
- Автобэкап по расписанию (ежедневно, еженедельно или ежемесячно) с
  ротацией «хранить N», закреплением копий и отчётами владельцам (#35, #53).
- Список бэкапов с проверкой целостности по SHA-256, удалением,
  восстановлением, комментариями (#53) и загрузкой бэкапа файлом через
  Telegram.
- Бэкапы хранятся в `backups/awgram/` как `awgram_backup_<ts>.tar.gz` и
  могут включать снимок БД бота. При восстановлении выбирается «AWG и БД
  бота» или «только AWG».

#### Изменено

- Чат больше не копит сообщения: ответ на нажатие кнопки редактирует
  исходное сообщение, вопросы с текстовым вводом занимают место меню и
  получили кнопку «Назад».
- Поддерживаемая версия инсталлера:
  [v5.31.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.31.0),
  минимальная по-прежнему v5.21.0.
- Старые архивы в `backups/` показываются как «снапшоты инсталлера»: их
  можно восстановить и удалить.
- В hardened-режиме `install.sh` выдаёт пользователю `awgram` права на
  `backups/`. Архивы самого инсталлера (`chmod 600`) для него нечитаемы.

### English

#### Added

- AllowedIPs selection when you create, edit or bulk-generate clients: the
  RFC 1918 ranges, the VPN subnet, a full tunnel, your own CIDR list or the
  server's mode. On edit and recreate the screen is pre-filled with the
  current routes.
- If the installer supports `add --allowed-ips`, a client is created with
  its routes in one command; otherwise the bot calls `add`, then `modify`.
  Bulk generation needs this flag to offer the routes step.
- Scheduled auto-backup (daily, weekly or monthly) with "keep N" rotation,
  pinning of copies and reports to the owners (#35, #53).
- A backup list with SHA-256 integrity verification, deletion, restore,
  comments (#53) and upload of a backup as a file through Telegram.
- Backups are stored in `backups/awgram/` as `awgram_backup_<ts>.tar.gz` and
  can include a snapshot of the bot DB. On restore you choose "AWG and the
  bot's DB" or "AWG only".

#### Changed

- The chat no longer piles up messages: the reply to a button press edits
  the source message, and text prompts take the place of the menu and have
  a "Back" button.
- Supported installer version:
  [v5.31.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.31.0);
  the minimum is still v5.21.0.
- Old archives in `backups/` are shown as "installer snapshots": they can be
  restored and deleted.
- In hardened mode `install.sh` grants the `awgram` user access to
  `backups/`. The installer's own archives (`chmod 600`) stay unreadable to
  it.

## [0.9.0] - 2026-08-21

### Русский

#### Добавлено

- Прокси до Telegram Bot API: приоритетный список `telegram_proxies` в
  конфиге (`socks5`, `socks5h`, `http`, `https`), см.
  [docs/proxy.md](docs/proxy.md)
  ([#48](https://github.com/ekuraev/awgram/issues/48)).

#### Изменено

- Для сборки из исходников нужен Rust не ниже 1.95.
- Поддерживаемая версия инсталлера:
  [v5.27.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.27.0),
  минимальная по-прежнему v5.21.0.

### English

#### Added

- A proxy to the Telegram Bot API: a `telegram_proxies` priority list in
  the config (`socks5`, `socks5h`, `http`, `https`), see
  [docs/proxy.en.md](docs/proxy.en.md)
  ([#48](https://github.com/ekuraev/awgram/issues/48)).

#### Changed

- Building from source needs Rust 1.95 or newer.
- Supported installer version:
  [v5.27.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.27.0);
  the minimum is still v5.21.0.

## [0.8.2] - 2026-08-03

### Русский

#### Добавлено

- Кнопка «Клиенты группы» в карточке группы открывает список её клиентов
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### Изменено

- Поддерживаемая версия инсталлера:
  [v5.23.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.23.0),
  минимальная v5.21.0.

#### Исправлено

- Раздел «Клиенты» не запирается на «клиентов нет», когда под фильтр никто
  не попал: кнопки фильтров остаются на экране.

### English

#### Added

- A "Group clients" button on the group card opens the list of its clients
  ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### Changed

- Supported installer version:
  [v5.23.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.23.0),
  minimum v5.21.0.

#### Fixed

- The "Clients" section no longer locks up on "no clients" when a filter
  matches nobody: the filter buttons stay on the screen.

## [0.8.1] - 2026-07-31

### Русский

#### Исправлено

- Квота группы не превышается при одновременных созданиях или переносах
  клиентов ([#20](https://github.com/ekuraev/awgram/issues/20)).
- После ошибки создания клиента бот показывает главное меню вместо «Готово»
  ([#40](https://github.com/ekuraev/awgram/issues/40)).
- При ошибке «Text file busy», например во время `awgram-setup update`, бот
  повторяет запуск manage-скрипта до 200 мс.

### English

#### Fixed

- A group quota is no longer exceeded by concurrent client creations or
  moves ([#20](https://github.com/ekuraev/awgram/issues/20)).
- After a failed client creation the bot shows the main menu instead of
  "Done" ([#40](https://github.com/ekuraev/awgram/issues/40)).
- On a "Text file busy" error, for example during `awgram-setup update`, the
  bot retries launching the manage script for up to 200 ms.

## [0.8.0] - 2026-07-31

### Русский

#### Добавлено

- База SQLite для настроек, статистики и истории. Путь задаётся ключом
  `db_path` в конфиге.
- Экран «Статистика»: трафик за сегодня, 7 и 30 дней, тренд и топ клиентов.
  Сборщик опрашивает `stats --json` раз в 60 с.
- Экран «История» по каждому клиенту: подключения, отключения и операции.
- Группы клиентов с групповыми админами, инвайт-ссылками на 24 часа и
  квотами ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### Изменено

- `state.json` один раз переносится в SQLite при первом запуске, старый
  файл остаётся.
- Каналы обновлений сокращены до `stable|rc`. `--channel beta|alpha`
  отклоняется, `CHANNEL=beta|alpha` в `setup.conf` читается как `stable`.

#### Исправлено

- Клиент с handshake старше 5 минут не показывается онлайн.
- Клиенты, которые никогда не подключались, снова показываются как 🟡.

### English

#### Added

- An SQLite database for settings, statistics and history. The path is set
  with the `db_path` config key.
- A "Stats" screen: traffic for today, 7 days and 30 days, trend and top
  clients. The collector polls `stats --json` every 60 s.
- A per-client "History" screen: connections, disconnections and operations.
- Client groups with group admins, invite links valid for 24 hours and
  quotas ([#20](https://github.com/ekuraev/awgram/issues/20)).

#### Changed

- `state.json` is migrated to SQLite once, on the first start, and the old
  file stays.
- Update channels are narrowed to `stable|rc`. `--channel beta|alpha` is
  rejected, and `CHANNEL=beta|alpha` in `setup.conf` is read as `stable`.

#### Fixed

- A client with a handshake older than 5 minutes is not shown as online.
- Clients that never connected are shown as 🟡 again.

## [0.7.0] - 2026-07-29

### Русский

#### Добавлено

- Каналы обновлений: `awgram-setup update --channel stable|rc|beta|alpha`
  ставит предрелизные сборки и запоминает канал. Обычный `update`
  предрелизы не видит.

### English

#### Added

- Update channels: `awgram-setup update --channel stable|rc|beta|alpha`
  installs pre-release builds and remembers the channel. A plain `update`
  does not see pre-releases.

## [0.6.0] - 2026-07-29

### Русский

#### Добавлено

- Массовая генерация до 10 клиентов по префиксу, конфиги приходят альбомом
  ([#22](https://github.com/ekuraev/awgram/issues/22)).
- Фильтр выдачи после создания (`.conf`, QR, ссылка) и отдельные кнопки для
  них в карточке клиента.
- Три статуса клиента (🟢, 🟡, 🔴) и время handshake в кнопке списка
  ([#21](https://github.com/ekuraev/awgram/issues/21)).
- Фильтр списка по статусу и сортировка «онлайн вперёд»
  ([#28](https://github.com/ekuraev/awgram/issues/28)).

### English

#### Added

- Bulk generation of up to 10 clients by prefix, with configs sent as an
  album ([#22](https://github.com/ekuraev/awgram/issues/22)).
- A post-creation delivery filter (`.conf`, QR, link) and separate buttons
  for them on the client card.
- Three client statuses (🟢, 🟡, 🔴) and the handshake time in the list
  button ([#21](https://github.com/ekuraev/awgram/issues/21)).
- A status filter for the list and "online-first" sorting
  ([#28](https://github.com/ekuraev/awgram/issues/28)).

## [0.5.0] - 2026-07-28

### Русский

#### Добавлено

- Обновление сообщения на месте работает на всех экранах, чат не
  заполняется дублями
  ([#16](https://github.com/ekuraev/awgram/issues/16)).

### English

#### Added

- In-place message updates cover every screen, so the chat does not fill up
  with duplicates ([#16](https://github.com/ekuraev/awgram/issues/16)).

## [0.4.0] - 2026-07-28

### Русский

#### Добавлено

- Переходы между меню и страницами списка клиентов обновляют сообщение на
  месте ([#16](https://github.com/ekuraev/awgram/issues/16)).
- Кнопка «Обновить» в списке клиентов.

#### Изменено

- Поддерживаемая версия инсталлера:
  [v5.21.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.2),
  минимальная v5.21.0.

### English

#### Added

- Moving between the menu and the pages of the client list updates the
  message in place ([#16](https://github.com/ekuraev/awgram/issues/16)).
- A "Refresh" button in the client list.

#### Changed

- Supported installer version:
  [v5.21.2](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.2),
  minimum v5.21.0.

## [0.3.0] - 2026-07-20

### Русский

#### Несовместимые изменения

- Минимальная версия инсталлера:
  [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0).
  На действующем VPS обновите инсталлер: `awgram-setup update` или
  `bash install_amneziawg.sh --force`.

#### Добавлено

- Изменение Keepalive, DNS, AllowedIPs и Endpoint клиента кнопкой
  «Изменить».
- Перезапуск сервиса и починка модуля ядра в главном меню.
- Карточка проверки со статусами вместо сырого текста.

#### Изменено

- Команды `remove`, `restore` и `restart` запускаются с
  `AWG_STRICT_CONFIRM=1` и `--yes`.

#### Исправлено

- Бот разбирает JSON-ответ скрипта и при ненулевом коде выхода: успешное
  восстановление не показывается как провал, ошибка `check` не выглядит
  пустым отчётом.
- После `add` и перевыпуска приходит ссылка импорта `vpn://` вместо пути к
  файлу на сервере.
- У `repair-module` таймаут 300 с вместо общих 60 с.
- Endpoint принимает порт от 1 до 65535, Keepalive от 0 до 65535.

### English

#### Breaking changes

- Minimum installer version:
  [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0).
  On a running VPS, update the installer: `awgram-setup update` or
  `bash install_amneziawg.sh --force`.

#### Added

- Editing a client's Keepalive, DNS, AllowedIPs and Endpoint with the
  "Modify" button.
- Service restart and kernel module repair in the main menu.
- A check card with statuses instead of raw text.

#### Changed

- The `remove`, `restore` and `restart` commands run with
  `AWG_STRICT_CONFIRM=1` and `--yes`.

#### Fixed

- The bot parses the script's JSON response on a non-zero exit code too: a
  successful restore is not reported as a failure, and a `check` error does
  not look like an empty report.
- After `add` and a reissue the user gets a `vpn://` import link instead of
  a file path on the server.
- `repair-module` has a 300 s timeout instead of the common 60 s.
- Endpoint accepts a port from 1 to 65535, Keepalive from 0 to 65535.

## [0.2.0] - 2026-07-15

### Русский

#### Добавлено

- Пробелы в имени нового клиента заменяются на «-».
- Необязательный ID-префикс имён из 5 символов (`k3x9f-alice`), включается
  в настройках бота.

### English

#### Added

- Spaces in a new client's name are replaced with "-".
- An optional 5-character ID prefix for names (`k3x9f-alice`), turned on in
  the bot settings.

## [0.1.0] - 2026-07-15

### Русский

#### Переименование awg-bot в awgram: миграция действующего деплоя

Изменились бинарник, юнит, переменные окружения и пути конфига. На
работающем VPS выполните один раз:

1. Остановите старый юнит: `systemctl disable --now awg-bot`.
2. Перенесите каталог конфига: `mv /etc/awg-bot /etc/awgram`.
3. В `/etc/awgram/env` переименуйте `AWG_BOT_TOKEN` в `AWGRAM_TOKEN`. Если
   в `config.toml` задан `state_file`, поправьте путь на
   `/etc/awgram/state.json`.
4. Установите бинарник `/usr/local/bin/awgram` и юнит
   `deploy/awgram.service`, затем выполните
   `systemctl daemon-reload && systemctl enable --now awgram`.
5. Удалите `/usr/local/bin/awg-bot` и
   `/etc/systemd/system/awg-bot.service`. В hardened-режиме обновите
   `/etc/sudoers.d/awg-bot`: пользователь теперь `awgram`.

#### Добавлено

- Telegram-бот для управления клиентами AmneziaWG через
  `manage_amneziawg.sh`: добавление, удаление, список, трафик, QR и `.conf`.
- Установщик `install.sh` и `awgram-setup` (update, config, status,
  uninstall), режимы root и hardened.
- Статические бинарники для amd64 и arm64.
- Перевыпуск конфигов, диагностика, бэкап и восстановление, интерфейс на
  русском и английском.

### English

#### Rename awg-bot to awgram: migrating an existing deployment

The binary, the unit, the environment variables and the config paths have
changed. On a running VPS, do this once:

1. Stop the old unit: `systemctl disable --now awg-bot`.
2. Move the config directory: `mv /etc/awg-bot /etc/awgram`.
3. In `/etc/awgram/env` rename `AWG_BOT_TOKEN` to `AWGRAM_TOKEN`. If
   `state_file` is set in `config.toml`, change the path to
   `/etc/awgram/state.json`.
4. Install the `/usr/local/bin/awgram` binary and the
   `deploy/awgram.service` unit, then run
   `systemctl daemon-reload && systemctl enable --now awgram`.
5. Remove `/usr/local/bin/awg-bot` and
   `/etc/systemd/system/awg-bot.service`. In hardened mode update
   `/etc/sudoers.d/awg-bot`: the user is now `awgram`.

#### Added

- A Telegram bot for managing AmneziaWG clients through
  `manage_amneziawg.sh`: add, remove, list, traffic, QR codes and `.conf`
  files.
- The `install.sh` installer and `awgram-setup` (update, config, status,
  uninstall), root and hardened modes.
- Static binaries for amd64 and arm64.
- Config reissue, diagnostics, backup and restore, and an interface in
  Russian and English.

[0.16.0]: https://github.com/ekuraev/awgram/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/ekuraev/awgram/compare/v0.14.0...v0.15.0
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
