# Operations: updates, backups and uninstall

[Русская версия](operations.md)

Operator notes that did not fit the README: update channels, hardened-mode
caveats (backups and client files), manual restore without the bot, user deadlines, and
uninstall.

## Update channels

`awgram-setup update` installs the latest stable release. Pre-release
builds (`vX.Y.Z-rc.N`) are available since **v0.7.0**:

```bash
awgram-setup update --channel rc       # switch to pre-releases
awgram-setup update --channel stable   # back to stable
```

The channel choice is sticky; the `rc` channel also sees stable releases,
so once the final version ships the update arrives on its own.

If the server's `awgram-setup` is older than v0.7.0, it has no `--channel`
flag yet. Options:

- run a plain `awgram-setup update` — it updates the script itself too,
  after which `--channel` becomes available;
- install an rc right away with a one-liner from the release:

  ```bash
  curl -fsSL https://github.com/ekuraev/awgram/releases/download/vX.Y.Z-rc.N/install.sh \
    | bash -s -- update --channel rc
  ```

## Backups in hardened mode

In hardened mode the service runs as the user `awgram`, while the archive
`awg_backup_<ts>.tar.gz` is created by `manage backup` as root. For the bot
to read the archive, the user needs traversal to `backups/` and inheritable
rights on the new files in it. Since awgram v0.13.6 `awgram-setup` grants all
of this itself. The archive is read only on installer **v6.3.13 or newer**:
there it is created with the right mode at once, while older versions run
`chmod 600` after the fact and turn the ACL off
([bivlked/amneziawg-installer#256](https://github.com/bivlked/amneziawg-installer/issues/256)).

What `awgram-setup install --mode hardened` sets (the path is your
`clients_dir`, `/root/awg` by default; on a server installed with
`--conf-dir` of installer v6.8.0 — the directory from
`/etc/amneziawg-installer.dir`, which `awgram-setup` picks up itself):

| Path | Access | Default (for new files) |
|---|---|---|
| `/root` and the other directories above `clients_dir` that `awgram` cannot traverse | `u:awgram:x` — traversal only, no listing | — |
| `/root/awg` | `u:awgram:r-x` on the directory and the existing files | `u:awgram:r-x` |
| `/root/awg/clients` (if present, installer v6.6.0 with `--clients-subdir`) | `u:awgram:r-x` on the directory and the existing files | `u:awgram:r-x` |
| `/root/awg/backups` | `u:awgram:rwx` | `u:awgram:r--`, `g::---`, `o::---` |
| `/root/awg/backups/awgram` | `u:awgram:rwx` | `u:awgram:rwx` |

`rwx` on `backups/` is needed because after packing the bundle the bot
removes the installer's archive from there. The `g::---` and `o::---` entries
of the default ACL are mandatory: with a default ACL the umask does not
apply, and without them an archive holding the keys would be readable by
everyone else. For every granted traversal of a parent directory `awgram-setup`
prints an `ACL: u:awgram:x on …` line. The traversal grant does not list the
files in `/root`, but a file there that is open to everyone (mode `644`, for
one) can be read by the bot by name.

Only `awgram-setup install --mode hardened` sets these entries;
`awgram-setup update` replaces the binary and the script and nothing else.
Rerun `sudo awgram-setup install --mode hardened` after upgrading to awgram
v0.13.6 and after reinstalling AmneziaWG with `--uninstall`: it removes the
work directory together with the ACLs. On an installer older than v6.4.1 the
same is needed after `manage restore` and after rerunning the AmneziaWG
installer — they reset the ACL mask on the client files; since v6.4.1 the
permissions are kept
([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).

If the installer is older than v6.3.13, `awgram-setup` warns about it, and
the bot answers every backup with "The backup archive isn't readable": the
archive stays `600`, but it is left in `backups/` as an installer snapshot.
Update the installer and rerun `sudo awgram-setup install --mode hardened`
— a reinstall reapplies the ACLs and keeps the other settings. Until the
installer is updated, such an archive can be opened for reading by hand —
the bot will then send it as an installer snapshot, but its own bundle with
the database still cannot be built:

```bash
sudo setfacl -m u:awgram:r /root/awg/backups/*.tar.gz
```

## Client files in hardened mode

Since installer **v6.4.1** client files (`.conf`, `.png`, `.vpnuri`) and the
expiry stamps keep the directory ACL after `add`, `regen`, `modify`,
`expiry` and `restore`, and the bot reads them with no manual steps
([bivlked/amneziawg-installer#437](https://github.com/bivlked/amneziawg-installer/issues/437)).
On a server with `--clients-subdir` (v6.6.0) the files live in
`clients_dir/clients`: the bot looks there before `clients_dir`, in the same
order as the installer, and the `clients/` folder itself inherits the
default ACL mask of `clients_dir`.

On an installer **older than v6.4.1** (`awgram-setup` warns about it in
hardened mode) the files are created by `mktemp` with mode 0600 and get
`chmod 600` after writing: the `u:awgram:r-x` entry stays in `getfacl` but
does not work. The config, QR or link of a client created or regenerated
after the ACL setup cannot be sent through the bot. Update the installer;
until then a reinstall reopens the existing files (its recursive `setfacl`
recalculates the mask):

```bash
sudo awgram-setup install --yes
# or only the rights on the client files — a recursive setfacl would cut
# the bot's write access to backups/:
sudo setfacl -m u:awgram:rx /root/awg/*.conf /root/awg/*.png /root/awg/*.vpnuri
```

In root mode there is no such problem.

## Manual restore from a bundle

The bot stores backups in `backups/awgram/` as `awgram_backup_<ts>.tar.gz`:
inside are the installer archive byte for byte, `meta.json` and, if
enabled, a snapshot of the bot's database. If the bot itself is
unavailable, AmneziaWG can be restored with the stock script:

```bash
tar -xzf awgram_backup_<ts>.tar.gz awg/ \
  && sudo bash /root/awg/manage_amneziawg.sh restore awg/awg_backup_<ts>.tar.gz
```

The bot's database (`awgram.db` inside the bundle) is not touched by this
restore — put it back manually while the `awgram` service is stopped.

## Users: access deadlines and restore

The bot itself keeps a user's access deadline, not the installer: the date
lives in the bot's database and a background task checks it once a minute.
3 days and 1 day before the end the bot warns the user and the owners, and
at expiry it deletes the user's configs (`manage remove`) and reports it. If
the deadline is set shorter than a day, a single warning is sent. While the
bot is stopped nothing happens: warnings and deletion run after it starts.
A config that could not be deleted is retried on the next tick. While the
deadline is expired, configs of the user that reappear (for example after an
installer restore or a manual `add`) are deleted the same way, without
repeated messages. The AmneziaWG installer knows nothing about this
deadline; its own client expiries are not used.

**Restoring the bot's database and deadlines.** Restoring the bot's DB rolls
it back to the snapshot, and the users' deadlines go with it. Extensions made
after the snapshot would be lost, and the bot would irreversibly delete the
configs of the "newly expired". So a restore that includes the bot's DB
pauses deadlines: the task neither warns nor deletes, and issuing configs
stays closed for expired users. The pause is in effect during the restore
itself, not only after it. If the snapshot contains no users, the pause is
lifted right after the restore. If it does, the pause stays: the owner who
ran the restore sees the line «⏸ User deadlines are paused — check the
«Users» section.» in its result, the other owners get the same line as a
separate message, and the «👥 Users» section shows a pause banner with the
«▶️ Resume deadlines» button. Check the deadlines on the cards and press it — only
then do warnings and deletion start again. If the pause could not be saved,
the restore result says so explicitly (the other owners get the same
warning as a separate message): the deadlines then follow the snapshot's
dates, so check the «Users» section right away. A snapshot made
before the users feature gives an empty user list — that is expected.

**Bulk reissue** («Regenerate all» by the owner) changes the keys of users'
configs too. The bot warns about it in the confirmation; afterwards users
have to reissue their own configs in «My configs» (their old files stopped
working).

**Upgrading.** No changes to `config.toml` or `install.sh` are required. The
bot's DB schema migrates itself (v3 → v4) on the first start of the new
version.

## Custom texts, announcements and language mode

The owner edits the bot's texts in «⚙️ Settings → ✏️ Texts»; what the slots
are and where they show up is in the [README](../README.en.md#custom-texts-and-announcements).

**Editing.** In the list pick a slot, press «✏️ ru» or «✏️ en» and send the
text in one message: Telegram formatting (bold, italic, underline,
strikethrough, code, code block, link, quote, spoiler) is kept. Before
writing, the bot shows a preview with sample placeholder values (your name,
the default limit, a date 30 days ahead): «✅ Save», «✏️ Again» or «Cancel».
Pressing «Save» on an outdated preview (the dialog was closed, the bot was
restarted, or a newer preview exists) writes nothing and says so. «👁
Preview» on the card shows the saved text, «♻️ Reset» removes the slot in
both languages (for the announcement, together with its audience and
end date).

**Markup rules and limits.**

- Allowed tags are `b`, `i`, `u`, `s`, `code`, `pre`, `a href`, `blockquote`,
  `tg-spoiler`; links only with `http`, `https` and `tg`. Any other tag, an
  unclosed or wrongly nested tag and unescaped `<`, `>`, `&` are rejected
  with an explanation. Tag names may be written in any case and are stored
  in lowercase. Premium emoji lose their styling and stay an ordinary
  character.
- «Service name» and «Support» are plain single-line text: formatting is
  dropped, a line break is rejected.
- An empty (whitespace-only) text is rejected.
- The limit counts visible characters the way Telegram does (in UTF-16
  units: most emoji count as two), without tags, an entity such as `&lt;` is
  one character, and a placeholder counts at its maximum:
  `{support}` 200, `{service}` 32, `{name}` 64, `{date}` 20, `{limit}` 2.
  Slot limits: «Service name» 32, «Welcome» 1000, «Announcement» 600,
  «Config instructions» 1500, «Support» 200, «How to renew» 600, «Help»
  3000, «Reply to strangers» 600.
- A placeholder works only in the slots where it is allowed (see the table in
  the README); elsewhere `{…}` stays as text. Substituted values are escaped
  (`<`, `>`, `&`, `"`), so a person's name cannot inject markup.
- If a slot is empty in the person's language, the other language is used;
  if it is set nowhere, the bot's standard text applies. «Reply to
  strangers» replaces the reply to any message from a person without access,
  not only to `/start`; button presses from such people are still ignored.
- `{support}` is substituted with the `{service}` inside «Support» already
  filled in. If no visible characters are left after substitution (for
  example, the text is just `{support}` and «Support» is not set), it is not
  sent: the bot's standard text applies, and the announcement is not shown
  and counts as not delivered in a broadcast.

**Welcome.** The «Welcome» slot goes to a new user as a separate message. If
the person has not chosen a language yet, they first see the language
picker, then the welcome. If the bot could not write to them first, the
welcome waits and arrives on their first `/start` or language choice.

**Announcement.** It is shown to users (on «My configs») and group admins
(in their menu) according to the audience; owners do not see it. «⏱ End date»
takes a number and a unit `h`, `d` or `w` (`12h`, `3d`, `2w`), «✖️ Remove end
date» makes it open-ended. An expired announcement is not shown but stays
in the slot.

**Broadcast** («📣 Send to everyone now» on the announcement card) is
available while the announcement is set and not expired. The bot shows the
number of recipients and waits for confirmation.

- Recipients are users and group admins per the chosen audience, without
  duplicates; owners do not get it. A user with an expired deadline does not
  get it as a user, but if they are also a group admin and the audience
  includes admins («everyone» or «group admins»), they still receive it.
- Sending is sequential, one message at a time with a pause of about 50 ms,
  to each person in their language (with the empty-language rule). At most
  one broadcast runs at a time; pressing again says one is already running.
- The text is taken at the moment of sending: if the announcement was
  removed, expired, or the person no longer fits the audience (for example,
  the user's deadline ran out), nothing is sent to them and they count as
  not delivered.
- A recipient the bot cannot write to (never opened the bot or blocked it)
  also counts as not delivered; the others are not affected. If Telegram
  asks to wait (rate limit), the broadcast waits the given time, at most
  30 s, and tries that recipient once more; if that fails too, they count
  as not delivered. When it finishes, the initiator gets a «delivered / not
  delivered» report.
- A broadcast is not resumed after a bot restart: one cut off midway is not
  finished and sends no report; run it again.

**File.** «📤 Export» sends `awgram-texts.toml`: every slot in both
languages (unset ones as an empty string) and the announcement audience.
Edit the file in any editor and upload it back with «📥 Import».

```toml
version = 1

[welcome]
ru = """
Привет, <b>{name}</b>! Ваш лимит — {limit}.
Доступ до {date}."""
en = "Hello, <b>{name}</b>! Your limit is {limit}."

[motd]
ru = "Завтра работы с 02:00 до 03:00"
en = ""
audience = "users"
```

- `version = 1` is required; an unknown version is rejected without parsing
  the rest. The file is UTF-8, at most 64 KB (a leading BOM is fine).
- The file's sections are the slot keys: `service_name` is «Service name»,
  `welcome` «Welcome», `motd` «Announcement», `config_note` «Config
  instructions», `support` «Support», `renew_note` «How to renew», `help`
  «Help», `denied` «Reply to strangers». Each section has the keys `ru` and
  `en`.
- Values are the same HTML that is stored in the slots, with the same tags
  and limits; for «Service name» and «Support» tags are dropped. `audience`
  is allowed only in `[motd]` and takes `"all"`, `"users"` or `"admins"`.
- **A missing key leaves the slot alone. Exactly an empty string `""`
  clears the language.** A whitespace-only string is an error (not a
  clear).
- The file is applied whole or not at all: any error (unknown slot or key,
  bad markup, over the limit, wrong audience) rejects the whole file; the
  bot lists the first 10 problems and the number of the rest. An accepted
  file is first shown as a summary: «will change», «will be cleared»,
  «unchanged». Changing only the announcement audience also counts as a
  change. «✅ Apply» writes everything in one transaction; on an outdated
  summary nothing is applied.
- The announcement period and the language mode are not part of the file:
  an import leaves the period and the mode as they are.

**Language mode.** «🌐 Languages» on the Settings screen is stored in the
bot DB (key `languages`). In single-language mode everyone, owners
included, gets the interface in that language, the language buttons are
hidden, and there is no language picker on first start. Choices people made
earlier are not erased: they apply again after you return to «both». If a
slot lacks the needed language but the other one is set, the other one is
shown.

**Where it lives.** The texts, the announcement parameters and the language
mode are stored in the bot DB (keys `text:<slot>:<ru|en>`, `motd_meta`,
`languages`; the pending welcome is `welcome_pending:<id>`), not in
`config.toml`. So they are part of the bot DB backup and come back with it
on restore. No separate migration is needed: the DB schema did not change.

## Uninstall

```bash
sudo awgram-setup uninstall
```

The command asks for confirmation and removes only the bot itself:

| Removed | Kept |
|---|---|
| the `awgram` service (stopped, disabled, unit file deleted) | AmneziaWG, `awg0`, the clients and their configs |
| the binary `/usr/local/bin/awgram` and its `.bak` copy | the bot's backups in `<clients dir>/backups/awgram` |
| the `/etc/sudoers.d/awgram` rule and the `awgram` user (hardened) | the `awgram` user's ACLs on the clients dir and its parent directories (hardened) |
| `awgram-setup` itself | the AmneziaWG installer and its scripts |

The config, the token and the bot's data — `/etc/awgram` (`config.toml`,
`env` with the token, `setup.conf`, and `state.json` in root mode) and
`/var/lib/awgram` (`awgram.db`: groups, history, settings) — are removed
separately:

| Invocation | Config and data |
|---|---|
| `awgram-setup uninstall` in a terminal | a second question: remove or keep |
| `awgram-setup uninstall --purge` | removed without asking |
| `awgram-setup uninstall --yes` | kept |
| `awgram-setup uninstall --yes --purge` | removed; no questions at all |

A later install picks up the config and data that were kept: it takes the
token and `admin_ids` from them without asking again, and the groups and
history come back with `awgram.db`. The token stays on disk in
`/etc/awgram/env` meanwhile — if the bot is gone for good, uninstall with
`--purge` and revoke the token at @BotFather.

Without a terminal (cron, CI, `ssh` with no tty) `--yes` is required:
otherwise there is nothing to confirm the removal with, and the command
exits without removing anything.

If `awgram-setup` is already gone from the server, the installer from the
release runs the same command:

```bash
curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh \
  | sudo bash -s -- uninstall
```

What is left to clean up by hand if everything has to go:

```bash
# the bot's backups (the path is your clients dir, /root/awg by default)
sudo rm -rf /root/awg/backups/awgram

# hardened mode: the awgram user's ACLs on the clients dir and on the parent
# directories it traverses (/root on the default layout; awgram-setup prints
# each such directory at install time).
# Run this BEFORE uninstall, while the user still exists:
sudo setfacl -R -x u:awgram /root/awg
sudo setfacl -R -d -x u:awgram /root/awg
sudo setfacl -x u:awgram /root
```

Help for the command — `awgram-setup help uninstall`; the other commands
work the same way: `awgram-setup help install | update | config | status`
or `awgram-setup <command> --help`.
