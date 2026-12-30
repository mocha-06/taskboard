use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("guest_expires_at").nullable().index();
        })
        .await?;

    if tx.driver() == Driver::Sqlite {
        // Inline references avoid rebuilding the existing pivot's parent tables.
        tx.query("ALTER TABLE tasks ADD COLUMN user_id INTEGER REFERENCES users(id) ON DELETE CASCADE")
            .statement()
            .await?;
        tx.query("ALTER TABLE tags ADD COLUMN user_id INTEGER REFERENCES users(id) ON DELETE CASCADE")
            .statement()
            .await?;
    } else {
        for table in ["tasks", "tags"] {
            tx.schema()
                .alter(table, |table| {
                    table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
                })
                .await?;
        }
    }

    tx.schema()
        .alter("tasks", |table| {
            table.index(["user_id", "id"]);
        })
        .await?;
    tx.schema()
        .alter("tags", |table| {
            table.drop_unique(["name"]);
            table.unique(["user_id", "name"]);
        })
        .await
}
