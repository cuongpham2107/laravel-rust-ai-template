use halogen::action::{Actions, ResourceUrlAction};
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, FormData, Repeater, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, HasOptions, Icon, Input, Notification, Status};
use laravel::db::{Builder, Json};
use laravel::model::Relation;
use serde::{Deserialize, Serialize};

use crate::actions::pricing_admin::{self, FeeRatePlaceRow, SaveFeeRate};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{
    Customer, FeeCalcMethod, FeeRate, FeeRatePlace, FeeRatePolicy, FeeType, Location, LocationMatchMode, User, Zone,
};

#[derive(Input, Serialize, Deserialize)]
pub struct FeeRateInput {
    #[serde(default)]
    pub places: Json<Vec<FeeRatePlaceRow>>,
}

async fn search_locations(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = Location::query().filter(Location::is_active.eq(true));
    if !trimmed.is_empty() {
        query = query.filter(Location::name.contains(trimmed) | Location::code.contains(trimmed));
    }

    let locations = query.order_by(Location::name.asc()).limit(50).get().await?;
    Ok(locations
        .into_iter()
        .map(|location| {
            let label = match &location.code {
                Some(code) if !code.is_empty() => format!("{code} - {}", location.name),
                _ => location.name,
            };
            (location.id, label)
        })
        .collect())
}

async fn label_location(id: u64) -> laravel::Result<Option<String>> {
    Ok(Location::find(id).await?.map(|location| match &location.code {
        Some(code) if !code.is_empty() => format!("{code} - {}", location.name),
        _ => location.name,
    }))
}

async fn search_zones(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = Zone::query().filter(Zone::is_active.eq(true));
    if !trimmed.is_empty() {
        query = query.filter(Zone::name.contains(trimmed) | Zone::code.contains(trimmed));
    }

    let zones = query.order_by(Zone::name.asc()).limit(50).get().await?;
    Ok(zones
        .into_iter()
        .map(|zone| (zone.id, format!("{} - {}", zone.code, zone.name)))
        .collect())
}

async fn label_zone(id: u64) -> laravel::Result<Option<String>> {
    Ok(Zone::find(id)
        .await?
        .map(|zone| format!("{} - {}", zone.code, zone.name)))
}

#[halogen::resource(
    model = FeeRate,
    policy = FeeRatePolicy,
    simple,
    model_label = "Đơn giá phí khác",
    plural_model_label = "Đơn giá phí khác",
    input = FeeRateInput,
    slug = "fee-rates",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::Coins,
    navigation_label = "Đơn giá phí khác",
    navigation_sort = 6,
    database_transactions = false
)]
impl halogen::ResourceHooks for FeeRateResource {
    fn query(query: Builder<FeeRate>, _user: Option<&User>, _config: &()) -> Builder<FeeRate> {
        query.with((
            FeeRate::fee_type,
            FeeRate::customer,
            FeeRate::pickup_location,
            FeeRate::destination_zone,
            FeeRate::places.with((FeeRatePlace::location, FeeRatePlace::zone)),
        ))
    }

    fn record_title(rate: &FeeRate) -> String {
        let fee_type = rate
            .fee_type
            .try_loaded()
            .map_or_else(|| format!("#{}", rate.fee_type_id), |item| item.name.clone());
        match &rate.label {
            Some(label) if !label.is_empty() => format!("{fee_type} ({label})"),
            _ => fee_type,
        }
    }

    fn form(form: Form<FeeRate>) -> Form<FeeRate> {
        form.components((
            Section::new("Thông tin đơn giá phí khác").columns(2).schema((
                Select::relationship(FeeRate::fee_type_id, FeeType::name)
                    .label("Loại phí")
                    .required()
                    .searchable()
                    .preload(),
                Select::relationship(FeeRate::customer_id, Customer::name)
                    .label("Khách hàng")
                    .searchable()
                    .preload(),
                TextInput::new(FeeRate::label).label("Nhãn áp dụng").max_length(255),
                Select::new(FeeRate::calc_method)
                    .label("Cách tính phí")
                    .enum_options()
                    .default(FeeCalcMethod::Fixed)
                    .required(),
                TextInput::new(FeeRate::amount)
                    .label("Số tiền (VNĐ)")
                    .numeric()
                    .min_value(0.0),
                Toggle::new(FeeRate::auto_apply).label("Tự động áp dụng").default(false),
                Select::relationship(FeeRate::pickup_location_id, Location::name)
                    .label("Địa điểm lấy hàng")
                    .searchable()
                    .preload(),
                Select::relationship(FeeRate::destination_zone_id, Zone::name)
                    .label("Vùng giao hàng")
                    .searchable()
                    .preload(),
                Select::new(FeeRate::location_match_mode)
                    .label("Kiểu khớp địa điểm")
                    .enum_options()
                    .default(LocationMatchMode::Any)
                    .required(),
                TextInput::new(FeeRate::sort_order)
                    .label("Thứ tự ưu tiên")
                    .numeric()
                    .default(0),
                Toggle::new(FeeRate::is_active).label("Đang hoạt động").default(true),
                Textarea::new(FeeRate::description).label("Mô tả").column_span_full(),
            )),
            Section::new("Phạm vi địa điểm / vùng áp dụng").schema((Repeater::new(FeeRateInput::places)
                .label("Nơi áp dụng")
                .add_action_label("Thêm nơi áp dụng")
                .column_span_full()
                .schema(|item: Form<FeeRatePlaceRow>| {
                    item.columns(2).components((
                        Select::new(FeeRatePlaceRow::location_id)
                            .label("Địa điểm")
                            .search_results_with(search_locations)
                            .option_label_with(label_location),
                        Select::new(FeeRatePlaceRow::zone_id)
                            .label("Vùng")
                            .search_results_with(search_zones)
                            .option_label_with(label_zone),
                    ))
                }),)),
        ))
    }

    fn table(table: Table<FeeRate>) -> Table<FeeRate> {
        table
            .columns((
                TextColumn::computed("fee_type_display", |rate: &FeeRate| {
                    rate.fee_type
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Loại phí"),
                TextColumn::computed("customer_display", |rate: &FeeRate| {
                    rate.customer
                        .try_loaded()
                        .and_then(Option::as_ref)
                        .map_or_else(|| "Chung".to_owned(), |customer| customer.name.clone())
                })
                .label("Khách hàng"),
                TextColumn::new(FeeRate::label).label("Nhãn").searchable(),
                TextColumn::new(FeeRate::calc_method)
                    .label("Cách tính")
                    .badge()
                    .labels(FeeCalcMethod::options()),
                TextColumn::new(FeeRate::amount).label("Số tiền").sortable(),
                IconColumn::new(FeeRate::auto_apply).label("Tự động").boolean(),
                TextColumn::computed("places_count", |rate: &FeeRate| rate.places.len().to_string()).label("Phạm vi"),
                IconColumn::new(FeeRate::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::query("fee_type_id")
                    .label("Loại phí")
                    .search_results_with(super::helpers::search_fee_types)
                    .option_labels_with(super::helpers::label_fee_types)
                    .query_with(|query: Builder<FeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FeeRate::fee_type_id.eq(id))
                    }),
                SelectFilter::query("customer_id")
                    .label("Khách hàng")
                    .search_results_with(super::helpers::search_customers)
                    .option_labels_with(super::helpers::label_customers)
                    .query_with(|query: Builder<FeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FeeRate::customer_id.eq(id))
                    }),
                SelectFilter::new(FeeRate::calc_method)
                    .label("Cách tính")
                    .enum_options(),
                SelectFilter::new(FeeRate::location_match_mode)
                    .label("Kiểu khớp địa điểm")
                    .enum_options(),
                SelectFilter::query("pickup_location_id")
                    .label("Điểm lấy hàng")
                    .search_results_with(super::helpers::search_locations)
                    .option_labels_with(super::helpers::label_locations)
                    .query_with(|query: Builder<FeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FeeRate::pickup_location_id.eq(id))
                    }),
                SelectFilter::query("destination_zone_id")
                    .label("Vùng giao hàng")
                    .search_results_with(super::helpers::search_zones)
                    .option_labels_with(super::helpers::label_zones)
                    .query_with(|query: Builder<FeeRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FeeRate::destination_zone_id.eq(id))
                    }),
                TernaryFilter::new(FeeRate::auto_apply).label("Tự động áp dụng"),
                TernaryFilter::new(FeeRate::is_active).label("Hoạt động"),
            ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_url(
            ResourceUrlAction::new("Tải file mẫu")
                .icon(Icon::Download)
                .color(Color::Gray)
                .url_with(|_user: &User| Ok("/admin/fee-rates/template".to_owned())),
        )
    }

    fn infolist(infolist: Infolist<FeeRate>) -> Infolist<FeeRate> {
        infolist.components((
            Section::new("Thông tin đơn giá").columns(2).schema((
                TextEntry::computed("fee_type_name", |rate: &FeeRate| {
                    rate.fee_type
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Loại phí"),
                TextEntry::new(FeeRate::calc_method)
                    .label("Cách tính")
                    .labels(FeeCalcMethod::options()),
                TextEntry::new(FeeRate::amount).label("Số tiền"),
                TextEntry::new(FeeRate::location_match_mode)
                    .label("Kiểu khớp địa điểm")
                    .labels(LocationMatchMode::options()),
            )),
            Section::new("Phạm vi áp dụng").schema((RepeatableEntry::relationship(FeeRate::places)
                .label("Nơi áp dụng")
                .schema((
                    TextEntry::computed("location_name", |place: &FeeRatePlace| {
                        place
                            .location
                            .try_loaded()
                            .and_then(Option::as_ref)
                            .map_or_else(String::new, |item| item.name.clone())
                    })
                    .label("Địa điểm"),
                    TextEntry::computed("zone_name", |place: &FeeRatePlace| {
                        place
                            .zone
                            .try_loaded()
                            .and_then(Option::as_ref)
                            .map_or_else(String::new, |item| item.name.clone())
                    })
                    .label("Vùng"),
                )),)),
        ))
    }

    async fn mutate_before_fill(data: &mut FormData<FeeRate>, rate: &FeeRate, _user: &User) -> laravel::Result<()> {
        let places = FeeRatePlace::query()
            .filter(FeeRatePlace::fee_rate_id.eq(rate.id))
            .order_by(FeeRatePlace::id.asc())
            .get()
            .await?;

        let rows: Vec<FeeRatePlaceRow> = places
            .into_iter()
            .map(|place| FeeRatePlaceRow {
                location_id: place.location_id,
                zone_id: place.zone_id,
            })
            .collect();

        data.insert(FeeRateInput::places, rows);
        Ok(())
    }

    async fn mutate_before_create(
        data: &mut FormData<FeeRate>,
        input: &FeeRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(FeeRateInput::places, input.places.clone());
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<FeeRate>,
        _record: &FeeRate,
        input: &FeeRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(FeeRateInput::places, input.places.clone());
        Ok(())
    }

    async fn create_record(data: FormData<FeeRate>, _user: &User) -> laravel::Result<FeeRate> {
        let save_input = SaveFeeRate {
            id: None,
            fee_type_id: data.get(FeeRate::fee_type_id).unwrap_or_default(),
            customer_id: data.get(FeeRate::customer_id).flatten(),
            label: data.get(FeeRate::label).flatten(),
            calc_method: data.get(FeeRate::calc_method).unwrap_or(FeeCalcMethod::Fixed),
            amount: data.get(FeeRate::amount).flatten(),
            auto_apply: data.get(FeeRate::auto_apply).unwrap_or(false),
            pickup_location_id: data.get(FeeRate::pickup_location_id).flatten(),
            destination_zone_id: data.get(FeeRate::destination_zone_id).flatten(),
            location_match_mode: data.get(FeeRate::location_match_mode).unwrap_or(LocationMatchMode::Any),
            sort_order: data.get(FeeRate::sort_order).unwrap_or(0),
            is_active: data.get(FeeRate::is_active).unwrap_or(true),
            description: data.get(FeeRate::description).flatten(),
            places: data.get(FeeRateInput::places).map(|json| json.0).unwrap_or_default(),
        };

        pricing_admin::save_fee_rate(save_input).await
    }

    async fn save_record(record: FeeRate, data: FormData<FeeRate>, _user: &User) -> laravel::Result<FeeRate> {
        let save_input = SaveFeeRate {
            id: Some(record.id),
            fee_type_id: data.get(FeeRate::fee_type_id).unwrap_or(record.fee_type_id),
            customer_id: data.get(FeeRate::customer_id).unwrap_or(record.customer_id),
            label: data.get(FeeRate::label).unwrap_or_else(|| record.label.clone()),
            calc_method: data.get(FeeRate::calc_method).unwrap_or(record.calc_method),
            amount: data.get(FeeRate::amount).unwrap_or(record.amount),
            auto_apply: data.get(FeeRate::auto_apply).unwrap_or(record.auto_apply),
            pickup_location_id: data
                .get(FeeRate::pickup_location_id)
                .unwrap_or(record.pickup_location_id),
            destination_zone_id: data
                .get(FeeRate::destination_zone_id)
                .unwrap_or(record.destination_zone_id),
            location_match_mode: data
                .get(FeeRate::location_match_mode)
                .unwrap_or(record.location_match_mode),
            sort_order: data.get(FeeRate::sort_order).unwrap_or(record.sort_order),
            is_active: data.get(FeeRate::is_active).unwrap_or(record.is_active),
            description: data
                .get(FeeRate::description)
                .unwrap_or_else(|| record.description.clone()),
            places: data.get(FeeRateInput::places).map(|json| json.0).unwrap_or_default(),
        };

        pricing_admin::save_fee_rate(save_input).await
    }

    async fn delete_record(record: FeeRate, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &FeeRate) -> Option<Notification> {
        Some(Notification::new("Đã tạo đơn giá phí khác").status(Status::Success))
    }

    fn saved_notification(_record: &FeeRate) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật đơn giá phí khác").status(Status::Success))
    }
}
