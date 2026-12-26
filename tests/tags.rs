use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tag_names_are_unique_per_owner_after_trimming(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.post("/tags")
        .acting_as(&user)
        .json(json!({ "name": "デザイン" }))
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.post("/tags")
        .acting_as(&user)
        .json(json!({ "name": " デザイン " }))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);

    app.post("/tags")
        .acting_as(&other)
        .json(json!({ "name": "デザイン", "user_id": user.id }))
        .await
        .assert_status(303);

    for owner in [&user, &other] {
        app.assert_database_has("tags", json!({ "name": "デザイン", "user_id": owner.id }))
            .await;
    }
    app.assert_database_count("tags", 2).await;
    Ok(())
}
