use crate::{snowflake::Snowflake, state::AppState};
use axum::{
    extract::Query,
    response::{IntoResponse, Redirect},
    Extension,
};
use axum_extra::{
    extract::{cookie::Cookie, CookieJar},
    headers::Host,
    TypedHeader,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

const CLIENT_ID: &str = "1539917963866415114";
const CLIENT_SECRET: &str = "ciXnVofPmkaMceh2gBZuwmQ1A4vjeEuy";
const PROTO: &str = "https";

fn auth_url(base: &str) -> String {
    let redir = format!("{base}/auth/complete");
    let redir = urlencoding::encode(&redir);

    format!("https://discord.com/oauth2/authorize?client_id={CLIENT_ID}&response_type=code&redirect_uri={redir}&scope=identify")
}

pub async fn auth_init(TypedHeader(host): TypedHeader<Host>) -> Redirect {
    let base = format!("{PROTO}://{host}");

    Redirect::to(&auth_url(&base))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteQuery {
    pub code: String,
    pub state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthReq {
    pub grant_type: String,
    pub code: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResp {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: String,
    pub scope: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
/// Typed Discord API object for `User`.
pub struct User {
    pub id: Snowflake,
    pub username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discriminator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mfa_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_flags: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collectibles: Option<UserCollectibles>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_guild: Option<UserPrimaryGuild>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
/// User collectibles exposed by Discord's user object.
pub struct UserCollectibles {
    /// Optional profile nameplate collectible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nameplate: Option<UserNameplate>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
/// Data for a user's avatar decoration.
pub struct AvatarDecorationData {
    /// Decoration asset hash.
    pub asset: String,
    /// SKU that owns the decoration.
    pub sku_id: Snowflake,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
/// Primary guild identity displayed on a user's profile.
pub struct UserPrimaryGuild {
    /// Guild ID for the displayed server identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_guild_id: Option<Snowflake>,
    /// Whether the identity is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_enabled: Option<bool>,
    /// Server tag text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Server tag badge hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
/// Data for a user's profile nameplate collectible.
pub struct UserNameplate {
    /// SKU that owns the nameplate.
    pub sku_id: Snowflake,
    /// Nameplate asset path.
    pub asset: String,
    /// Nameplate label.
    pub label: String,
    /// Nameplate palette name.
    pub palette: String,
}

pub async fn auth_complete(
    Extension(lock): Extension<Arc<RwLock<AppState>>>,
    Query(complete): Query<CompleteQuery>,
    TypedHeader(host): TypedHeader<Host>,
    cookies: CookieJar,
) -> impl IntoResponse {
    let base = format!("{PROTO}://{host}",);
    let redir = format!("{base}/auth/complete");

    let res = reqwest::Client::new()
        .post("https://discord.com/api/oauth2/token")
        .form(&AuthReq {
            code: complete.code,
            grant_type: "authorization_code".into(),
            redirect_uri: redir,
        })
        .basic_auth(CLIENT_ID, Some(CLIENT_SECRET))
        .send()
        .await
        .unwrap()
        .json::<AuthResp>()
        .await
        .unwrap();

    let user = reqwest::Client::new()
        .get("https://discord.com/api/v10/users/@me")
        .bearer_auth(res.access_token)
        .send()
        .await
        .unwrap()
        .json::<User>()
        .await
        .unwrap();

    let uuid = Uuid::new_v4();

    {
        let mut state = lock.write();

        state.users.insert(uuid, user.id.to_string());

        state
            .user_names
            .insert(user.id.to_string(), user.username.to_string());
    }

    let mut c = Cookie::new("_session", uuid.to_string());

    c.make_permanent();
    c.set_path("/");

    (cookies.add(c), Redirect::to("/"))
}

pub async fn auth_logout(
    Extension(lock): Extension<Arc<RwLock<AppState>>>,
    cookies: CookieJar,
) -> Redirect {
    if let Some(uuid) = cookies.get("_session").cloned() {
        let mut state = lock.write();

        state.users.remove(&uuid.value().parse().unwrap());
    }

    Redirect::to("/")
}
