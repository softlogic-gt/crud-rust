<?php

// What setField() stores for every type, with its defaults, and the lists derived from it.

require_once dirname(__DIR__) . '/lib.php';

return function ($app) {
    parity_dataset($app);

    $crud = parity_crud(function ($crud) {
        $crud->setModel(new ParityClient());
        $crud->setField(['field' => 'id']);
        $crud->setField(['field' => 'name']);
        $crud->setField(['field' => 'first_name', 'name' => 'First name', 'class' => 'text-end', 'default' => 'x', 'editClass' => 'col-sm-6']);
        $crud->setField(['field' => 'country.name AS country_name', 'name' => '<b>Country</b>']);
        $crud->setField(['field' => 'country.name', 'isforeign' => false]);
        $crud->setField(['field' => 'tags', 'type' => 'multi']);
        $crud->setField(['field' => 'balance', 'type' => 'numeric', 'decimals' => 2, 'validationRules' => 'required|numeric']);
        $crud->setField(['field' => 'born_on', 'type' => 'date']);
        $crud->setField(['field' => 'registered_at', 'type' => 'datetime', 'utc' => false, 'editable' => false]);
        $crud->setField(['field' => 'opens_at', 'type' => 'time', 'show' => false]);
        $crud->setField(['field' => 'active', 'type' => 'bool']);
        $crud->setField(['field' => 'country_id', 'type' => 'combobox', 'collection' => ParityCountry::select('id', 'name')->get()]);
        $crud->setField(['field' => 'secret', 'type' => 'password']);
        $crud->setField(['field' => 'status', 'type' => 'enum', 'enumarray' => ['a' => 'Alpha', 'b' => 'Beta']]);
        $crud->setField(['field' => 'logo', 'type' => 'file', 'filepath' => '/uploads/', 'filewidth' => 40, 'fileheight' => 30]);
        $crud->setField(['field' => 'photo', 'type' => 'image', 'filepath' => '/img/', 'target' => '_self']);
        $crud->setField(['field' => 'notes', 'type' => 'textarea']);
        $crud->setField(['field' => 'site', 'type' => 'url']);
        $crud->setField(['field' => 'body', 'type' => 'summernote', 'show' => false]);
        $crud->setField(['field' => 'doc', 'type' => 'securefile', 'filepath' => 'docs', 'filedisk' => 's3']);
    });
    $crud->setup(new Illuminate\Http\Request());

    // A field over an expression gets a clock based alias in PHP; the case keeps only its shape.
    $fields = array_map(function ($field) {
        $field['alias'] = preg_replace('/^a\d{10}\d*$/', 'a<time><count>', $field['alias']);
        if ($field['collection'] instanceof Illuminate\Support\Collection) {
            $field['collection'] = $field['collection']->toArray();
        }

        return $field;
    }, $crud->state('fields'));

    $names = fn ($list) => array_column($list, 'field');

    return [
        'fields'            => $fields,
        'validations'       => $crud->state('validations'),
        'show_fields'       => $names($crud->privately('getShowFields')),
        'local_show_fields' => $names($crud->privately('getLocalShowFields')),
        'local_edit_fields' => $names($crud->privately('getLocalEditFields')),
        'edit_fields'       => $names($crud->privately('getCamposEdit')),
        'multi_fields'      => $names($crud->privately('getShowMultipleFields')),
        'foreign_fields'    => $crud->privately('getForeignShowFields'),
        'field_order'       => $crud->privately('getFieldOrder'),
        'filter_columns'    => $crud->privately('getFilterColumns'),
    ];
};
