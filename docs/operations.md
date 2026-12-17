# Эксплуатация: обновления, бэкапы и удаление

[English version](operations.en.md)

Операторские заметки, которые не поместились в README: каналы обновлений,
особенности hardened-режима (бэкапы и файлы клиентов), ручное
восстановление без бота и удаление.

## Каналы обновлений

`awgram-setup update` ставит последний стабильный релиз. Предрелизные
сборки (`vX.Y.Z-rc.N`) доступны начиная с **v0.7.0**:

```bash
awgram-setup update --channel rc       # перейти на предрелизы
awgram-setup update --channel stable   # вернуться на стабильные
```

Выбор канала запоминается; канал `rc` видит и стабильные релизы, так что
после выхода финальной версии обновление придёт само.

Если на сервере `awgram-setup` старше v0.7.0, флага `--channel` у него ещё
нет. Варианты:

- выполнить обычный `awgram-setup update` — он обновит и сам скрипт, после
  чего `--channel` появится;
- поставить rc сразу однострочником из нужного релиза:

  ```bash
  curl -fsSL https://github.com/ekuraev/awgram/releases/download/vX.Y.Z-rc.N/install.sh \
    | bash -s -- update --channel rc
  ```

## Бэкапы в hardened-режиме

В hardened-режиме сервис работает от пользователя `awgram`, а архив
`awg_backup_<ts>.tar.gz` создаёт `manage backup` от root. Чтобы бот прочитал
архив, пользователю нужны проход до `backups/` и наследуемые права на новые
файлы в нём. С awgram v0.13.6 `awgram-setup` выставляет это сам. Читается
архив только на инсталлере **v6.3.13 и новее**: там он создаётся сразу
с нужными правами, а более старые версии делают `chmod 600` уже после
создания и гасят тем самым ACL
([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).

Что ставит `awgram-setup install --mode hardened` (путь — ваш `clients_dir`,
по умолчанию `/root/awg`; на сервере с `--conf-dir` инсталлера v6.8.0 —
папка из `/etc/amneziawg-installer.dir`, её `awgram-setup` берёт сам):

| Путь | Доступ | Default (для новых файлов) |
|---|---|---|
| `/root` и другие каталоги выше `clients_dir`, которые `awgram` не может пройти | `u:awgram:x` — только проход, без списка файлов | — |
| `/root/awg` | `u:awgram:r-x` на каталог и существующие файлы | `u:awgram:r-x` |
| `/root/awg/clients` (если есть, инсталлер v6.6.0 с `--clients-subdir`) | `u:awgram:r-x` на каталог и существующие файлы | `u:awgram:r-x` |
| `/root/awg/backups` | `u:awgram:rwx` | `u:awgram:r--`, `g::---`, `o::---` |
| `/root/awg/backups/awgram` | `u:awgram:rwx` | `u:awgram:rwx` |

Запись `rwx` на `backups/` нужна потому, что после упаковки бандла бот
удаляет оттуда архив инсталлера. Записи `g::---` и `o::---` в default ACL
обязательны: при default ACL `umask` не действует, и без них архив с ключами
читался бы всеми остальными. О каждом выданном проходе по родительскому
каталогу установщик печатает строку `ACL: u:awgram:x на …`. Право прохода не
даёт списка файлов в `/root`, но открытые всем файлы в нём (например, с
режимом `644`) бот сможет прочитать по имени.

Эти права выставляет только `awgram-setup install --mode hardened`;
`awgram-setup update` ограничивается бинарником и скриптом. Повторите
`sudo awgram-setup install --mode hardened` после обновления до awgram
v0.13.6 и после переустановки AmneziaWG с `--uninstall`: она удаляет
рабочую папку вместе с ACL. На инсталлере старше v6.4.1 то же нужно и после
`manage restore` и повторного запуска установщика AmneziaWG — они гасят
маску ACL на файлах клиентов; с v6.4.1 права сохраняются
([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

Если инсталлер старше v6.3.13, `awgram-setup` предупреждает об этом, а бот
на каждый бэкап отвечает «Архив бэкапа недоступен для чтения»: архив остаётся
`600`, но лежит в `backups/` как снапшот инсталлера. Обновите инсталлер и
повторите `sudo awgram-setup install --mode hardened` — переустановка
выставляет ACL заново, остальные настройки сохраняются. Пока инсталлер не
обновлён, такой архив можно открыть для чтения вручную — бот отдаст его как
снапшот инсталлера, но собственный бандл с базой всё равно не соберёт:

```bash
sudo setfacl -m u:awgram:r /root/awg/backups/*.tar.gz
```

## Файлы клиентов в hardened-режиме

С инсталлера **v6.4.1** файлы клиентов (`.conf`, `.png`, `.vpnuri`) и метки
срока сохраняют ACL каталога после `add`, `regen`, `modify`, `expiry` и
`restore`, и бот читает их без ручных действий
([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).
На сервере с `--clients-subdir` (v6.6.0) файлы лежат в `clients_dir/clients`:
бот ищет их там раньше, чем в `clients_dir`, — тем же порядком, что и
инсталлер, а сама папка `clients/` наследует маску default ACL с
`clients_dir`.

На инсталлере **старше v6.4.1** (`awgram-setup` в hardened-режиме об этом
предупреждает) файлы создаются через `mktemp` с режимом 0600, а после записи
следует `chmod 600`: запись `u:awgram:r-x` остаётся в `getfacl`, но не
действует. Отправить конфиг, QR или ссылку клиента, созданного или
перевыпущенного после настройки ACL, через бота не выйдет. Обновите
инсталлер; до тех пор существующие файлы открывает повторная установка (её
рекурсивный `setfacl` пересчитывает маску):

```bash
sudo awgram-setup install --yes
# или только права на файлах клиентов — рекурсивный setfacl срезал бы боту
# право записи в backups/:
sudo setfacl -m u:awgram:rx /root/awg/*.conf /root/awg/*.png /root/awg/*.vpnuri
```

В root-режиме проблемы нет.

## Ручное восстановление из бандла

Бот хранит бэкапы в `backups/awgram/` как `awgram_backup_<ts>.tar.gz`:
внутри — архив инсталлера байт в байт, `meta.json` и, если включено,
снимок БД бота. Если сам бот недоступен, восстановить AmneziaWG можно
штатным скриптом:

```bash
tar -xzf awgram_backup_<ts>.tar.gz awg/ \
  && sudo bash /root/awg/manage_amneziawg.sh restore awg/awg_backup_<ts>.tar.gz
```

БД бота (`awgram.db` внутри бандла) при таком восстановлении не
затрагивается — её можно положить на место вручную при остановленном
сервисе `awgram`.

## Удаление

```bash
sudo awgram-setup uninstall
```

Команда спрашивает подтверждение и удаляет только самого бота:

| Удаляется | Остаётся |
|---|---|
| сервис `awgram` (остановка, отключение, unit-файл) | AmneziaWG, `awg0`, клиенты и их конфиги |
| бинарник `/usr/local/bin/awgram` и его копия `.bak` | бэкапы бота в `<каталог клиентов>/backups/awgram` |
| правило `/etc/sudoers.d/awgram` и пользователь `awgram` (hardened) | ACL пользователя `awgram` на каталоге клиентов и его родительских каталогах (hardened) |
| сам `awgram-setup` | инсталлер AmneziaWG и его скрипты |

Конфиг, токен и данные бота — `/etc/awgram` (`config.toml`, `env` с токеном,
`setup.conf`, в root-режиме `state.json`) и `/var/lib/awgram` (`awgram.db`:
группы, история, настройки) — удаляются отдельно:

| Запуск | Конфиг и данные |
|---|---|
| `awgram-setup uninstall` в терминале | второй вопрос: удалить или оставить |
| `awgram-setup uninstall --purge` | удаляются без вопроса |
| `awgram-setup uninstall --yes` | остаются |
| `awgram-setup uninstall --yes --purge` | удаляются; вопросов нет вообще |

Оставленные конфиг и данные подхватит следующая установка: токен и
`admin_ids` она возьмёт из них и повторно не спросит, а группы и история
вернутся вместе с `awgram.db`. Токен при этом продолжает лежать на диске в
`/etc/awgram/env` — если бот больше не нужен, удаляйте с `--purge` и
отзовите токен у @BotFather.

Без терминала (cron, CI, `ssh` без tty) нужен `--yes`: иначе подтвердить
удаление нечем, и команда завершится, ничего не удалив.

Если `awgram-setup` на сервере уже нет, ту же команду выполняет установщик
из релиза:

```bash
curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh \
  | sudo bash -s -- uninstall
```

Что остаётся убрать вручную, если нужно удалить всё:

```bash
# бэкапы бота (путь — ваш каталог клиентов, по умолчанию /root/awg)
sudo rm -rf /root/awg/backups/awgram

# hardened-режим: ACL пользователя awgram на каталоге клиентов и на
# родительских, через которые идёт проход (на стандартной раскладке это /root;
# awgram-setup печатает каждый такой каталог при установке).
# Выполнять ДО uninstall, пока пользователь существует:
sudo setfacl -R -x u:awgram /root/awg
sudo setfacl -R -d -x u:awgram /root/awg
sudo setfacl -x u:awgram /root
```

Справка по команде — `awgram-setup help uninstall`; так же устроена справка
по остальным командам: `awgram-setup help install | update | config | status`
или `awgram-setup <команда> --help`.
