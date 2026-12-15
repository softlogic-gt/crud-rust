mod common;

use csgt_crud::{Crud, Field, Relation};
use serde_json::{Value, json};

use common::Client;

/// The fields of `parity/cases/field-metadata.php`, in the same order.
fn every_type() -> Crud<Client> {
    Crud::new()
        .relation("country", Relation::belongs_to("countries", "country_id", "id"))
        .field(Field::text("id"))
        .field(Field::text("name"))
        .field(
            Field::text("first_name")
                .label("First name")
                .class("text-end")
                .default_value("x")
                .edit_class("col-sm-6"),
        )
        .field(Field::text("country.name AS country_name").label("<b>Country</b>"))
        .field(Field::text("country.name").foreign(false))
        .field(Field::multi(
            "tags",
            Relation::belongs_to_many("tags", "client_tag", "client_id", "tag_id"),
        ))
        .field(Field::numeric("balance").decimals(2))
        .field(Field::date("born_on"))
        .field(Field::datetime("registered_at").utc(false).editable(false))
        .field(Field::time("opens_at").show(false))
        .field(Field::boolean("active"))
        .field(Field::combobox(
            "country_id",
            [(1, "Guatemala"), (2, "Mexico"), (3, "Belize")],
        ))
        .field(Field::password("secret"))
        .field(Field::enumeration("status", [("a", "Alpha"), ("b", "Beta")]))
        .field(Field::file("logo", "/uploads/").width(40).height(30))
        .field(Field::image("photo", "/img/").target("_self"))
        .field(Field::textarea("notes"))
        .field(Field::url("site"))
        .field(Field::summernote("body").show(false))
        .field(Field::secure_file("doc", "docs", "s3"))
}

/// The keys the PHP package calls differently, and the ones it has no counterpart for.
fn php_shape(field: &Value) -> Value {
    let mut shape = field.clone();
    let object = shape.as_object_mut().expect("a field is an object");
    for (rust, php) in [
        ("column", "campoReal"),
        ("foreign", "isforeign"),
        ("edit_class", "editClass"),
    ] {
        let value = object.remove(rust).unwrap_or_else(|| panic!("the field has `{rust}`"));
        object.insert(php.to_owned(), value);
    }
    for key in ["options", "filedisk", "collection", "enumarray"] {
        object.remove(key);
    }

    shape
}

#[test]
fn every_declared_field_has_the_metadata_php_stores() {
    let expected = common::fixture("field-metadata");
    let fields = serde_json::to_value(every_type().fields()).unwrap();

    let mut declared: Vec<Value> = fields.as_array().unwrap().iter().map(php_shape).collect();
    let mut php: Vec<Value> = expected["fields"].as_array().unwrap().clone();
    for field in &mut php {
        for key in ["collection", "enumarray", "filedisk"] {
            field.as_object_mut().unwrap().remove(key);
        }
    }

    for (field, php) in declared.iter_mut().zip(&php) {
        assert_eq!(field["field"], php["field"]);
    }
    assert_eq!(declared, php);
}

#[test]
fn the_lists_derived_from_the_fields_match_php() {
    let expected = common::fixture("field-metadata");
    let crud = every_type();

    assert_eq!(json!(crud.show_fields()), expected["show_fields"]);
    assert_eq!(json!(crud.local_show_fields()), expected["local_show_fields"]);
    assert_eq!(json!(crud.local_edit_fields()), expected["local_edit_fields"]);
    assert_eq!(json!(crud.edit_fields()), expected["edit_fields"]);
    assert_eq!(json!(crud.multi_fields()), expected["multi_fields"]);
    assert_eq!(json!(crud.field_order()), expected["field_order"]);
    assert_eq!(json!(crud.filter_columns()), expected["filter_columns"]);
}

#[test]
fn foreign_fields_are_grouped_by_relation() {
    let expected = common::fixture("field-metadata");

    assert_eq!(json!(every_type().foreign_fields()), expected["foreign_fields"]);
}

#[test]
fn the_key_column_is_never_editable() {
    let crud = every_type();

    let id = &crud.fields()[0];
    assert!(!id.is_editable());
    assert_eq!(id.alias(), "idsinenc0");
}

#[test]
fn combobox_and_enumeration_options_are_kept_in_order() {
    let crud = every_type();

    let combobox = crud.fields().iter().find(|field| field.name() == "Country id").unwrap();
    assert_eq!(
        json!(combobox.options()),
        json!([["1", "Guatemala"], ["2", "Mexico"], ["3", "Belize"]])
    );
    assert!(!combobox.is_shown(), "a combobox is only in the form");
}
