# WhatsApp auto-reply bot

A small Rust program that answers private WhatsApp chats using Claude. It runs
on cPanel in `/home4/juicyly/wabot`, outside the public website.

## Turn it on

Have the spare phone with you.

1. Create an API key at https://platform.claude.com and set a monthly spending limit there.
2. In cPanel, open **File Manager > wabot**. Right-click `config.env` and choose **Edit**.
3. Paste the key after `ANTHROPIC_API_KEY=`. Put the spare number after `PHONE=`, digits only, starting with 218. Save. Never put the key in a chat or in this repo.
4. Delete `STOPPED.txt`. The bot starts within a minute.
5. Click **Reload** and open `LINK-CODE.txt`. On the spare phone, go to **WhatsApp > Linked devices > Link a device > Link with phone number instead** and type the code.

You have about 5 minutes to link it before it stops. If it does, repeat steps 4 and 5.

## Pause or stop

- Pause: create a file named `PAUSE` in the `wabot` folder. Delete it to resume.
- Unlink: on the spare phone, remove the device under **Linked devices**.
- Stop completely: delete the cron job in cPanel, then unlink the device.

## How it behaves

- Answers every private chat. Ignores groups, statuses and messages over an hour old.
- Waits 30 seconds after a message, and at least 30 seconds between any two replies.
- Stays quiet in a chat for 30 minutes after the owner replies there.
- Sends at most 15 replies an hour per chat and 200 a day. Change these in `config.env`.
- `persona.txt` on the server sets its voice and facts. Edits apply without a restart.

A cron job runs this every minute. Extra copies exit at once:

    umask 077; /home4/juicyly/wabot/wabot >> /home4/juicyly/wabot/bot.log 2>&1

This uses an unofficial WhatsApp connection, so WhatsApp may ban the number.

## Build

Needs Rust 1.95 or newer, Zig and `cargo-zigbuild`. Last built with Rust 1.100.0.

    cargo test
    cargo zigbuild --release --target x86_64-unknown-linux-musl

Upload the binary to `/home4/juicyly/wabot/wabot` with permissions 0700. For a new
install, also copy `config.env.example` to `config.env` and `persona.example.txt`
to `persona.txt`, both with permissions 0600.
