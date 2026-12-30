#!/bin/sh
set -eu

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

[ "${DB_CONNECTION:-}" = postgres ] || fail 'Set DB_CONNECTION=postgres.'
case ${DATABASE_URL:-} in
    postgres://*|postgresql://*) ;;
    *) fail 'Set DATABASE_URL to a PostgreSQL connection URI.' ;;
esac
: "${APP_KEY:?Set APP_KEY before starting Taskboard.}"

if [ "${RENDER:-}" = true ]; then
    APP_URL=${APP_URL:-${RENDER_EXTERNAL_URL:-}}
    case ${APP_URL:-} in
        https://?*) ;;
        *) fail 'Set APP_URL to the public HTTPS URL on Render.' ;;
    esac
    export APP_URL
    export GOOGLE_REDIRECT_URI="${APP_URL%/}/auth/google/callback"
    export GITHUB_REDIRECT_URI="${APP_URL%/}/auth/github/callback"

    database_uri=${DATABASE_URL%%\#*}
    case $database_uri in
        *\?*) query=${database_uri#*\?} ;;
        *) query= ;;
    esac
    verified=false
    while [ -n "$query" ]; do
        option=${query%%&*}
        case ${option%%=*} in
            *%*|*+*) fail 'Use literal parameter names in DATABASE_URL.' ;;
            sslmode|ssl-mode)
                [ "$option" = sslmode=verify-full ] && [ "$verified" = false ] \
                    || fail 'Set sslmode=verify-full exactly once in DATABASE_URL.'
                verified=true
                ;;
        esac
        [ "$query" != "$option" ] || break
        query=${query#*&}
    done
    [ "$verified" = true ] || fail 'Set sslmode=verify-full in DATABASE_URL.'
fi
: "${APP_URL:?Set APP_URL to the public URL.}"

migration_pid=
server_pid=
scheduler_pid=

stop() {
    trap '' TERM INT
    for pid in "$migration_pid" "$server_pid" "$scheduler_pid"; do
        [ -z "$pid" ] || kill -TERM "$pid" 2>/dev/null || true
    done
    for pid in "$migration_pid" "$server_pid" "$scheduler_pid"; do
        [ -z "$pid" ] || wait "$pid" 2>/dev/null || true
    done
    exit "$1"
}

trap 'stop 143' TERM
trap 'stop 130' INT

./taskboard migrate --force &
migration_pid=$!
wait "$migration_pid"
migration_pid=

./taskboard serve --host 0.0.0.0 --port "${PORT:-10000}" &
server_pid=$!
./taskboard schedule:work &
scheduler_pid=$!

while kill -0 "$server_pid" 2>/dev/null && kill -0 "$scheduler_pid" 2>/dev/null; do
    sleep 1
done

if ! kill -0 "$server_pid" 2>/dev/null; then
    exited_pid=$server_pid
    server_pid=
    exited_command=serve
else
    exited_pid=$scheduler_pid
    scheduler_pid=
    exited_command=schedule:work
fi

status=0
wait "$exited_pid" || status=$?
printf 'Taskboard %s exited with status %s.\n' "$exited_command" "$status" >&2
# Both processes must remain available, including when one exits cleanly.
if [ "$status" -eq 0 ]; then
    status=1
fi
stop "$status"
