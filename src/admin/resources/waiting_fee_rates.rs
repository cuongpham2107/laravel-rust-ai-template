use halogen::action::{Actions, ResourceUrlAction};
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{DatePicker, Form, FormData, Repeater, Section, Select, TableColumn, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, HasOptions, Icon, Input, Notification, Status};
use laravel::db::{Builder, Json};
use serde::{Deserialize, Serialize};

use crate::actions::pricing_admin::{self, SaveWaitingFeeRate, WaitingFeeTierRow};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{User, WaitingFeeRate, WaitingFeeRatePolicy, WaitingFeeTier, WaitingMode, WaitingStops, Zone};

#[derive(Input, Serialize, Deserialize)]
pub struct WaitingFeeRateInput {
    #[serde(default)]
    pub tiers: Json<Vec<WaitingFeeTierRow>>,
}

#[halogen::resource(
    model = WaitingFeeRate,
    policy = WaitingFeeRatePolicy,
    simple,
    model_label = "Phí giờ chờ",
    plural_model_label = "Phí giờ chờ",
    input = WaitingFeeRateInput,
    slug = "waiting-fee-rates",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::Clock,
    navigation_label = "Phí giờ chờ",
    navigation_sort = 3,
    database_transactions = false
)]
impl halogen::ResourceHooks for WaitingFeeRateResource {
    fn query(query: Builder<WaitingFeeRate>, _user: Option<&User>, _config: &()) -> Builder<WaitingFeeRate> {
        query.with((
            WaitingFeeRate::customer,
            WaitingFeeRate::location,
            WaitingFeeRate::zone,
            WaitingFeeRate::tiers,
        ))
    }

    fn record_title(rate: &WaitingFeeRate) -> String {
        if let Some(customer) = rate.customer.try_loaded().and_then(Option::as_ref) {
            format!("Phí chờ - {}", super::helpers::customer_code_label(customer))
        } else if let Some(location) = rate.location.try_loaded().and_then(Option::as_ref) {
            format!("Phí chờ - {}", super::helpers::location_code_label(location))
        } else if let Some(zone) = rate.zone.try_loaded().and_then(Option::as_ref) {
            format!("Phí chờ - {}", zone.name)
        } else {
            format!("Bảng phí chờ #{}", rate.id)
        }
    }

    fn form(form: Form<WaitingFeeRate>) -> Form<WaitingFeeRate> {
        form.components((Section::new("Phí giờ chờ").columns(3).schema((
            Select::new(WaitingFeeRate::customer_id)
                .label("Khách hàng")
                .search_results_with(super::helpers::search_customers)
                .option_label_with(super::helpers::label_customer),
            TextInput::new(WaitingFeeRate::surcharge_type)
                .label("Loại phụ phí")
                .max_length(255),
            Select::new(WaitingFeeRate::stop_kind)
                .label("Điểm dừng áp dụng")
                .enum_options()
                .default(WaitingStops::Both)
                .required(),
            Select::new(WaitingFeeRate::waiting_mode)
                .label("Hình thức chờ")
                .enum_options()
                .default(WaitingMode::Normal)
                .required(),
            Select::new(WaitingFeeRate::location_id)
                .label("Địa điểm áp dụng")
                .search_results_with(super::helpers::search_locations)
                .option_label_with(super::helpers::label_location),
            Select::relationship(WaitingFeeRate::zone_id, Zone::name)
                .label("Vùng áp dụng")
                .searchable()
                .preload(),
            TextInput::new(WaitingFeeRate::block_minutes)
                .label("Khối tính phí (phút)")
                .numeric()
                .min_value(1)
                .default(60)
                .required(),
            TextInput::new(WaitingFeeRate::grace_minutes)
                .label("Gia hạn miễn phí (phút)")
                .numeric()
                .min_value(0)
                .default(0)
                .required(),
            DatePicker::new(WaitingFeeRate::effective_from).label("Hiệu lực từ ngày"),
            DatePicker::new(WaitingFeeRate::effective_to).label("Hiệu lực đến ngày"),
            Repeater::new(WaitingFeeRateInput::tiers)
                .label("Danh sách bậc phí chờ")
                .add_action_label("Thêm bậc phí chờ")
                .default_items(1)
                .without_reordering()
                .compact()
                .table([
                    TableColumn::new("Tải trọng"),
                    TableColumn::new("Từ tấn"),
                    TableColumn::new("Đến tấn"),
                    TableColumn::new("Đơn giá (đ/khối)"),
                    TableColumn::new("Miễn phí (phút)"),
                ])
                .column_span_full()
                .schema(|item: Form<WaitingFeeTierRow>| {
                    item.columns(5).components((
                        TextInput::new(WaitingFeeTierRow::tonnage).label("Tải trọng").numeric(),
                        TextInput::new(WaitingFeeTierRow::from_ton).label("Từ tấn").numeric(),
                        TextInput::new(WaitingFeeTierRow::to_ton).label("Đến tấn").numeric(),
                        TextInput::new(WaitingFeeTierRow::fee)
                            .label("Đơn giá (đ/khối)")
                            .numeric()
                            .min_value(0.0)
                            .required(),
                        TextInput::new(WaitingFeeTierRow::free_minutes)
                            .label("Miễn phí (phút)")
                            .numeric()
                            .min_value(0)
                            .default(0)
                            .required(),
                    ))
                }),
        )),))
    }

    fn table(table: Table<WaitingFeeRate>) -> Table<WaitingFeeRate> {
        table
            .columns((
                TextColumn::computed("customer_display", |rate: &WaitingFeeRate| {
                    rate.customer
                        .try_loaded()
                        .and_then(Option::as_ref)
                        .map_or_else(|| "Chung".to_owned(), super::helpers::customer_code_label)
                })
                .label("Khách hàng"),
                TextColumn::computed("place_display", |rate: &WaitingFeeRate| {
                    if let Some(location) = rate.location.try_loaded().and_then(Option::as_ref) {
                        format!("Địa điểm: {}", super::helpers::location_code_label(location))
                    } else if let Some(zone) = rate.zone.try_loaded().and_then(Option::as_ref) {
                        format!("Vùng: {}", zone.name)
                    } else {
                        "Toàn bộ".to_owned()
                    }
                })
                .label("Địa điểm / Vùng"),
                TextColumn::new(WaitingFeeRate::stop_kind)
                    .label("Điểm dừng")
                    .badge()
                    .labels(WaitingStops::options()),
                TextColumn::new(WaitingFeeRate::waiting_mode)
                    .label("Hình thức chờ")
                    .badge()
                    .labels(WaitingMode::options()),
                TextColumn::new(WaitingFeeRate::block_minutes).label("Khối (phút)"),
                TextColumn::new(WaitingFeeRate::effective_from).label("Từ ngày").date(),
                TextColumn::computed("tiers_count", |rate: &WaitingFeeRate| rate.tiers.len().to_string())
                    .label("Số bậc"),
            ))
            .filters((
                SelectFilter::query("customer_id")
                    .label("Khách hàng")
                    .search_results_with(super::helpers::search_customers)
                    .option_labels_with(super::helpers::label_customers)
                    .query_with(|query: Builder<WaitingFeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(WaitingFeeRate::customer_id.eq(id))
                    }),
                SelectFilter::query("surcharge_type")
                    .label("Loại hình phụ phí")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<WaitingFeeRate>, _user: &User, values: &[String]| {
                        match values.first().filter(|value| !value.is_empty()) {
                            Some(value) => query.filter(WaitingFeeRate::surcharge_type.eq(value)),
                            None => query,
                        }
                    }),
                SelectFilter::new(WaitingFeeRate::stop_kind)
                    .label("Điểm dừng")
                    .enum_options(),
                SelectFilter::new(WaitingFeeRate::waiting_mode)
                    .label("Kiểu chờ")
                    .enum_options(),
                SelectFilter::query("location_id")
                    .label("Địa điểm")
                    .search_results_with(super::helpers::search_locations)
                    .option_labels_with(super::helpers::label_locations)
                    .query_with(|query: Builder<WaitingFeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(WaitingFeeRate::location_id.eq(id))
                    }),
                SelectFilter::query("zone_id")
                    .label("Vùng")
                    .search_results_with(super::helpers::search_zones)
                    .option_labels_with(super::helpers::label_zones)
                    .query_with(|query: Builder<WaitingFeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(WaitingFeeRate::zone_id.eq(id))
                    }),
            ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_url(
            ResourceUrlAction::new("Tải file mẫu")
                .icon(Icon::Download)
                .color(Color::Gray)
                .url_with(|_user: &User| Ok("/admin/waiting-fee-rates/template".to_owned())),
        )
    }

    fn infolist(infolist: Infolist<WaitingFeeRate>) -> Infolist<WaitingFeeRate> {
        infolist.components((
            Section::new("Thông tin bảng phí chờ").columns(2).schema((
                TextEntry::new(WaitingFeeRate::stop_kind)
                    .label("Điểm dừng")
                    .labels(WaitingStops::options()),
                TextEntry::new(WaitingFeeRate::waiting_mode)
                    .label("Hình thức chờ")
                    .labels(WaitingMode::options()),
                TextEntry::new(WaitingFeeRate::block_minutes).label("Khối tính phí (phút)"),
                TextEntry::new(WaitingFeeRate::grace_minutes).label("Gia hạn miễn phí (phút)"),
                TextEntry::new(WaitingFeeRate::effective_from)
                    .label("Hiệu lực từ ngày")
                    .date(),
                TextEntry::new(WaitingFeeRate::effective_to)
                    .label("Hiệu lực đến ngày")
                    .date(),
            )),
            Section::new("Các bậc phí chờ").schema((RepeatableEntry::relationship(WaitingFeeRate::tiers)
                .label("Bậc phí")
                .schema((
                    TextEntry::new(WaitingFeeTier::tonnage).label("Số tấn"),
                    TextEntry::new(WaitingFeeTier::from_ton).label("Từ tấn"),
                    TextEntry::new(WaitingFeeTier::to_ton).label("Đến tấn"),
                    TextEntry::new(WaitingFeeTier::fee).label("Đơn giá"),
                    TextEntry::new(WaitingFeeTier::free_minutes).label("Miễn phí (phút)"),
                )),)),
        ))
    }

    async fn mutate_before_fill(
        data: &mut FormData<WaitingFeeRate>,
        rate: &WaitingFeeRate,
        _user: &User,
    ) -> laravel::Result<()> {
        let tiers = WaitingFeeTier::query()
            .filter(WaitingFeeTier::waiting_fee_rate_id.eq(rate.id))
            .order_by(WaitingFeeTier::id.asc())
            .get()
            .await?;

        let rows: Vec<WaitingFeeTierRow> = tiers
            .into_iter()
            .map(|tier| WaitingFeeTierRow {
                tonnage: tier.tonnage,
                from_ton: tier.from_ton,
                to_ton: tier.to_ton,
                fee: tier.fee,
                free_minutes: tier.free_minutes,
            })
            .collect();

        data.insert(WaitingFeeRateInput::tiers, rows);
        Ok(())
    }

    async fn mutate_before_create(
        data: &mut FormData<WaitingFeeRate>,
        input: &WaitingFeeRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(WaitingFeeRateInput::tiers, input.tiers.clone());
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<WaitingFeeRate>,
        _record: &WaitingFeeRate,
        input: &WaitingFeeRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(WaitingFeeRateInput::tiers, input.tiers.clone());
        Ok(())
    }

    async fn create_record(data: FormData<WaitingFeeRate>, _user: &User) -> laravel::Result<WaitingFeeRate> {
        let save_input = SaveWaitingFeeRate {
            id: None,
            customer_id: data.get(WaitingFeeRate::customer_id).flatten(),
            surcharge_type: data.get(WaitingFeeRate::surcharge_type).flatten(),
            stop_kind: data.get(WaitingFeeRate::stop_kind).unwrap_or(WaitingStops::Both),
            waiting_mode: data.get(WaitingFeeRate::waiting_mode).unwrap_or(WaitingMode::Normal),
            location_id: data.get(WaitingFeeRate::location_id).flatten(),
            zone_id: data.get(WaitingFeeRate::zone_id).flatten(),
            block_minutes: data.get(WaitingFeeRate::block_minutes).unwrap_or(60),
            grace_minutes: data.get(WaitingFeeRate::grace_minutes).unwrap_or(0),
            effective_from: data.get(WaitingFeeRate::effective_from).flatten(),
            effective_to: data.get(WaitingFeeRate::effective_to).flatten(),
            tiers: data
                .get(WaitingFeeRateInput::tiers)
                .map(|json| json.0)
                .unwrap_or_default(),
        };

        pricing_admin::save_waiting_fee_rate(save_input).await
    }

    async fn save_record(
        record: WaitingFeeRate,
        data: FormData<WaitingFeeRate>,
        _user: &User,
    ) -> laravel::Result<WaitingFeeRate> {
        let save_input = SaveWaitingFeeRate {
            id: Some(record.id),
            customer_id: data.get(WaitingFeeRate::customer_id).unwrap_or(record.customer_id),
            surcharge_type: data
                .get(WaitingFeeRate::surcharge_type)
                .unwrap_or_else(|| record.surcharge_type.clone()),
            stop_kind: data.get(WaitingFeeRate::stop_kind).unwrap_or(record.stop_kind),
            waiting_mode: data.get(WaitingFeeRate::waiting_mode).unwrap_or(record.waiting_mode),
            location_id: data.get(WaitingFeeRate::location_id).unwrap_or(record.location_id),
            zone_id: data.get(WaitingFeeRate::zone_id).unwrap_or(record.zone_id),
            block_minutes: data.get(WaitingFeeRate::block_minutes).unwrap_or(record.block_minutes),
            grace_minutes: data.get(WaitingFeeRate::grace_minutes).unwrap_or(record.grace_minutes),
            effective_from: data
                .get(WaitingFeeRate::effective_from)
                .unwrap_or(record.effective_from),
            effective_to: data.get(WaitingFeeRate::effective_to).unwrap_or(record.effective_to),
            tiers: data
                .get(WaitingFeeRateInput::tiers)
                .map(|json| json.0)
                .unwrap_or_default(),
        };

        pricing_admin::save_waiting_fee_rate(save_input).await
    }

    async fn delete_record(record: WaitingFeeRate, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &WaitingFeeRate) -> Option<Notification> {
        Some(Notification::new("Đã tạo bảng phí chờ").status(Status::Success))
    }

    fn saved_notification(_record: &WaitingFeeRate) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật bảng phí chờ").status(Status::Success))
    }
}
