/// How a field reaches another table. A relation is declared once and named by the fields that use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub(crate) kind: RelationKind,
    pub(crate) table: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RelationKind {
    /// The model's `foreign_key` points at the related table's `owner_key`.
    BelongsTo { foreign_key: String, owner_key: String },
    /// The related table's `foreign_key` points at the model's `local_key`; the first row is read.
    HasOne { foreign_key: String, local_key: String },
    /// Rows of the related table, through a pivot table; the label is the related `label_column`.
    BelongsToMany {
        pivot: String,
        pivot_key: String,
        related_key: String,
        owner_key: String,
        label_column: String,
    },
}

impl Relation {
    /// `model.foreign_key` holds the key of the `table` row (`clients.country_id` -> `countries.id`).
    pub fn belongs_to(table: impl Into<String>, foreign_key: impl Into<String>, owner_key: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            kind: RelationKind::BelongsTo {
                foreign_key: foreign_key.into(),
                owner_key: owner_key.into(),
            },
        }
    }

    /// `table.foreign_key` holds the key of the model; the listing reads the first row.
    pub fn has_one(table: impl Into<String>, foreign_key: impl Into<String>, local_key: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            kind: RelationKind::HasOne {
                foreign_key: foreign_key.into(),
                local_key: local_key.into(),
            },
        }
    }

    /// Rows of `table` linked through `pivot`, where `pivot_key` holds the model's key and
    /// `related_key` the related row's. The related table's `id` is its key and `name` its label.
    pub fn belongs_to_many(
        table: impl Into<String>,
        pivot: impl Into<String>,
        pivot_key: impl Into<String>,
        related_key: impl Into<String>,
    ) -> Self {
        Self {
            table: table.into(),
            kind: RelationKind::BelongsToMany {
                pivot: pivot.into(),
                pivot_key: pivot_key.into(),
                related_key: related_key.into(),
                owner_key: "id".to_owned(),
                label_column: "name".to_owned(),
            },
        }
    }

    /// The related column that labels a `belongs_to_many` row (`name` by default; PHP's `fetch<Field>Column`).
    #[must_use]
    pub fn label(mut self, column: impl Into<String>) -> Self {
        if let RelationKind::BelongsToMany { label_column, .. } = &mut self.kind {
            *label_column = column.into();
        }
        self
    }

    /// The related table's key column of a `belongs_to_many` (`id` by default).
    #[must_use]
    pub fn key(mut self, column: impl Into<String>) -> Self {
        if let RelationKind::BelongsToMany { owner_key, .. } = &mut self.kind {
            *owner_key = column.into();
        }
        self
    }
}
