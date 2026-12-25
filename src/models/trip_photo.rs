use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::TripCheckpoint;

/// Ảnh lái xe chụp tại một mốc.
#[model]
pub struct TripPhoto {
    pub id: u64,
    pub trip_checkpoint_id: u64,
    pub photo_path: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub trip_checkpoint: BelongsTo<TripCheckpoint>,
}

#[factory(TripPhoto)]
pub struct TripPhotoFactory;

impl TripPhotoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TripPhoto> {
        create!(TripPhoto {
            trip_checkpoint: TripCheckpoint::factory(),
            photo_path: format!("trips/{}.jpg", fake.uuid()),
        })
    }
}
