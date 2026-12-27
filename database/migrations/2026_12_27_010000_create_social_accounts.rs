use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("social_accounts", |table| {
        table.id();
        table.foreign_id("user_id").constrained().cascade_on_delete();
        table.string("provider");
        table.string("external_id");
        table.unique(["provider", "external_id"]);
        table.unique(["user_id", "provider"]);
        table.timestamps();
    }).await
}
