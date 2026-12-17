<?php

// What edit() and create() hand to the form: the editable fields, the combo options, the widgets
// the form needs and the paths it posts to. Also show() and the breadcrumb.

require_once dirname(__DIR__) . '/lib.php';

return function ($app) {
    parity_dataset($app);

    $declare = function ($crud) {
        $crud->setModel(new ParityClient());
        $crud->setTitle('Clients');
        $crud->setField(['field' => 'id', 'name' => 'Id']);
        $crud->setField(['field' => 'name', 'name' => 'Name', 'validationRules' => 'required|max:40']);
        $crud->setField(['field' => 'country.name AS country_name', 'name' => 'Country']);
        $crud->setField(['field' => 'country_id', 'name' => 'Country', 'type' => 'combobox', 'collection' => ParityCountry::select('id', 'name')->get()]);
        $crud->setField(['field' => 'tags', 'name' => 'Tags', 'type' => 'multi']);
        $crud->setField(['field' => 'balance', 'name' => 'Balance', 'type' => 'numeric', 'default' => 0]);
        $crud->setField(['field' => 'active', 'name' => 'Active', 'type' => 'bool']);
        $crud->setField(['field' => 'notes', 'name' => 'Notes', 'type' => 'summernote', 'show' => false]);
    };

    $form = function (string $method, string $uri, $id = null) use ($declare) {
        $request = Illuminate\Http\Request::create($uri, 'GET');
        $crud = parity_crud($declare);
        $view = $method === 'create' ? $crud->callAction('create', [$request]) : $crud->callAction('edit', [$request, $id]);
        $data = $view->getData();

        return [
            'view' => $view->name(),
            'pathstore' => $data['pathstore'],
            'template' => $data['template'],
            'breadcrumb' => $data['breadcrumb'],
            'columns' => array_column($data['columns'], 'field'),
            'data' => $data['data'] ? $data['data']->only(['id', 'name', 'country_id', 'balance', 'active']) : null,
            'combos' => json_decode(json_encode($data['combos']), true),
            'queryParameters' => $data['queryParameters'],
            'uses' => $data['uses'],
        ];
    };

    $breadcrumb = function (callable $configure, string $type, string $url = '') {
        $crud = parity_crud($configure);
        $crud->setup(new Illuminate\Http\Request());

        return $crud->generateBreadcrumb($type, $url);
    };
    $custom = function ($crud) {
        $crud->setTitle('Clients');
        $crud->setBreadcrumb([
            ['url' => '', 'title' => 'Catalogs', 'icon' => 'fa fa-book'],
            ['url' => 'catalogs/groups', 'title' => 'Groups', 'icon' => ''],
            ['url' => 'catalogs/clients', 'title' => 'Clients', 'icon' => 'fa fa-users'],
        ]);
    };
    $plain = fn ($crud) => $crud->setTitle('Clients');
    $hidden = function ($crud) {
        $crud->setTitle('Clients');
        $crud->showBreadcrumb(false);
    };

    $show = function ($id, bool $json) use ($declare) {
        $request = Illuminate\Http\Request::create('/clients/' . $id, 'GET');
        if ($json) {
            $request->headers->set('Accept', 'application/json');
        }
        $response = parity_crud($declare)->callAction('show', [$request, $id]);

        return $response === null ? null : parity_json($response);
    };

    return [
        'edit'            => $form('edit', '/catalogs/clients/1/edit?page=2', 1),
        'edit-no-query'   => $form('edit', '/clients/3/edit', 3),
        'create'          => $form('create', '/catalogs/clients/create'),
        'breadcrumb-index'  => $breadcrumb($plain, 'index'),
        'breadcrumb-edit'   => $breadcrumb($plain, 'edit', 'catalogs/clients/'),
        'breadcrumb-create' => $breadcrumb($plain, 'create', 'catalogs/clients/'),
        'breadcrumb-custom-index'  => $breadcrumb($custom, 'index'),
        'breadcrumb-custom-edit'   => $breadcrumb($custom, 'edit', 'catalogs/clients'),
        'breadcrumb-custom-create' => $breadcrumb($custom, 'create', 'catalogs/clients'),
        'breadcrumb-hidden' => $breadcrumb($hidden, 'index'),
        'show-json'       => $show(1, true),
        'show-missing'    => $show(99, true),
        'show-html'       => $show(1, false),
    ];
};
