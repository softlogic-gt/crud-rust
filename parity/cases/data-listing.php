<?php

// The JSON of POST /clients/data for a set of requests against the fixed dataset: paging, ordering
// (local, related, expression, multi), column filters, fixed wheres, scopes, joins and row options.

require_once dirname(__DIR__) . '/lib.php';

return function ($app) {
    parity_dataset($app);

    $data = function (callable $declare, array $input) {
        $crud = parity_crud($declare);
        $request = parity_post('/clients/data', $input);

        return parity_json($crud->callAction('data', [$request]));
    };
    $clients = fn ($crud) => parity_declare_clients($crud);
    $order = fn (int $column, string $dir = 'asc') => [['column' => $column, 'dir' => $dir]];
    $filter = fn (int $column, $value) => ['filters' => [['column' => $column, 'value' => $value]]];
    $page = ['draw' => 3, 'start' => 0, 'length' => 50];

    return [
        'first-page'          => $data($clients, ['draw' => 1, 'start' => 0, 'length' => 3, 'order' => $order(0)]),
        'second-page'         => $data($clients, ['draw' => 2, 'start' => 3, 'length' => 3, 'order' => $order(0)]),
        'past-the-end'        => $data($clients, ['draw' => 2, 'start' => 30, 'length' => 3, 'order' => $order(0)]),
        'no-order'            => $data($clients, $page),
        'order-id-desc'       => $data($clients, $page + ['order' => $order(0, 'desc')]),
        'order-name-desc'     => $data($clients, $page + ['order' => $order(1, 'desc')]),
        'order-related'       => $data($clients, $page + ['order' => $order(2)]),
        'order-related-desc'  => $data($clients, $page + ['order' => $order(2, 'desc')]),
        'order-expression'    => $data($clients, $page + ['order' => $order(4, 'desc')]),
        'order-unknown-column' => $data($clients, $page + ['order' => $order(99)]),
        'order-two-columns'   => $data($clients, $page + ['order' => [['column' => 5, 'dir' => 'asc'], ['column' => 1, 'dir' => 'desc']]]),
        'order-bad-direction' => $data($clients, $page + ['order' => $order(1, 'sideways')]),
        'filter-local'        => $data($clients, $page + $filter(1, 'a')),
        'filter-related'      => $data($clients, $page + $filter(2, 'mex')),
        'filter-multi'        => $data($clients, $page + $filter(3, 'vip')),
        'filter-expression'   => $data($clients, $page + $filter(4, 'Acme1')),
        'filter-two'          => $data($clients, $page + ['filters' => [['column' => 1, 'value' => 'a'], ['column' => 2, 'value' => 'guat']]]),
        'filter-trimmed'      => $data($clients, $page + $filter(1, '  beta  ')),
        'filter-percent'      => $data($clients, $page + $filter(1, '%')),
        'filter-no-match'     => $data($clients, $page + $filter(1, 'zzz')),
        'filter-ignored'      => $data($clients, $page + ['filters' => [
            ['column' => 'x', 'value' => 'a'], ['column' => 99, 'value' => 'a'], ['column' => 1, 'value' => '  '],
            ['column' => 1], 'junk', ['column' => 1, 'value' => ['a']],
        ]]),
        'filters-not-array'   => $data($clients, $page + ['filters' => 'name']),
        'where'               => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setWhere('active', 1);
        }, $page),
        'where-operator'      => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setWhere('balance', '>', 50);
        }, $page),
        'where-in'            => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setWhereIn('clients.id', [1, 3, 5]);
        }, $page),
        'where-raw'           => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setWhereRaw('balance < 100');
        }, $page),
        'query-scope'         => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setQueryScope(fn ($query) => $query->where('name', '!=', 'Acme'));
            $crud->setQueryScope(fn ($query) => $query->where('active', 1));
        }, $page + $filter(1, 'a')),
        'left-join'           => $data(function ($crud) {
            $crud->setModel(new ParityClient());
            $crud->setField(['field' => 'clients.name', 'name' => 'Name', 'isforeign' => false]);
            $crud->setField(['field' => 'countries.name AS country', 'name' => 'Country', 'isforeign' => false]);
            $crud->setLeftJoin('countries', 'countries.id', '=', 'clients.country_id');
        }, $page + ['order' => $order(1)]),
        'row-options'         => $data(function ($crud) {
            parity_declare_clients($crud);
            $crud->setRowOptions(fn ($client) => ['update' => (bool) $client->active, 'view' => ! $client->active]);
        }, $page),
        'hidden-and-types'    => $data(function ($crud) {
            $crud->setModel(new ParityClient());
            $crud->setField(['field' => 'name', 'name' => 'Name']);
            $crud->setField(['field' => 'secret', 'name' => 'Secret', 'show' => false]);
            $crud->setField(['field' => 'opens_at', 'name' => 'Opens', 'type' => 'time']);
            $crud->setField(['field' => 'born_on', 'name' => 'Born', 'type' => 'date']);
            $crud->setField(['field' => 'registered_at', 'name' => 'Created', 'type' => 'datetime']);
            $crud->setField(['field' => 'balance', 'name' => 'Balance', 'type' => 'numeric']);
        }, $page),
        'same-controller-twice' => (function () use ($clients, $page) {
            $crud = parity_crud($clients);
            $request = parity_post('/clients/data', $page);
            $crud->callAction('data', [$request]);

            return parity_json($crud->callAction('data', [$request]));
        })(),
    ];
};
