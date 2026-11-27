//! Browser login/logout on Loco's server-side session (`auth.session` in
//! config). The JSON API in `auth.rs` keeps using JWT; browsers get a session
//! cookie, like Laravel's `web` and `api` guards.
use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{request::Parts, StatusCode},
};
use loco_rs::{
    auth::session::{self, Session},
    prelude::*,
};
use serde::Deserialize;

use crate::models::users;

/// The logged-in user for **HTML** routes.
///
/// Loco's `CurrentUser` already redirects a signed-out browser to
/// `auth.session.sign_in_path`. It decides "browser" by `Accept: text/html`,
/// and htmx requests don't send that, so they would get a bare 401. This
/// wrapper answers them with `HX-Redirect`, which makes htmx load the login
/// page as a full page.
pub struct CurrentUser(pub users::Model);

impl FromRequestParts<AppContext> for CurrentUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        ctx: &AppContext,
    ) -> std::result::Result<Self, Self::Rejection> {
        type Loco = session::CurrentUser<users::Model>;
        match <Loco as FromRequestParts<AppContext>>::from_request_parts(parts, ctx).await {
            Ok(session::CurrentUser(user)) => Ok(Self(user)),
            Err(_) if parts.headers.contains_key("hx-request") => {
                let here = parts.uri.path_and_query().map_or("/", |pq| pq.as_str());
                let to = format!("/login?return_to={}", session::encode(here));
                Err((StatusCode::UNAUTHORIZED, [("hx-redirect", to)]).into_response())
            }
            Err(rejection) => Err(rejection),
        }
    }
}

/// `Option<CurrentUser>`: logged-in user or `None`.
impl OptionalFromRequestParts<AppContext> for CurrentUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        ctx: &AppContext,
    ) -> std::result::Result<Option<Self>, Self::Rejection> {
        type Loco = session::CurrentUser<users::Model>;
        let user =
            <Loco as OptionalFromRequestParts<AppContext>>::from_request_parts(parts, ctx).await?;
        Ok(user.map(|session::CurrentUser(user)| Self(user)))
    }
}

/// Only same-site relative paths: blocks `?return_to=https://evil.example`
/// and `?return_to=//evil.example` (open redirect).
fn safe_return_to(return_to: Option<&str>) -> &str {
    match return_to {
        Some(p) if p.starts_with('/') && !p.starts_with("//") && !p.contains('\\') => p,
        _ => "/admin",
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginQuery {
    pub return_to: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
    pub return_to: Option<String>,
    /// An HTML checkbox sends `remember=on` when ticked and nothing otherwise.
    pub remember: Option<String>,
}

/// `GET /login`
#[debug_handler]
pub async fn new(
    ViewEngine(v): ViewEngine<TeraView>,
    State(_ctx): State<AppContext>,
    Query(q): Query<LoginQuery>,
) -> Result<Response> {
    let return_to = safe_return_to(q.return_to.as_deref());
    crate::views::session::login(&v, return_to, "", None, StatusCode::OK)
}

/// `POST /login` (form): starts a session and redirects.
#[debug_handler]
pub async fn create(
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    Form(form): Form<LoginForm>,
) -> Result<Response> {
    let return_to = safe_return_to(form.return_to.as_deref());
    let Ok(user) = users::Model::authenticate(&ctx.db, &form.email, &form.password).await else {
        return crate::views::session::login(
            &v,
            return_to,
            &form.email,
            Some("Invalid email or password."),
            StatusCode::UNAUTHORIZED,
        );
    };

    // `renew()` drops whatever was in the session before the login (session
    // fixation), `set_user_id` is Laravel's `Auth::login($user)`.
    let mut session = session.renew().set_user_id(user.pid.to_string());
    if form.remember.is_some() {
        session = session.remember()?;
    }
    Ok((session, format::redirect(return_to)?).into_response())
}

/// `POST /logout`: deletes the session on the server, not just the cookie.
#[debug_handler]
pub async fn destroy(State(_ctx): State<AppContext>, session: Session) -> Result<Response> {
    Ok((session.clear(), format::redirect("/")?).into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/login", get(new))
        .add("/login", post(create))
        .add("/logout", post(destroy))
}
