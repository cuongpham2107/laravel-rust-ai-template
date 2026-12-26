use halogen::action::{ActionDefinition, Actions, ResourceAction, ResourceUrlAction};
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, FormData, Section as EntrySection, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TextColumn};
use halogen::{Action, ActionResult, Color, HasOptions, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::db::{Builder, Condition};
use laravel::model::{Relation, create, update};
use serde::{Deserialize, Serialize};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{
    DocumentType, Driver, User, Vehicle, VehicleAvailability, VehicleOwner, VehicleOwnership, VehiclePolicy,
    VehicleType, WorkShift,
};

#[derive(Input, Serialize, Deserialize)]
pub struct VehicleInput {
    #[serde(default)]
    pub even_driver_id: Option<u64>,
    #[serde(default)]
    pub odd_driver_id: Option<u64>,
}

#[derive(Action)]
pub struct CreateVehicleOwner;

#[derive(Input, Serialize, Deserialize)]
pub struct CreateVehicleOwnerInput {
    pub name: String,
    #[serde(default)]
    pub tracks_km_over: bool,
}

impl ResourceAction<VehicleResource> for CreateVehicleOwner {
    type Input = CreateVehicleOwnerInput;

    fn definition(
        definition: ActionDefinition<(), CreateVehicleOwnerInput>,
    ) -> ActionDefinition<(), CreateVehicleOwnerInput> {
        definition.label("Thêm chủ xe").icon(Icon::UserPlus).schema((
            TextInput::new(CreateVehicleOwnerInput::name)
                .label("Tên chủ xe")
                .required()
                .max_length(255),
            Toggle::new(CreateVehicleOwnerInput::tracks_km_over)
                .label("Theo dõi vượt định mức km")
                .default(false),
        ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(VehiclePolicy::create(user).await?.into())
    }

    async fn handle(_user: &User, input: CreateVehicleOwnerInput) -> laravel::Result<ActionResult> {
        let owner = create!(VehicleOwner {
            name: input.name.trim(),
            tracks_km_over: input.tracks_km_over,
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "name"))?;

        Ok(ActionResult::success(format!("Đã thêm chủ xe {}", owner.name)))
    }
}

async fn search_owners(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = VehicleOwner::query();
    if !trimmed.is_empty() {
        query = query.filter(VehicleOwner::name.contains(trimmed));
    }

    let owners = query.order_by(VehicleOwner::name.asc()).limit(50).get().await?;
    Ok(owners.into_iter().map(|owner| (owner.id, owner.name)).collect())
}

async fn label_owner(id: u64) -> laravel::Result<Option<String>> {
    Ok(VehicleOwner::find(id).await?.map(|owner| owner.name))
}

fn format_shift_drivers(vehicle: &Vehicle) -> String {
    let mut parts = Vec::new();
    for driver in &vehicle.drivers {
        let name = driver
            .user
            .try_loaded()
            .map_or_else(|| format!("LX #{}", driver.id), |user| user.name.clone());
        let shift = match driver.work_shift {
            Some(WorkShift::Even) => "Chẵn",
            Some(WorkShift::Odd) => "Lẻ",
            None => "Chưa chia ca",
        };
        parts.push(format!("{shift}: {name}"));
    }

    if parts.is_empty() {
        "—".to_owned()
    } else {
        parts.join(" | ")
    }
}

#[halogen::resource(
    model = Vehicle,
    policy = VehiclePolicy,
    simple,
    model_label = "Phương tiện",
    plural_model_label = "Phương tiện",
    input = VehicleInput,
    slug = "vehicles",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::Truck,
    navigation_label = "Phương tiện",
    navigation_sort = 0,
    record_title_attribute = Vehicle::plate_number
)]
impl halogen::ResourceHooks for VehicleResource {
    fn query(query: Builder<Vehicle>, _user: Option<&User>, _config: &()) -> Builder<Vehicle> {
        query.filter(Vehicle::is_not_deleted()).with((
            Vehicle::owner,
            Vehicle::drivers.with(Driver::user),
            Vehicle::documents,
        ))
    }

    fn form(form: Form<Vehicle>) -> Form<Vehicle> {
        form.components((
            EntrySection::new("Thông tin phương tiện").columns(2).schema((
                TextInput::new(Vehicle::plate_number)
                    .label("Biển kiểm soát")
                    .required()
                    .max_length(255)
                    .unique(),
                TextInput::new(Vehicle::registration_number)
                    .label("Số đăng ký")
                    .max_length(255),
                Select::new(Vehicle::vehicle_type)
                    .label("Loại xe")
                    .enum_options()
                    .default(VehicleType::Normal)
                    .required(),
                Select::new(Vehicle::ownership)
                    .label("Hình thức sở hữu")
                    .enum_options()
                    .default(VehicleOwnership::Company)
                    .required(),
                Select::new(Vehicle::availability)
                    .label("Trạng thái sẵn sàng")
                    .enum_options()
                    .default(VehicleAvailability::Available)
                    .required(),
                Select::new(Vehicle::owner_id)
                    .label("Chủ xe")
                    .search_results_with(search_owners)
                    .option_label_with(label_owner)
                    .required(),
                TextInput::new(Vehicle::make).label("Hãng xe").max_length(255),
                TextInput::new(Vehicle::model_year).label("Năm sản xuất").integer(),
                TextInput::new(Vehicle::load_capacity)
                    .label("Tải trọng (tấn)")
                    .numeric(),
                TextInput::new(Vehicle::door_count).label("Số cửa").integer(),
                TextInput::new(Vehicle::cargo_volume)
                    .label("Thể tích thùng (m³)")
                    .numeric(),
                TextInput::new(Vehicle::odometer_km)
                    .label("Số công tơ mét (km)")
                    .numeric(),
                TextInput::new(Vehicle::km_limit)
                    .label("Định mức km")
                    .integer()
                    .min_value(0)
                    .default(3000)
                    .required(),
            )),
            EntrySection::new("Phân công & ghi chú").columns(2).schema((
                Select::new(VehicleInput::even_driver_id)
                    .label("Lái xe ca chẵn")
                    .search_results_with(super::helpers::search_drivers)
                    .option_label_with(|id: u64| async move { super::helpers::option_label_driver(id).await }),
                Select::new(VehicleInput::odd_driver_id)
                    .label("Lái xe ca lẻ")
                    .search_results_with(super::helpers::search_drivers)
                    .option_label_with(|id: u64| async move { super::helpers::option_label_driver(id).await }),
                TextInput::new(Vehicle::external_driver_name)
                    .label("Lái xe thuê ngoài")
                    .max_length(255),
                Toggle::new(Vehicle::is_active).label("Đang hoạt động").default(true),
                Textarea::new(Vehicle::notes).label("Ghi chú").column_span_full(),
            )),
        ))
    }

    fn infolist(infolist: Infolist<Vehicle>) -> Infolist<Vehicle> {
        infolist.components((
            EntrySection::new("Thông tin xe").columns(2).schema((
                TextEntry::new(Vehicle::plate_number).label("Biển kiểm soát"),
                TextEntry::new(Vehicle::vehicle_type)
                    .label("Loại xe")
                    .badge()
                    .labels(VehicleType::options()),
                TextEntry::computed("owner_name", |vehicle: &Vehicle| {
                    vehicle.owner.try_loaded().map_or_else(String::new, |o| o.name.clone())
                })
                .label("Chủ xe"),
                TextEntry::computed("shift_drivers", format_shift_drivers).label("Phân công lái xe chẵn/lẻ"),
            )),
            EntrySection::new("Lịch sử giấy tờ xe").schema((RepeatableEntry::relationship(Vehicle::documents)
                .label("Danh sách giấy tờ")
                .schema((
                    TextEntry::new(crate::models::Document::doc_type)
                        .label("Loại giấy tờ")
                        .badge()
                        .labels(DocumentType::options()),
                    TextEntry::new(crate::models::Document::number).label("Số giấy tờ"),
                    TextEntry::new(crate::models::Document::expires_on)
                        .label("Ngày hết hạn")
                        .date(),
                )),)),
        ))
    }

    fn table(table: Table<Vehicle>) -> Table<Vehicle> {
        table
            .columns((
                TextColumn::new(Vehicle::plate_number)
                    .label("Biển số")
                    .searchable()
                    .sortable(),
                TextColumn::new(Vehicle::vehicle_type)
                    .label("Loại xe")
                    .badge()
                    .labels(VehicleType::options()),
                TextColumn::computed("owner_name", |vehicle: &Vehicle| {
                    vehicle.owner.try_loaded().map_or_else(String::new, |o| o.name.clone())
                })
                .label("Chủ xe"),
                TextColumn::new(Vehicle::load_capacity).label("Tải trọng (tấn)"),
                TextColumn::new(Vehicle::cargo_volume).label("Số khối (m³)"),
                TextColumn::new(Vehicle::door_count).label("Số cửa"),
                TextColumn::new(Vehicle::make).label("Hãng xe"),
                TextColumn::new(Vehicle::model_year).label("Năm SX"),
                TextColumn::new(Vehicle::odometer_km).label("Số km"),
                TextColumn::new(Vehicle::km_limit).label("Định mức km"),
                TextColumn::new(Vehicle::ownership)
                    .label("Sở hữu")
                    .badge()
                    .labels(VehicleOwnership::options()),
                TextColumn::new(Vehicle::availability)
                    .label("Trạng thái")
                    .badge()
                    .labels(VehicleAvailability::options()),
                TextColumn::computed("shift_drivers", format_shift_drivers).label("Lái xe chẵn/lẻ"),
                TextColumn::new(Vehicle::external_driver_name).label("Lái xe thuê ngoài"),
                IconColumn::new(Vehicle::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::query("status")
                    .label("Trạng thái")
                    .options([("on", "Sẵn sàng"), ("off", "Tắt hoạt động"), ("bdsc", "Bảo dưỡng")])
                    .query_with(|query: Builder<Vehicle>, _user: &User, values: &[String]| {
                        match values.first().map(String::as_str) {
                            Some("on") => query.filter(
                                Vehicle::is_active.eq(true) & Vehicle::availability.eq(VehicleAvailability::Available),
                            ),
                            Some("off") => query.filter(Vehicle::is_active.eq(false)),
                            Some("bdsc") => query.filter(Vehicle::availability.eq(VehicleAvailability::Maintenance)),
                            _ => query,
                        }
                    }),
                SelectFilter::query("type")
                    .label("Quản lý xe")
                    .options([("company", "Xe công ty"), ("rent", "Xe thuê")])
                    .query_with(|query: Builder<Vehicle>, _user: &User, values: &[String]| {
                        match values.first().map(String::as_str) {
                            Some("company") => query.filter(Vehicle::ownership.eq(VehicleOwnership::Company)),
                            Some("rent") => query.filter(Vehicle::ownership.eq(VehicleOwnership::Rent)),
                            _ => query,
                        }
                    }),
                SelectFilter::query("place")
                    .label("Khu vực / Trạm")
                    .options([
                        ("NBA", "NBA (Nội Bài)"),
                        ("BN", "BN (Bắc Ninh)"),
                        ("TN", "TN (Thái Nguyên)"),
                        ("ASG", "ASG"),
                    ])
                    .query_with(|query: Builder<Vehicle>, _user: &User, values: &[String]| {
                        let Some(code) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let condition: Condition = laravel::db::raw!(
                            "vehicles.id IN (
                                SELECT t.vehicle_id
                                FROM trips t
                                INNER JOIN orders o ON o.id = t.order_id
                                INNER JOIN areas a ON a.id = o.area_id
                                WHERE a.code = {code}
                            )"
                        )
                        .into();
                        query.filter(condition)
                    }),
            ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_action::<CreateVehicleOwner>().add_resource_url(
            ResourceUrlAction::new("Xuất Excel")
                .icon(Icon::Download)
                .color(Color::Success)
                .url_with(|_user: &User| Ok("/admin/vehicles/export".to_owned())),
        )
    }

    async fn mutate_before_fill(data: &mut FormData<Vehicle>, vehicle: &Vehicle, _user: &User) -> laravel::Result<()> {
        let drivers = Driver::query()
            .filter(Driver::vehicle_id.eq(vehicle.id) & Driver::work_shift.is_not_null())
            .get()
            .await?;
        let even = drivers
            .iter()
            .find(|driver| driver.work_shift == Some(WorkShift::Even))
            .map(|driver| driver.id);
        let odd = drivers
            .iter()
            .find(|driver| driver.work_shift == Some(WorkShift::Odd))
            .map(|driver| driver.id);
        data.insert(VehicleInput::even_driver_id, even);
        data.insert(VehicleInput::odd_driver_id, odd);
        Ok(())
    }

    async fn after_create(record: &Vehicle, input: &VehicleInput, _user: &User) -> laravel::Result<()> {
        sync_driver_shifts(record.id, input).await
    }

    async fn after_save(record: &Vehicle, input: &VehicleInput, _user: &User) -> laravel::Result<()> {
        sync_driver_shifts(record.id, input).await
    }

    async fn create_record(data: FormData<Vehicle>, _user: &User) -> laravel::Result<Vehicle> {
        create!(Vehicle {
            plate_number: data.get(Vehicle::plate_number).unwrap_or_default(),
            registration_number: data.get(Vehicle::registration_number).flatten(),
            vehicle_type: data.get(Vehicle::vehicle_type).unwrap_or(VehicleType::Normal),
            owner_id: data.get(Vehicle::owner_id).unwrap_or_default(),
            ownership: data.get(Vehicle::ownership).unwrap_or(VehicleOwnership::Company),
            availability: data
                .get(Vehicle::availability)
                .unwrap_or(VehicleAvailability::Available),
            make: data.get(Vehicle::make).flatten(),
            model_year: data.get(Vehicle::model_year).flatten(),
            load_capacity: data.get(Vehicle::load_capacity).flatten(),
            door_count: data.get(Vehicle::door_count).flatten(),
            cargo_volume: data.get(Vehicle::cargo_volume).flatten(),
            odometer_km: data.get(Vehicle::odometer_km).flatten(),
            km_limit: data.get(Vehicle::km_limit).unwrap_or(3000),
            external_driver_name: data.get(Vehicle::external_driver_name).flatten(),
            notes: data.get(Vehicle::notes).flatten(),
            is_active: data.get(Vehicle::is_active).unwrap_or(true),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "plate_number"))
    }

    async fn save_record(mut record: Vehicle, data: FormData<Vehicle>, _user: &User) -> laravel::Result<Vehicle> {
        update!(record {
            plate_number: data
                .get(Vehicle::plate_number)
                .unwrap_or_else(|| record.plate_number.clone()),
            registration_number: data
                .get(Vehicle::registration_number)
                .unwrap_or_else(|| record.registration_number.clone()),
            vehicle_type: data.get(Vehicle::vehicle_type).unwrap_or(record.vehicle_type),
            owner_id: data.get(Vehicle::owner_id).unwrap_or(record.owner_id),
            ownership: data.get(Vehicle::ownership).unwrap_or(record.ownership),
            availability: data.get(Vehicle::availability).unwrap_or(record.availability),
            make: data.get(Vehicle::make).unwrap_or_else(|| record.make.clone()),
            model_year: data.get(Vehicle::model_year).unwrap_or(record.model_year),
            load_capacity: data
                .get(Vehicle::load_capacity)
                .unwrap_or_else(|| record.load_capacity.clone()),
            door_count: data.get(Vehicle::door_count).unwrap_or(record.door_count),
            cargo_volume: data
                .get(Vehicle::cargo_volume)
                .unwrap_or_else(|| record.cargo_volume.clone()),
            odometer_km: data
                .get(Vehicle::odometer_km)
                .unwrap_or_else(|| record.odometer_km.clone()),
            km_limit: data.get(Vehicle::km_limit).unwrap_or(record.km_limit),
            external_driver_name: data
                .get(Vehicle::external_driver_name)
                .unwrap_or_else(|| record.external_driver_name.clone()),
            notes: data.get(Vehicle::notes).unwrap_or_else(|| record.notes.clone()),
            is_active: data.get(Vehicle::is_active).unwrap_or(record.is_active),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "plate_number"))?;

        Ok(record)
    }

    async fn delete_record(record: Vehicle, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Vehicle) -> Option<Notification> {
        Some(Notification::new("Đã tạo xe").status(Status::Success))
    }

    fn saved_notification(_record: &Vehicle) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật xe").status(Status::Success))
    }
}

async fn sync_driver_shifts(vehicle_id: u64, input: &VehicleInput) -> laravel::Result<()> {
    for (driver_id, shift) in [
        (input.even_driver_id, WorkShift::Even),
        (input.odd_driver_id, WorkShift::Odd),
    ] {
        let Some(driver_id) = driver_id else {
            continue;
        };
        let Some(driver) = Driver::find(driver_id).await? else {
            continue;
        };
        let previous = Driver::query()
            .filter(Driver::vehicle_id.eq(vehicle_id) & Driver::work_shift.eq(shift) & Driver::id.ne(driver.id))
            .get()
            .await?;
        for mut old in previous {
            update!(old {
                vehicle_id: None::<u64>,
            })
            .await?;
        }
        let mut driver = driver;
        update!(driver {
            vehicle_id: Some(vehicle_id),
            work_shift: Some(shift),
        })
        .await?;
    }
    Ok(())
}
