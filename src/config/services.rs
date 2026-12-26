use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Fcm {
    #[env("FCM_ENDPOINT")]
    pub endpoint: Option<String>,
    #[env("FCM_SERVER_TOKEN")]
    pub server_token: Option<String>,
}
