use laravel::testing::prelude::*;

#[laravel::test]
async fn tag_names_are_unique_after_trimming(app: Application) {
    app.post("/tags")
        .json(json!({ "name": "デザイン" }))
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.post("/tags")
        .json(json!({ "name": " デザイン " }))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);

    app.assert_database_has("tags", json!({ "name": "デザイン" })).await;
    app.assert_database_count("tags", 1).await;
}
