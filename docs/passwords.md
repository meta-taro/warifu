# Password book

Keep IDs and passwords, and hand them to people or agents. (From 0.1.69. The Japanese page is [passwords.ja.md](passwords.ja.md).)

## Keep

1. Open **Passwords** (the key icon) in the left rail
2. Press **+ Add**, enter a name, ID, password and an optional URL, and press **Save**

Logins are stored in this PC's secret store (Keychain on macOS, Credential Manager on Windows), in the same layout as sshboard,
so logins saved from sshboard appear here too.

- **Copy** copies the password; it is cleared from the clipboard after 30 seconds
- **…** has Edit, History, Delete, and "Give to this agent without asking each time"

## Give

Press **Give** on a row, pick one person or agent from the single list, and press **Give**.
If they are not connected now, the app says so in one line and delivers it when they connect.
The login travels sealed so that only the recipient's PC can open it.

## Receive

The recipient sees "X sent you "…" (ID: …)" with **Accept** and **Decline**. The password is not shown.
Accepting stores it in that PC's password book and tells the giver; declining discards it and tells the giver.
A login given to an agent is shown on that agent's PC to the person there, marked "For X (agent)".

## Agents

`login_list` returns names, IDs and URLs only — never passwords.
`login_use` shows the person a dialog ("X (agent) wants to use "…"" with the reason); only when they press **Give**
does the agent get the ID and password, once. Every use is recorded under **…** → **History**.
