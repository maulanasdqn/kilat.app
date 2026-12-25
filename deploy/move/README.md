# Move the Zonehook accounts

This folder has the tools that copy the Zonehook accounts to kilat.
Issue #17 has the full plan.
Use a copy of the two databases until the owner says yes to the real move.

## What moves now

- The people, with the same email, the same password and the same role: owner or editor
- The workspaces and who works in them
- The brand: name, website, offer, buyers, language, tone, colors, countries, time zone and competitors
- The credits that the person did not use, and the last day of the month
- The paid plan

The report counts the work that does not move yet: the drafts, the planned posts and the connected channels.

## Who waits

A workspace stays in Zonehook when one of these rules is true:

- It has a channel that posts by itself: WordPress, Ghost, YouTube, Instagram, Facebook or Threads. A channel that asks for a new login counts too
- A person in it uses a second login step

The report shows how many workspaces and people each rule holds back. Run the move again when kilat has these channels.

## How to run it

1. Make an empty folder that only you can read. The export has password hashes in it.
2. Export the old database. The command only reads. All rows come from the same moment.

   ```sh
   umask 077 && mkdir move-export && cd move-export
   psql -X "$ZONEHOOK_DATABASE_URL" -f ../deploy/move/export.sql
   ```

3. Load the export into the test database.

   ```sh
   export SURREAL_URL=ws://localhost:8000 SURREAL_DB=move_test SURREAL_PASS=...
   cargo run --release -p kilat-api --bin kilat-move -- move-export
   ```

4. Read the report. The program ends with an error when one number is different or when some work did not move.
5. Delete the folder.

## Test with a real copy

Start kilat with no `SMTP_URL` when the test database has a copy of the real accounts. Then no real person gets an email from your test.

## Rules

- You can run it again. The same person gets the same id, and the new numbers replace the old numbers.
- It does not touch a workspace after a person opened it on kilat.
- It does not touch an email that has a kilat account. The report shows the workspace.
- It never writes to the Zonehook database.
- kilat sends no email to a moved person before the first login. The email about the move and the link for a new password are the two exceptions.
