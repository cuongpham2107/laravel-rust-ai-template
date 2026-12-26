use laravel::auth::policy;
use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, User, Vehicle};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum DocumentType {
    #[label("Bằng lái xe")]
    DrivingLicense,
    #[label("CCCD / CMND")]
    NationalId,
    #[label("Thẻ an ninh hàng không")]
    AviationSecurity,
    #[label("Chứng chỉ hàng nguy hiểm")]
    DangerousGoodsCert,
    #[label("Đăng ký xe")]
    Registration,
    #[label("Đăng kiểm")]
    Inspection,
    #[label("Giấy phép hàng nguy hiểm")]
    DangerousGoodsPermit,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "UPPERCASE")]
pub enum LicenseClass {
    #[label("B")]
    B,
    #[label("B1")]
    B1,
    #[label("C1")]
    C1,
    #[label("C")]
    C,
    #[label("FC")]
    Fc,
    #[label("D")]
    D,
    #[label("E")]
    E,
}

/// Giấy tờ của một lái xe hoặc của một xe, không bao giờ của cả hai. Còn hạn hay hết hạn thì tính từ
/// `expires_on`, không lưu.
#[model]
pub struct Document {
    pub id: u64,
    pub driver_id: Option<u64>,
    pub vehicle_id: Option<u64>,
    pub doc_type: DocumentType,
    pub number: Option<String>,
    pub issued_by: Option<String>,
    pub issued_on: Option<Date>,
    pub expires_on: Option<Date>,
    pub license_class: Option<LicenseClass>,
    pub renewal_cost: Option<Decimal>,
    pub last_renewed_on: Option<Date>,
    pub images: Option<Json<Vec<String>>>,
    pub notes: Option<String>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub driver: BelongsTo<Option<Driver>>,
    #[belongs_to]
    pub vehicle: BelongsTo<Option<Vehicle>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
}

impl Document {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

pub struct DocumentPolicy;

#[policy]
impl DocumentPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Document").await
    }

    pub async fn view(user: &User, _document: &Document) -> laravel::Result<bool> {
        user.has_permission("View:Document").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Document").await
    }

    pub async fn update(user: &User, _document: &Document) -> laravel::Result<bool> {
        user.has_permission("Update:Document").await
    }

    pub async fn delete(user: &User, _document: &Document) -> laravel::Result<bool> {
        user.has_permission("Delete:Document").await
    }
}

#[factory(Document)]
pub struct DocumentFactory;

impl DocumentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Document> {
        create!(Document {
            vehicle: Vehicle::factory(),
            doc_type: DocumentType::Registration,
            number: fake.unique().alphanumeric(10),
        })
    }
}
