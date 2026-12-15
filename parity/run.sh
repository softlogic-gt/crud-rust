#!/usr/bin/env sh
# Regenerates parity/fixtures from the PHP package, inside Docker.
# Usage: parity/run.sh [case ...]
#
# Composer installs with network access. The cases then run with --network none: the throwaway
# MySQL (also without a network) and the PHP container share a unix socket through a directory.
set -eu

dir=$(cd "$(dirname "$0")" && pwd)
database=csgt-crud-parity-mysql
socket=$(mktemp -d)
chmod 777 "$socket"

cleanup() {
    docker rm -f "$database" >/dev/null 2>&1 || true
    docker run --rm --volume "$socket":/socket alpine:3 rm -rf /socket/mysqld.sock /socket/mysqld.sock.lock >/dev/null 2>&1 || true
    rm -rf "$socket" 2>/dev/null || true
}
trap cleanup EXIT INT TERM
cleanup
socket=$(mktemp -d)
chmod 777 "$socket"

docker build --quiet --tag csgt-crud-parity "$dir" >/dev/null

docker run --rm \
    --user "$(id -u):$(id -g)" \
    --env COMPOSER_HOME=/tmp/composer \
    --volume "$dir":/parity \
    --workdir /parity \
    csgt-crud-parity \
    sh -c 'composer install --quiet --no-interaction --no-progress ${PARITY_COMPOSER_FLAGS:-}'

docker run --detach --name "$database" --network none \
    --env MYSQL_ROOT_PASSWORD=password --env MYSQL_DATABASE=parity \
    --volume "$socket":/var/run/mysqld \
    mysql:8.4 --socket=/var/run/mysqld/mysqld.sock >/dev/null

# The image first starts a temporary server (no network, same socket); the real one logs its port.
until docker logs "$database" 2>&1 | grep -q "ready for connections.*port: 3306"; do
    sleep 1
done

docker run --rm --network none \
    --user "$(id -u):$(id -g)" \
    --env PARITY_DB_SOCKET=/socket/mysqld.sock \
    --volume "$dir":/parity \
    --volume "$socket":/socket \
    --workdir /parity \
    csgt-crud-parity \
    php generate.php "$@"
