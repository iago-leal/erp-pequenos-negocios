use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn anyone_can_see_the_presentation_with_the_prices(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .equals("price", "59.90")
        .equals("annual_price", "599.00")
        .equals("trial_days", 14);
}

#[laravel::test]
async fn a_signed_in_user_still_reaches_the_presentation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Home")
        .equals("auth.user.email", user.email.as_str());

    Ok(())
}
