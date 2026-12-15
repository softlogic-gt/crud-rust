use laravel::errors::Status;

/// A CRUD declared in a way that cannot work. Reported on the request that runs it, with a `500`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
#[status(500)]
pub enum CrudError {
    #[error("the field `{field}` is not a column of the table `{table}`")]
    UnknownColumn { field: String, table: String },
    #[error("the relation `{0}` is not declared: add `.relation(\"{0}\", Relation::belongs_to(..))`")]
    UndeclaredRelation(String),
}
