# awgram

[Русский](README.md) · English

[![CI](https://github.com/ekuraev/awgram/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ekuraev/awgram/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ekuraev/awgram?logo=github&label=release)](https://github.com/ekuraev/awgram/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ekuraev/awgram/total?logo=github&label=downloads)](https://github.com/ekuraev/awgram/releases)
[![Discussions](https://img.shields.io/github/discussions/ekuraev/awgram?logo=github&label=discussions)](https://github.com/ekuraev/awgram/discussions)
<br>
[![Platform](https://img.shields.io/badge/linux-amd64%20%7C%20arm64-informational?logo=linux&logoColor=white)](https://github.com/ekuraev/awgram/releases/latest)
[![Rust](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fekuraev%2Fawgram%2Fmain%2FCargo.toml&query=%24.package.rust-version&prefix=%E2%89%A5%20&label=rust&logo=rust&color=orange)](Cargo.toml)
[![Installer](https://img.shields.io/badge/amneziawg--installer-%E2%89%A5%20v5.21.0%20%C2%B7%20tested%20v6.8.0-blue)](docs/compat.en.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A Telegram bot written in Rust that manages
[AmneziaWG](https://amnezia.org/) clients from your phone: it adds and
removes clients and shows the list and traffic. You do not need SSH after
the install.

<p align="center">
  <img src="docs/media/social-preview.png" alt="awgram: manage AmneziaWG from Telegram" width="100%">
</p>

https://github.com/user-attachments/assets/35af60f4-c7d8-44d5-9c90-bcd06b20c864

The bot works with native AmneziaWG, the Linux kernel module set up by the
[installer](https://github.com/bivlked/amneziawg-installer). Native AWG is
noticeably faster and lighter than container-based setups, which matters
most on budget VPS hosts.

## What it does

- Creates clients with an expiry and PSK, one at a time or up to 10 at
  once, and sends back a `.conf`, a QR code and an import link.
- Shows the client list with connection status, last-handshake time and
  traffic.
- Changes a client's Keepalive, DNS, AllowedIPs and Endpoint, renames it,
  edits its expiry and reissues its config. AllowedIPs come from presets.
- Keeps traffic statistics for today, 7 days and 30 days, plus connection
  history, in its own SQLite database.
- Splits clients into groups and hands a group to a separate admin with a
  quota on the number of clients.
- Lets users issue configs for themselves within a limit and an access
  deadline.
- Checks and diagnoses the server, restarts the service, repairs the kernel
  module, changes the port and exit address, and manages the Russia block.
- Makes scheduled backups and restores AmneziaWG and the bot's database
  from them.
- Replaces the standard texts with yours and broadcasts announcements.
- Works through a proxy when the server cannot reach `api.telegram.org`.

The interface is available in Russian and English. Each item is described
in detail in [docs/features.en.md](docs/features.en.md).

### Roles

| Role | How it is assigned | What it can do |
|---|---|---|
| Owner | `admin_ids` in the bot config | everything: clients, groups, users, server, settings |
| Group admin | by the owner, with an invite link or by user ID | the clients of their own group, within its quota |
| User | by the owner, picked from Telegram or with an invite link | their own configs, within the limit and the access deadline |

## Quick start

You need:

- A Linux VPS on amd64 or arm64 with systemd, and root or sudo during the
  install.
- Native AmneziaWG set up by
  [bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer)
  v5.21.0 or newer.
- A bot token from [@BotFather](https://t.me/BotFather) (`/newbot`) and the
  numeric Telegram IDs of the administrators.
  [@userinfobot](https://t.me/userinfobot) shows your own ID.
- Access from the server to `api.telegram.org`, directly or through a
  [proxy](docs/proxy.en.md).

Run this on the VPS:

```bash
curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh | bash
```

The installer asks for the language, the mode (root or hardened), the token
and the admin IDs. Then open your bot in Telegram and press `/start`.

For an install without questions, pass flags:

```bash
curl -fsSL https://github.com/ekuraev/awgram/releases/latest/download/install.sh \
  | bash -s -- install --lang en --mode root --token 'TOKEN' --admins 111111111 --yes
```

To keep the token out of `argv` and shell history, drop `--token` and run
`export AWGRAM_TOKEN='TOKEN'` before the command.

## After the install

| Command | What it does |
|---|---|
| `awgram-setup update` | updates the binary and `awgram-setup` itself; `--channel rc` installs a pre-release build |
| `awgram-setup config` | changes the settings of an installed bot |
| `awgram-setup status` | shows the state of the install |
| `sudo awgram-setup uninstall` | removes the bot; AmneziaWG and the clients stay |
| `awgram-setup help <command>` | help for a command |

On uninstall the installer asks separately whether to remove the bot's
config and data; `--purge` removes them without asking. Update channels and
the full list of what gets removed are in
[docs/operations.en.md](docs/operations.en.md).

## Documentation

| Document | What it covers |
|---|---|
| [docs/features.en.md](docs/features.en.md) | clients, groups, users, server, settings |
| [docs/texts.en.md](docs/texts.en.md) | custom texts, announcements and broadcasts, language mode |
| [docs/operations.en.md](docs/operations.en.md) | update channels, backups, hardened mode, uninstall |
| [docs/proxy.en.md](docs/proxy.en.md) | reaching the Telegram Bot API through a proxy or routing |
| [docs/compat.en.md](docs/compat.en.md) | compatibility with AmneziaWG installer releases |
| [CHANGELOG.md](CHANGELOG.md) | change history |

## How it works

`awgram` is a single static binary (Rust, `teloxide`, long polling without
a webhook) that runs on the same VPS as the VPN. It does not edit the
AmneziaWG configuration itself. The bot calls the standard
`manage_amneziawg.sh` script from
[bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer)
with `--json`, without a shell, and shows the result in a Telegram inline
menu. The token and the contents of `.conf` files and QR codes never reach
the logs.

The bot depends on the script's `--json` interface, so the installer
version matters. The minimum is
[v5.21.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v5.21.0),
and the contract is verified against
[v6.8.0](https://github.com/bivlked/amneziawg-installer/releases/tag/v6.8.0).
Some features (`rename`, `expiry`, `block-ru`, `port`, `exit-ip`,
`add --allowed-ips`, `add --no-psk`) are detected from the script's help,
which the bot reads once per process. After upgrading the installer, run
`systemctl restart awgram`. The list of subcommands and the changes in each
installer release are in [docs/compat.en.md](docs/compat.en.md).

## Building from source

You need a stable Rust toolchain, 1.95 or newer, and `cargo`. TLS uses
rustls, so no system `libssl` is required.

```bash
cargo build --release                 # target/release/awgram
./scripts/build-musl.sh [arm64|all]   # static Linux binaries in dist/ (requires Docker)
```

Releases on a `v*` tag build amd64 and arm64 binaries with `sha256`
checksums automatically.

## Community

- Questions and discussion: [Discussions](https://github.com/ekuraev/awgram/discussions).
- Bugs and ideas: [Issues](https://github.com/ekuraev/awgram/issues/new/choose),
  using the templates. The roadmap is the list of
  [open proposals](https://github.com/ekuraev/awgram/issues?q=is%3Aissue+is%3Aopen+label%3Aenhancement).
- Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).
- To contribute, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Acknowledgements

- [bivlked/amneziawg-installer](https://github.com/bivlked/amneziawg-installer):
  the installer and `manage_amneziawg.sh` that the bot builds on.
- [Amnezia](https://amnezia.org/): AmneziaWG.
- [teloxide](https://github.com/teloxide/teloxide): Telegram Bot API in Rust.

## License

[MIT](LICENSE)
