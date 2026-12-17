#!/usr/bin/env bash
# awgram — установщик и менеджер (https://github.com/ekuraev/awgram)
# Установка одной командой:
#   curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
# После установки доступен как awgram-setup (install|update|config|status|uninstall|help).
set -euo pipefail

# shellcheck disable=SC2034  # версия скрипта, зарезервирована для будущего использования (self-update/--version)
SCRIPT_VERSION="1.0.0"
REPO="ekuraev/awgram"
BIN_PATH="/usr/local/bin/awgram"
SETUP_PATH="/usr/local/bin/awgram-setup"
CFG_DIR="/etc/awgram"
CFG_FILE="$CFG_DIR/config.toml"
ENV_FILE="$CFG_DIR/env"
SETUP_CONF="$CFG_DIR/setup.conf"
UNIT_FILE="/etc/systemd/system/awgram.service"
SUDOERS_FILE="/etc/sudoers.d/awgram"
SVC_USER="awgram"
# Инсталлер AmneziaWG v6.8.0 с --conf-dir ставит рабочую папку не в /root/awg
# и записывает её сюда (bivlked/amneziawg-installer#268). Переменная — для тестов.
AWG_DIR_POINTER="${AWG_DIR_POINTER:-/etc/amneziawg-installer.dir}"

UI_LANG=""; MODE=""; TOKEN=""; ADMINS=""; MANAGE_SCRIPT=""; CLIENTS_DIR=""
PIN_VERSION=""; ASSUME_YES=0; NO_SYSTEMD=0; BINARY_FILE=""; PURGE=0; CHANNEL=""
COMMAND=""; HELP_TOPIC=""; PKG=""; ARCH=""; INSTALLED_VERSION=""; TTY_IN=""
PREV_MODE=""  # режим из setup.conf до этого запуска — для миграции state при смене
STATE_DIR="/var/lib/awgram"

# используется fetch_binary; выставляется вызывающим (cmd_install/cmd_update)
# перед вызовом, чтобы trap ниже мог гарантированно убрать временный каталог
TMPD=""
trap '[ -n "$TMPD" ] && rm -rf "$TMPD"' EXIT

# ---------- i18n ----------
declare -A MSG_RU MSG_EN

MSG_RU[err_not_implemented]="Команда ещё не реализована"
MSG_EN[err_not_implemented]="Command not implemented yet"
MSG_RU[err_unknown_arg]="Неизвестный аргумент: %s (см. help) / Unknown argument: %s (see help)"
MSG_EN[err_unknown_arg]="Неизвестный аргумент: %s (см. help) / Unknown argument: %s (see help)"
MSG_RU[err_help_topic]="Нет справки по '%s': команды — install, update, config, status, uninstall / No help for '%s': commands are install, update, config, status, uninstall"
MSG_EN[err_help_topic]="Нет справки по '%s': команды — install, update, config, status, uninstall / No help for '%s': commands are install, update, config, status, uninstall"
MSG_RU[err_bad_lang]="Недопустимое значение --lang: %s (ru|en)"
MSG_EN[err_bad_lang]="Invalid --lang value: %s (ru|en)"
MSG_RU[err_need_root]="Нужны права root: запустите через sudo"
MSG_EN[err_need_root]="Root required: run with sudo"
MSG_RU[err_no_tty]="Нет терминала для вопросов: задайте параметры флагами и добавьте --yes (см. help)"
MSG_EN[err_no_tty]="No terminal for prompts: pass parameters as flags and add --yes (see help)"
MSG_RU[err_os]="Поддерживаются Ubuntu/Debian и RHEL-семейство (AlmaLinux/Rocky/CentOS)"
MSG_EN[err_os]="Supported: Ubuntu/Debian and the RHEL family (AlmaLinux/Rocky/CentOS)"
MSG_RU[err_arch]="Неподдерживаемая архитектура: %s (нужна x86_64 или aarch64)"
MSG_EN[err_arch]="Unsupported architecture: %s (x86_64 or aarch64 required)"
MSG_RU[err_admins]="admin_ids: только цифры через запятую, например 111111111,222222222"
MSG_EN[err_admins]="admin_ids: digits separated by commas, e.g. 111111111,222222222"
MSG_RU[q_deps]="Установить пакеты: %s?"
MSG_EN[q_deps]="Install packages: %s?"
MSG_RU[err_deps]="Без этих пакетов установка невозможна"
MSG_EN[err_deps]="Cannot continue without these packages"
MSG_RU[yn]="[y/N]"
MSG_EN[yn]="[y/N]"
MSG_RU[err_latest]="Не удалось получить последний релиз %s (репо публичный? есть релизы?)"
MSG_EN[err_latest]="Failed to fetch the latest release of %s (is the repo public? any releases?)"
MSG_RU[dl_binary]="Скачиваю %s"
MSG_EN[dl_binary]="Downloading %s"
MSG_RU[err_sha]="Контрольная сумма sha256 не совпала — файл повреждён при загрузке, попробуйте ещё раз"
MSG_EN[err_sha]="sha256 checksum mismatch — the download is corrupted, please retry"
MSG_RU[err_no_file]="Файл не найден: %s"
MSG_EN[err_no_file]="File not found: %s"
MSG_RU[err_download]="Не удалось скачать %s (релиз существует? ассеты приложены?)"
MSG_EN[err_download]="Failed to download %s (does the release exist? are assets attached?)"
MSG_RU[q_mode]="Режим сервиса: 1) root (проще)  2) hardened (отдельный пользователь + sudoers)"
MSG_EN[q_mode]="Service mode: 1) root (simpler)  2) hardened (dedicated user + sudoers)"
MSG_RU[err_mode]="Недопустимый --mode: %s (root|hardened)"
MSG_EN[err_mode]="Invalid --mode: %s (root|hardened)"
MSG_RU[q_token]="Токен бота от @BotFather (ввод скрыт)"
MSG_EN[q_token]="Bot token from @BotFather (input hidden)"
MSG_RU[err_token]="Токен обязателен (флаг --token или интерактивный ввод)"
MSG_EN[err_token]="Token is required (--token flag or interactive input)"
MSG_RU[q_admins]="Telegram ID администраторов через запятую (узнать: @userinfobot)"
MSG_EN[q_admins]="Comma-separated Telegram admin IDs (get yours: @userinfobot)"
MSG_RU[q_script]="Путь к manage_amneziawg.sh"
MSG_EN[q_script]="Path to manage_amneziawg.sh"
MSG_RU[warn_no_script]="Файл %s не найден — бот не заработает, пока скрипт не появится"
MSG_EN[warn_no_script]="File %s not found — the bot won't work until the script exists"
MSG_RU[q_existing]="awgram уже установлен: 1) обновить  2) перенастроить  3) выйти"
MSG_EN[q_existing]="awgram is already installed: 1) update  2) reconfigure  3) exit"
MSG_RU[svc_ok]="Сервис awgram запущен"
MSG_EN[svc_ok]="awgram service is running"
MSG_RU[svc_failed]="Сервис не запустился — последние строки журнала ниже (частая причина: неверный токен)"
MSG_EN[svc_failed]="Service failed to start — last log lines below (most common cause: invalid token)"
MSG_RU[warn_no_systemd]="systemd недоступен — запуск сервиса пропущен"
MSG_EN[warn_no_systemd]="systemd unavailable — skipping service start"
MSG_RU[warn_self]="Не удалось установить awgram-setup (не критично)"
MSG_EN[warn_self]="Failed to install awgram-setup (not critical)"
MSG_RU[done_install]="Готово! Установлен awgram %s (режим: %s)"
MSG_EN[done_install]="Done! Installed awgram %s (mode: %s)"
MSG_RU[sum_paths]="Конфиг: %s | Токен: %s | Логи: journalctl -u awgram -f | Управление: awgram-setup help"
MSG_EN[sum_paths]="Config: %s | Token: %s | Logs: journalctl -u awgram -f | Manage: awgram-setup help"
MSG_RU[err_sudoers]="Сгенерированный sudoers не прошёл visudo -c — файл не установлен"
MSG_EN[err_sudoers]="Generated sudoers failed visudo -c — file not installed"
MSG_RU[warn_no_cdir]="Каталог %s не существует — ACL не выставлен; после его появления повторите: sudo awgram-setup install --mode hardened"
MSG_EN[warn_no_cdir]="Directory %s does not exist — ACL not set; once it exists rerun: sudo awgram-setup install --mode hardened"
MSG_RU[warn_acl_failed]="Не удалось выставить ACL на %s (ФС без поддержки ACL?) — выдайте пользователю awgram доступ на чтение вручную: setfacl -R -m u:awgram:rx %s"
MSG_EN[warn_acl_failed]="Failed to set ACL on %s (filesystem without ACL support?) — grant the awgram user read access manually: setfacl -R -m u:awgram:rx %s"
MSG_RU[info_acl_parent]="ACL: u:%s:x на %s — проход к каталогу клиентов (без листинга)"
MSG_EN[info_acl_parent]="ACL: u:%s:x on %s — traversal to the clients dir (no listing)"
MSG_RU[warn_acl_parent]="Не удалось открыть проход через %s для пользователя %s — бот не доберётся до каталога клиентов. Вручную: setfacl -m u:%s:x %s"
MSG_EN[warn_acl_parent]="Failed to grant traversal of %s to user %s — the bot cannot reach the clients dir. Run manually: setfacl -m u:%s:x %s"
MSG_RU[warn_acl_failed_backups]="Не удалось выставить ACL на %s (ФС без поддержки ACL?) — вручную: setfacl -m u:%s:rwx %s && setfacl -d -m u:%s:r,g::-,o::- %s"
MSG_EN[warn_acl_failed_backups]="Failed to set ACL on %s (filesystem without ACL support?) — run manually: setfacl -m u:%s:rwx %s && setfacl -d -m u:%s:r,g::-,o::- %s"
MSG_RU[warn_installer_old]="Инсталлер %s старше v6.3.13: его архивы бэкапа создаются с chmod 600, и бот в hardened-режиме их не прочитает (bivlked/amneziawg-installer#256). Обновите инсталлер и повторите awgram-setup install --mode hardened."
MSG_EN[warn_installer_old]="Installer %s is older than v6.3.13: its backup archives are created with chmod 600 and the bot cannot read them in hardened mode (bivlked/amneziawg-installer#256). Update the installer and rerun awgram-setup install --mode hardened."
MSG_RU[warn_installer_clients_old]="Инсталлер %s старше v6.4.1: файлы клиентов, созданных или перевыпущенных после настройки ACL, бот в hardened-режиме не прочитает — конфиг, QR и ссылку такого клиента он не отправит (bivlked/amneziawg-installer#437). Обновите инсталлер; до тех пор права открывает повторный awgram-setup install --mode hardened."
MSG_EN[warn_installer_clients_old]="Installer %s is older than v6.4.1: the bot in hardened mode cannot read the files of clients created or regenerated after the ACL setup — it will not send their config, QR or link (bivlked/amneziawg-installer#437). Update the installer; until then, rerunning awgram-setup install --mode hardened reopens the files."
MSG_RU[warn_acl_failed_bot]="Не удалось выставить ACL на %s (ФС без поддержки ACL?) — вручную: setfacl -m u:%s:rwx %s && setfacl -d -m u:%s:rwx %s"
MSG_EN[warn_acl_failed_bot]="Failed to set ACL on %s (filesystem without ACL support?) — run manually: setfacl -m u:%s:rwx %s && setfacl -d -m u:%s:rwx %s"
MSG_RU[warn_dir_failed]="Не удалось создать каталог %s — проверьте права на родительский каталог и свободное место"
MSG_EN[warn_dir_failed]="Failed to create directory %s — check the permissions of its parent and free disk space"
MSG_RU[err_not_installed]="awgram не установлен — сначала выполните install"
MSG_EN[err_not_installed]="awgram is not installed — run install first"
MSG_RU[up_to_date]="Уже последняя версия: %s"
MSG_EN[up_to_date]="Already up to date: %s"
MSG_RU[updated]="Обновлено до %s"
MSG_EN[updated]="Updated to %s"
MSG_RU[rollback]="Откатываюсь на предыдущий бинарник"
MSG_EN[rollback]="Rolling back to the previous binary"
MSG_RU[err_update]="Обновление не удалось — сервис не запустился (выполнен откат)"
MSG_EN[err_update]="Update failed — service did not start (rolled back)"
MSG_RU[cfg_menu]="Что изменить: 1) токен  2) admin_ids  3) путь manage-скрипта  4) показать текущие  5) выход"
MSG_EN[cfg_menu]="What to change: 1) token  2) admin_ids  3) manage-script path  4) show current  5) exit"
MSG_RU[cfg_saved]="Сохранено"
MSG_EN[cfg_saved]="Saved"
MSG_RU[q_restart]="Перезапустить сервис, чтобы применить изменения?"
MSG_EN[q_restart]="Restart the service to apply changes?"
MSG_RU[cfg_current]="Текущие настройки (%s):"
MSG_EN[cfg_current]="Current settings (%s):"
MSG_RU[token_set]="задан"
MSG_EN[token_set]="set"
MSG_RU[token_unset]="не задан"
MSG_EN[token_unset]="not set"
MSG_RU[st_installed]="Установлено: %s | Последний релиз: %s"
MSG_EN[st_installed]="Installed: %s | Latest release: %s"
MSG_RU[st_service]="Сервис: %s | Режим: %s"
MSG_EN[st_service]="Service: %s | Mode: %s"
MSG_RU[st_none]="awgram не установлен"
MSG_EN[st_none]="awgram is not installed"
MSG_RU[q_uninstall]="Удалить awgram (бинарник, сервис, sudoers, пользователь)?"
MSG_EN[q_uninstall]="Remove awgram (binary, service, sudoers, user)?"
MSG_RU[q_purge]="Удалить также конфиг, токен и состояние (%s)?"
MSG_EN[q_purge]="Also remove config, token and state (%s)?"
MSG_RU[uninstalled]="awgram удалён"
MSG_EN[uninstalled]="awgram removed"
MSG_RU[unknown]="неизвестно"
MSG_EN[unknown]="unknown"
MSG_RU[err_bad_path]="Недопустимый путь: %s (символы | \" & \\\\ и перевод строки не поддерживаются)"
MSG_EN[err_bad_path]="Invalid path: %s (characters | \" & \\\\ and newlines are not supported)"
MSG_RU[warn_check_acl]="Путь скрипта изменён — проверьте clients_dir и ACL (setfacl) для нового расположения"
MSG_EN[warn_check_acl]="Script path changed — verify clients_dir and ACL (setfacl) for the new location"
MSG_RU[err_bad_token]="Токен выглядит некорректно (допустимы буквы/цифры/:/_/-)"
MSG_EN[err_bad_token]="Token looks invalid (letters/digits/:/_/- allowed)"
MSG_RU[err_update_norollback]="Обновление не удалось, откат тоже не запустился — проверьте journalctl -u awgram"
MSG_EN[err_update_norollback]="Update failed and rollback did not start either — check journalctl -u awgram"
MSG_RU[err_path_not_abs]="Путь должен быть абсолютным (начинаться с /): %s"
MSG_EN[err_path_not_abs]="Path must be absolute (start with /): %s"
MSG_RU[err_space_path]="В hardened-режиме путь manage-скрипта не может содержать пробелы (ограничение sudoers): %s"
MSG_EN[err_space_path]="In hardened mode the manage-script path cannot contain spaces (sudoers limitation): %s"
MSG_RU[warn_script_perms]="%s writable не только для root — пользователь awgram сможет получить root через sudoers. Исправьте: chown root %s && chmod go-w %s"
MSG_EN[warn_script_perms]="%s is writable by non-root — the awgram user could escalate to root via sudoers. Fix: chown root %s && chmod go-w %s"
MSG_RU[state_migrated]="Файл состояния перенесён: %s -> %s"
MSG_EN[state_migrated]="State file migrated: %s -> %s"
MSG_RU[err_locked]="Другой запуск awgram-setup ещё не завершился (lock: %s)"
MSG_EN[err_locked]="Another awgram-setup run is still in progress (lock: %s)"
MSG_RU[err_bad_channel]="Недопустимое значение --channel: %s (stable|rc)"
MSG_EN[err_bad_channel]="Invalid --channel value: %s (stable|rc)"
MSG_RU[st_channel]="Канал обновлений: %s"
MSG_EN[st_channel]="Update channel: %s"

msg() {
  local key="$1"; shift || true
  local tpl
  if [ "$UI_LANG" = "en" ]; then tpl="${MSG_EN[$key]:-$key}"; else tpl="${MSG_RU[$key]:-$key}"; fi
  # shellcheck disable=SC2059
  printf "$tpl\n" "$@"
}
info() { printf '\033[1;32m==> \033[0m' >&2; msg "$@" >&2; }
warn() { printf '\033[1;33m !  \033[0m' >&2; msg "$@" >&2; }
die()  { printf '\033[1;31mERR \033[0m' >&2; msg "$@" >&2; exit 1; }

# ---------- утилиты окружения ----------
ensure_root() { [ "$(id -u)" = "0" ] || die err_need_root; }

LOCK_FILE="/run/awgram-setup.lock"
acquire_lock() { # защита от параллельных запусков; вызывать после ensure_root
  command -v flock >/dev/null 2>&1 || return 0
  # фигурные скобки: 2>/dev/null должен действовать только на exec,
  # иначе редирект stderr останется у шелла навсегда
  { exec 9>"$LOCK_FILE"; } 2>/dev/null || return 0
  flock -n 9 || die err_locked "$LOCK_FILE"
}

init_tty() {
  if [ -t 0 ]; then TTY_IN="/dev/stdin"
  elif [ -r /dev/tty ] && [ -w /dev/tty ]; then TTY_IN="/dev/tty"
  else TTY_IN=""
  fi
}

choose_language() {
  [ -n "$UI_LANG" ] && return 0
  if [ -f "$SETUP_CONF" ]; then
    UI_LANG="$(sed -n 's/^LANG=//p' "$SETUP_CONF" | head -1)"
    [ -n "$UI_LANG" ] && return 0
  fi
  if [ "$ASSUME_YES" = 1 ] || [ -z "$TTY_IN" ]; then UI_LANG="en"; return 0; fi
  printf '1) Русский  2) English\nЯзык / Language [1/2]: ' >&2
  local a=""; IFS= read -r a <"$TTY_IN" || true
  case "$a" in 2*|[eE]*) UI_LANG="en" ;; *) UI_LANG="ru" ;; esac
}

detect_os() {
  [ -r /etc/os-release ] || die err_os
  # shellcheck disable=SC1091
  . /etc/os-release
  case " ${ID:-} ${ID_LIKE:-} " in
    *" debian "*|*" ubuntu "*) PKG="apt" ;;
    *" rhel "*|*" fedora "*|*" centos "*)
      if command -v dnf >/dev/null 2>&1; then PKG="dnf"; else PKG="yum"; fi ;;
    *) die err_os ;;
  esac
}

detect_arch() {
  case "$(uname -m)" in
    x86_64)  ARCH="amd64" ;;
    aarch64) ARCH="arm64" ;;
    *) die err_arch "$(uname -m)" ;;
  esac
}

is_systemd() { [ "$NO_SYSTEMD" != 1 ] && command -v systemctl >/dev/null 2>&1; }

ask() { # $1=msg-ключ, $2=default; stdout=ответ
  local key="$1" def="${2:-}" ans=""
  if [ "$ASSUME_YES" = 1 ] || [ -z "$TTY_IN" ]; then
    [ -n "$def" ] && { printf '%s\n' "$def"; return 0; }
    die err_no_tty
  fi
  msg "$key" >&2
  if [ -n "$def" ]; then printf '  [%s]: ' "$def" >&2; else printf '  : ' >&2; fi
  IFS= read -r ans <"$TTY_IN" || true
  printf '%s\n' "${ans:-$def}"
}

ask_secret() { # $1=msg-ключ; stdout=ответ (ввод скрыт)
  local key="$1" ans=""
  if [ "$ASSUME_YES" = 1 ] || [ -z "$TTY_IN" ]; then die err_no_tty; fi
  msg "$key" >&2; printf '  : ' >&2
  IFS= read -rs ans <"$TTY_IN" || true
  printf '\n' >&2
  printf '%s\n' "$ans"
}

confirm() { # 0=да; --yes → всегда да
  [ "$ASSUME_YES" = 1 ] && return 0
  [ -z "$TTY_IN" ] && return 1
  msg "$@" >&2; printf '  %s ' "$(msg yn)" >&2
  local a=""; IFS= read -r a <"$TTY_IN" || true
  case "$a" in [yYдД]*) return 0 ;; *) return 1 ;; esac
}

validate_admins() { [[ "$ADMINS" =~ ^[0-9]+(,[0-9]+)*$ ]]; }

validate_path() { # $1=путь; 0 если безопасен для set_toml/конфига
  case "$1" in
    *'|'*|*'"'*|*'&'*|*[\\]*|*$'\n'*) return 1 ;;
    *) return 0 ;;
  esac
}

validate_token() { [[ "$TOKEN" =~ ^[A-Za-z0-9:_-]+$ ]]; }

validate_abs() { case "$1" in /*) return 0 ;; *) return 1 ;; esac; }

version_lt() { # 0, если $1 строго меньше $2 по компонентам (6.3.9 < 6.3.10, 6.9.0 < 6.10.0)
  local first
  [ -n "$1" ] && [ -n "$2" ] || return 1 # пустой операнд — не версия
  [ "$1" != "$2" ] || return 1
  first="$(printf '%s\n%s\n' "$1" "$2" | sort -V)"
  [ "${first%%$'\n'*}" = "$1" ]
}

default_manage_script() { # stdout=путь manage-скрипта по умолчанию
  # Указатель рабочей папки инсталлера (v6.8.0, --conf-dir) читаем с теми же
  # требованиями, что и сам manage: обычный файл root, закрытый для записи
  # группе и другим, одна строка с абсолютным путём к существующему каталогу.
  # Не подошёл — прежний путь: на сервере без --conf-dir указателя нет.
  local f="$AWG_DIR_POINTER" d="" n
  if [ -f "$f" ] && [ ! -L "$f" ] \
     && [ -z "$(find "$f" -maxdepth 0 \( ! -user root -o -perm /022 \) 2>/dev/null)" ]; then
    n="$(wc -l < "$f" 2>/dev/null)" || n=2
    if [ "${n// /}" -le 1 ]; then
      IFS= read -r d < "$f" || true
      if [[ "$d" =~ ^/[A-Za-z0-9._/-]+$ ]] && [[ "$d" != */ ]] && [ -d "$d" ] && [ ! -L "$d" ]; then
        printf '%s\n' "$d/manage_amneziawg.sh"
        return 0
      fi
    fi
  fi
  printf '%s\n' "/root/awg/manage_amneziawg.sh"
}

validate_script_path() { # полная проверка MANAGE_SCRIPT; die при нарушении
  validate_path "$MANAGE_SCRIPT" || die err_bad_path "$MANAGE_SCRIPT"
  validate_abs "$MANAGE_SCRIPT" || die err_path_not_abs "$MANAGE_SCRIPT"
  # в sudoers пробел отделяет команду от аргументов — путь с пробелом
  # проходит visudo -c, но даёт не то правило (команда + фикс. аргумент)
  if [ "$MODE" = "hardened" ]; then
    case "$MANAGE_SCRIPT" in *[[:space:]]*) die err_space_path "$MANAGE_SCRIPT" ;; esac
  fi
  [ -f "$MANAGE_SCRIPT" ] || warn warn_no_script "$MANAGE_SCRIPT"
}

check_script_perms() { # sudoers даёт root-запуск скрипта — он не должен быть писуем не-root
  [ -f "$MANAGE_SCRIPT" ] || return 0
  if [ -n "$(find "$MANAGE_SCRIPT" -maxdepth 0 \( ! -user root -o -perm /022 \) 2>/dev/null)" ]; then
    warn warn_script_perms "$MANAGE_SCRIPT" "$MANAGE_SCRIPT" "$MANAGE_SCRIPT"
  fi
}

load_setup_conf() {
  [ -f "$SETUP_CONF" ] || return 0
  local v
  v="$(sed -n 's/^LANG=//p' "$SETUP_CONF" | head -1)";           [ -n "$UI_LANG" ] || UI_LANG="$v"
  v="$(sed -n 's/^MODE=//p' "$SETUP_CONF" | head -1)";           PREV_MODE="$v"; [ -n "$MODE" ] || MODE="$v"
  v="$(sed -n 's/^VERSION=//p' "$SETUP_CONF" | head -1)";        INSTALLED_VERSION="$v"
  v="$(sed -n 's/^CHANNEL=//p' "$SETUP_CONF" | head -1)"
  case "$v" in stable|rc) [ -n "$CHANNEL" ] || CHANNEL="$v" ;; esac
  v="$(sed -n 's/^MANAGE_SCRIPT=//p' "$SETUP_CONF" | head -1)";  [ -n "$MANAGE_SCRIPT" ] || MANAGE_SCRIPT="$v"
  v="$(sed -n 's/^CLIENTS_DIR=//p' "$SETUP_CONF" | head -1)";    [ -n "$CLIENTS_DIR" ] || CLIENTS_DIR="$v"
}

save_setup_conf() {
  mkdir -p "$CFG_DIR"
  cat > "$SETUP_CONF" <<EOF
LANG=$UI_LANG
MODE=$MODE
VERSION=$INSTALLED_VERSION
CHANNEL=${CHANNEL:-stable}
MANAGE_SCRIPT=$MANAGE_SCRIPT
CLIENTS_DIR=$CLIENTS_DIR
EOF
}

ensure_deps() {
  local pkgs=()
  command -v curl >/dev/null 2>&1 || pkgs+=(curl ca-certificates)
  if [ "$MODE" = "hardened" ]; then
    command -v visudo  >/dev/null 2>&1 || pkgs+=(sudo)
    command -v setfacl >/dev/null 2>&1 || pkgs+=(acl)
  fi
  [ "${#pkgs[@]}" -eq 0 ] && return 0
  confirm q_deps "${pkgs[*]}" || die err_deps
  case "$PKG" in
    apt) DEBIAN_FRONTEND=noninteractive apt-get update -qq >&2
         DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${pkgs[@]}" >&2 ;;
    dnf) dnf install -y -q "${pkgs[@]}" >&2 ;;
    yum) yum install -y -q "${pkgs[@]}" >&2 ;;
  esac
}

# ---------- релизы ----------
# общие опции curl: не виснуть на плохой сети, пару повторов на сбой
CURL_BASE=(--connect-timeout 10 --retry 2)

tag_matches_channel() { # $1=тег, $2=канал; 0 = тег допустим для канала
  # канал = минимальный уровень стабильности: rc видит stable+rc;
  # любой другой суффикс (в т.ч. -beta./-alpha.) — никому
  local tag="$1" ch="$2"
  case "$tag" in
    *-rc.*) case "$ch" in rc) return 0 ;; esac ;;
    *-*)    ;;
    *)      return 0 ;;
  esac
  return 1
}

pick_channel_tag() { # $1=канал; stdin=теги по строке (новые сверху); stdout=первый подходящий
  local ch="$1" t
  while IFS= read -r t; do
    if tag_matches_channel "$t" "$ch"; then printf '%s\n' "$t"; return 0; fi
  done
  return 1
}

fetch_latest_tag() { # $1=канал (пусто → stable)
  local ch="${1:-stable}" tag
  if [ "$ch" = "stable" ]; then
    # /releases/latest игнорирует prerelease — прежнее поведение без изменений
    tag="$(curl -fsSL "${CURL_BASE[@]}" --max-time 30 "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null \
          | grep -o '"tag_name": *"[^"]*"' | head -1 | cut -d'"' -f4)" || true
  else
    # список отсортирован по дате создания (новые сверху) — берём первый тег,
    # проходящий фильтр канала; prerelease-поле API не нужно, фильтр по суффиксу
    tag="$(curl -fsSL "${CURL_BASE[@]}" --max-time 30 "https://api.github.com/repos/$REPO/releases?per_page=30" 2>/dev/null \
          | grep -o '"tag_name": *"[^"]*"' | cut -d'"' -f4 | pick_channel_tag "$ch")" || true
  fi
  [ -n "$tag" ] || die err_latest "$REPO"
  printf '%s\n' "$tag"
}

fetch_binary() { # $1=tag; вызывающий обязан выставить TMPD="$(mktemp -d)" ДО вызова
                  # (fetch_binary обычно вызывается в $()-подоболочке — mktemp
                  # внутри неё не был бы виден вызывающему для очистки через trap)
                  # stdout=путь staged-файла
  local tag="$1" url
  if [ -n "$BINARY_FILE" ]; then
    [ -f "$BINARY_FILE" ] || die err_no_file "$BINARY_FILE"
    cp "$BINARY_FILE" "$TMPD/awgram-linux-$ARCH"
  else
    url="https://github.com/$REPO/releases/download/$tag/awgram-linux-$ARCH"
    info dl_binary "$url"
    curl -fSL "${CURL_BASE[@]}" --max-time 600 --progress-bar -o "$TMPD/awgram-linux-$ARCH" "$url" >&2 || die err_download "$url"
    curl -fsSL "${CURL_BASE[@]}" --max-time 30 -o "$TMPD/awgram-linux-$ARCH.sha256" "$url.sha256" || die err_download "$url.sha256"
    (cd "$TMPD" && sha256sum -c "awgram-linux-$ARCH.sha256" >/dev/null 2>&1) || die err_sha
  fi
  printf '%s\n' "$TMPD/awgram-linux-$ARCH"
}

install_binary() { # $1=staged
  [ -f "$BIN_PATH" ] && cp -f "$BIN_PATH" "$BIN_PATH.bak"
  install -m 755 "$1" "$BIN_PATH.new"
  mv -f "$BIN_PATH.new" "$BIN_PATH"
}

# ---------- конфигурация ----------
write_env_token() {
  mkdir -p "$CFG_DIR"
  ( umask 077; printf 'AWGRAM_TOKEN=%s\n' "$TOKEN" > "$ENV_FILE" )
  chmod 600 "$ENV_FILE"
}

write_config() {
  mkdir -p "$CFG_DIR"
  # переустановка перегенерирует конфиг с нуля — ручные правки сохраняем в .bak
  [ -f "$CFG_FILE" ] && cp -f "$CFG_FILE" "$CFG_FILE.bak"
  local sudo_prefix="" state_file="$CFG_DIR/state.json"
  if [ "$MODE" = "hardened" ]; then
    sudo_prefix="sudo"
    state_file="$STATE_DIR/state.json"
  fi
  cat > "$CFG_FILE" <<EOF
# Сгенерировано awgram-setup / Generated by awgram-setup
bot_token     = ""                              # токен в $ENV_FILE (AWGRAM_TOKEN) / token lives in $ENV_FILE
admin_ids     = [${ADMINS//,/, }]
manage_script = "$MANAGE_SCRIPT"
clients_dir   = "$CLIENTS_DIR"
sudo_prefix   = "$sudo_prefix"
op_timeout_secs = 60
state_file = "$state_file"
db_path = "$STATE_DIR/awgram.db"
EOF
  chmod 640 "$CFG_FILE"
}

install_unit() {
  local user_line=""
  [ "$MODE" = "hardened" ] && user_line="User=$SVC_USER"
  cat > "$UNIT_FILE" <<EOF
[Unit]
Description=awgram — Telegram bot for AmneziaWG
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
${user_line}
ExecStart=$BIN_PATH
Environment=AWGRAM_CONFIG=$CFG_FILE
EnvironmentFile=-$ENV_FILE
Restart=on-failure
RestartSec=5
NoNewPrivileges=false

[Install]
WantedBy=multi-user.target
EOF
}

wait_active() {
  # Type=simple становится active сразу после exec — бот с неверным токеном
  # живёт 1-2с и падает, разовая проверка is-active даёт ложный успех (и в
  # cmd_update по ней пропускался бы откат). Успех = 3с подряд active и ни
  # одного авторестарта с момента запуска (NRestarts сбрасывается при
  # ручном start/restart, авторестарты Restart=on-failure его увеличивают).
  local ok=0 nr
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    sleep 1
    if systemctl is-active --quiet awgram; then ok=$((ok+1)); else ok=0; fi
    if [ "$ok" -ge 3 ]; then
      nr="$(systemctl show -p NRestarts --value awgram 2>/dev/null)" || nr=""
      [ "${nr:-0}" = "0" ] && return 0
      return 1
    fi
  done
  return 1
}

start_service() {
  if ! is_systemd; then warn warn_no_systemd; return 0; fi
  systemctl daemon-reload
  systemctl enable --now awgram >/dev/null 2>&1 || true
  if wait_active; then info svc_ok; return 0; fi
  warn svc_failed
  journalctl -u awgram -n 20 --no-pager >&2 || true
  return 1
}

fetch_setup_to_new() { # $1=git-ref; скачивает install.sh этой ревизии в $SETUP_PATH.new
  # для тега сначала ассет релиза (не тратит rate-limit raw/API);
  # raw-fallback покрывает старые релизы без ассета install.sh
  if [ "$1" != "main" ]; then
    curl -fsSL "${CURL_BASE[@]}" --max-time 60 \
      "https://github.com/$REPO/releases/download/$1/install.sh" -o "$SETUP_PATH.new" 2>/dev/null \
      && return 0
  fi
  curl -fsSL "${CURL_BASE[@]}" --max-time 60 \
    "https://raw.githubusercontent.com/$REPO/$1/install.sh" -o "$SETUP_PATH.new" 2>/dev/null
}

update_setup_script() { # $1=тег релиза ("local"/пусто → main); при неудаче только warn
  local ref="${1:-}"
  { [ -n "$ref" ] && [ "$ref" != "local" ]; } || ref="main"
  # setup-скрипт берём той же версии, что и бинарник (иначе при --version
  # возможен рассинхрон); fallback — main
  if fetch_setup_to_new "$ref" || { [ "$ref" != "main" ] && fetch_setup_to_new "main"; }; then
    if install -m 755 "$SETUP_PATH.new" "$SETUP_PATH"; then
      rm -f "$SETUP_PATH.new"
      return 0
    fi
  fi
  rm -f "$SETUP_PATH.new"
  warn warn_self
}

self_install() {
  local src="${BASH_SOURCE[0]:-}"
  if [ -n "$src" ] && [ -f "$src" ]; then
    [ "$src" -ef "$SETUP_PATH" ] 2>/dev/null || install -m 755 "$src" "$SETUP_PATH"
  else
    update_setup_script "$INSTALLED_VERSION"
  fi
}

summary() {
  info done_install "$INSTALLED_VERSION" "$MODE"
  info sum_paths "$CFG_FILE" "$ENV_FILE"
}

cmd_install() {
  [ -n "$TOKEN" ] || TOKEN="${AWGRAM_TOKEN:-}"
  ensure_root; acquire_lock; init_tty; choose_language; detect_os; detect_arch
  # повторная установка
  if [ -f "$SETUP_CONF" ] && [ -x "$BIN_PATH" ]; then
    if [ "$ASSUME_YES" != 1 ] && [ -n "$TTY_IN" ]; then
      msg q_existing >&2; printf '  [1/2/3]: ' >&2
      local a=""; IFS= read -r a <"$TTY_IN" || true
      case "$a" in
        1) cmd_update; return 0 ;;
        2) load_setup_conf ;;
        *) return 0 ;;
      esac
    else
      load_setup_conf
    fi
  fi
  # параметры
  if [ -z "$MODE" ]; then
    local m; m="$(ask q_mode "1")"
    case "$m" in 2*|h*) MODE="hardened" ;; *) MODE="root" ;; esac
  fi
  case "$MODE" in root|hardened) ;; *) die err_mode "$MODE" ;; esac
  ensure_deps
  # токен обязателен только если ещё не задан и не сохранён с прошлой установки
  # (--yes-переустановка без --token не должна требовать его повторно)
  if [ -z "$TOKEN" ] && [ ! -s "$ENV_FILE" ]; then
    TOKEN="$(ask_secret q_token)"
    [ -n "$TOKEN" ] || die err_token
  fi
  [ -z "$TOKEN" ] || validate_token || die err_bad_token
  # admin_ids хранятся только в config.toml — при переустановке без --admins
  # берём их оттуда, а не требуем заново (симметрично токену из env-файла)
  if [ -z "$ADMINS" ] && [ -f "$CFG_FILE" ]; then
    ADMINS="$(sed -n 's/^admin_ids[[:space:]]*=[[:space:]]*\[\(.*\)\].*/\1/p' "$CFG_FILE" | head -1 | tr -d '[:space:]')"
  fi
  [ -n "$ADMINS" ] || ADMINS="$(ask q_admins "")"
  validate_admins || die err_admins
  [ -n "$MANAGE_SCRIPT" ] || MANAGE_SCRIPT="$(ask q_script "$(default_manage_script)")"
  validate_script_path
  [ -n "$CLIENTS_DIR" ] || CLIENTS_DIR="$(dirname "$MANAGE_SCRIPT")"
  validate_path "$CLIENTS_DIR" || die err_bad_path "$CLIENTS_DIR"
  validate_abs "$CLIENTS_DIR" || die err_path_not_abs "$CLIENTS_DIR"
  # бинарник
  local tag staged
  if [ -n "$PIN_VERSION" ]; then tag="$PIN_VERSION"
  elif [ -n "$BINARY_FILE" ]; then tag="local"
  else tag="$(fetch_latest_tag "${CHANNEL:-stable}")"; fi
  TMPD="$(mktemp -d)"
  staged="$(fetch_binary "$tag")"
  install_binary "$staged"
  # конфигурация и запуск
  write_config
  [ -z "$TOKEN" ] || write_env_token
  if [ "$MODE" = "hardened" ]; then
    setup_hardened
  else
    # в hardened каталог создаёт setup_hardened (с owner=awgram); здесь — root-режим
    install -d -m 750 "$STATE_DIR"
    rm -f "$SUDOERS_FILE"
  fi
  # STATE_DIR уже существует (создан выше) — до первого старта сервиса
  migrate_state
  install_unit
  INSTALLED_VERSION="$tag"
  save_setup_conf
  self_install
  start_service || exit 1
  summary
}

# ---------- help ----------
help_ru() {
  cat <<'EOF'
awgram-setup — установка и управление awgram (Telegram-бот для AmneziaWG)

Использование:
  install.sh | awgram-setup [КОМАНДА] [ФЛАГИ]

Команды:
  install     установить бота (по умолчанию; интерактивно или флагами)
  update      обновить бинарник до последнего релиза (и сам awgram-setup)
  config      изменить параметры: токен, admin_ids, путь к manage-скрипту
  status      версия, состояние сервиса, режим, пути
  uninstall   удалить бота (конфиг — с подтверждением или --purge)
  help [cmd]  эта справка или справка по команде (то же: КОМАНДА --help)

Флаги (install; для config действуют --token/--admins/--script-path):
  --lang ru|en          язык интерфейса (сохраняется)
  --mode root|hardened  режим сервиса: от root или отдельный пользователь+sudoers
  --token TOKEN         токен бота от @BotFather (пишется в /etc/awgram/env)
  --admins 1,2,3        Telegram ID администраторов через запятую
  --script-path PATH    путь к manage_amneziawg.sh (по умолчанию — в папке из
                        /etc/amneziawg-installer.dir, иначе /root/awg/manage_amneziawg.sh)
  --clients-dir PATH    каталог client-конфигов (по умолчанию каталог manage-скрипта)
  --version vX.Y.Z      установить конкретный релиз вместо последнего (канал не меняет)
  --channel stable|rc   канал обновлений, доступен с v0.7.0 (запоминается); канал rc
                        видит и стабильные релизы; вернуться: update --channel stable
  --yes | -y            без вопросов (для автоматизации; недостающий параметр — ошибка)
  --purge               (uninstall) удалить также конфиг и состояние

Токен можно передать переменной окружения AWGRAM_TOKEN вместо --token —
так он не попадает в историю shell и не виден в ps.

Примеры:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
  curl -fsSL ... | bash -s -- install --lang ru --mode hardened --token 'X' --admins 1 --yes
  awgram-setup config --admins 1,2
  awgram-setup update --channel rc
EOF
}
help_en() {
  cat <<'EOF'
awgram-setup — install and manage awgram (Telegram bot for AmneziaWG)

Usage:
  install.sh | awgram-setup [COMMAND] [FLAGS]

Commands:
  install     install the bot (default; interactive or via flags)
  update      update the binary to the latest release (and awgram-setup itself)
  config      change settings: token, admin_ids, manage-script path
  status      version, service state, mode, paths
  uninstall   remove the bot (config removed only with confirmation or --purge)
  help [cmd]  this help or per-command help (same as COMMAND --help)

Flags (install; config accepts --token/--admins/--script-path):
  --lang ru|en          interface language (persisted)
  --mode root|hardened  service mode: run as root or dedicated user + sudoers
  --token TOKEN         bot token from @BotFather (written to /etc/awgram/env)
  --admins 1,2,3        comma-separated Telegram admin IDs
  --script-path PATH    path to manage_amneziawg.sh (default: the directory from
                        /etc/amneziawg-installer.dir, else /root/awg/manage_amneziawg.sh)
  --clients-dir PATH    client-config dir (default: the manage-script directory)
  --version vX.Y.Z      install a specific release instead of the latest (does not change the channel)
  --channel stable|rc   update channel, available since v0.7.0 (sticky); the rc
                        channel also sees stable releases; to return: update --channel stable
  --yes | -y            no questions (for automation; a missing parameter is an error)
  --purge               (uninstall) also remove config and state

The token can be passed via the AWGRAM_TOKEN environment variable instead of
--token — it then stays out of shell history and ps output.

Examples:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
  curl -fsSL ... | bash -s -- install --lang en --mode hardened --token 'X' --admins 1 --yes
  awgram-setup config --admins 1,2
  awgram-setup update --channel rc
EOF
}

# Справка по одной команде: $1 = install|update|config|status|uninstall|help.
help_topic_ru() {
  case "$1" in
    install) cat <<'EOF'
awgram-setup install — установить бота или перенастроить уже установленного

Использование:
  install.sh | awgram-setup [install] [ФЛАГИ]

Команда по умолчанию. Без флагов задаёт вопросы: язык, режим сервиса, токен,
ID администраторов, путь к manage-скрипту. Скачивает бинарник последнего
релиза (с проверкой sha256), пишет /etc/awgram/config.toml и токен в
/etc/awgram/env, ставит сервис awgram и сам awgram-setup. Нужен root.

Поверх существующей установки: в терминале — выбор «обновить / перенастроить /
выйти»; с --yes — перенастройка. Сохранённые токен и admin_ids повторно не
спрашиваются, прежний config.toml остаётся рядом как config.toml.bak.

Флаги:
  --lang ru|en          язык интерфейса (сохраняется)
  --mode root|hardened  режим сервиса: от root или отдельный пользователь+sudoers
  --token TOKEN         токен бота от @BotFather; безопаснее — переменной
                        окружения AWGRAM_TOKEN (не виден в ps и истории shell)
  --admins 1,2,3        Telegram ID администраторов через запятую
  --script-path PATH    путь к manage_amneziawg.sh (по умолчанию — в папке из
                        /etc/amneziawg-installer.dir, иначе /root/awg/manage_amneziawg.sh)
  --clients-dir PATH    каталог client-конфигов (по умолчанию каталог manage-скрипта)
  --version vX.Y.Z      конкретный релиз вместо последнего (канал не меняет)
  --channel stable|rc   канал обновлений (запоминается)
  --yes | -y            без вопросов; недостающий параметр — ошибка

Примеры:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
  curl -fsSL ... | bash -s -- install --lang ru --mode hardened --token 'X' --admins 1 --yes
  awgram-setup install --mode root --yes      # сменить режим, остальное сохранить
EOF
      ;;
    update) cat <<'EOF'
awgram-setup update — обновить бинарник и сам awgram-setup

Использование:
  awgram-setup update [--channel stable|rc] [--version vX.Y.Z]

Скачивает последний релиз выбранного канала (с проверкой sha256), заменяет
бинарник и перезапускает сервис. Если сервис на новой версии не поднялся,
возвращает прежний бинарник и завершается с ошибкой. Конфиг, токен и данные
бота не трогает. Нужен root.

Флаги:
  --channel stable|rc   канал обновлений (запоминается); канал rc видит и
                        стабильные релизы; вернуться: update --channel stable
  --version vX.Y.Z      поставить конкретный релиз, в том числе более старый
                        (канал не меняет)

Примеры:
  awgram-setup update
  awgram-setup update --channel rc
  awgram-setup update --version v0.13.0
EOF
      ;;
    config) cat <<'EOF'
awgram-setup config — изменить параметры установленного бота

Использование:
  awgram-setup config [--token TOKEN] [--admins 1,2,3] [--script-path PATH]

Без флагов открывает меню: токен, admin_ids, путь к manage-скрипту, показ
текущих значений. С флагами меняет названные параметры без вопросов. После
изменения предлагает перезапустить сервис (с --yes перезапускает сам).
Прежний config.toml остаётся как config.toml.bak. Нужен root.

Флаги:
  --token TOKEN         новый токен (или переменная окружения AWGRAM_TOKEN)
  --admins 1,2,3        новый список Telegram ID администраторов
  --script-path PATH    новый путь к manage_amneziawg.sh; в режиме hardened
                        заодно перевыпускается правило sudoers
  --yes | -y            не спрашивать о перезапуске

Режим сервиса и каталог клиентов меняет install (см. help install).

Примеры:
  awgram-setup config
  awgram-setup config --admins 1,2 --yes
EOF
      ;;
    status) cat <<'EOF'
awgram-setup status — показать состояние установки

Использование:
  awgram-setup status

Печатает установленную версию и последний релиз канала, состояние сервиса,
режим (root/hardened), канал обновлений и текущие настройки из config.toml
(токен — только «задан / не задан»). Ничего не меняет. Настройки видны при
запуске от root: config.toml закрыт для остальных.
EOF
      ;;
    uninstall) cat <<'EOF'
awgram-setup uninstall — удалить бота

Использование:
  awgram-setup uninstall [--purge] [--yes]

Удаляет:
  - сервис awgram (останавливает, отключает, убирает unit-файл);
  - бинарник /usr/local/bin/awgram и его копию .bak;
  - правило /etc/sudoers.d/awgram и пользователя awgram (режим hardened);
  - сам awgram-setup.

Конфиг, токен и данные бота (/etc/awgram, /var/lib/awgram):
  - в терминале — отдельный вопрос;
  - с --purge — удаляются без вопроса;
  - с --yes без --purge — остаются: повторная установка возьмёт из них
    токен и admin_ids.

Не трогает: AmneziaWG, клиентов и их конфиги, бэкапы бота в
<каталог клиентов>/backups/awgram, ACL на каталоге клиентов и его
родительских каталогах.

Флаги:
  --purge               удалить также конфиг, токен и данные бота
  --yes | -y            без вопросов (без терминала обязателен: иначе
                        удаление не подтвердить и ничего не удалится)

Нужен root. Если awgram-setup уже нет:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash -s -- uninstall

Примеры:
  awgram-setup uninstall                  # с вопросами
  awgram-setup uninstall --yes            # удалить, конфиг и данные оставить
  awgram-setup uninstall --yes --purge    # удалить всё
EOF
      ;;
    help) cat <<'EOF'
awgram-setup help — справка

Использование:
  awgram-setup help [КОМАНДА]
  awgram-setup КОМАНДА --help

Без команды — общая справка, с командой (install, update, config, status,
uninstall) — подробности о ней. Язык: --lang ru|en; по умолчанию — язык
установки.
EOF
      ;;
  esac
}
help_topic_en() {
  case "$1" in
    install) cat <<'EOF'
awgram-setup install — install the bot or reconfigure an existing install

Usage:
  install.sh | awgram-setup [install] [FLAGS]

The default command. Without flags it asks for the language, service mode,
token, admin IDs and the manage-script path. It downloads the latest release
binary (sha256-verified), writes /etc/awgram/config.toml and the token to
/etc/awgram/env, and installs the awgram service and awgram-setup itself.
Requires root.

Over an existing install: in a terminal it offers "update / reconfigure /
exit"; with --yes it reconfigures. The saved token and admin_ids are not asked
again, and the previous config.toml is kept next to it as config.toml.bak.

Flags:
  --lang ru|en          interface language (persisted)
  --mode root|hardened  service mode: run as root or dedicated user + sudoers
  --token TOKEN         bot token from @BotFather; safer via the AWGRAM_TOKEN
                        environment variable (stays out of ps and shell history)
  --admins 1,2,3        comma-separated Telegram admin IDs
  --script-path PATH    path to manage_amneziawg.sh (default: the directory from
                        /etc/amneziawg-installer.dir, else /root/awg/manage_amneziawg.sh)
  --clients-dir PATH    client-config dir (default: the manage-script directory)
  --version vX.Y.Z      a specific release instead of the latest (does not change the channel)
  --channel stable|rc   update channel (sticky)
  --yes | -y            no questions; a missing parameter is an error

Examples:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
  curl -fsSL ... | bash -s -- install --lang en --mode hardened --token 'X' --admins 1 --yes
  awgram-setup install --mode root --yes      # switch the mode, keep the rest
EOF
      ;;
    update) cat <<'EOF'
awgram-setup update — update the binary and awgram-setup itself

Usage:
  awgram-setup update [--channel stable|rc] [--version vX.Y.Z]

Downloads the latest release of the selected channel (sha256-verified),
replaces the binary and restarts the service. If the service does not come up
on the new version, the previous binary is put back and the command fails.
The config, the token and the bot's data are left alone. Requires root.

Flags:
  --channel stable|rc   update channel (sticky); the rc channel also sees
                        stable releases; to return: update --channel stable
  --version vX.Y.Z      install a specific release, an older one included
                        (does not change the channel)

Examples:
  awgram-setup update
  awgram-setup update --channel rc
  awgram-setup update --version v0.13.0
EOF
      ;;
    config) cat <<'EOF'
awgram-setup config — change the settings of an installed bot

Usage:
  awgram-setup config [--token TOKEN] [--admins 1,2,3] [--script-path PATH]

Without flags it opens a menu: token, admin_ids, manage-script path, show
current values. With flags it changes the named settings without questions.
After a change it offers to restart the service (with --yes it restarts by
itself). The previous config.toml is kept as config.toml.bak. Requires root.

Flags:
  --token TOKEN         new token (or the AWGRAM_TOKEN environment variable)
  --admins 1,2,3        new list of Telegram admin IDs
  --script-path PATH    new path to manage_amneziawg.sh; in hardened mode the
                        sudoers rule is regenerated too
  --yes | -y            do not ask about the restart

The service mode and the clients dir are changed by install (see help install).

Examples:
  awgram-setup config
  awgram-setup config --admins 1,2 --yes
EOF
      ;;
    status) cat <<'EOF'
awgram-setup status — show the state of the install

Usage:
  awgram-setup status

Prints the installed version and the latest release of the channel, the
service state, the mode (root/hardened), the update channel and the current
settings from config.toml (the token only as "set / not set"). Changes
nothing. The settings are shown when run as root: config.toml is closed to
everyone else.
EOF
      ;;
    uninstall) cat <<'EOF'
awgram-setup uninstall — remove the bot

Usage:
  awgram-setup uninstall [--purge] [--yes]

Removes:
  - the awgram service (stops and disables it, deletes the unit file);
  - the binary /usr/local/bin/awgram and its .bak copy;
  - the /etc/sudoers.d/awgram rule and the awgram user (hardened mode);
  - awgram-setup itself.

Config, token and the bot's data (/etc/awgram, /var/lib/awgram):
  - in a terminal — a separate question;
  - with --purge — removed without asking;
  - with --yes and no --purge — kept: a later install picks up the token
    and admin_ids from them.

Left alone: AmneziaWG, the clients and their configs, the bot's backups in
<clients dir>/backups/awgram, ACLs on the clients dir and its parent
directories.

Flags:
  --purge               also remove the config, the token and the bot's data
  --yes | -y            no questions (required without a terminal: otherwise
                        the removal cannot be confirmed and nothing is removed)

Requires root. If awgram-setup is already gone:
  curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash -s -- uninstall

Examples:
  awgram-setup uninstall                  # with questions
  awgram-setup uninstall --yes            # remove, keep the config and data
  awgram-setup uninstall --yes --purge    # remove everything
EOF
      ;;
    help) cat <<'EOF'
awgram-setup help — help

Usage:
  awgram-setup help [COMMAND]
  awgram-setup COMMAND --help

Without a command — the general help; with one (install, update, config,
status, uninstall) — the details of that command. Language: --lang ru|en; the
default is the language of the install.
EOF
      ;;
  esac
}
cmd_help() {
  # язык: --lang, иначе язык установки; setup.conf читаем без load_setup_conf —
  # справка не должна падать у не-root, которому каталог конфига закрыт
  if [ -z "$UI_LANG" ] && [ -r "$SETUP_CONF" ]; then
    UI_LANG="$(sed -n 's/^LANG=//p' "$SETUP_CONF" 2>/dev/null | head -1)" || UI_LANG=""
  fi
  case "$HELP_TOPIC" in
    "")
      # без выбранного языка печатаем обе версии
      case "$UI_LANG" in
        ru) help_ru ;;
        en) help_en ;;
        *)  help_ru; echo; help_en ;;
      esac ;;
    install|update|config|status|uninstall|help)
      case "$UI_LANG" in
        ru) help_topic_ru "$HELP_TOPIC" ;;
        en) help_topic_en "$HELP_TOPIC" ;;
        *)  help_topic_ru "$HELP_TOPIC"; echo; help_topic_en "$HELP_TOPIC" ;;
      esac ;;
    *) die err_help_topic "$HELP_TOPIC" "$HELP_TOPIC" ;;
  esac
}

# ---------- hardened mode setup ----------
write_sudoers() {
  local tmp; tmp="$(mktemp)"
  printf '%s ALL=(root) NOPASSWD: %s\n' "$SVC_USER" "$MANAGE_SCRIPT" > "$tmp"
  chmod 440 "$tmp"
  visudo -c -f "$tmp" >/dev/null 2>&1 || { rm -f "$tmp"; die err_sudoers; }
  mv -f "$tmp" "$SUDOERS_FILE"
}

migrate_state() { # при смене root<->hardened переносит state.json и передаёт владение БД
  { [ -n "$PREV_MODE" ] && [ "$PREV_MODE" != "$MODE" ]; } || return 0
  local old new
  if [ "$PREV_MODE" = "hardened" ]; then old="$STATE_DIR/state.json"; else old="$CFG_DIR/state.json"; fi
  if [ "$MODE" = "hardened" ]; then new="$STATE_DIR/state.json"; else new="$CFG_DIR/state.json"; fi
  if [ -f "$old" ] && [ ! -e "$new" ]; then
    mv "$old" "$new"
    if [ "$MODE" = "hardened" ]; then chown "$SVC_USER:$SVC_USER" "$new"; else chown root:root "$new"; fi
    info state_migrated "$old" "$new"
  fi
  # БД (db_path) тоже живёт в STATE_DIR; при переходе в hardened существующий
  # файл должен принадлежать awgram, иначе сервис не сможет в него писать;
  # старый root-процесс мог держать БД в режиме WAL, тогда рядом лежат
  # awgram.db-wal/awgram.db-shm (тоже root-owned) — переносим владение на все
  # файлы БД, иначе новый процесс упадёт с EACCES при открытии;
  # при переходе обратно в root ничего не делаем — root читает/пишет всё
  if [ "$MODE" = "hardened" ]; then
    # `[ -f ] && chown` последней командой цикла нельзя: БД ещё нет (бот ни
    # разу не стартовал) — glob не раскрылся, цикл и функция вернули бы 1,
    # и set -e молча оборвал бы установку до записи unit-файла
    for f in "$STATE_DIR"/awgram.db*; do
      [ -f "$f" ] || continue
      chown "$SVC_USER:$SVC_USER" "$f"
    done
  fi
}

# hardened-режим зависит от прав на файлы: сервис читает то, что создал root.
# chmod на существующем файле или каталоге с ACL пересчитывает маску и гасит
# именованные записи — по этой причине инсталлер с v6.3.13 не делает chmod
# после tar (bivlked/amneziawg-installer#256). Поэтому существующие каталоги
# установщик не трогает: режим 700 получает только новый каталог (очищенный
# от унаследованных ACL), а ACL выставляется после — сверху вниз.
make_dir_700() { # $1=каталог; новый каталог получает чистый режим 700; 1 — не удалось создать
  [ -d "$1" ] && return 0
  mkdir -p "$1" 2>/dev/null || return 1
  # Родитель с default ACL навязывает новому каталогу свои записи; для
  # каталога, который обещан как 700, они лишние — снимаем.
  setfacl -b "$1" 2>/dev/null || true
  chmod 700 "$1" 2>/dev/null || true
}

setup_acl() {
  local bd="$CLIENTS_DIR/backups" sub="$CLIENTS_DIR/backups/awgram" p i
  local -a up=()
  if [ -d "$CLIENTS_DIR" ]; then
    # Проход по каталогам выше clients_dir. Без x на любом из них (обычно это
    # /root с режимом 700) сервис не доберётся ни до клиентов, ни до архивов,
    # какие бы ACL ни стояли ниже. Идём сверху вниз: test -x от имени сервиса
    # проверяет весь путь, и пока закрыт внешний каталог, про внутренний не
    # узнать, нужен ли ему свой проход. Где «другие» и так проходят, ничего
    # не нужно; иначе спрашиваем у ядра — так учитываются и режим каталога,
    # и уже выданные ACL.
    p="$CLIENTS_DIR"
    while [ "$p" != "/" ]; do
      p="$(dirname "$p")"
      up+=("$p")
    done
    for ((i=${#up[@]}-1; i>=0; i--)); do
      p="${up[i]}"
      [ -n "$(find "$p" -maxdepth 0 -perm /o=x 2>/dev/null)" ] && continue
      if ! runuser -u "$SVC_USER" -- test -x "$p" 2>/dev/null; then
        if setfacl -m "u:$SVC_USER:x" "$p" 2>/dev/null; then
          info info_acl_parent "$SVC_USER" "$p"
        else
          warn warn_acl_parent "$p" "$SVC_USER" "$SVC_USER" "$p"
        fi
      fi
    done
    # Файлы клиентов: чтение существующих и наследование для новых — как раньше.
    { setfacl -R -m "u:$SVC_USER:rx" "$CLIENTS_DIR" \
        && setfacl -R -d -m "u:$SVC_USER:rx" "$CLIENTS_DIR"; } 2>/dev/null \
      || warn warn_acl_failed "$CLIENTS_DIR" "$CLIENTS_DIR"
  else
    warn warn_no_cdir "$CLIENTS_DIR"
  fi
  # Архивы инсталлера (awg_backup_*.tar.gz): создаёт root, читает бот. С v6.3.13
  # архив рождается под umask 077 без chmod, и права на нём задаёт default ACL
  # этого каталога. rwx, а не rx: после упаковки бот удаляет архив из backups/.
  # g::- и o::- в default обязательны: при default ACL umask не действует, tar
  # создаёт файл с 0666 — на каталоге не 700 архив с ключами ушёл бы в чтение всем.
  if make_dir_700 "$bd"; then
    { setfacl -m "u:$SVC_USER:rwx" "$bd" \
        && setfacl -d -m "u:$SVC_USER:r,g::-,o::-" "$bd"; } 2>/dev/null \
      || warn warn_acl_failed_backups "$bd" "$SVC_USER" "$bd" "$SVC_USER" "$bd"
  else
    warn warn_dir_failed "$bd"
  fi
  # Бандлы бота: пишет и удаляет их сам сервис.
  if make_dir_700 "$sub"; then
    { setfacl -m "u:$SVC_USER:rwx" "$sub" \
        && setfacl -d -m "u:$SVC_USER:rwx" "$sub"; } 2>/dev/null \
      || warn warn_acl_failed_bot "$sub" "$SVC_USER" "$sub" "$SVC_USER" "$sub"
  else
    warn warn_dir_failed "$sub"
  fi
}

warn_if_installer_old() { # архив бэкапа (с v6.3.13) и файлы новых клиентов (с v6.4.1) сервис читает только на свежем инсталлере
  local ver
  [ -f "$MANAGE_SCRIPT" ] || return 0
  # Без конвейера с head: под pipefail SIGPIPE в $() оборвал бы установку;
  # отказ sed тоже не должен прерывать установку — предупреждение не блокирует
  ver="$(sed -n 's/^SCRIPT_VERSION="\([^"]*\)"$/\1/p' "$MANAGE_SCRIPT")" || return 0
  ver="${ver%%$'\n'*}"
  [ -n "$ver" ] || return 0
  version_lt "$ver" "6.3.13" && warn warn_installer_old "$ver"
  version_lt "$ver" "6.4.1" && warn warn_installer_clients_old "$ver"
  return 0
}

setup_hardened() {
  if ! id -u "$SVC_USER" >/dev/null 2>&1; then
    useradd --system --no-create-home --shell /usr/sbin/nologin "$SVC_USER" 2>/dev/null \
      || useradd --system --no-create-home --shell /sbin/nologin "$SVC_USER"
  fi
  # config.toml по умолчанию root:root 640 — User=awgram не сможет его прочитать;
  # state_file (см. write_config) указывает на $STATE_DIR, который должен быть
  # писуем пользователем awgram
  chown "root:$SVC_USER" "$CFG_FILE"
  install -d -o "$SVC_USER" -g "$SVC_USER" -m 750 "$STATE_DIR"
  check_script_perms
  write_sudoers
  setup_acl
  warn_if_installer_old
}

# ---------- заглушки (заменяются задачами 6-8) ----------
cmd_update() {
  ensure_root; acquire_lock; init_tty; load_setup_conf; choose_language; detect_os; detect_arch
  [ -x "$BIN_PATH" ] || die err_not_installed
  local tag staged
  if [ -n "$PIN_VERSION" ]; then tag="$PIN_VERSION"
  elif [ -n "$BINARY_FILE" ]; then tag="local"
  else tag="$(fetch_latest_tag "${CHANNEL:-stable}")"; fi
  if [ "$tag" = "$INSTALLED_VERSION" ] && [ -z "$BINARY_FILE" ] && [ -z "$PIN_VERSION" ]; then
    [ ! -f "$SETUP_CONF" ] || save_setup_conf
    info up_to_date "$tag"; return 0
  fi
  TMPD="$(mktemp -d)"
  staged="$(fetch_binary "$tag")"
  install_binary "$staged"
  if is_systemd; then
    systemctl restart awgram 2>/dev/null || true
    if ! wait_active; then
      warn svc_failed
      journalctl -u awgram -n 20 --no-pager >&2 || true
      if [ -f "$BIN_PATH.bak" ]; then
        warn rollback
        mv -f "$BIN_PATH.bak" "$BIN_PATH"
        systemctl restart awgram 2>/dev/null || true
        if wait_active; then
          die err_update
        else
          die err_update_norollback
        fi
      fi
      die err_update
    fi
  fi
  if [ -f "$SETUP_CONF" ]; then
    INSTALLED_VERSION="$tag"
    save_setup_conf
  fi
  info updated "$tag"
  # самообновление awgram-setup (не критично при отказе)
  update_setup_script "$tag"
}
set_toml() { # $1=ключ, $2=готовое toml-значение (без экранирования | в значении)
  cp -f "$CFG_FILE" "$CFG_FILE.bak"
  sed -i "s|^\($1[[:space:]]*=\).*|\1 $2|" "$CFG_FILE"
}

show_current() {
  msg cfg_current "$CFG_FILE" >&2
  grep -E '^(admin_ids|manage_script|clients_dir|sudo_prefix)' "$CFG_FILE" >&2 || true
  if [ -s "$ENV_FILE" ]; then printf 'token: %s\n' "$(msg token_set)" >&2
  else printf 'token: %s\n' "$(msg token_unset)" >&2; fi
}

maybe_restart() {
  is_systemd || return 0
  confirm q_restart || return 0
  systemctl restart awgram 2>/dev/null || true
  if wait_active; then
    info svc_ok
  else
    warn svc_failed
    journalctl -u awgram -n 20 --no-pager >&2 || true
  fi
}

cmd_config() {
  [ -n "$TOKEN" ] || TOKEN="${AWGRAM_TOKEN:-}"
  # load_setup_conf ниже безусловно подставляет сохранённый MANAGE_SCRIPT,
  # если флаг не передан в этом запуске — поэтому исходное значение флага
  # запоминаем заранее, иначе ветка "смена manage_script" срабатывала бы
  # на КАЖДОМ вызове config (даже --admins-only), лишний раз перегенерируя
  # sudoers и показывая warn_check_acl
  local script_flag="$MANAGE_SCRIPT"
  ensure_root; acquire_lock; init_tty; load_setup_conf; choose_language
  [ -f "$CFG_FILE" ] || die err_not_installed
  local changed=0
  if [ -n "$TOKEN" ]; then
    validate_token || die err_bad_token
    write_env_token; changed=1
  fi
  if [ -n "$ADMINS" ]; then
    validate_admins || die err_admins
    set_toml admin_ids "[${ADMINS//,/, }]"; changed=1
  fi
  if [ -n "$script_flag" ]; then
    validate_script_path
    set_toml manage_script "\"$MANAGE_SCRIPT\""
    save_setup_conf; changed=1
    if [ "$MODE" = "hardened" ]; then
      check_script_perms
      write_sudoers
      warn warn_check_acl "$MANAGE_SCRIPT"
    fi
  fi
  if [ "$changed" = 0 ]; then
    [ -n "$TTY_IN" ] || die err_no_tty
    while true; do
      local c; c="$(ask cfg_menu "5")"
      case "$c" in
        1) TOKEN="$(ask_secret q_token)"; [ -n "$TOKEN" ] || continue
           if validate_token; then write_env_token; changed=1; info cfg_saved
           else warn err_bad_token; fi ;;
        2) ADMINS="$(ask q_admins "")"; validate_admins || { warn err_admins; continue; }
           set_toml admin_ids "[${ADMINS//,/, }]"; changed=1; info cfg_saved ;;
        3) MANAGE_SCRIPT="$(ask q_script "")"; [ -n "$MANAGE_SCRIPT" ] || continue
           validate_path "$MANAGE_SCRIPT" || { warn err_bad_path "$MANAGE_SCRIPT"; continue; }
           validate_abs "$MANAGE_SCRIPT" || { warn err_path_not_abs "$MANAGE_SCRIPT"; continue; }
           if [ "$MODE" = "hardened" ]; then
             case "$MANAGE_SCRIPT" in
               *[[:space:]]*) warn err_space_path "$MANAGE_SCRIPT"; continue ;;
             esac
           fi
           [ -f "$MANAGE_SCRIPT" ] || warn warn_no_script "$MANAGE_SCRIPT"
           set_toml manage_script "\"$MANAGE_SCRIPT\""; save_setup_conf; changed=1
           if [ "$MODE" = "hardened" ]; then
             check_script_perms
             write_sudoers
             warn warn_check_acl "$MANAGE_SCRIPT"
           fi
           info cfg_saved ;;
        4) show_current ;;
        *) break ;;
      esac
    done
  else
    info cfg_saved
  fi
  [ "$changed" = 1 ] && maybe_restart
  return 0
}

cmd_status() {
  init_tty; load_setup_conf; choose_language
  if [ ! -x "$BIN_PATH" ]; then msg st_none >&2; return 0; fi
  local latest svc
  latest="$(fetch_latest_tag "${CHANNEL:-stable}" 2>/dev/null)" || latest=""
  [ -n "$latest" ] || latest="$(msg unknown)"
  if is_systemd; then svc="$(systemctl is-active awgram 2>/dev/null || true)"; else svc="$(msg unknown)"; fi
  msg st_installed "${INSTALLED_VERSION:-$(msg unknown)}" "$latest" >&2
  msg st_service "${svc:-$(msg unknown)}" "${MODE:-$(msg unknown)}" >&2
  msg st_channel "${CHANNEL:-stable}" >&2
  if [ -r "$CFG_FILE" ]; then
    show_current || true
  fi
}

cmd_uninstall() {
  ensure_root; acquire_lock; init_tty; load_setup_conf; choose_language
  confirm q_uninstall || return 0
  if is_systemd; then
    systemctl disable --now awgram >/dev/null 2>&1 || true
  fi
  rm -f "$UNIT_FILE" "$SUDOERS_FILE" "$BIN_PATH" "$BIN_PATH.bak"
  if is_systemd; then
    systemctl daemon-reload || true
  fi
  if id -u "$SVC_USER" >/dev/null 2>&1; then
    userdel "$SVC_USER" 2>/dev/null || true
  fi
  if [ "$PURGE" = 1 ]; then
    rm -rf "$CFG_DIR" "$STATE_DIR"
  elif [ "$ASSUME_YES" != 1 ] && confirm q_purge "$CFG_DIR, $STATE_DIR"; then
    rm -rf "$CFG_DIR" "$STATE_DIR"
  fi
  rm -f "$SETUP_PATH"
  info uninstalled
}

# ---------- парсинг аргументов и диспетчер ----------
main() {
  local help_req=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --lang)        UI_LANG="${2:?--lang}"; shift 2
                     case "$UI_LANG" in ru|en) ;; *) die err_bad_lang "$UI_LANG" ;; esac ;;
      --mode)        MODE="${2:?--mode}"; shift 2 ;;
      --token)       TOKEN="${2:?--token}"; shift 2 ;;
      --admins)      ADMINS="${2:?--admins}"; shift 2 ;;
      --script-path) MANAGE_SCRIPT="${2:?--script-path}"; shift 2 ;;
      --clients-dir) CLIENTS_DIR="${2:?--clients-dir}"; shift 2 ;;
      --version)     PIN_VERSION="${2:?--version}"; shift 2 ;;
      --channel)     CHANNEL="${2:?--channel}"; shift 2
                     case "$CHANNEL" in stable|rc) ;; *) die err_bad_channel "$CHANNEL" ;; esac ;;
      --repo)        REPO="${2:?--repo}"; shift 2 ;;
      --binary-file) BINARY_FILE="${2:?--binary-file}"; shift 2 ;;
      --yes|-y)      ASSUME_YES=1; shift ;;
      --no-systemd)  NO_SYSTEMD=1; shift ;;
      --purge)       PURGE=1; shift ;;
      -h|--help)     help_req=1; shift ;;
      install|update|config|status|uninstall) COMMAND="$1"; shift ;;
      help)          help_req=1; shift
                     # тема — следующий аргумент, если это не флаг (help --lang en)
                     case "${1:-}" in ""|-*) ;; *) HELP_TOPIC="$1"; shift ;; esac ;;
      *)             die err_unknown_arg "$1" "$1" ;;
    esac
  done
  # Справка побеждает команду в любом порядке: `uninstall --help` и
  # `--help uninstall` печатают справку по uninstall и ничего не удаляют.
  if [ "$help_req" = 1 ]; then
    [ -n "$HELP_TOPIC" ] || HELP_TOPIC="$COMMAND"
    COMMAND="help"
  fi
  : "${COMMAND:=install}"
  case "$COMMAND" in
    install)   cmd_install ;;
    update)    cmd_update ;;
    config)    cmd_config ;;
    status)    cmd_status ;;
    uninstall) cmd_uninstall ;;
    help)      cmd_help ;;
  esac
}

main "$@"
