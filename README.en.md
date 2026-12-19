# awgram

[🇷🇺 Русский](README.md) · 🇬🇧 English

[![CI](https://github.com/ekuraev/awgram/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ekuraev/awgram/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ekuraev/awgram?logo=github&label=release)](https://github.com/ekuraev/awgram/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ekuraev/awgram/total?logo=github&label=downloads)](https://github.com/ekuraev/awgram/releases)
[![Discussions](https://img.shields.io/github/discussions/ekuraev/awgram?logo=github&label=discussions)](https://github.com/ekuraev/awgram/discussions)
<br>
[![Platform](https://img.shields.io/badge/linux-amd64%20%7C%20arm64-informational?logo=linux&logoColor=white)](https://github.com/ekuraev/awgram/releases/latest)
[![Rust](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fekuraev%2Fawgram%2Fmain%2FCargo.toml&query=%24.package.rust-version&prefix=%E2%89%A5%20&label=rust&logo=rust&color=orange)](Cargo.toml)
[![Installer](https://img.shields.io/badge/amneziawg--installer-%E2%89%A5%20v5.21.0%20%C2%B7%20tested%20v6.8.0-blue)](docs/compat.en.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A Rust Telegram bot for managing [AmneziaWG](https://amnezia.org/) clients
straight from your phone: add/remove a client, view the list and traffic —
no SSH required.

<p align="center">
  <img src="docs/media/social-preview.png" alt="awgram — manage AmneziaWG from Telegram" width="100%">
</p>

https://github.com/user-attachments/assets/35af60f4-c7d8-44d5-9c90-bcd06b20c864

**awgram manages native AmneziaWG** — the Linux kernel module (set up by the
[installer](https://github.com/bivlked/amneziawg-installer)) — entirely from
Telegram: once installed, no console or terminal is ever needed. Native AWG
is noticeably faster and lighter than container-based setups — especially
tangible on budget VPS hosts.

## Features

### Clients

- ➕ **Add**: expiry (1d–365d presets or custom), PSK, duplicate guard with
  recreate; you get back a `.conf`, a QR and an import link.
- 👥 **List**: three-color status (🟢 online / 🟡 no handshake / 🔴 offline)
  with last-handshake time right in the button, ↓/↑ traffic, ⏳ expiry badge;
  status filter and "online-first" sorting; client card, deletion with
  confirmation; menus, lists, prompts and operation results all live in one
  message — the chat never piles up duplicates.
- 🔗 **AllowedIPs from presets** — at creation, in bulk creation and when
  editing a client: RFC 1918 local networks and typical home-router /24s, the
  VPN subnet, a full tunnel or your own CIDR list; you can also keep the
  server's routing mode. The "exclude from VPN" mode sends everything through
  the tunnel except the marked networks, so the client stays reachable on its
  LAN. When the
  installer supports `add --allowed-ips`, the routes are set by the same call
  that creates the client, otherwise by a separate edit right after it.
- ✏️ **Rename** a client and ⏳ **edit its expiry** (extend, set from today, or clear) without
  new keys; history, traffic and group are kept. Owner and group admin (own
  group).
- ⚙️ **Modify client parameters**: Keepalive, DNS, AllowedIPs, Endpoint.
- 🔄 **Config re-issue**: one client or all at once (optionally with route
  reset).
- 📊 **Detailed traffic stats**: today / 7 days / 30 days, trends, top
  clients — a dedicated SQLite store, data survives reboots.
- 📜 **History** of connections and operations for every client.
- 🟢 **Honest online status**: online only when the handshake is under
  5 minutes old.
- 📦 **Bulk generation** — create up to 10 clients at once by prefix
  (`user-01 … user-10`) in a single action, delivering configs as an album.
- 🎛️ **Delivery filter** — configure which artifacts (`.conf` / QR / link)
  are automatically sent after creation.
- 🧩 **Per-artifact delivery** — from the client card you can request config,
  QR, link, or all of them separately.

### Groups & delegation

- 🗂️ **Client groups**: create, rename, delete; move clients between
  groups and re-issue all configs of a group at once.
- 🤝 **Delegation**: group admins see and manage only their own group;
  assigned via a one-time invite link (24 h TTL) or by user ID.
- 📏 **Quotas**: per-group client limit — applies to group admins (the
  owner is unlimited).

### Users

A third role after the owner and the group admin: a person who issues
configs for themselves without asking the owner. The «👥 Users» section is
owner-only; users are not tied to groups, and group admins do not see their
configs.

- 🔑 **What a user can do**: in «My configs», issue a config (by a label such
  as `phone`; the bot prepends a short per-user prefix — `k7q-phone`),
  reissue it (new keys, the old file stops working) and delete it. They
  never see other people's configs or the owner's screens. A group admin can
  also be a user — then «🔑 My configs» appears in their menu.
- ➕ **Two ways to add**: «➕ Add» — pick people from Telegram (up to 10 at a
  time), or «🔗 Invite link» — a one-time link valid for 24 hours; «Revoke
  all links» cancels the ones issued. A new user only has to press Start; if
  Telegram does not let the bot write first, it tells the owner to ask the
  person to open the bot.
- 🔢 **Config limit**: 0 to 50 per user (0 means issuing is forbidden). The
  default is 2 and is changed on the Settings screen; a personal limit is
  set with «🔢 Limit» on the user card or reset to «Default». A deleted
  config frees its slot at once, including one deleted by the owner.
  Lowering the limit deletes nothing — it only blocks new configs.
- ⏳ **Access deadline**: «⏳ Deadline» — `+30 days`, `+90 days`, `+1 year`,
  a custom value or «♾ No end date». The bot keeps the deadline: it warns the
  user and the owners 3 days and 1 day ahead, and at expiry deletes the
  user's configs (the user stays in the list marked ⛔). After an extension
  the user issues configs again. Details, and what happens while the bot is
  stopped, are in [docs/operations.en.md](docs/operations.en.md#users-access-deadlines-and-restore).
- 👤 **Handing over an existing config**: on the client card, «👤 Hand to a
  user» and back with «↩️ Take back from user». The name stays as is, the
  config takes a slot in the limit (handing over above the limit is
  allowed). A config in a group and a config for an expired user cannot be
  handed over. The file is not sent on hand-over; the user can get a new one
  by reissuing.
- 🏷 **Marks for the owner**: users' configs are marked 👤 in the common
  list, and the card shows who owns the config. The bulk «Regenerate all»
  changes keys of users' configs too — they reissue those themselves.

### Custom texts and announcements

The owner sets the bot's texts in «⚙️ Settings → ✏️ Texts»: eight slots,
each in two languages (ru and en). The text is sent as an ordinary message
with Telegram formatting (bold, italic, links, quote, etc.), and before
saving the bot shows a preview with sample values. If a person's language
has no text, they see the other language; a slot that is set nowhere works
as before.

| Slot | Where it appears | Placeholders |
|---|---|---|
| 🏷 Service name | instead of «AmneziaWG» in menu headers | — |
| 👋 Welcome | to a new user when they are added, instead of the standard one | `{service}` `{support}` `{name}` `{limit}` `{date}` |
| 📢 Announcement | a paragraph under the header for users («My configs») and group admins; the owner does not see it | `{service}` `{support}` |
| 📄 Config instructions | a separate message after an issued config | `{service}` `{support}` |
| 🆘 Support | in «Help», on the «My configs» screen, in the expiry messages and in the `{support}` placeholder | `{service}` |
| ⏳ How to renew | added to the deadline warning and the expiry message | `{service}` `{support}` `{date}` |
| ℹ️ Help | the «ℹ️ Help» screen for users and group admins (the button is there when «Help» or «Support» is set) | `{service}` `{support}` |
| ⛔ Reply to strangers | the reply to any message from a person without access | `{service}` `{support}` |

| Placeholder | Value |
|---|---|
| `{service}` | the service name («AmneziaWG» by default) |
| `{support}` | the «Support» slot text with its `{service}` filled in (empty if not set) |
| `{name}` | the person's Telegram name |
| `{limit}` | their config limit |
| `{date}` | the access end date or «no end date» |

- 📢 **Announcement**: «👥 Audience» — everyone (users and group admins),
  users only or group admins only; «⏱ End date» — how long until it is taken
  down (`3d`, `12h`, `2w`), after which it is no longer shown; «📣 Send to
  everyone now» — send the announcement to each recipient as a separate
  message, without waiting for the person to open the bot (one by one, with
  a report to you; owners do not get it, users with an expired deadline
  only as group admins when the audience includes them).
- 🌐 **Language mode**: the «🌐 Languages» button on the Settings screen
  cycles «both» → «ru only» → «en only». In single-language mode the bot
  speaks that language to everyone, the user has no «🌐 Language» button,
  and the texts editor shows only that language. People's saved choices
  come back when you return to «both».
- 📤 **File**: «📤 Export» sends `awgram-texts.toml` with all the texts,
  «📥 Import» applies such a file after a check and a summary. The format
  and rules are in [docs/texts.en.md](docs/texts.en.md#export-and-import-as-a-file).

The full guide with examples, markup rules and limits is
[docs/texts.en.md](docs/texts.en.md).

### Server

- 🩺 **Check**: card with service, interface, port, module, clients and
  firewall status (✅/⚠️/❌); entry and exit address, Russia block state.
- 🔬 **Environment diagnostics**, with an operator profile for the owner.
- 🌐 **Network** (owner only): Russia block (on/off/update list), port change,
  exit address. Buttons show only if the installer supports them.
- 🔁 **Restart service** and 🛠 **kernel module repair** (DKMS rebuild).
- 💾 **Backups**: scheduled with rotation and reports, comments and
  pinning, restore AmneziaWG and, optionally, the bot's own database
  (groups, users, stats), backup download as a file. Hardened-mode caveats and
  manual restore are covered in [docs/operations.en.md](docs/operations.en.md).

### Settings & security

- ⚙️ **Settings**: RU/EN language (per admin), default PSK, client name
  ID prefix, default config limit for users; everything survives restarts (persistent state).
- 🔒 **Security**: access restricted to owners from `admin_ids`, the
  group admins they appoint and the users they add (who see only their own
  configs), shell-free manage-script invocation, secrets
  never reach the logs, hardened mode (dedicated user + sudoers).
- 🧦 **Proxy to Telegram**: a priority list of `socks5`/`socks5h`/`http`/
  `https` proxies in `telegram_proxies` with automatic failover — for
  servers where the Bot API is unreachable directly; details and the
  routing-based alternative in [docs/proxy.en.md](docs/proxy.en.md).

## Requirements

- A Linux VPS on amd64 or arm64 with systemd; root or sudo during install.
- Native AmneziaWG set up by
  [bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer)
  v5.21.0 or newer (verified against v6.8.0, see
  [docs/compat.en.md](docs/compat.en.md)).
- A bot token from [@BotFather](https://t.me/BotFather) and the numeric
  Telegram IDs of the administrators.
- Access from the server to `api.telegram.org` — directly or via a proxy
  ([docs/proxy.en.md](docs/proxy.en.md)).

## Quick start

1. Get a bot token from [@BotFather](https://t.me/BotFather) (`/newbot`)
   and your numeric ID from [@userinfobot](https://t.me/userinfobot).
2. On a VPS with the
   [AmneziaWG installer](https://github.com/bivlked/amneziawg-installer) set up, run:

   ```bash
   curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
   ```

3. Answer the installer's questions (language, root/hardened mode, token,
   admin IDs) — done: open your bot in Telegram and press `/start`.

Fully automated install — via flags:

```bash
curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh \
  | bash -s -- install --lang en --mode root --token 'TOKEN' --admins 111111111 --yes
```

You can skip the `--token` flag (so the token never lands in `argv` or shell
history) — `export AWGRAM_TOKEN='TOKEN'` before the same command without
`--token` instead.

Post-install management: `awgram-setup update | config | status | uninstall`;
help for any command — `awgram-setup help <command>`.
Pre-release builds: `awgram-setup update --channel rc`; update channels are
described in [docs/operations.en.md](docs/operations.en.md#update-channels).

To remove the bot run `sudo awgram-setup uninstall`: AmneziaWG and the
clients stay, the bot's config and data are removed on a separate question
or with `--purge`. What exactly is removed and what is kept — in
[docs/operations.en.md](docs/operations.en.md#uninstall).

## How it works

`awgram` is a single static binary (Rust, `teloxide`, long polling, no
webhook) living on the same VPS as the VPN. It never touches the AmneziaWG
configuration directly — it invokes the standard `manage_amneziawg.sh`
script (shell-free, with `--json`) and renders the result as an inline
Telegram menu. Access is restricted to owners from `admin_ids`, the
group admins they appoint and the users they add; the token and `.conf`/QR contents never reach
the logs.

## AmneziaWG installer compatibility

The bot is a layer on top of `manage_amneziawg.sh` from
[bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer)
and depends directly on its `--json` interface.

- **Supported version — [v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0)**
  (`--json` contract verified), minimum —
  [v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0).
- Subcommands: `add`, `remove`, `list`, `stats`, `regen`, `modify`, `backup`,
  `restore`, `check`, `restart`, `repair-module` — all with `--json`; plus
  `diagnose` as plain text, whose report the bot shows as is; `rename`,
  `expiry`, `block-ru`, `port`, `exit-ip` are detected from the script's help
  (read once per process: after upgrading the installer run
  `systemctl restart awgram`).
- The optional `add --allowed-ips` (installer v5.32.0 and newer) is detected
  from the script's help rather than its version; without it the `add` +
  `modify` path is used.
- Since v6.3.0 the installer gives every new client a PresharedKey; the bot
  passes the "no PSK" choice as `add --no-psk` (also detected from the help).

What changed in each installer release and how it affected the bot — in
[docs/compat.en.md](docs/compat.en.md).

## Building from source

You need a stable Rust toolchain (1.95 or newer) and `cargo`; TLS is
rustls-based, no system `libssl` required.

```bash
cargo build --release                 # target/release/awgram
./scripts/build-musl.sh [arm64|all]   # static Linux binaries in dist/ (requires Docker)
```

Releases on a `v*` tag build amd64+arm64 binaries with `sha256` checksums
automatically.

## Community

- 💬 Questions and discussion — [Discussions](https://github.com/ekuraev/awgram/discussions).
- 🐞 Bugs and ideas — [Issues](https://github.com/ekuraev/awgram/issues/new/choose)
  via the templates; roadmap — [open proposals](https://github.com/ekuraev/awgram/issues?q=is%3Aissue+is%3Aopen+label%3Aenhancement).
- 🔐 Vulnerabilities — privately, per [SECURITY.md](SECURITY.md).
- 🤝 Contributing — [CONTRIBUTING.md](CONTRIBUTING.md); change history —
  [CHANGELOG.md](CHANGELOG.md).

## Acknowledgements

- [bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer) —
  the installer and `manage_amneziawg.sh` the bot builds upon.
- [Amnezia](https://amnezia.org/) — for AmneziaWG.
- [teloxide](https://github.com/teloxide/teloxide) — Telegram Bot API in Rust.

## License

[MIT](LICENSE)
