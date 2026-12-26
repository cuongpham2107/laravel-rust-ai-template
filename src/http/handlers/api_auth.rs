use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::models::User;

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

pub async fn logout(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    if let Some(token) = request.bearer_token() {
        actions::auth::revoke_api_token(token, &user).await?;
    }

    Ok(Json(json!({ "ok": true })))
}
