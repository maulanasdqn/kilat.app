# Move the Zonehook accounts

This folder has the tools that copy the Zonehook accounts to kilat.
Issue #17 has the full plan.
Use a copy of the two databases until the owner says yes to the real move.

## What moves now

- The people, with the same email, the same password and the same role: owner or editor. A person who uses a second login step moves without the password
- The workspaces and who works in them
- The brand: name, website, offer, buyers, language, tone, colors, countries, time zone and competitors
- The credits that the person did not use, and the last day of the month
- The paid plan
- The drafts, with their words, their pictures and their clips. Each format of a Zonehook draft becomes one post
- The planned posts, with the same place and the same time. A second time for the same draft becomes a copy of the post
- The dates of the posts that went out

The report counts the work that does not move: the connected channels, the archive and the drafts with no words.
A date that nobody approved in Zonehook does not become a plan. The draft moves with no plan.
This rule also applies to a planned post that waits for a new approval after a change.

The script of a video does not become its caption. The caption has the title and the description of the video.
The page shows the script as scenes.

A person cannot change these posts in kilat yet: a blog post, a carousel, a video, and a thread for X.
A person can read them, copy the words and download the files.

## Who waits

A workspace stays in Zonehook when one of these rules is true:

- It has a channel that posts by itself: WordPress, Ghost, YouTube, Instagram, Facebook or Threads. A channel that asks for a new login counts too
- It has a planned post for a channel that is not in kilat, such as WordPress or YouTube

A person who uses a second login step sets a new password with the link in the email. Then the person turns on the second step in kilat.
The key of the old code app does not move, because Zonehook locks it with its own secret. Set `BLOG_KEY` before the move, or kilat cannot offer the second step.

The report shows how many workspaces and people each rule holds back. Run the move again when kilat has these channels.

## How to run it

1. Make an empty folder that only you can read. The export has password hashes in it.
2. Export the old database. The command only reads. All rows come from the same moment.

   ```sh
   umask 077 && mkdir move-export && cd move-export
   psql -X "$ZONEHOOK_DATABASE_URL" -f ../deploy/move/export.sql
   ```

3. Get the files. `files.txt` has one key on each line. Save each file as `move-export/files/<key>`.

   - Pictures are in the general bucket of Zonehook. Clips (`.mp4`) are in its media bucket
   - kilat cannot read an SVG logo. Make a PNG picture from it and save it as `<key>.png`, for example `logo.svg.png`

4. Load the export into the test database. `MEDIA_DIR` is the folder for the files. For a bucket, use the same `S3_` settings as the API.

   ```sh
   export SURREAL_URL=ws://localhost:8000 SURREAL_DB=move_test SURREAL_PASS=...
   export MEDIA_DIR=./move-media
   cargo run --release -p kilat-api --bin kilat-move -- move-export
   ```

5. Read the report. The program ends with an error when one number is different or when some work did not move. A lost file makes the number of files different, and the report shows its key.
6. Delete the folder.

## Tell the people

`kilat-move-mail` sends the email about the move. Send it 7 days before the move, and one more time on the day of the move.

```sh
export SMTP_URL=... SITE_URL=https://kilat.app
export MOVE_MAIL_FROM="Zonehook <hello@example.com>" SUPPORT_EMAIL=help@example.com
cargo run --release -p kilat-api --bin kilat-move-mail -- move-export 2027-01-18
cargo run --release -p kilat-api --bin kilat-move-mail -- move-export 2027-01-18 send
cargo run --release -p kilat-api --bin kilat-move-mail -- move-export moved send
```

- Use the settings of the real database and the real media store. Make a new export first
- Without the word `send` it only counts the people. No email goes out
- `MOVE_MAIL_FROM` has the name that the person knows. The mail service must accept its domain
- An answer goes to `SUPPORT_EMAIL`. A person must read this inbox
- Only the people who move get it. A workspace that waits, or that a person opened on kilat, gets nothing before the move
- The second email goes only to a workspace that is in kilat. Run `kilat-move` first
- You can run it again. One person gets each email one time for each workspace
- "Download my work" is a secret link to one zip file. It works for 90 days, with no login. The zip has the words, the photos and the clips of the drafts
- A person with no confirmed address gets no email. The report counts them

## Send the old addresses

kilat knows the addresses of Zonehook below `/zonehook`. For example, `https://kilat.app/zonehook/app/studio/<id>` opens the same draft in "Your posts".

1. Wait until no workspace waits. A person who still uses Zonehook must not go to kilat.
2. Add one redirect rule on `zonehook.com` with the code 301. Send each address to `https://kilat.app/zonehook` plus the old path and the old query.
3. Leave `/api` out of this rule. The payment service and the "Stop these emails" links still use it.

A draft with a copy for a second place opens as its first post. A page that kilat does not have opens Home.

## The copy of the old database

Make a last copy on the day of the move, and keep it for 90 days.

```sh
umask 077 && pg_dump -Fc "$ZONEHOOK_DATABASE_URL" -f zonehook-last.dump
```

- Save the copy and the two buckets in a place that only the owner can open. The copy has password hashes in it
- Try the copy one time with `pg_restore --list zonehook-last.dump`
- Do not remove the old database before the copy is safe
- Delete the copy after 90 days

## Test with a real copy

Start kilat with no `SMTP_URL` when the test database has a copy of the real accounts. Then no real person gets an email from your test.

## Rules

- Run it at an hour with no planned post. A post that goes out between the export and the move is in both apps.
- You can run it again. The same person gets the same id, and the new numbers replace the old numbers.
- It does not touch a workspace after a person opened it on kilat.
- It does not touch an email that has a kilat account. The report shows the workspace.
- It never writes to the Zonehook database.
- kilat sends no email to a moved person before the first login. The email about the move and the link for a new password are the two exceptions.
