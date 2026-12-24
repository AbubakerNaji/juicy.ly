# juicy.ly

Two things live here:

- The website: `index.html`, `style.css`, `img/`, `.htaccess`. Plain HTML and CSS, no build step.
- `wabot/`: a Rust WhatsApp auto-reply bot. Read `wabot/README.md` first.

## Rules

- This repo is public. Never commit API keys, passwords, `config.env`, `persona.txt`, WhatsApp session files or chat history.
- Pushing does not update the live site. In cPanel: Git Version Control > Manage > Pull or Deploy > Update from Remote, then Deploy HEAD Commit.
- `.cpanel.yml` lists what gets copied to the live site. Do not add `wabot/` to it.

## Status, 24 December 2026

- Website, SSL and email hosting are live on cPanel. Sending and receiving email with an outside address still needs a test.
- The bot is installed and its cron job runs. It is waiting for the API key and the WhatsApp link.
- Not tested yet: real WhatsApp messages, real Claude replies, and whether the host allows it to run all day.
