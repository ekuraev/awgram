# Custom texts, announcements and language mode

[Русская версия](texts.md)

The owner can replace the bot's texts with their own: the service name, the
welcome, an announcement, config instructions, a support contact and more.
Everything is done in the bot itself, with no `config.toml` edits and no
restart. Available since version 0.16.0.

- [Quick start](#quick-start)
- [Slots](#slots)
- [Placeholders](#placeholders)
- [Formatting and limits](#formatting-and-limits)
- [Two languages](#two-languages)
- [Welcome](#welcome)
- [Announcement and broadcast](#announcement-and-broadcast)
- [Export and import as a file](#export-and-import-as-a-file)
- [Language mode](#language-mode)
- [Storage and backup](#storage-and-backup)
- [Why a text was rejected](#why-a-text-was-rejected)

## Quick start

1. Open «⚙️ Settings → ✏️ Texts». Only the owner sees this section.
2. Pick a slot, for example «🏷 Service name».
3. Press «✏️ ru» or «✏️ en» and send the text in one message. Format it the
   usual Telegram way: bold, italic and links are kept.
4. The bot shows a preview with sample placeholder values (your name, the
   default limit, a date 30 days ahead). Press «✅ Save», «✏️ Again» or
   «Cancel».

The text takes effect as soon as it is saved.

On the slot card, «👁 Preview ru/en» shows the saved text, and «♻️ Reset»
removes the slot in both languages and brings back the bot's standard
behaviour (for the announcement, the audience and end date are reset too).

Pressing «Save» on an outdated preview writes nothing, and the bot says so.
A preview becomes outdated when you close the dialog, send a newer text, or
the bot restarts. Open the slot and send the text again.

## Slots

There are eight slots, each in two languages.

| Slot | Key in the file | Where it appears | Placeholders | Limit |
|---|---|---|---|---|
| 🏷 Service name | `service_name` | instead of «AmneziaWG» in menu headers | — | 32 |
| 👋 Welcome | `welcome` | to a new user when they are added, instead of the standard one | `{service}` `{support}` `{name}` `{limit}` `{date}` | 1000 |
| 📢 Announcement | `motd` | a paragraph under the header for users («My configs») and group admins; the owner does not see it | `{service}` `{support}` | 600 |
| 📄 Config instructions | `config_note` | a separate message after an issued config | `{service}` `{support}` | 1500 |
| 🆘 Support | `support` | in «Help», on the «My configs» screen, in the limit and deadline messages, in the `{support}` placeholder | `{service}` | 200 |
| ⏳ How to renew | `renew_note` | added to the deadline warning and the expiry message | `{service}` `{support}` `{date}` | 600 |
| ℹ️ Help | `help` | the «ℹ️ Help» screen for users and group admins | `{service}` `{support}` | 3000 |
| ⛔ Reply to strangers | `denied` | the reply to any message from a person without access | `{service}` `{support}` | 600 |

A few notes on the table.

- **Support** is embedded in the bot's own sentences: «Your access has
  expired, contact: *your text*.», «Limit reached — delete a config you no
  longer need or contact: *your text*.», and in «Help» it is printed as
  «Support: *your text*». So a short contact works best here: `@my_support`
  or `support@example.com`. Without this slot the bot says «contact the
  administrator».
- **Help**: users and group admins get the «ℹ️ Help» button when «Help» or
  «Support» is set. If neither is set, there is no button.
- **Reply to strangers** replaces the reply to any message from a person
  without access, not only to `/start`. Button presses from such people are
  still ignored.
- **Config instructions** suit app links and import steps: the message
  arrives every time a person receives a config.

## Placeholders

| Placeholder | Value | Counts towards the limit as |
|---|---|---|
| `{service}` | the service name (the «Service name» slot, «AmneziaWG» by default) | 32 |
| `{support}` | the «Support» slot text (empty if not set) | 200 |
| `{name}` | the person's Telegram name | 64 |
| `{limit}` | their config limit | 2 |
| `{date}` | the access end date or «no end date» | 20 |

- A placeholder works only in the slots where it is allowed (see the slot
  table). Elsewhere `{…}` stays as plain text.
- Substituted values are escaped (`<`, `>`, `&`, `"`), so a person's name
  cannot inject markup into your text.
- `{support}` is substituted with the `{service}` inside «Support» already
  filled in.
- If no visible characters are left after substitution (for example, the
  text is just `{support}` and «Support» is not set), the text is not sent:
  the bot's standard text applies, and the announcement is not shown and
  counts as not delivered in a broadcast.

A welcome example:

```
Hello, {name}! This is {service}.
You can have {limit} configs, access until {date}.
Questions: {support}
```

## Formatting and limits

Format the text with Telegram's own tools right in the message. Bold,
italic, underline, strikethrough, code, code block, link, quote and spoiler
are supported. Premium emoji lose their styling and stay an ordinary
character.

Internally the bot stores the text as HTML. This matters for the
[file import](#export-and-import-as-a-file), where you write the tags
yourself:

- allowed tags are `b`, `i`, `u`, `s`, `code`, `pre`, `a href`, `blockquote`,
  `tg-spoiler`;
- links only with the `http`, `https` and `tg` schemes;
- the characters `<`, `>`, `&` in the text are written as `&lt;`, `&gt;`,
  `&amp;`;
- any other tag, an unclosed or wrongly nested tag is rejected with an
  explanation;
- tag names may be written in any case and are stored in lowercase.

«Service name» and «Support» are stored as plain single-line text:
formatting is dropped, a line break is rejected.

An empty (whitespace-only) text is rejected. To remove a text, use
«♻️ Reset» or an empty string in the file.

**How length is counted.** The limit is in visible characters, counted the
way Telegram does, in UTF-16 units: most emoji take two characters. Tags are
not counted, and an entity such as `&lt;` is one character. A placeholder
counts at its maximum, not at its current value: a welcome with `{name}` and
`{support}` «weighs» 264 characters more than the rest of its text. So a
text can be rejected even though it looks shorter than the limit.

## Two languages

Every slot has a Russian and an English text. A person sees the text in
their language. If the slot is empty in their language, the other language
is used. If the slot is set nowhere, the bot's standard text applies.

Filling in one language is enough: everyone will see it. The editor marks
such a language as «not set (ru is shown)».

## Welcome

The «Welcome» slot goes to a new user as a separate message instead of the
standard one.

- If the person has not chosen a language yet, they first see the language
  picker, then the welcome.
- If the bot could not write to the person first (they have not opened the
  bot yet), the welcome waits and arrives on their first `/start` or
  language choice.

## Announcement and broadcast

The announcement is shown as a paragraph under the header: to users on the
«My configs» screen, to group admins in their menu. Owners do not see it.
The slot card has three extra buttons.

**👥 Audience** switches the recipients: «everyone» (users and group
admins), «users» or «group admins».

**⏱ End date** sets how long until the announcement is taken down: a number
and a unit `h`, `d` or `w` (`12h`, `3d`, `2w`). An expired announcement is
not shown but stays in the slot. «✖️ Remove end date» makes it open-ended.

**📣 Send to everyone now** sends the announcement to each recipient as a
separate message, without waiting for the person to open the bot. The button
works while the announcement is set and not expired. The bot shows the
number of recipients and waits for confirmation, and when it finishes it
sends a «delivered / not delivered» report.

How a broadcast works:

- Recipients are users and group admins per the chosen audience, without
  duplicates. Owners do not get it. A user with an expired deadline does not
  get it as a user, but if they are also a group admin and the audience
  includes admins, they still receive it.
- Messages go out one at a time with a pause of about 50 ms, to each person
  in their language. At most one broadcast runs at a time; pressing again
  says one is already running.
- The text is taken at the moment of sending. If the announcement was
  removed, expired, or the person no longer fits the audience, nothing is
  sent to them and they count as not delivered.
- A recipient the bot cannot write to (never opened the bot or blocked it)
  also counts as not delivered. The others are not affected.
- If Telegram asks to wait because of the sending rate, the broadcast waits
  the given time, at most 30 seconds, and tries that recipient once more. If
  that fails too, they count as not delivered.
- A broadcast is not resumed after a bot restart: one cut off midway is not
  finished and sends no report. Run it again.

## Export and import as a file

The buttons are at the bottom of the slot list.

«📤 Export» sends `awgram-texts.toml`: every slot in both languages (unset
ones as an empty string) and the announcement audience. Edit the file in any
editor and bring it back with «📥 Import». This is handy for preparing texts
in advance, moving them between servers and keeping them in git.

```toml
version = 1

[service_name]
ru = "Мой VPN"
en = "My VPN"

[welcome]
ru = "Привет, <b>{name}</b>! Ваш лимит: {limit}."
en = """
Hello, <b>{name}</b>! Your limit is {limit}.
Access until {date}."""

[support]
en = "@my_support"

[motd]
ru = ""
en = "Maintenance tomorrow from 02:00 to 03:00"
audience = "users"
```

File rules:

- `version = 1` is required. An unknown version is rejected without parsing
  the rest.
- The file is UTF-8, at most 64 KB. A leading BOM is fine.
- The file's sections are the slot keys from the [table](#slots), each with
  the keys `ru` and `en`.
- Values are the same HTML that is stored in the slots, with the same
  [tags and limits](#formatting-and-limits). In «Service name» and «Support»
  tags are dropped.
- `audience` is allowed only in `[motd]` and takes `"all"`, `"users"` or
  `"admins"`.
- **A missing key leaves the slot alone. Exactly an empty string `""`
  clears the language.** A whitespace-only string is an error, not a clear.
- The announcement end date and the language mode are not part of the file;
  an import does not change them.

The file is applied whole or not at all. Any error (unknown slot or key, bad
markup, over the limit, wrong audience) rejects the whole file; the bot
lists the first 10 problems and the number of the rest.

An accepted file is first shown as a summary: how many values will change,
will be cleared and stay unchanged. Changing only the announcement audience
also counts as a change. «✅ Apply» writes everything in one transaction. On
an outdated summary nothing is applied: upload the file again.

## Language mode

The «🌐 Languages» button on the Settings screen cycles the mode: «both» →
«ru only» → «en only».

In single-language mode:

- everyone, owners included, gets the interface in that language;
- the language buttons are hidden, and the language is not asked on first
  start;
- the text editor shows only that language;
- if a slot has no text in that language but has one in the other, the other
  one is shown.

Language choices people made earlier are not erased and apply again after
you return to «both». Texts in the hidden language stay in place too. But
«♻️ Reset» removes a slot in both languages in any mode.

## Storage and backup

The texts, the announcement parameters and the language mode are stored in
the bot DB, not in `config.toml`:

| Key | What it holds |
|---|---|
| `text:<slot>:<ru\|en>` | the slot text in a language |
| `motd_meta` | the announcement audience and end date |
| `languages` | the language mode |
| `welcome_pending:<id>` | a welcome waiting for the first `/start` |

So they are part of the bot DB backup and come back with it on restore (see
[docs/operations.en.md](operations.en.md)). No separate migration is needed:
the DB schema has not changed since version 0.15.0.

## Why a text was rejected

| Bot message | What to do |
|---|---|
| the text is empty | send a non-empty text; to clear a slot use «♻️ Reset» |
| too long: N characters, the limit is M | shorten the text; remember that placeholders count at their longest and emoji as two characters |
| it must be one line | remove the line break in «Service name» and «Support» |
| formatting “…” is not supported | remove the tag that is not in the allowed list |
| formatting is nested incorrectly | close tags in the reverse order of opening |
| link “…” is not accepted | keep only `http`, `https` and `tg` links |
| the characters <, > and & must be escaped | in the file replace them with `&lt;`, `&gt;`, `&amp;` |
| Text is needed — photos, stickers and files won't do | send an ordinary text message |
| This preview is outdated | open the slot and send the text again |
| The file was rejected, nothing changed | fix the listed problems and upload the file again |
