use laravel::auth::policy;
use laravel::db::{self, Builder, Condition};
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Area, Customer, RouteStop, Trip, TripStatus, User};

/// Trạng thái hiển thị của đơn, tính từ `Trip` thay vì lưu cột riêng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Draft,
    Assigned,
    Sent,
    InTransit,
    Handover,
    Completed,
    Cancelled,
}

impl OrderStatus {
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Assigned => "assigned",
            Self::Sent => "sent",
            Self::InTransit => "in_transit",
            Self::Handover => "handover",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    #[must_use]
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Draft => "Nháp",
            Self::Assigned => "Đã gán",
            Self::Sent => "Đã gửi",
            Self::InTransit => "Đang vận chuyển",
            Self::Handover => "Chờ đổi lái",
            Self::Completed => "Hoàn thành",
            Self::Cancelled => "Đã hủy",
        }
    }

    #[must_use]
    pub fn parse_key(raw: &str) -> Option<Self> {
        match raw {
            "draft" => Some(Self::Draft),
            "assigned" => Some(Self::Assigned),
            "sent" => Some(Self::Sent),
            "in_transit" => Some(Self::InTransit),
            "handover" => Some(Self::Handover),
            "completed" => Some(Self::Completed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

/// `Hhhk` là đơn hàng hóa hàng không, `External` là đơn hàng ngoài.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
pub enum OrderType {
    #[label("HHHK")]
    #[serde(rename = "HHHK")]
    #[label("HHHK")]
    Hhhk,
    #[label("Hàng ngoài")]
    #[serde(rename = "external")]
    #[label("Hàng ngoài")]
    External,
}

/// `Gcr` là hàng thường, `Dgr` là hàng nguy hiểm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "UPPERCASE")]
pub enum CargoType {
    #[label("GCR (Hàng thường)")]
    Gcr,
    #[label("DGR (Hàng nguy hiểm)")]
    Dgr,
}

/// Đơn hàng: khách nào, chở gì. Mỗi đơn có tối đa một chuyến; đơn đang ở bước nào thì xem trạng thái
/// của `Trip`.
#[model]
pub struct Order {
    pub id: u64,
    #[default]
    pub order_code: String,
    #[column("type")]
    #[default]
    pub order_type: OrderType,
    pub area_id: u64,
    pub customer_id: u64,
    pub cargo_name: Option<String>,
    #[default]
    pub cargo_type: CargoType,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub planned_loading_at: Option<Timestamp>,
    #[default]
    pub is_return_load: bool,
    pub rate_type: Option<String>,
    pub bill_number: Option<String>,
    pub pallet_count: Option<i32>,
    pub notes: Option<String>,
    pub created_by: u64,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub area: BelongsTo<Area>,
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[has_one]
    pub trip: HasOne<Option<Trip>>,
    #[has_many]
    pub stops: HasMany<RouteStop>,
}

impl Order {
    /// Tính trạng thái đơn từ chuyến; phải nạp `Order::trip` trước.
    pub fn status(&self) -> OrderStatus {
        let Some(trip) = self.trip.as_ref() else {
            return if self.cancelled_at.is_some() {
                OrderStatus::Cancelled
            } else {
                OrderStatus::Draft
            };
        };

        if trip.delivered_at.is_some() {
            return OrderStatus::Completed;
        }

        match trip.status {
            TripStatus::Pending if trip.sent_at.is_some() => OrderStatus::Sent,
            TripStatus::Pending => OrderStatus::Assigned,
            TripStatus::Started => OrderStatus::Sent,
            TripStatus::Delivering => OrderStatus::InTransit,
            TripStatus::Handover => OrderStatus::Handover,
            TripStatus::Delivered | TripStatus::Completed => OrderStatus::Completed,
            TripStatus::Cancelled => OrderStatus::Cancelled,
        }
    }

    /// Lọc SQL khớp tuyệt đối với `Order::status()`; `delivered_at` được ưu tiên trước trạng thái chuyến.
    #[must_use]
    pub fn apply_status_filter(query: Builder<Order>, status: OrderStatus) -> Builder<Order> {
        let condition: Condition = match status {
            OrderStatus::Draft => {
                db::raw!("NOT EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id) AND orders.cancelled_at IS NULL")
                    .into()
            }
            OrderStatus::Assigned => db::raw!(
                "EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND trips.delivered_at IS NULL AND trips.status = 'pending' AND trips.sent_at IS NULL)"
            )
            .into(),
            OrderStatus::Sent => db::raw!(
                "EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND trips.delivered_at IS NULL AND ((trips.status = 'pending' AND trips.sent_at IS NOT NULL) OR trips.status = 'started'))"
            )
            .into(),
            OrderStatus::InTransit => db::raw!(
                "EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND trips.delivered_at IS NULL AND trips.status = 'delivering')"
            )
            .into(),
            OrderStatus::Handover => db::raw!(
                "EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND trips.delivered_at IS NULL AND trips.status = 'handover')"
            )
            .into(),
            OrderStatus::Completed => db::raw!(
                "EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND (trips.delivered_at IS NOT NULL OR trips.status IN ('delivered', 'completed')))"
            )
            .into(),
            OrderStatus::Cancelled => db::raw!(
                "(EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id AND trips.delivered_at IS NULL AND trips.status = 'cancelled')) OR (NOT EXISTS (SELECT 1 FROM trips WHERE trips.order_id = orders.id) AND orders.cancelled_at IS NOT NULL)"
            )
            .into(),
        };
        query.filter(condition)
    }
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Order").await
    }

    pub async fn view(user: &User, _order: &Order) -> laravel::Result<bool> {
        user.has_permission("View:Order").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Order").await
    }

    pub async fn update(user: &User, _order: &Order) -> laravel::Result<bool> {
        user.has_permission("Update:Order").await
    }

    pub async fn delete(user: &User, _order: &Order) -> laravel::Result<bool> {
        user.has_permission("Delete:Order").await
    }
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            area: Area::factory(),
            customer: Customer::factory(),
            cargo_name: fake.word(),
            creator: User::factory(),
        })
    }
}
