MIGRATION_DIR := "store/migrations"

_default:
    @just --list

# run sqlx migration
migrate *ARGS:
    ./scripts/sqlx-migrate.sh {{ ARGS }}

# run application
run:
    cargo run --package webapp --bin server

# watch application
watch:
    cargo watch --quiet --clear --exec 'run --package server --bin server'

# build tailwind css
tailwind *ARGS:
    ./scripts/tailwind.sh {{ ARGS }}
