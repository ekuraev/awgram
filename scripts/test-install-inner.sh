#!/usr/bin/env bash
# Выполняется в контейнере от root. Задачи 5-8 добавляют сценарии перед финальным echo.
set -euo pipefail
fail() { echo "FAIL: $*" >&2; exit 1; }

mkdir -p /root/awg
printf '#!/bin/sh\necho ok\n' > /root/awg/manage_amneziawg.sh
chmod +x /root/awg/manage_amneziawg.sh
# клиентский файл, как его оставляет инсталлер: владелец root, режим 600
printf 'key' > /root/awg/alice.conf; chmod 600 /root/awg/alice.conf
printf '#!/bin/sh\necho awgram-stub\n' > /tmp/fakebin; chmod +x /tmp/fakebin

# --- сценарий 1: root install (без сети GitHub, без systemd) ---
bash /repo/install.sh install --yes --lang en --mode root \
  --token TESTTOKEN --admins 1,2 --binary-file /tmp/fakebin --no-systemd
[ -x /usr/local/bin/awgram ] || fail "binary missing"
# cmp/diff отсутствуют в минимальном almalinux:9 — сверяем содержимое через sha256sum (есть в обоих образах)
[ "$(sha256sum < /usr/local/bin/awgram)" = "$(sha256sum < /tmp/fakebin)" ] || fail "binary content"
grep -q '^admin_ids     = \[1, 2\]$' /etc/awgram/config.toml || fail "admins in config"
grep -q '^AWGRAM_TOKEN=TESTTOKEN$' /etc/awgram/env || fail "token in env"
[ "$(stat -c %a /etc/awgram/env)" = "600" ] || fail "env perms"
grep -q '^sudo_prefix   = ""$' /etc/awgram/config.toml || fail "sudo_prefix root"
grep -q '^manage_script = "/root/awg/manage_amneziawg.sh"$' /etc/awgram/config.toml || fail "manage_script"
grep -q '^clients_dir   = "/root/awg"$' /etc/awgram/config.toml || fail "clients_dir default"
[ -x /usr/local/bin/awgram-setup ] || fail "awgram-setup missing"
grep -q '^LANG=en$' /etc/awgram/setup.conf || fail "lang persisted"
grep -q '^MODE=root$' /etc/awgram/setup.conf || fail "mode persisted"
grep -q '^VERSION=local$' /etc/awgram/setup.conf || fail "version persisted"
[ -f /etc/systemd/system/awgram.service ] || fail "unit file"
grep -q '^User=' /etc/systemd/system/awgram.service && fail "root unit must not have User="

# --- сценарий 2: hardened reinstall поверх root-установки ---
# /root — 700, как на настоящем сервере: hardened-режим должен открыть через
# него проход (u:awgram:x), иначе сервис не добирается до /root/awg
chmod 700 /root
hard_out="$(bash /repo/install.sh install --yes --lang en --mode hardened \
  --token T2 --admins 5 --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$hard_out"; fail "hardened install failed"; }
grep -q 'ACL: u:awgram:x on /root —' <<<"$hard_out" || fail "no info line for granted traversal"
id awgram >/dev/null 2>&1 || fail "hardened user"
[ -f /etc/sudoers.d/awgram ] || fail "sudoers file"
visudo -c -f /etc/sudoers.d/awgram >/dev/null || fail "sudoers invalid"
grep -q 'awgram ALL=(root) NOPASSWD: /root/awg/manage_amneziawg.sh' /etc/sudoers.d/awgram || fail "sudoers content"
[ "$(stat -c %a /etc/sudoers.d/awgram)" = "440" ] || fail "sudoers perms"
grep -q '^User=awgram$' /etc/systemd/system/awgram.service || fail "unit User="
grep -q '^sudo_prefix   = "sudo"$' /etc/awgram/config.toml || fail "sudo_prefix hardened"
grep -q '^AWGRAM_TOKEN=T2$' /etc/awgram/env || fail "token updated"
# hardened: сервис проходит /root; на /root/awg — чтение существующих файлов и наследование
su -s /bin/sh awgram -c 'test -x /root' >/dev/null 2>&1 || fail "awgram cannot traverse /root"
grep -qx 'user:awgram:--x' <<<"$(getfacl /root 2>/dev/null)" || fail "acl traversal on /root"
acl_out="$(getfacl /root/awg 2>/dev/null)"
grep -qx 'user:awgram:r-x' <<<"$acl_out" || fail "acl"
grep -qx 'default:user:awgram:r-x' <<<"$acl_out" || fail "default acl"
# запись в getfacl может стоять и с погасшей маской — проверяем реальным чтением
su -s /bin/sh awgram -c 'cat /root/awg/alice.conf' >/dev/null 2>&1 \
  || fail "existing client file unreadable by awgram (ACL mask dead?)"
# --- Critical 1: config/state доступны User=awgram в hardened ---
[ "$(stat -c %U:%G /etc/awgram/config.toml)" = "root:awgram" ] || fail "config.toml owner"
su -s /bin/sh awgram -c 'cat /etc/awgram/config.toml' >/dev/null || fail "config unreadable by awgram"
su -s /bin/sh awgram -c 'touch /var/lib/awgram/state.json' || fail "state dir unwritable"
grep -q '^state_file = "/var/lib/awgram/state.json"$' /etc/awgram/config.toml || fail "state_file hardened path"
# --yes-переустановка без --mode не должна терять hardened
re_out="$(bash /repo/install.sh install --yes \
  --token T3 --admins 7 --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$re_out"; fail "reinstall failed"; }
grep -q 'ACL: u:awgram:x on /root —' <<<"$re_out" && fail "traversal must not be re-granted on reinstall"
grep -q '^MODE=hardened$' /etc/awgram/setup.conf || fail "mode lost on --yes reinstall"
grep -q '^User=awgram$' /etc/systemd/system/awgram.service || fail "unit user lost"
grep -q '^sudo_prefix   = "sudo"$' /etc/awgram/config.toml || fail "sudo_prefix lost"

# --- сценарий 2e: backups/ не существовал до установки — каталог и default ACL
# на нём создаёт setup_acl; архив инсталлера (umask 077, как в v6.3.13) читается
# сервисом и закрыт для остальных ---
acl_bd="$(getfacl /root/awg/backups 2>/dev/null)"
grep -qx 'user:awgram:rwx' <<<"$acl_bd" || fail "acl on backups"
grep -qx 'default:user:awgram:r--' <<<"$acl_bd" || fail "backups/ created without default ACL for awgram"
grep -qx 'default:group::---' <<<"$acl_bd" || fail "default group on backups must be empty"
grep -qx 'default:other::---' <<<"$acl_bd" || fail "default other on backups must be empty"
grep -qx 'other::---' <<<"$acl_bd" || fail "backups/ must be created with mode 700"
grep -qx 'group::---' <<<"$acl_bd" || fail "backups/ must be created without inherited group access"
acl_sub="$(getfacl /root/awg/backups/awgram 2>/dev/null)"
grep -qx 'user:awgram:rwx' <<<"$acl_sub" || fail "acl on backups/awgram"
grep -qx 'default:user:awgram:rwx' <<<"$acl_sub" || fail "default acl on backups/awgram"
( umask 077; tar -czf /root/awg/backups/awg_backup_test.tar.gz -C /root/awg manage_amneziawg.sh )
su -s /bin/sh awgram -c 'cat /root/awg/backups/awg_backup_test.tar.gz' >/dev/null 2>&1 \
  || fail "installer archive unreadable by awgram"
grep -qx 'other::---' <<<"$(getfacl /root/awg/backups/awg_backup_test.tar.gz 2>/dev/null)" \
  || fail "installer archive must not be readable by others"
rm -f /root/awg/backups/awg_backup_test.tar.gz

# --- сценарий 2f: режим существующего backups/ не трогается, default ACL всё равно закрытый ---
rm -rf /root/awg/backups
mkdir -m 755 /root/awg/backups
bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd
acl_bd="$(getfacl /root/awg/backups 2>/dev/null)"
grep -qx 'other::r-x' <<<"$acl_bd" || fail "mode of existing backups/ must not be forced to 700"
grep -qx 'user:awgram:rwx' <<<"$acl_bd" || fail "acl on existing backups"
grep -qx 'default:user:awgram:r--' <<<"$acl_bd" || fail "default acl on existing backups"
grep -qx 'default:group::---' <<<"$acl_bd" || fail "default group on existing backups must be empty"
grep -qx 'default:other::---' <<<"$acl_bd" || fail "default other on existing backups must be empty"
( umask 077; tar -czf /root/awg/backups/awg_backup_755.tar.gz -C /root/awg manage_amneziawg.sh )
grep -qx 'other::---' <<<"$(getfacl /root/awg/backups/awg_backup_755.tar.gz 2>/dev/null)" \
  || fail "archive in a 755 backups/ must not be readable by others"
su -s /bin/sh awgram -c 'cat /root/awg/backups/awg_backup_755.tar.gz' >/dev/null 2>&1 \
  || fail "archive in a 755 backups/ must be readable by awgram"
rm -f /root/awg/backups/awg_backup_755.tar.gz
# возвращаем обычное состояние (свежий backups/ с режимом 700) для следующих сценариев
rm -rf /root/awg/backups
bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd
grep -qx 'other::---' <<<"$(getfacl /root/awg/backups 2>/dev/null)" \
  || fail "fixture restore: backups/ must be back to mode 700"

# --- сценарий 2h: два закрытых родительских каталога — проход выдаётся только внешнему ---
# над каталогом клиентов /t/a/b/c лежат /t/a (700) и /t/a/b (750 root:awgram):
# внутренний сервис и так проходит через группу, отдельная запись ему не нужна;
# повторный запуск ничего не выдаёт
install -d -m 755 /t
install -d -m 700 /t/a
install -d -g awgram -m 750 /t/a/b
install -d -m 755 /t/a/b/c
sed '$d' /repo/install.sh > /tmp/awgram-funcs.sh
walk_out="$(bash -c 'source /tmp/awgram-funcs.sh; SVC_USER=awgram; CLIENTS_DIR=/t/a/b/c; UI_LANG=en; setup_acl' 2>&1)" \
  || { printf '%s\n' "$walk_out"; fail "setup_acl run failed"; }
grep -q 'ACL: u:awgram:x on /t/a —' <<<"$walk_out" || fail "outer restricted ancestor must get traversal"
grep -q 'ACL: u:awgram:x on /t/a/b' <<<"$walk_out" && fail "inner ancestor traversable via group must not get a redundant grant"
walk2_out="$(bash -c 'source /tmp/awgram-funcs.sh; SVC_USER=awgram; CLIENTS_DIR=/t/a/b/c; UI_LANG=en; setup_acl' 2>&1)" \
  || { printf '%s\n' "$walk2_out"; fail "second setup_acl run failed"; }
grep -q 'ACL: u:awgram:x on /t' <<<"$walk2_out" && fail "second setup_acl run must not grant traversal again"
rm -rf /t

# --- сценарий 2g: hardened + инсталлер старше v6.3.13 — предупреждение ---
printf '#!/bin/sh\nSCRIPT_VERSION="6.3.12"\necho ok\n' > /root/awg/manage_amneziawg.sh
chmod +x /root/awg/manage_amneziawg.sh
old_out="$(bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$old_out"; fail "install with the v6.3.12 stub failed"; }
grep -q 'older than v6.3.13' <<<"$old_out" || fail "no warning for installer older than v6.3.13 in hardened mode"
sed -i 's/^SCRIPT_VERSION=.*/SCRIPT_VERSION="6.3.13"/' /root/awg/manage_amneziawg.sh
new_out="$(bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$new_out"; fail "install with the v6.3.13 stub failed"; }
grep -q 'older than v6.3.13' <<<"$new_out" && fail "warning shown for installer v6.3.13"
# v6.3.13–v6.4.0: архив читается, а файлы новых клиентов — нет (до v6.4.1, #437)
grep -q 'older than v6.4.1' <<<"$new_out" || fail "no warning for installer older than v6.4.1 in hardened mode"
sed -i 's/^SCRIPT_VERSION=.*/SCRIPT_VERSION="6.4.1"/' /root/awg/manage_amneziawg.sh
cur_out="$(bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$cur_out"; fail "install with the v6.4.1 stub failed"; }
grep -q 'older than v6' <<<"$cur_out" && fail "installer warning shown for v6.4.1"

# --- сценарий 2j: файлы клиентов в подпапке clients/ (инсталлер v6.6.0,
# --clients-subdir) — повторная установка открывает их сервису ---
mkdir -p /root/awg/clients; chmod 700 /root/awg/clients
printf 'key' > /root/awg/clients/bob.conf; chmod 600 /root/awg/clients/bob.conf
bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd
su -s /bin/sh awgram -c 'cat /root/awg/clients/bob.conf' >/dev/null 2>&1 \
  || fail "2j: client file in clients/ must be readable by awgram after reinstall"
rm -rf /root/awg/clients

# --- сценарий 2i: установщик инсталлера погасил ACL (chmod 700 каталога клиентов,
# chmod 600 файлов) — запись остаётся в getfacl, но не действует; повторная
# установка awgram-setup пересчитывает маску ---
chmod 700 /root/awg
chmod 600 /root/awg/alice.conf
grep -q '^user:awgram:r-x' <<<"$(getfacl /root/awg 2>/dev/null)" \
  || fail "2i precondition: the awgram entry must still be listed after chmod"
grep -qx 'user:awgram:r-x' <<<"$(getfacl /root/awg 2>/dev/null)" \
  && fail "2i: a whole-line match must reject an entry with a dead mask"
su -s /bin/sh awgram -c 'cat /root/awg/alice.conf' >/dev/null 2>&1 \
  && fail "2i: after chmod 700 on clients_dir the client file must be unreadable"
bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd
su -s /bin/sh awgram -c 'cat /root/awg/alice.conf' >/dev/null 2>&1 \
  || fail "2i: reinstall must revive the ACL (client file unreadable by awgram)"

# --- сценарий 2b: --yes-переустановка БЕЗ --admins берёт admin_ids из config.toml ---
echo '# canary-edit' >> /etc/awgram/config.toml
bash /repo/install.sh install --yes --binary-file /tmp/fakebin --no-systemd \
  || fail "--yes reinstall without --admins must succeed"
grep -q '^admin_ids     = \[7\]$' /etc/awgram/config.toml || fail "admins not preserved on reinstall"
# --- сценарий 2c: переустановка бэкапит config.toml (ручные правки не теряются молча) ---
[ -f /etc/awgram/config.toml.bak ] || fail "no config backup on reinstall"
grep -q '^# canary-edit$' /etc/awgram/config.toml.bak || fail "config backup lacks previous content"

# --- сценарий 2d: валидация manage_script для sudoers (hardened) ---
if bash /repo/install.sh install --yes --script-path 'awg/relative.sh' \
     --binary-file /tmp/fakebin --no-systemd >/dev/null 2>&1; then
  fail "relative script path must be rejected"
fi
if bash /repo/install.sh install --yes --script-path '/root/awg/my script.sh' \
     --binary-file /tmp/fakebin --no-systemd >/dev/null 2>&1; then
  fail "script path with spaces must be rejected in hardened"
fi
printf '#!/bin/sh\necho ww\n' > /root/awg/worldwritable.sh; chmod 777 /root/awg/worldwritable.sh
ww_out="$(bash /repo/install.sh install --yes --script-path /root/awg/worldwritable.sh \
  --binary-file /tmp/fakebin --no-systemd 2>&1)" || fail "install with world-writable script must still succeed"
grep -qi 'writable' <<<"$ww_out" || fail "no warning about world-writable manage script"
# восстанавливаем канонический путь для следующих сценариев
bash /repo/install.sh install --yes --script-path /root/awg/manage_amneziawg.sh \
  --binary-file /tmp/fakebin --no-systemd

# --- сценарий 3: update локальным файлом ---
printf '#!/bin/sh\necho v2\n' > /tmp/fakebin2; chmod +x /tmp/fakebin2
/usr/local/bin/awgram-setup update --binary-file /tmp/fakebin2 --yes --no-systemd
[ "$(sha256sum < /usr/local/bin/awgram)" = "$(sha256sum < /tmp/fakebin2)" ] || fail "update binary content"
[ -f /usr/local/bin/awgram.bak ] || fail "update backup"
[ "$(sha256sum < /usr/local/bin/awgram.bak)" = "$(sha256sum < /tmp/fakebin)" ] || fail "backup is previous binary"

# --- сценарий 4: config флагами ---
/usr/local/bin/awgram-setup config --admins 3 --yes --no-systemd
grep -q '^admin_ids     = \[3\]$' /etc/awgram/config.toml || fail "config admins"
[ -f /etc/awgram/config.toml.bak ] || fail "config backup"
/usr/local/bin/awgram-setup config --token NEWTOKEN --yes --no-systemd
grep -q '^AWGRAM_TOKEN=NEWTOKEN$' /etc/awgram/env || fail "config token"
/usr/local/bin/awgram-setup config --script-path /root/awg/manage_amneziawg.sh --yes --no-systemd
grep -q '^manage_script = "/root/awg/manage_amneziawg.sh"$' /etc/awgram/config.toml || fail "config script"

# --- сценарий 5: status (без сети → latest unknown, не падает) ---
# Вывод сначала захватывается в переменную, а не грепается напрямую из пайпа:
# `grep -q` завершается по первому совпадению и закрывает читающий конец, из-за
# чего awgram-setup может словить SIGPIPE на последующей записи (гонка,
# зависящая от буферизации/планировщика) и pipefail пометит шаг как упавший,
# даже если само совпадение было найдено.
status_out="$(/usr/local/bin/awgram-setup status --no-systemd 2>&1)"
grep -qi 'Installed:' <<<"$status_out" || fail "status output"
grep -qi 'hardened' <<<"$status_out" || fail "status mode"

# --- сценарий 5b: переключение hardened→root мигрирует state.json ---
echo '{"canary":1}' > /var/lib/awgram/state.json
chown awgram:awgram /var/lib/awgram/state.json
# предупреждение об инсталлере старше v6.3.13 — только в hardened, в root его нет
sed -i 's/^SCRIPT_VERSION=.*/SCRIPT_VERSION="6.3.12"/' /root/awg/manage_amneziawg.sh
grep -q '^SCRIPT_VERSION="6.3.12"$' /root/awg/manage_amneziawg.sh \
  || fail "5b precondition: stub must carry SCRIPT_VERSION 6.3.12"
root_out="$(bash /repo/install.sh install --yes --mode root --binary-file /tmp/fakebin --no-systemd 2>&1)" \
  || { printf '%s\n' "$root_out"; fail "switch to root mode failed"; }
grep -q 'older than v6.3.13' <<<"$root_out" && fail "installer warning must be hardened-only"
[ -f /etc/awgram/state.json ] || fail "state not migrated to /etc/awgram"
grep -q '"canary":1' /etc/awgram/state.json || fail "migrated state content"
[ ! -e /var/lib/awgram/state.json ] || fail "old state file left behind"
grep -q '^state_file = "/etc/awgram/state.json"$' /etc/awgram/config.toml || fail "state_file not switched to root path"
grep -q '^User=' /etc/systemd/system/awgram.service && fail "User= left in unit after switch to root"
[ ! -e /etc/sudoers.d/awgram ] || fail "sudoers left after switch to root"

# --- сценарий 5c: конкурентный запуск блокируется (flock) ---
exec 9>/run/awgram-setup.lock
flock -n 9 || fail "cannot take test lock"
if bash /repo/install.sh config --admins 9 --yes --no-systemd >/dev/null 2>&1; then
  fail "second run must fail while lock is held"
fi
exec 9>&-
grep -q '^admin_ids     = \[3\]$' /etc/awgram/config.toml || fail "config changed despite lock"

# --- сценарий 5d: help упоминает AWGRAM_TOKEN (передача токена без CLI-флага) ---
# захват в переменную, не пайп в grep -q — см. комментарий к сценарию 5 (SIGPIPE)
help_out="$(bash /repo/install.sh help)"
grep -q 'AWGRAM_TOKEN' <<<"$help_out" || fail "help lacks AWGRAM_TOKEN"
grep -q -- '--channel' <<<"$help_out" || fail "help lacks --channel"

# --- сценарий 5d2: справка по команде (help <cmd>, <cmd> --help) ---
help_un="$(bash /repo/install.sh help uninstall --lang en)"
grep -q -- '--purge' <<<"$help_un" || fail "help uninstall lacks --purge"
grep -q 'backups/awgram' <<<"$help_un" || fail "help uninstall lacks what is left alone"
grep -q 'parent' <<<"$help_un" || fail "help uninstall must mention ACLs on parent dirs"
grep -q 'родительских' <<<"$(bash /repo/install.sh help uninstall --lang ru)" \
  || fail "help uninstall --lang ru must mention parent dirs"
grep -q -- '--channel' <<<"$help_un" && fail "help uninstall must not be the general help"
grep -q 'Удаляет' <<<"$help_un" && fail "help uninstall --lang en must be English only"
# язык установки (setup.conf: LANG=en) без --lang
grep -q 'Удаляет' <<<"$(bash /repo/install.sh help uninstall)" && fail "help must follow the install language"
grep -q 'Удаляет' <<<"$(bash /repo/install.sh help uninstall --lang ru)" || fail "help uninstall --lang ru"
# справка побеждает команду в любом порядке и ничего не удаляет
[ "$(bash /repo/install.sh uninstall --help --lang en)" = "$help_un" ] || fail "uninstall --help differs from help uninstall"
[ "$(bash /repo/install.sh --help uninstall --yes --purge --lang en)" = "$help_un" ] || fail "--help uninstall differs from help uninstall"
[ -x /usr/local/bin/awgram ] || fail "uninstall --help removed the bot"
[ -f /etc/awgram/config.toml ] || fail "uninstall --help removed the config"
for c in install update config status help; do
  out="$(bash /repo/install.sh help "$c" --lang en)"
  grep -q "^awgram-setup $c " <<<"$out" || fail "help $c: wrong topic"
done
if bash /repo/install.sh help nosuchcmd >/dev/null 2>&1; then
  fail "help for an unknown command must fail"
fi

# --- сценарий 5e: невалидный токен отклоняется ---
if bash /repo/install.sh config --token 'bad token!' --yes --no-systemd >/dev/null 2>&1; then
  fail "invalid token must be rejected"
fi

# --- сценарий 6: uninstall --purge ---
/usr/local/bin/awgram-setup uninstall --yes --purge --no-systemd
[ ! -e /usr/local/bin/awgram ] || fail "binary not removed"
[ ! -e /etc/awgram ] || fail "cfg dir not purged"
[ ! -e /var/lib/awgram ] || fail "state dir not purged"
[ ! -e /etc/sudoers.d/awgram ] || fail "sudoers not removed"
[ ! -e /etc/systemd/system/awgram.service ] || fail "unit not removed"
[ ! -e /usr/local/bin/awgram-setup ] || fail "setup not removed"
id awgram >/dev/null 2>&1 && fail "user not removed"

# --- сценарий 7: health-check ловит crash-loop сервиса (fake systemctl) ---
# Бот с плохим токеном живёт 1-2с и падает: is-active успевает вернуть active.
# Фейк: active только на первый вызов is-active, затем activating; NRestarts=2.
mkdir -p /tmp/fake-sysd
echo 1 > /tmp/fake-sysd/alive; echo 2 > /tmp/fake-sysd/nrestarts; rm -f /tmp/fake-sysd/n
cat > /usr/local/bin/systemctl <<'FAKE'
#!/bin/bash
d=/tmp/fake-sysd
case "$*" in
  *is-active*)
    n=$(( $(cat "$d/n" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$d/n"
    [ "$n" -le "$(cat "$d/alive")" ] && exit 0 || exit 3 ;;
  *NRestarts*) cat "$d/nrestarts" ;;
esac
exit 0
FAKE
printf '#!/bin/sh\nexit 0\n' > /usr/local/bin/journalctl
chmod +x /usr/local/bin/systemctl /usr/local/bin/journalctl
if bash /repo/install.sh install --yes --lang en --mode root \
     --token TESTTOKEN --admins 1 --binary-file /tmp/fakebin >/dev/null 2>&1; then
  fail "install must fail when service crash-loops"
fi
# здоровый сервис: install проходит
echo 999 > /tmp/fake-sysd/alive; echo 0 > /tmp/fake-sysd/nrestarts; rm -f /tmp/fake-sysd/n
bash /repo/install.sh install --yes --lang en --mode root \
  --token TESTTOKEN --admins 1 --binary-file /tmp/fakebin >/dev/null 2>&1 \
  || fail "install must succeed when service is stable"
rm -f /usr/local/bin/systemctl /usr/local/bin/journalctl
/usr/local/bin/awgram-setup uninstall --yes --purge --no-systemd
[ ! -e /etc/awgram ] || fail "cleanup after scenario 7"

# --- сценарий 8: юниты канального фильтра и сравнения версий (без сети) ---
# main "$@" — последняя строка install.sh; отрезаем её и сорсим только функции
sed '$d' /repo/install.sh > /tmp/install-funcs.sh
# shellcheck disable=SC1091
source /tmp/install-funcs.sh
version_lt 6.3.12 6.3.13 || fail "version_lt: 6.3.12 < 6.3.13"
version_lt 5.21.0 6.3.13 || fail "version_lt: 5.21.0 < 6.3.13"
version_lt 6.3.9 6.3.10 || fail "version_lt: 6.3.9 < 6.3.10 (числом, не лексикографически)"
version_lt 5.99.0 6.0.0 || fail "version_lt: 5.99.0 < 6.0.0"
version_lt 6.3.13 6.3.13 && fail "version_lt: равные версии — не «меньше»"
version_lt 6.4.0 6.3.13 && fail "version_lt: 6.4.0 не меньше 6.3.13"
version_lt 6.9.0 6.10.0 || fail "version_lt: 6.9.0 < 6.10.0 (числом в среднем компоненте)"
version_lt "" 6.3.13 && fail "version_lt: пустая версия — не «меньше»"
# default_manage_script: указатель рабочей папки инсталлера v6.8.0 (--conf-dir)
mkdir -p /opt/awgtest
dms() { AWG_DIR_POINTER="$1" bash -c 'source /tmp/install-funcs.sh; default_manage_script'; }
[ "$(dms /nonexistent)" = "/root/awg/manage_amneziawg.sh" ] || fail "dms: no pointer -> /root/awg"
printf '/opt/awgtest\n' > /tmp/ptr; chmod 644 /tmp/ptr
[ "$(dms /tmp/ptr)" = "/opt/awgtest/manage_amneziawg.sh" ] || fail "dms: valid pointer"
chmod 666 /tmp/ptr
[ "$(dms /tmp/ptr)" = "/root/awg/manage_amneziawg.sh" ] || fail "dms: world-writable pointer must be ignored"
chmod 644 /tmp/ptr; chown nobody /tmp/ptr
[ "$(dms /tmp/ptr)" = "/root/awg/manage_amneziawg.sh" ] || fail "dms: pointer not owned by root must be ignored"
chown root /tmp/ptr; printf '/opt/awgtest\n/x\n' > /tmp/ptr
[ "$(dms /tmp/ptr)" = "/root/awg/manage_amneziawg.sh" ] || fail "dms: two-line pointer must be ignored"
printf '/opt/nonexistent\n' > /tmp/ptr
[ "$(dms /tmp/ptr)" = "/root/awg/manage_amneziawg.sh" ] || fail "dms: missing directory must be ignored"
rm -rf /tmp/ptr /opt/awgtest
# warn_no_cdir: совет один и в одной строке — повторить установку в hardened-режиме
cdir_out="$(bash -c 'source /tmp/install-funcs.sh; UI_LANG=en; warn warn_no_cdir /nonexistent' 2>&1)"
[ "$(grep -c 'sudo awgram-setup install --mode hardened' <<<"$cdir_out")" = "1" ] \
  || fail "warn_no_cdir must print the reinstall advice exactly once"
tag_matches_channel v0.6.0 stable          || fail "stable tag must match stable"
tag_matches_channel v0.6.0 rc              || fail "stable tag must match rc"
tag_matches_channel v0.7.0-rc.1 stable     && fail "rc tag must not match stable"
tag_matches_channel v0.7.0-rc.1 rc         || fail "rc tag must match rc"
tag_matches_channel v0.7.0-beta.2 rc       && fail "beta tag must not match rc"
tag_matches_channel v0.7.0-alpha.1 rc      && fail "alpha tag must not match rc"
tag_matches_channel v0.7.0-nightly.1 rc    && fail "unknown suffix must match no channel"
tags=$'v0.7.0-beta.2\nv0.7.0-rc.1\nv0.6.0'
[ "$(pick_channel_tag stable <<<"$tags")" = "v0.6.0" ]      || fail "pick stable"
[ "$(pick_channel_tag rc     <<<"$tags")" = "v0.7.0-rc.1" ] || fail "pick rc skips beta tag"
pick_channel_tag rc <<<"v0.1.0-nightly.1" && fail "pick must fail when nothing matches"

# --- сценарий 8b: каналы end-to-end через фейковый curl (без сети) ---
# после сценария 7 всё удалено — ставим заново локальным бинарником
bash /repo/install.sh install --yes --lang en --mode root \
  --token TESTTOKEN --admins 1 --binary-file /tmp/fakebin --no-systemd
printf '#!/bin/sh\necho rc1\n' > /tmp/fakebin3; chmod +x /tmp/fakebin3
sha256sum < /tmp/fakebin3 | cut -d' ' -f1 > /tmp/fakebin3.hash
# фейковый GitHub: /releases/latest → v0.6.0 (stable), /releases → rc.1 сверху;
# бинарники/чек-суммы/install.sh отдаются локально (тот же приём, что fake systemctl)
cat > /usr/local/bin/curl <<'FAKE'
#!/bin/bash
out=""; url=""; prev=""
for a in "$@"; do
  [ "$prev" = "-o" ] && out="$a"
  case "$a" in http*) url="$a" ;; esac
  prev="$a"
done
emit() { if [ -n "$out" ]; then cat > "$out"; else cat; fi; }
case "$url" in
  *api.github.com*releases/latest*) printf '{"tag_name": "v0.6.0"}\n' | emit ;;
  *api.github.com*per_page*) printf '[{"tag_name": "v0.7.0-rc.1"},{"tag_name": "v0.6.0"}]\n' | emit ;;
  *.sha256) f="${url##*/}"; printf '%s  %s\n' "$(cat /tmp/fakebin3.hash)" "${f%.sha256}" | emit ;;
  *awgram-linux-*) emit < /tmp/fakebin3 ;;
  *install.sh) emit < /repo/install.sh ;;
  *) exit 22 ;;
esac
FAKE
chmod +x /usr/local/bin/curl
# переход на rc-канал: резолвится v0.7.0-rc.1, канал персистится
/usr/local/bin/awgram-setup update --channel rc --yes --no-systemd
grep -q '^CHANNEL=rc$' /etc/awgram/setup.conf || fail "channel not persisted"
grep -q '^VERSION=v0.7.0-rc.1$' /etc/awgram/setup.conf || fail "rc version not installed"
[ "$(sha256sum < /usr/local/bin/awgram)" = "$(sha256sum < /tmp/fakebin3)" ] || fail "rc binary content"
# обычный update следует сохранённому каналу (rc.1 уже стоит → up to date)
upd_out="$(/usr/local/bin/awgram-setup update --yes --no-systemd 2>&1)"
grep -q 'v0.7.0-rc.1' <<<"$upd_out" || fail "sticky channel must resolve rc tag"
grep -q '^VERSION=v0.7.0-rc.1$' /etc/awgram/setup.conf || fail "sticky update must stay on rc"
# неизвестный канал (в т.ч. упразднённые beta/alpha) отклоняется валидацией флага
/usr/local/bin/awgram-setup update --channel beta --yes --no-systemd >/dev/null 2>&1 \
  && fail "removed channel beta must be rejected"
grep -q '^CHANNEL=rc$' /etc/awgram/setup.conf || fail "rejected channel must not be persisted"
# status: показывает канал и последний релиз СВОЕГО канала
status_out="$(/usr/local/bin/awgram-setup status --no-systemd 2>&1)"
grep -qi 'channel: rc' <<<"$status_out" || fail "status lacks channel line"
grep -q 'v0.7.0-rc.1' <<<"$status_out" || fail "status latest must be per-channel"
# --version не должен трогать сохранённый канал (channel-neutrality)
/usr/local/bin/awgram-setup update --version v0.6.0 --yes --no-systemd
grep -q '^CHANNEL=rc$' /etc/awgram/setup.conf || fail "explicit --version must not change channel"
grep -q '^VERSION=v0.6.0$' /etc/awgram/setup.conf || fail "explicit --version must install pinned version"
# возврат на stable: канал резолвит уже установленную v0.6.0 — up-to-date-путь,
# канал обязан персистится, даже когда бинарник не меняется (регрессия к finding 1)
/usr/local/bin/awgram-setup update --channel stable --yes --no-systemd
grep -q '^CHANNEL=stable$' /etc/awgram/setup.conf || fail "channel must persist on up-to-date path"
grep -q '^VERSION=v0.6.0$' /etc/awgram/setup.conf || fail "version must stay unchanged on up-to-date path"
rm -f /usr/local/bin/curl /tmp/fakebin3 /tmp/fakebin3.hash
/usr/local/bin/awgram-setup uninstall --yes --purge --no-systemd
[ ! -e /etc/awgram ] || fail "cleanup after scenario 8b"

echo "OK: all scenarios passed"
