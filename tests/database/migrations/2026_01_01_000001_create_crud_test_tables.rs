use laravel::db::Transaction;

// The dataset's tables, as `parity/lib.php` creates them for the PHP package.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("countries", |table| {
            table.id();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("clients", |table| {
            table.id();
            table.string("name");
            table.big_integer("country_id").unsigned().nullable();
            table.boolean("active").default(true);
            table.decimal("balance", 10, 2).default(0);
            table.time("opens_at").nullable();
            table.date_time("registered_at").nullable();
            table.date("born_on").nullable();
            table.string("secret").nullable();
            table.text("notes").nullable();
            // Not in the `Client` model: only the screens that declare `soft_deletes("deleted_at")` use it.
            table.date_time("deleted_at").nullable();
        })
        .await?;
    tx.schema()
        .create("client_tag", |table| {
            table.big_integer("client_id").unsigned();
            table.big_integer("tag_id").unsigned();
        })
        .await
}
