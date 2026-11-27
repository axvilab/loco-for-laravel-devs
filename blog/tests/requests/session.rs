use axum::http::HeaderValue;
use blog::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data::{browser_login, create_user, ADMIN_EMAIL, ADMIN_PASSWORD};

fn cookies() -> RequestConfig {
    RequestConfigBuilder::new().save_cookies(true).build()
}

/// The `Set-Cookie` header for the cookie `name`, if the response sets it.
fn find_set_cookie<'a>(
    headers: impl Iterator<Item = &'a HeaderValue>,
    name: &str,
) -> Option<String> {
    headers
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with(&format!("{name}=")))
        .map(ToString::to_string)
}

#[tokio::test]
#[serial]
async fn login_page_renders() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/login?return_to=/admin").await;
        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains(r#"name="return_to" value="/admin""#));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_sets_httponly_session_cookie_and_redirects() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;

        let res = request
            .post("/login")
            .form(&[
                ("email", ADMIN_EMAIL),
                ("password", ADMIN_PASSWORD),
                ("return_to", "/admin"),
            ])
            .await;
        assert_eq!(res.status_code(), 303);
        assert_eq!(res.header("location"), "/admin");
        let set_cookie = res.header("set-cookie");
        let set_cookie = set_cookie.to_str().unwrap();
        assert!(set_cookie.starts_with("loco_session="));
        assert!(set_cookie.contains("HttpOnly"));
        assert!(set_cookie.contains("SameSite=Lax"));
        // no "Remember me": no long-lived cookie
        assert!(find_set_cookie(res.iter_headers_by_name("set-cookie"), "loco_remember").is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn remember_me_sets_a_second_cookie() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;

        let res = request
            .post("/login")
            .form(&[
                ("email", ADMIN_EMAIL),
                ("password", ADMIN_PASSWORD),
                ("remember", "on"),
            ])
            .await;
        assert_eq!(res.status_code(), 303);
        let remember = find_set_cookie(res.iter_headers_by_name("set-cookie"), "loco_remember")
            .expect("remember-me cookie");
        assert!(remember.contains("HttpOnly"));
        assert!(remember.contains("Max-Age=2592000"), "{remember}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn wrong_password_rerenders_form_with_401() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;

        let res = request
            .post("/login")
            .form(&[("email", ADMIN_EMAIL), ("password", "wrong")])
            .await;
        assert_eq!(res.status_code(), 401);
        let html = res.text();
        assert!(html.contains("Invalid email or password."));
        assert!(html.contains(r#"value="admin@example.com""#), "email kept");
        assert!(res.maybe_header("set-cookie").is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn return_to_cannot_redirect_off_site() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;
        for evil in ["//evil.example", "https://evil.example", "/\\evil.example"] {
            let res = request
                .post("/login")
                .form(&[
                    ("email", ADMIN_EMAIL),
                    ("password", ADMIN_PASSWORD),
                    ("return_to", evil),
                ])
                .await;
            assert_eq!(res.header("location"), "/admin", "{evil}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn logout_ends_the_session_on_the_server() {
    request_with_config::<App, _, _>(cookies(), |request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;
        let res = request
            .post("/login")
            .form(&[("email", ADMIN_EMAIL), ("password", ADMIN_PASSWORD)])
            .await;
        let stolen = find_set_cookie(res.iter_headers_by_name("set-cookie"), "loco_session")
            .expect("session cookie");
        let stolen = stolen.split(';').next().unwrap();
        assert_eq!(request.get("/admin").await.status_code(), 200);

        let res = request.post("/logout").await;
        assert_eq!(res.status_code(), 303);
        assert_eq!(request.get("/admin").await.status_code(), 401);

        // A copy of the old cookie is worthless too: the session row is gone.
        // With a JWT cookie it would keep working until it expired.
        let res = request
            .get("/admin")
            .clear_cookies()
            .add_header("Cookie", stolen)
            .await;
        assert_eq!(res.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_form_on_another_site_is_refused() {
    request_with_config::<App, _, _>(cookies(), |request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;
        browser_login(&request, ADMIN_EMAIL).await;

        // What a browser sends when the form is on evil.example
        let res = request
            .post("/logout")
            .add_header("Origin", "https://evil.example")
            .add_header("Sec-Fetch-Site", "cross-site")
            .await;
        assert_eq!(res.status_code(), 403);
        assert_eq!(request.get("/admin").await.status_code(), 200);

        // ...and when it is on our own page
        let res = request
            .post("/logout")
            .add_header("Sec-Fetch-Site", "same-origin")
            .await;
        assert_eq!(res.status_code(), 303);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn session_survives_between_requests() {
    request_with_config::<App, _, _>(cookies(), |request, ctx| async move {
        create_user(&ctx, ADMIN_EMAIL, "Admin").await;
        browser_login(&request, ADMIN_EMAIL).await;
        assert_eq!(request.get("/admin").await.status_code(), 200);
        assert_eq!(request.get("/admin").await.status_code(), 200);
    })
    .await;
}
