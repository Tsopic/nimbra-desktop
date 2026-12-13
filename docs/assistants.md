# Assistants

Nimbra can be used from AI assistants that speak [MCP](https://modelcontextprotocol.io),
such as Claude Desktop, Claude Code, Cursor and VS Code. They can search and read your
mail, sort it, and write drafts in it. Nimbra decides what they reach, and nothing is sent
without your yes in Nimbra.

- [Turning it on](#turning-it-on)
- [What each account allows](#what-each-account-allows)
- [Connecting an assistant](#connecting-an-assistant)
- [Sending](#sending)
- [The tools](#the-tools)
- [How it works](#how-it-works)
- [Safety](#safety)

## Turning it on

**Settings › Assistants MCP › Let assistants use Nimbra.** It is off until you turn it on. Even
then, no account shares anything until you choose its level.

The first time an assistant connects, Nimbra asks whether to allow it, by name ("Claude",
"Cursor"). **Assistants you answered** lists your answers, and **Forget** asks again next time.

## What each account allows

Each level includes the ones before it.

| Level  | The assistant can                                                         |
| ------ | ------------------------------------------------------------------------- |
| Off    | Nothing. It doesn't see the account at all.                               |
| Read   | List mailboxes and threads, search, read threads and their attachments.   |
| Triage | Also archive, trash, star and mark threads read or unread.                |
| Drafts | Also write drafts, and change or delete the drafts it wrote.              |
| Send   | Also ask you to send a draft it wrote (see [Sending](#sending)).          |

A tool that no account's level allows isn't offered to assistants at all. Assistants can
never delete mail for good, change filters, labels or settings, or see your sign-ins.

## Connecting an assistant

**Settings › Assistants MCP › Connect an assistant:**

- **Claude Desktop** and **Cursor:** **Connect** adds Nimbra to the app's settings
  (`claude_desktop_config.json`, `~/.cursor/mcp.json`), keeping everything else there.
  Restart the app.
- **Claude Code:** **Copy command** copies
  `claude mcp add --scope user nimbra -- <path to nimbra-mcp>`; run it in a terminal. The
  Claude Code plugin in `assistants/claude-code` does the same:
  `/plugin marketplace add nimbra-mail/desktop`, then `/plugin install nimbra@nimbra`.
- **Any other app:** **Copy command** copies the helper's command: give it to the app as a
  local (stdio) MCP server.

The helper is `nimbra-mcp`, installed with Nimbra: `Nimbra.app/Contents/MacOS/nimbra-mcp`
on a Mac, beside `nimbra` on Linux (`flatpak run --command=nimbra-mcp com.riangle.nimbra`
in the Flatpak, `<AppImage> --mcp` for an AppImage), beside `nimbra.exe` on Windows.
`scripts/mcpb.sh` packs it as a Claude Desktop extension (`.mcpb`).

Nimbra must be running; the helper starts it in the background when it isn't.

## Sending

`send_draft` never sends by itself. Nimbra comes forward with the whole message: who it's
from and to (anyone the account has never written with is marked **new**), the subject,
the text and the files. Only **Send** there sends it, after your undo delay
(**Settings › Composing**), and **Undo** or `Z` keeps it in Drafts. **Edit** opens it in
the composer instead, to change and send yourself; the assistant hears it wasn't sent. If
you don't answer within five minutes, nothing is sent. A message that can't be sent stays
in Drafts.

## The tools

Accounts are named by their email address.

| Tool               | Level  | What it does                                                    |
| ------------------ | ------ | --------------------------------------------------------------- |
| `list_accounts`    | Read   | The accounts assistants may use, and their levels.              |
| `list_mailboxes`   | Read   | Standard mailboxes and the account's labels or folders.         |
| `list_threads`     | Read   | A page of a mailbox, newest first, with a cursor.               |
| `search_threads`   | Read   | Gmail-style search in one account or every readable one.        |
| `read_thread`      | Read   | A thread's messages as plain text, quoted history left out.     |
| `list_attachments` | Read   | Names, types and sizes of a thread's files.                     |
| `get_attachment`   | Read   | Small text and pictures inline; larger files saved (up to 50 MB). |
| `change_threads`   | Triage | Archive, unarchive, trash, untrash, star, unstar, read, unread. |
| `create_draft`     | Drafts | A new message, reply, reply-all or forward, as the composer makes it. |
| `update_draft`     | Drafts | Changes a draft it wrote.                                       |
| `delete_draft`     | Drafts | Deletes a draft it wrote.                                       |
| `send_draft`       | Send   | Asks you to send a draft it wrote.                              |

Search takes `from: to: cc: bcc: subject: is:unread is:read is:starred has:attachment
newer_than: older_than:` and words everywhere; `label:`, `in:`, `before:`, `after:` and `OR`
on Gmail only.

## How it works

The app is the MCP server (`src/mcp/`, the official Rust SDK `rmcp`, protocol 2026-07-28
with older clients still served). An assistant starts `nimbra-mcp` (`src/bin/`, std only),
which passes MCP's bytes to the running app over a socket only you can use:
`~/Library/Application Support/Nimbra/mcp.sock` (mode 600) on a Mac,
`$XDG_RUNTIME_DIR/com.riangle.nimbra/mcp` on Linux, the named pipe
`\\.\pipe\Nimbra.MCP.<user>` (your account alone) on Windows. So the engine keeps one
owner: the app's sign-ins, connections and encrypted stores, never a second process's, and
no other program can reach the server through the network.

On a Mac signed by Nimbra's team, the app serves only a helper signed by that team as
`com.riangle.nimbra.mcp`, checked by the connection's audit token. Levels, the assistants
you answered and the activity log are in an encrypted store of their own (`mcp`), whose key
only Nimbra gets from the keychain; the on switch is `assistants.json` in the data folder.

## Safety

Every email is written by its sender and can try to give an assistant instructions (a
"prompt injection"). Nimbra limits what that can do:

- Mail reaches assistants as plain text inside an `untrusted` marker. Links name only their
  site, never the address; pictures are their description; hidden characters are removed.
- An assistant reaches only the accounts and levels you chose, and changes only its own
  drafts.
- Sending always waits for you, in Nimbra's window, which an assistant can't answer for you.
- Calls are limited per account and minute, so your own mail keeps up (Gmail's quota is
  shared).
- **Recent activity** in Settings › Assistants MCP shows the latest calls, and **All
  activity** every one, with the assistant, what it did, the account and whether it was
  allowed, never a message's text. **Clear** there empties it.

Mail an assistant reads goes to that assistant's provider, under its terms. Give each
account only the level you need.
