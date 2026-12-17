<?php

// store(), update() and destroy(): what lands in the database and what the action answers.

require_once dirname(__DIR__) . '/lib.php';

use Illuminate\Support\Facades\DB;

return function ($app) {
    parity_dataset($app);

    $declare = function ($crud) {
        $crud->setModel(new ParityClient());
        $crud->setTitle('Clients');
        $crud->setField(['field' => 'id']);
        $crud->setField(['field' => 'name', 'validationRules' => 'required|max:20']);
        $crud->setField(['field' => 'country_id', 'type' => 'combobox', 'collection' => ParityCountry::select('id', 'name')->get()]);
        $crud->setField(['field' => 'tags', 'type' => 'multi']);
        $crud->setField(['field' => 'balance', 'type' => 'numeric', 'validationRules' => 'nullable|numeric|min:0']);
        $crud->setField(['field' => 'active', 'type' => 'bool']);
        $crud->setField(['field' => 'born_on', 'type' => 'date']);
        $crud->setField(['field' => 'registered_at', 'type' => 'datetime']);
        $crud->setField(['field' => 'notes', 'type' => 'textarea']);
        $crud->setHidden(['field' => 'secret', 'value' => 'set-by-hidden']);
        $crud->setignoreFields('ignored');
    };

    $session = fn (Illuminate\Http\Request $request) => $request->setLaravelSession($app['session']->driver());
    $call = function (string $action, string $method, string $uri, array $input, array $args = [], bool $json = false) use ($declare, $session) {
        $request = Illuminate\Http\Request::create($uri, $method, $input);
        if ($json) {
            $request->headers->set('Accept', 'application/json');
        }
        $session($request);

        try {
            $response = parity_crud($declare)->callAction($action, array_merge([$request], $args));
        } catch (Illuminate\Validation\ValidationException $e) {
            return ['validation' => $e->errors()];
        }

        return $response instanceof Illuminate\Http\RedirectResponse
            ? ['redirect' => $response->getTargetUrl()]
            : ['json' => parity_json($response)];
    };
    $row = fn ($id) => ($r = DB::table('clients')->where('id', $id)->first()) ? (array) $r : null;
    $tags = fn ($id) => DB::table('client_tag')->where('client_id', $id)->orderBy('tag_id')->pluck('tag_id')->all();

    $out = [];

    $out['store'] = $call('store', 'POST', '/clients?page=2', [
        '_token' => 'x', 'ignored' => 'nope', 'name' => 'Nova', 'country_id' => '2', 'tags' => ['1', '3'],
        'balance' => '12.5', 'active' => '1', 'notes' => 'Hello',
    ]);
    $out['store-row'] = $row(8);
    $out['store-tags'] = $tags(8);

    $out['store-json'] = $call('store', 'POST', '/clients', ['name' => 'Json', 'balance' => '1'], [], true);
    $out['store-json-row'] = $row(9);

    $out['store-without-multi'] = $call('store', 'POST', '/clients', ['name' => 'Lonely']);
    $out['store-without-multi-tags'] = $tags(10);

    $out['update'] = $call('update', 'PUT', '/clients/1?page=2', [
        'name' => 'Acme 2', 'country_id' => '3', 'tags' => ['2'], 'active' => '0', 'balance' => '99',
    ], [1]);
    $out['update-row'] = $row(1);
    $out['update-tags'] = $tags(1);

    $out['update-clears-multi'] = $call('update', 'PUT', '/clients/3', ['name' => 'Cielo'], [3]);
    $out['update-clears-multi-tags'] = $tags(3);

    $out['update-json'] = $call('update', 'PUT', '/clients/2', ['name' => 'Beta 2'], [2], true);

    $out['update-template-text'] = $call('update', 'PUT', '/clients/5', ['name' => 'Eco {{ y }}'], [5]);
    $out['update-template-text-row'] = $row(5);

    $out['date-utc'] = $call('update', 'PUT', '/clients/4', [
        'name' => 'Delta', 'registered_at' => '2026-05-01 10:00:00', 'born_on' => '2026-05-01', '__tz__' => '-6',
    ], [4]);
    $out['date-utc-row'] = $row(4);

    $out['date-no-tz'] = $call('update', 'PUT', '/clients/6', ['name' => 'Fenix', 'registered_at' => '2026-05-01 10:00:00'], [6]);
    $out['date-no-tz-row'] = $row(6);

    $out['invalid-required'] = $call('store', 'POST', '/clients', ['name' => '']);
    $out['invalid-max'] = $call('store', 'POST', '/clients', ['name' => str_repeat('x', 21)]);
    $out['invalid-numeric'] = $call('store', 'POST', '/clients', ['name' => 'ok', 'balance' => 'abc']);
    $out['invalid-min'] = $call('store', 'POST', '/clients', ['name' => 'ok', 'balance' => '-1']);
    $out['invalid-two'] = $call('store', 'POST', '/clients', ['balance' => '-1']);
    $out['invalid-count'] = DB::table('clients')->count();

    $out['destroy'] = $call('destroy', 'DELETE', '/clients/7', [], [7]);
    $out['destroy-row'] = $row(7);
    $out['destroy-flash'] = [
        'message' => $app['session']->driver()->get('message'),
        'type' => $app['session']->driver()->get('type'),
    ];
    $out['destroy-json'] = $call('destroy', 'DELETE', '/clients/6', [], [6], true);
    $out['destroy-missing'] = $call('destroy', 'DELETE', '/clients/99', [], [99], true);

    return $out;
};
