# Bot features

[Русская версия](features.md)

This page describes what the bot has and how it behaves: clients, groups,
users, the server and settings. Custom texts and announcements are covered
in [texts.en.md](texts.en.md); updates, backups and uninstall are in
[operations.en.md](operations.en.md).

- [Roles](#roles)
- [Clients](#clients)
- [Groups and delegation](#groups-and-delegation)
- [Users](#users)
- [Server](#server)
- [Settings](#settings)
- [Access and security](#access-and-security)

## Roles

| Role | How it is assigned | What it can do |
|---|---|---|
| Owner | `admin_ids` in the bot config | everything: clients, groups, users, server, settings |
| Group admin | by the owner, with an invite link or by user ID | the clients of their own group, within its quota |
| User | by the owner, picked from Telegram or with an invite link | their own configs, within the limit and the access deadline |

A group admin can also be a user. Their menu then has a "My configs" item.

## Clients

### Creating and delivering

When you create a client you set its expiry (presets from 1 to 365 days, or
a custom value) and PSK. If a client with that name already exists, the bot
says so and offers to recreate it. You get back a `.conf`, a QR code and an
import link.

The delivery filter decides which of these the bot sends right after
creation. From the client card you can request the config, the QR and the
link one by one or all together.

Bulk generation creates up to 10 clients at once by prefix
(`user-01 … user-10`) and sends their configs as an album.

### List and card

Each button in the list shows the client's status, the time of the last
handshake, ↓/↑ traffic and a ⏳ badge if the client has an expiry.

| Status | Meaning |
|---|---|
| 🟢 | online: the last handshake was under 5 minutes ago |
| 🟡 | no handshake |
| 🔴 | offline |

The list can be filtered by status and can show online clients first. A
client is deleted from its card, and the bot asks for confirmation.

Menus, lists, prompts and operation results all appear in one message, so
the chat does not fill up with duplicates.

### AllowedIPs

Routes are picked from presets when you create a client, in bulk generation
and when you edit a client:

- RFC 1918 local networks and typical home-router /24s;
- the VPN subnet;
- a full tunnel;
- your own CIDR list;
- the server's routing mode, unchanged.

In "exclude from VPN" mode all traffic goes through the tunnel except the
marked networks. The client stays reachable on its own LAN.

If the installer supports `add --allowed-ips`, the routes are set by the
same command that creates the client. If it does not, the bot edits them in
a separate call right after creation.

### Editing, renaming and reissuing

A client's Keepalive, DNS, AllowedIPs and Endpoint can be changed.

Renaming a client and editing its expiry (extend, set from today, or clear)
keep the keys: the client's history, traffic and group stay as they are. The
owner can do this, and so can a group admin in their own group.

A config can be reissued for one client or for all of them at once,
optionally with a route reset.

### Statistics and history

Traffic statistics cover today, 7 days and 30 days, with trends and top
clients. The bot keeps them in its own SQLite database, so the data survives
a server reboot.

Each client has a history of connections and operations.

## Groups and delegation

Groups can be created, renamed and deleted. Clients can be moved between
groups, and all configs of a group can be reissued in one action.

A group admin sees and manages only their own group. The owner appoints one
with a one-time invite link that is valid for 24 hours, or by user ID.

A quota caps the number of clients in a group. It applies to group admins
and does not limit the owner.

## Users

A user issues configs for themselves without asking the owner. Only the
owner has the "Users" section. Users are not tied to groups, and group
admins do not see their configs.

### What a user can do

In "My configs" a user issues a config by a label such as `phone`. The bot
prepends a short per-user prefix, which gives `k7q-phone`. A config can be
reissued (the keys change and the old file stops working) and deleted. A
user never sees other people's configs or the owner's screens.

### Adding a user

There are two ways:

- "Add": pick people from Telegram, up to 10 at a time.
- "Invite link": a one-time link valid for 24 hours. "Revoke all links"
  cancels the ones already issued.

A new user only has to press Start. If Telegram does not let the bot write
to them first, the bot tells the owner to ask the person to open the bot.

### Config limit

The limit is set per user, from 0 to 50. At zero the user cannot issue
configs. The default is 2 and is changed on the Settings screen. A personal
limit is set with the "Limit" button on the user card, or reset to
"Default".

A deleted config frees its slot at once, including one deleted by the owner.
Lowering the limit deletes nothing and only blocks new configs.

### Access deadline

The "Deadline" button offers `+30 days`, `+90 days`, `+1 year`, a custom
value or "No end date". The bot keeps the deadline. It warns the user and
the owners 3 days and 1 day ahead, and at expiry it deletes the user's
configs. The user stays in the list marked ⛔ and issues configs again after
an extension.

What happens to deadlines while the bot is stopped and after a restore from
a backup is described in
[operations.en.md](operations.en.md#users-access-deadlines-and-restore).

### Handing over an existing config

The client card has "Hand to a user" and "Take back from user" buttons. The
client keeps its name. The config takes a slot in the user's limit, although
you can hand one over above the limit.

A config that belongs to a group cannot be handed over, and neither can a
config for a user whose deadline has passed. No file is sent on hand-over;
the user gets one by reissuing.

### What the owner sees

Users' configs are marked 👤 in the common list, and the card shows who
owns the config. The bulk "Regenerate all" changes the keys of users'
configs too, and afterwards they reissue those themselves.

## Server

- Check: a card with the status of the service, interface, port, module,
  clients and firewall (✅, ⚠️ or ❌), the entry and exit addresses and the
  state of the Russia block.
- Environment diagnostics. For the owner the report includes an operator
  profile.
- Network, owner only: the Russia block (turn on, turn off, update the
  list), port change, exit address. The buttons are shown if the installer
  supports them; see [compat.en.md](compat.en.md).
- Service restart and kernel module repair (DKMS rebuild).

Backups run on a schedule, with rotation and reports. A backup can be
commented, pinned and uploaded as a file. A restore brings back AmneziaWG
and, optionally, the bot's database: groups, users and statistics.
Hardened-mode caveats and manual restore are described in
[operations.en.md](operations.en.md).

## Settings

The Settings screen holds:

- the interface language, Russian or English, separate for each admin;
- the default PSK;
- the ID prefix for client names;
- the default config limit for users;
- the language mode and custom texts, see [texts.en.md](texts.en.md).

Settings are stored on disk and survive a bot restart.

If the server cannot reach `api.telegram.org` directly, set a
`telegram_proxies` list in the bot config (`socks5`, `socks5h`, `http`,
`https`). The bot tries the proxies in priority order and fails over to the
next one by itself. Setup and the routing alternative without a proxy are
described in [proxy.en.md](proxy.en.md).

## Access and security

The bot answers only owners from `admin_ids`, the group admins they appoint
and the users they add. Users see only their own configs.

The bot calls `manage_amneziawg.sh` directly, without a shell. The token and
the contents of `.conf` files and QR codes never reach the logs.

In hardened mode the bot runs as a dedicated system user with sudoers
rules. The mode is chosen at install time.
