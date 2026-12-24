# Move the Zonehook accounts

This folder has the tools that copy the Zonehook accounts to kilat.
Issue #17 has the full plan.
Use a copy of the two databases until the owner says yes to the real move.

## What moves now

- The people, with the same email and the same password
- The workspaces and who works in them
- The brand: name, website, offer, buyers, language, tone, colors, countries, time zone and competitors
- The credits that the person did not use, and the last day of the month
- The paid plan

The report counts the work that does not move yet: the drafts, the planned posts and the connected channels.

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

## Rules

- You can run it again. The same person gets the same id, and the new numbers replace the old numbers.
- It does not touch a workspace after a person opened it on kilat.
- It does not touch an email that has a kilat account. The report shows the workspace.
- It never writes to the Zonehook database.
