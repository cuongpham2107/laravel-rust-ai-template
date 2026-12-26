use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::tms::TmsConfig;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let config = laravel::config();
        let tms = config.section::<TmsConfig>();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            googleMapsKey => tms.google_maps_browser_key.clone(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
