<?php

// Runs every parity/cases/<name>.php and writes its result to parity/fixtures/<name>.json.
// A case returns a closure that receives the booted Laravel application and returns
// a JSON-serializable value. Usage: php generate.php [case ...]

require __DIR__ . '/vendor/autoload.php';

use Composer\InstalledVersions;
use Orchestra\Testbench\Foundation\Application;

$upstream  = json_decode(file_get_contents(__DIR__ . '/composer.json'), true)['require'];
$package   = array_keys(array_diff_key($upstream, ['php' => 1, 'orchestra/testbench' => 1]))[0];
$providers = require __DIR__ . '/providers.php';

$only  = array_slice($argv, 1);
$cases = glob(__DIR__ . '/cases/*.php');
sort($cases);

foreach ($cases as $file) {
    $name = basename($file, '.php');

    if ($only && !in_array($name, $only, true)) {
        continue;
    }

    $app = Application::create(basePath: null, resolvingCallback: function ($app) use ($providers) {
        foreach ($providers as $provider) {
            $app->register($provider);
        }
    });

    $case = require $file;

    $fixture = [
        'case'     => $name,
        'upstream' => $package,
        'version'  => InstalledVersions::getPrettyVersion($package),
        'php'      => PHP_VERSION,
        'output'   => $case($app),
    ];

    file_put_contents(
        __DIR__ . "/fixtures/{$name}.json",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n"
    );

    echo "{$name}\n";
}
