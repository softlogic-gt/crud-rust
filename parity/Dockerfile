# PHP with pdo_mysql: the cases run the package's migrations against a real MySQL.
FROM php:8.3-cli

RUN apt-get update \
    && apt-get install --no-install-recommends --yes git unzip \
    && docker-php-ext-install pdo_mysql \
    && rm -rf /var/lib/apt/lists/*

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
