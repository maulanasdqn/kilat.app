# CI and deploy

The workflow `.github/workflows/ci.yml` runs on a self-hosted runner on vivobook.
GitHub-hosted machines do not run any job.

## What runs

1. A push to `develop` starts the `Check` job. You can also start it from the Actions page.
2. `check.sh` runs `cargo fmt --check`, clippy for the workspace and for the WASM UI, the STE checks, and the tests.
3. If all checks pass, the `Deploy` job runs `deploy.sh`.
4. `deploy.sh` builds the api, worker, and ui images, and loads them on the 3 nodes.
5. If an image is missing on a node, the deploy stops before `kubectl apply`.
6. If a rollout or the health check fails, the script rolls back each app and stops.
7. If the deploy works, the script pushes a `build: deploy` commit on top of the newest `develop`. A commit with the subject prefix `build:` does not start the workflow.

The tests use a port-forward to the cluster SurrealDB, in the `kilat_test` namespace.
Each test makes a new database. After the tests, the script removes each test database, one at a time, because old test databases make SurrealDB slow.
The script unsets `KILAT_TEST_AMQP_URL`, because the queue tests drain the live job queue.

## The runner

The runner is the nixpkgs `github-runner` package, at `~/.github-runner-pkg`.
The systemd user service `github-runner` starts it. Its state is in `~/.github-runner`.
The cargo target folder is `~/.cache/kilat-ci/target`, so builds keep their cache.
CI builds have no debug info, because the test binaries with debug info used 61 GB.

WARNING: Do not let the vivobook disk fill. A full disk pauses the 3 node VMs with the state `io-error`, and the API stops.
The scripts stop before a build if the disk has less than 40 GB free.
To resume the VMs after you free space, send the QMP command `cont` to `/var/lib/microvms/<vm>/<vm>.sock` for each VM.

WARNING: Do not run `REMOVE NAMESPACE kilat_test` when the namespace has many databases. On 2026-12-29 it held SurrealDB for more than 10 minutes, and the API gave 503.

To see the runner log, run `journalctl --user -u github-runner -f` on vivobook.
To stop the runner, run `systemctl --user stop github-runner` on vivobook.

CAUTION: Run `nix build -o ~/.github-runner-pkg nixpkgs#github-runner` to update the runner. GitHub refuses a runner that is too old, and this runner cannot update itself.

WARNING: Do not approve a workflow run from a fork pull request before you read its changes. The repo is public, and a fork can change the workflow file to run code on vivobook. GitHub asks for approval only for first-time contributors.
