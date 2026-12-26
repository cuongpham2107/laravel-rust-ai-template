use laravel::prelude::*;

use crate::services::public_tracking::{self, PublicTripMap};

/// Public tracking data for a customer's trip, protected by a temporary signed URL.
pub async fn show(Params(trip_id): Params<u64>) -> laravel::Result<Json<PublicTripMap>> {
    Ok(Json(public_tracking::build_trip_map(trip_id).await?))
}
