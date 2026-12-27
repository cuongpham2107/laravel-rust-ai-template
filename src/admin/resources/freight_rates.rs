use halogen::action::{ActionDefinition, Actions, ResourceAction, ResourceUrlAction};
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{
    DatePicker, FileUpload, Form, FormData, Repeater, Section, Select, TableColumn, TextInput, Textarea,
};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Action, ActionResult, Color, HasOptions, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::db::{Builder, Json};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::pricing_admin::{self, FreightRateTierRow, SaveFreightRate};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{
    CargoType, FreightRate, FreightRatePolicy, FreightRateTier, PricingMethod, User, VehicleType, Zone,
};

#[derive(Input, Serialize, Deserialize)]
pub struct FreightRateInput {
    #[serde(default)]
    pub rate_type: Option<String>,
    #[serde(default)]
    pub tiers: Json<Vec<FreightRateTierRow>>,
}

#[derive(Action)]
pub struct ImportFreightRatesAction;

#[derive(Input, Serialize, Deserialize)]
pub struct ImportFreightRatesInput {
    #[serde(default)]
    pub file: Option<String>,
}

impl ResourceAction<FreightRateResource> for ImportFreightRatesAction {
    type Input = ImportFreightRatesInput;

    fn definition(
        definition: ActionDefinition<(), ImportFreightRatesInput>,
    ) -> ActionDefinition<(), ImportFreightRatesInput> {
        definition
            .label("Import Excel")
            .icon(Icon::Upload)
            .schema((FileUpload::new(ImportFreightRatesInput::file)
                .label("Tệp Excel (.xlsx)")
                .accepted_file_types([
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    "xlsx",
                ]),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(FreightRatePolicy::create(user).await?.into())
    }

    async fn handle(_user: &User, input: ImportFreightRatesInput) -> laravel::Result<ActionResult> {
        let path = input
            .file
            .ok_or_else(|| InvalidInput::new().with("file", "Vui lòng chọn tệp Excel cần nhập."))?;
        let bytes = laravel::storage::get(&path).await?;
        let report = crate::services::imports::freight_rates::import_freight_rates(&bytes).await?;
        Ok(ActionResult::notify(super::import_notification(
            "Nhập bảng giá cước",
            report,
        )))
    }
}

#[halogen::resource(
    model = FreightRate,
    policy = FreightRatePolicy,
    simple,
    model_label = "Đơn giá vận chuyển",
    plural_model_label = "Đơn giá vận chuyển",
    input = FreightRateInput,
    slug = "freight-rates",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::CircleDollarSign,
    navigation_label = "Đơn giá vận chuyển",
    navigation_sort = 2,
    database_transactions = false
)]
impl halogen::ResourceHooks for FreightRateResource {
    fn query(query: Builder<FreightRate>, _user: Option<&User>, _config: &()) -> Builder<FreightRate> {
        query.with((
            FreightRate::customer,
            FreightRate::origin_zone,
            FreightRate::destination_zone,
            FreightRate::tiers,
        ))
    }

    fn record_title(rate: &FreightRate) -> String {
        let customer = rate
            .customer
            .try_loaded()
            .map_or_else(|| format!("#{}", rate.customer_id), |item| item.code.clone());
        let origin = rate
            .origin_zone
            .try_loaded()
            .map_or_else(|| format!("#{}", rate.origin_zone_id), |item| item.name.clone());
        let destination = rate
            .destination_zone
            .try_loaded()
            .map_or_else(|| format!("#{}", rate.destination_zone_id), |item| item.name.clone());
        format!("{customer}: {origin} → {destination}")
    }

    fn form(form: Form<FreightRate>) -> Form<FreightRate> {
        form.components((
            Section::new("Tuyến & khách hàng").columns(2).schema((
                Select::new(FreightRate::customer_id)
                    .label("Khách hàng")
                    .required()
                    .search_results_with(super::helpers::search_customers)
                    .option_label_with(super::helpers::label_customer),
                TextInput::new(FreightRateInput::rate_type)
                    .label("Loại giá")
                    .default("Chuẩn")
                    .max_length(255),
                Select::relationship(FreightRate::origin_zone_id, Zone::name)
                    .label("Vùng đi")
                    .required()
                    .searchable()
                    .preload(),
                Select::relationship(FreightRate::destination_zone_id, Zone::name)
                    .label("Vùng đến")
                    .required()
                    .searchable()
                    .preload(),
            )),
            Section::new("Giá").columns(2).schema((
                Select::new(FreightRate::cargo_type)
                    .label("Loại hàng")
                    .enum_options()
                    .default(CargoType::Gcr)
                    .required(),
                Select::new(FreightRate::pricing_method)
                    .label("Cách tính giá")
                    .enum_options()
                    .default(PricingMethod::ByVehicle)
                    .required(),
                Repeater::new(FreightRateInput::tiers)
                    .label("Danh sách bậc giá")
                    .add_action_label("Thêm bậc tải")
                    .default_items(1)
                    .without_reordering()
                    .compact()
                    .table([
                        TableColumn::new("Tải trọng xe (tấn)"),
                        TableColumn::new("Đơn giá (đ/chuyến)"),
                        TableColumn::new("Loại xe"),
                        TableColumn::new("Từ tấn"),
                        TableColumn::new("Đến tấn"),
                        TableColumn::new("Nhãn"),
                    ])
                    .column_span_full()
                    .schema(|item: Form<FreightRateTierRow>| {
                        item.columns(6).components((
                            TextInput::new(FreightRateTierRow::tonnage).label("Số tấn").numeric(),
                            TextInput::new(FreightRateTierRow::price)
                                .label("Đơn giá (VNĐ)")
                                .numeric()
                                .min_value(0.0)
                                .required(),
                            Select::new(FreightRateTierRow::vehicle_types)
                                .label("Loại xe")
                                .enum_options()
                                .multiple(),
                            TextInput::new(FreightRateTierRow::from_ton).label("Từ tấn").numeric(),
                            TextInput::new(FreightRateTierRow::to_ton).label("Đến tấn").numeric(),
                            TextInput::new(FreightRateTierRow::label).label("Nhãn").max_length(255),
                        ))
                    }),
                DatePicker::new(FreightRate::effective_from).label("Hiệu lực từ ngày"),
                DatePicker::new(FreightRate::effective_to).label("Hiệu lực đến ngày"),
                Textarea::new(FreightRate::notes).label("Ghi chú").column_span_full(),
            )),
        ))
    }

    fn table(table: Table<FreightRate>) -> Table<FreightRate> {
        table
            .columns((
                TextColumn::computed("customer_display", |rate: &FreightRate| {
                    rate.customer
                        .try_loaded()
                        .map_or_else(String::new, super::helpers::customer_code_label)
                })
                .label("Khách hàng"),
                TextColumn::computed("origin_zone_display", |rate: &FreightRate| {
                    rate.origin_zone
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Vùng đi"),
                TextColumn::computed("destination_zone_display", |rate: &FreightRate| {
                    rate.destination_zone
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Vùng đến"),
                TextColumn::new(FreightRate::cargo_type)
                    .label("Loại hàng")
                    .badge()
                    .labels(CargoType::options()),
                TextColumn::computed("rate_type_display", |rate: &FreightRate| {
                    if rate.rate_type.is_empty() {
                        "Chuẩn".to_owned()
                    } else {
                        rate.rate_type.clone()
                    }
                })
                .label("Loại giá"),
                TextColumn::new(FreightRate::pricing_method)
                    .label("Cách tính")
                    .badge()
                    .labels(PricingMethod::options()),
                TextColumn::new(FreightRate::effective_from)
                    .label("Từ ngày")
                    .date()
                    .sortable(),
                TextColumn::new(FreightRate::effective_to)
                    .label("Đến ngày")
                    .date()
                    .sortable(),
                TextColumn::computed("tiers_count", |rate: &FreightRate| rate.tiers.len().to_string()).label("Số bậc"),
            ))
            .filters((
                SelectFilter::query("customer_id")
                    .label("Khách hàng")
                    .search_results_with(super::helpers::search_customers)
                    .option_labels_with(super::helpers::label_customers)
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FreightRate::customer_id.eq(id))
                    }),
                SelectFilter::query("pricing_method")
                    .label("Phương thức tính giá")
                    .options([
                        ("by_vehicle", "Theo tải trọng xe"),
                        ("by_trip", "Theo chuyến"),
                        ("by_weight_range", "Theo khoảng trọng tải hàng"),
                    ])
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let method = match values.first().map(String::as_str) {
                            Some("by_vehicle" | "by_trip" | "Theo chuyến" | "Theo tải trọng xe") => {
                                Some(PricingMethod::ByVehicle)
                            }
                            Some("by_weight_range" | "Theo khoảng trọng tải hàng") => {
                                Some(PricingMethod::ByWeightRange)
                            }
                            _ => None,
                        };
                        match method {
                            Some(method) => query.filter(FreightRate::pricing_method.eq(method)),
                            None => query,
                        }
                    }),
                SelectFilter::query("cargo_type")
                    .label("Loại hàng")
                    .options([("gcr", "Hàng thường (GCR)"), ("dgr", "Hàng nguy hiểm (DGR)")])
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let Some(value) = values.first() else {
                            return query;
                        };
                        let cargo = match value.as_str() {
                            "gcr" | "GCR" => Some(CargoType::Gcr),
                            "dgr" | "DGR" => Some(CargoType::Dgr),
                            other => serde_json::from_value(serde_json::Value::String(other.to_owned())).ok(),
                        };
                        match cargo {
                            Some(cargo) => query.filter(FreightRate::cargo_type.eq(cargo)),
                            None => query,
                        }
                    }),
                SelectFilter::query("rate_type")
                    .label("Loại hình")
                    .options([
                        ("Chuẩn", "Chuẩn"),
                        ("2 điểm trả", "2 điểm trả"),
                        ("CLC/SDV", "CLC/SDV"),
                        ("Hàng lạnh", "Hàng lạnh"),
                        ("KIOWAY 1", "KIOWAY 1"),
                        ("KIOWAY 2", "KIOWAY 2"),
                        ("NGOÀI", "NGOÀI"),
                        ("NÚI PHÁO", "NÚI PHÁO"),
                    ])
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let Some(value) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let condition: laravel::db::Condition = laravel::db::raw!(
                            "(freight_rates.rate_type = {value} OR (lower({value}) = 'chuẩn' AND freight_rates.rate_type = ''))"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("origin_zone_id")
                    .label("Khu vực đi")
                    .search_results_with(super::helpers::search_zones)
                    .option_labels_with(super::helpers::label_zones)
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FreightRate::origin_zone_id.eq(id))
                    }),
                SelectFilter::query("destination_zone_id")
                    .label("Khu vực đến")
                    .search_results_with(super::helpers::search_zones)
                    .option_labels_with(super::helpers::label_zones)
                    .query_with(|query: Builder<FreightRate>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(FreightRate::destination_zone_id.eq(id))
                    }),
            ))
    }

    fn infolist(infolist: Infolist<FreightRate>) -> Infolist<FreightRate> {
        infolist.components((
            Section::new("Thông tin bảng giá").columns(2).schema((
                TextEntry::computed("customer_name", |rate: &FreightRate| {
                    rate.customer
                        .try_loaded()
                        .map_or_else(String::new, super::helpers::customer_code_label)
                })
                .label("Khách hàng"),
                TextEntry::new(FreightRate::cargo_type)
                    .label("Loại hàng")
                    .labels(CargoType::options()),
                TextEntry::computed("origin_zone_name", |rate: &FreightRate| {
                    rate.origin_zone
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Vùng đi"),
                TextEntry::computed("destination_zone_name", |rate: &FreightRate| {
                    rate.destination_zone
                        .try_loaded()
                        .map_or_else(String::new, |item| item.name.clone())
                })
                .label("Vùng đến"),
                TextEntry::new(FreightRate::pricing_method)
                    .label("Cách tính")
                    .labels(PricingMethod::options()),
                TextEntry::new(FreightRate::effective_from)
                    .label("Hiệu lực từ ngày")
                    .date(),
                TextEntry::new(FreightRate::effective_to)
                    .label("Hiệu lực đến ngày")
                    .date(),
            )),
            Section::new("Chi tiết các bậc giá").schema((RepeatableEntry::relationship(FreightRate::tiers)
                .label("Bậc giá")
                .schema((
                    TextEntry::new(FreightRateTier::vehicle_type)
                        .label("Loại xe")
                        .labels(VehicleType::options()),
                    TextEntry::new(FreightRateTier::tonnage).label("Số tấn"),
                    TextEntry::new(FreightRateTier::from_ton).label("Từ tấn"),
                    TextEntry::new(FreightRateTier::to_ton).label("Đến tấn"),
                    TextEntry::new(FreightRateTier::price).label("Đơn giá"),
                    TextEntry::new(FreightRateTier::label).label("Nhãn"),
                )),)),
        ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions
            .add_resource_action::<ImportFreightRatesAction>()
            .add_resource_url(
                ResourceUrlAction::new("Tải file mẫu")
                    .icon(Icon::Download)
                    .color(Color::Gray)
                    .url_with(|_user: &User| Ok("/admin/freight-rates/template".to_owned())),
            )
    }

    async fn mutate_before_fill(
        data: &mut FormData<FreightRate>,
        rate: &FreightRate,
        _user: &User,
    ) -> laravel::Result<()> {
        let display_rate_type = if rate.rate_type.is_empty() {
            "Chuẩn".to_owned()
        } else {
            rate.rate_type.clone()
        };
        data.insert(FreightRateInput::rate_type, Some(display_rate_type));

        let tiers = FreightRateTier::query()
            .filter(FreightRateTier::freight_rate_id.eq(rate.id))
            .order_by(FreightRateTier::id.asc())
            .get()
            .await?;

        let rows: Vec<FreightRateTierRow> = tiers
            .into_iter()
            .map(|tier| FreightRateTierRow {
                vehicle_types: tier.vehicle_type.into_iter().collect(),
                tonnage: tier.tonnage,
                from_ton: tier.from_ton,
                to_ton: tier.to_ton,
                price: tier.price,
                label: tier.label,
            })
            .collect();

        data.insert(FreightRateInput::tiers, rows);
        Ok(())
    }

    async fn mutate_before_create(
        data: &mut FormData<FreightRate>,
        input: &FreightRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(FreightRateInput::rate_type, input.rate_type.clone());
        data.insert(FreightRateInput::tiers, input.tiers.clone());
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<FreightRate>,
        _record: &FreightRate,
        input: &FreightRateInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(FreightRateInput::rate_type, input.rate_type.clone());
        data.insert(FreightRateInput::tiers, input.tiers.clone());
        Ok(())
    }

    async fn create_record(data: FormData<FreightRate>, _user: &User) -> laravel::Result<FreightRate> {
        let save_input = SaveFreightRate {
            id: None,
            customer_id: data.get(FreightRate::customer_id).unwrap_or_default(),
            origin_zone_id: data.get(FreightRate::origin_zone_id).unwrap_or_default(),
            destination_zone_id: data.get(FreightRate::destination_zone_id).unwrap_or_default(),
            cargo_type: data.get(FreightRate::cargo_type).unwrap_or(CargoType::Gcr),
            rate_type: data.get(FreightRateInput::rate_type).flatten().unwrap_or_default(),
            pricing_method: data
                .get(FreightRate::pricing_method)
                .unwrap_or(PricingMethod::ByVehicle),
            effective_from: data.get(FreightRate::effective_from).flatten(),
            effective_to: data.get(FreightRate::effective_to).flatten(),
            notes: data.get(FreightRate::notes).flatten(),
            tiers: data.get(FreightRateInput::tiers).map(|json| json.0).unwrap_or_default(),
        };

        pricing_admin::save_freight_rate(save_input).await
    }

    async fn save_record(
        record: FreightRate,
        data: FormData<FreightRate>,
        _user: &User,
    ) -> laravel::Result<FreightRate> {
        let save_input = SaveFreightRate {
            id: Some(record.id),
            customer_id: data.get(FreightRate::customer_id).unwrap_or(record.customer_id),
            origin_zone_id: data.get(FreightRate::origin_zone_id).unwrap_or(record.origin_zone_id),
            destination_zone_id: data
                .get(FreightRate::destination_zone_id)
                .unwrap_or(record.destination_zone_id),
            cargo_type: data.get(FreightRate::cargo_type).unwrap_or(record.cargo_type),
            rate_type: data
                .get(FreightRateInput::rate_type)
                .flatten()
                .unwrap_or_else(|| record.rate_type.clone()),
            pricing_method: data.get(FreightRate::pricing_method).unwrap_or(record.pricing_method),
            effective_from: data.get(FreightRate::effective_from).unwrap_or(record.effective_from),
            effective_to: data.get(FreightRate::effective_to).unwrap_or(record.effective_to),
            notes: data.get(FreightRate::notes).unwrap_or_else(|| record.notes.clone()),
            tiers: data.get(FreightRateInput::tiers).map(|json| json.0).unwrap_or_default(),
        };

        pricing_admin::save_freight_rate(save_input).await
    }

    async fn delete_record(record: FreightRate, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &FreightRate) -> Option<Notification> {
        Some(Notification::new("Đã tạo bảng giá cước").status(Status::Success))
    }

    fn saved_notification(_record: &FreightRate) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật bảng giá cước").status(Status::Success))
    }
}
