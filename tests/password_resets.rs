use app::mail::ResetPasswordLink;
use app::models::User;
use laravel::hash;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

fn token_from(url: &str) -> String {
    let path = url.split('?').next().unwrap_or_default();

    path.rsplit('/').next().unwrap_or_default().to_string()
}

#[laravel::test]
async fn users_reset_a_forgotten_password_by_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { name: "Ana", password: "esquecida1" }).await?;

    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "esquecida1")])
        .await;

    app.post("/esqueci-a-senha")
        .form([("email", user.email.to_uppercase().as_str())])
        .await
        .assert_redirect_to("/esqueci-a-senha");

    mail.assert_queued_where::<ResetPasswordLink>(|queued| {
        queued.has_to(&user.email)
            && queued.subject() == "Redefinição de senha"
            && queued
                .html()
                .is_some_and(|html| html.contains("Olá, Ana.") && html.contains("Redefinir senha"))
    });

    let url = mail.queued::<ResetPasswordLink>()[0].mailable().url.clone();
    let token = token_from(&url);

    app.get(url.as_str())
        .await
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("valid", true)
        .equals("email", user.email.as_str());

    app.post("/redefinir-senha")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "novasenha9"),
            ("password_confirmation", "novasenha9"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("novasenha9", &user.password).await);

    app.get("/painel")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "novasenha9")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_used_or_forged_link_is_refused(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "esquecida1" }).await?;

    app.post("/esqueci-a-senha")
        .form([("email", user.email.as_str())])
        .await;
    let token = token_from(&mail.queued::<ResetPasswordLink>()[0].mailable().url);

    let reset = |password: &'static str, token: String| {
        let email = user.email.clone();
        let app = &app;
        async move {
            app.post("/redefinir-senha")
                .form([
                    ("token", token.as_str()),
                    ("email", email.as_str()),
                    ("password", password),
                    ("password_confirmation", password),
                ])
                .await
        }
    };

    reset("invasora12", "token-falso".to_string())
        .await
        .assert_invalid_messages(&[("email", "Este link de redefinição é inválido ou expirou. Peça um novo.")]);

    reset("novasenha9", token.clone()).await.assert_redirect_to("/login");
    reset("outrasenha9", token.clone()).await.assert_invalid(&["email"]);

    app.get(format!("/redefinir-senha/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("valid", false);

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("novasenha9", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.get("/esqueci-a-senha")
        .await
        .assert_inertia()
        .component("Auth/ForgotPassword");

    app.post("/esqueci-a-senha")
        .form([("email", "ninguem@example.com")])
        .await
        .assert_redirect_to("/esqueci-a-senha");

    mail.assert_nothing_sent();

    app.post("/esqueci-a-senha")
        .form([("email", "isto-nao-e-email")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}
