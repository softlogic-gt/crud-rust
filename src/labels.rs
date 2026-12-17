use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::{Map, Value};

type Table = HashMap<String, String>;

static ENGLISH: OnceLock<Table> = OnceLock::new();
static SPANISH: OnceLock<Table> = OnceLock::new();

fn table(locale: &str) -> &'static Table {
    let (cell, source) = match locale {
        "es" => (&SPANISH, include_str!("../resources/lang/es.json")),
        _ => (&ENGLISH, include_str!("../resources/lang/en.json")),
    };

    cell.get_or_init(|| serde_json::from_str(source).expect("the language file is valid JSON"))
}

/// The package's texts in one language (`en` or `es`; anything else reads as English).
///
/// The keys are the ones the PHP package uses in `resources/lang/<locale>/crud.php` and `vue.php`,
/// because `CrudIndex.vue` reads them from the schema it receives.
#[derive(Debug, Clone, Copy)]
pub struct Labels {
    locale: &'static str,
}

/// The keys `CrudIndex.vue` takes from the page's own texts, besides the ones of `vue.php`.
const SHARED: [&str; 13] = [
    "agregar",
    "editar",
    "ver",
    "eliminar",
    "seguro",
    "agregarfiltro",
    "quitarfiltro",
    "sProcessing",
    "sZeroRecords",
    "sFirst",
    "sPrevious",
    "sNext",
    "sLast",
];

impl Labels {
    #[must_use]
    pub fn new(locale: &str) -> Self {
        Self {
            locale: if locale.starts_with("es") { "es" } else { "en" },
        }
    }

    /// The text of `key`, in English when this language lacks it, and empty when both do.
    #[must_use]
    pub fn get(&self, key: &str) -> &'static str {
        table(self.locale)
            .get(key)
            .or_else(|| table("en").get(key))
            .map_or("", String::as_str)
    }

    pub(crate) fn rule(&self, key: &str, attribute: &str, replace: &[(&str, String)]) -> String {
        let mut message = self
            .get(&format!("rule.{key}"))
            .replace(":attribute", &attribute.replace('_', " "));
        for (name, value) in replace {
            message = message.replace(&format!(":{name}"), value);
        }

        message
    }

    /// The texts of the Vue index: the shared ones and everything in `vue.php`.
    pub(crate) fn vue(&self) -> Map<String, Value> {
        const VUE_ONLY: [&str; 16] = [
            "acciones",
            "activo",
            "inactivo",
            "cargaerror",
            "reintentar",
            "descargar",
            "pagina",
            "paginacion",
            "filtros",
            "aplicarfiltros",
            "limpiarfiltros",
            "campofiltro",
            "valorfiltro",
            "sInfo",
            "sInfoEmpty",
            "sInfoFiltered",
        ];

        SHARED
            .iter()
            .chain(&VUE_ONLY)
            .map(|key| ((*key).to_owned(), Value::String(self.get(key).to_owned())))
            .collect()
    }

    /// The texts of the form: the ones of the listing and the save and cancel buttons.
    pub(crate) fn form(&self) -> Map<String, Value> {
        let mut texts = self.vue();
        for key in ["guardar", "cancelar", "si", "revisarcampo"] {
            texts.insert(key.to_owned(), Value::String(self.get(key).to_owned()));
        }

        texts
    }

    #[must_use]
    pub const fn locale(&self) -> &'static str {
        self.locale
    }
}

#[cfg(test)]
mod tests {
    use super::Labels;

    #[test]
    fn spanish_locales_read_spanish_and_anything_else_english() {
        assert_eq!(Labels::new("es-GT").get("agregar"), "Agregar");
        assert_eq!(Labels::new("es").locale(), "es");
        assert_eq!(Labels::new("fr").get("agregar"), "Add");
        assert_eq!(Labels::new("en").get("nope"), "");
    }

    #[test]
    fn rule_messages_fill_the_attribute_and_values() {
        let labels = Labels::new("en");

        assert_eq!(
            labels.rule("max.string", "first_name", &[("max", "5".to_owned())]),
            "The first name field must not be greater than 5 characters."
        );
    }
}
