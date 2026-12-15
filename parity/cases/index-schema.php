<?php

// What GET /clients answers to the Vue index (Accept: application/vnd.csgt.crud-index+json), and the
// data the HTML page receives, for a few declarations.

require_once dirname(__DIR__) . '/lib.php';

use Csgt\Crud\VueIndex;

return function ($app) {
    parity_dataset($app);

    $schema = function (callable $declare, string $uri = '/clients') {
        $request = Illuminate\Http\Request::create($uri, 'GET');
        $request->headers->set('Accept', VueIndex::MEDIA_TYPE);
        $response = parity_crud($declare)->callAction('index', [$request]);

        return ['headers' => [
            'content-type' => $response->headers->get('Content-Type'),
            'cache-control' => $response->headers->get('Cache-Control'),
            'vary' => $response->headers->get('Vary'),
        ], 'body' => parity_json($response)];
    };

    $page = function (callable $declare, string $uri = '/clients') {
        $request = Illuminate\Http\Request::create($uri, 'GET');
        $view = parity_crud($declare)->callAction('index', [$request]);
        $data = $view->getData();

        return [
            'view' => $view->name(),
            'title' => $data['title'],
            'layout' => $data['layout'],
            'breadcrumb' => $data['breadcrumb'],
            'columns' => array_column($data['columns'], 'field'),
            'filterColumns' => $data['filterColumns'],
            'permisos' => $data['permisos'],
            'orders' => $data['orders'],
            'extraButtons' => $data['extraButtons'],
            'extraActions' => $data['extraActions'],
            'queryParameters' => $data['queryParameters'],
            'perPage' => $data['perPage'],
            'showSearch' => $data['showSearch'],
            'responsive' => $data['responsive'],
            'stateSave' => $data['stateSave'],
        ];
    };

    $full = function ($crud) {
        parity_declare_clients($crud);
        $crud->setPermissions(['create' => true, 'update' => true, 'destroy' => true]);
        $crud->setOrderBy(['column' => 1, 'direction' => 'desc']);
        $crud->setPerPage(25);
        $crud->setExtraAction(['url' => '/clients/import', 'title' => 'Import', 'target' => '_blank']);
        $crud->setExtraButton(['url' => '/clients/{id}/pdf', 'title' => 'PDF', 'icon' => 'fa fa-file', 'class' => 'btn-warning', 'confirm' => true]);
        $crud->setExtraButton(['url' => '/clients/log']);
    };
    $bare = function ($crud) {
        $crud->setModel(new ParityClient());
        $crud->setField(['field' => 'name', 'name' => 'Name', 'class' => 'text-end']);
        $crud->setField(['field' => 'balance', 'type' => 'numeric', 'decimals' => 2]);
        $crud->setField(['field' => 'logo', 'type' => 'image', 'filepath' => '/img/', 'filewidth' => 50]);
        $crud->setShowSearch(false);
        $crud->setResponsive(false);
        $crud->setTitle('Bare');
    };
    $partial = function ($crud) {
        parity_declare_clients($crud);
        $crud->setPermissions(['create' => true, 'update' => false, 'destroy' => true]);
    };

    return [
        'schema-full'    => $schema($full, '/clients?page=2&q=a%20b'),
        'schema-bare'    => $schema($bare),
        'schema-partial' => $schema($partial),
        'page-full'      => $page($full, '/clients?page=2'),
        'page-bare'      => $page($bare),
    ];
};
