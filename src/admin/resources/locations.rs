use halogen::form::{Form, FormData, Section, Select, TextInput, Textarea, Toggle, field};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{HasOptions, Icon, Notification, Status};
use laravel::model::{create, update};
use laravel::validation::InvalidInput;

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{GeofenceType, Location, LocationPolicy, LocationType, User, Zone};

fn validate_zone_requirement(data: &FormData<Location>, existing: Option<&Location>) -> laravel::Result<()> {
    let loc_type = data
        .get(Location::loc_type)
        .or_else(|| existing.map(|loc| loc.loc_type))
        .unwrap_or(LocationType::Warehouse);
    let zone_id = match data.get(Location::zone_id) {
        Some(value) => value,
        None => existing.and_then(|loc| loc.zone_id),
    };

    if loc_type != LocationType::Bdsc && zone_id.is_none() {
        return Err(InvalidInput::new()
            .with(
                "zone_id",
                "Địa điểm không phải xưởng/trạm đăng kiểm bắt buộc phải chọn vùng.",
            )
            .into());
    }

    Ok(())
}

#[halogen::resource(
    model = Location,
    policy = LocationPolicy,
    slug = "locations",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::MapPin,
    navigation_label = "Địa điểm",
    navigation_sort = 1,
    record_title_attribute = Location::name
)]
impl halogen::ResourceHooks for LocationResource {
    fn form(form: Form<Location>) -> Form<Location> {
        form.components((
            Select::new(Location::loc_type)
                .label("Loại địa điểm")
                .enum_options()
                .default(LocationType::Warehouse)
                .required(),
            Select::relationship(Location::zone_id, Zone::name)
                .label("Vùng")
                .searchable()
                .preload(),
            TextInput::new(Location::code)
                .label("Mã địa điểm")
                .max_length(255)
                .unique(),
            TextInput::new(Location::name)
                .label("Tên địa điểm")
                .required()
                .max_length(255),
            Textarea::new(Location::address).label("Địa chỉ"),
            Textarea::new(Location::statement_address).label("Địa chỉ bảng kê"),
            Textarea::new(Location::old_address).label("Địa chỉ cũ"),
            Section::new("Tọa độ & Geofence").columns(2).schema((
                TextInput::new(Location::lat).label("Vĩ độ (Lat)").numeric(),
                TextInput::new(Location::lng).label("Kinh độ (Lng)").numeric(),
                Select::new(Location::geofence_type)
                    .label("Kiểu Geofence")
                    .enum_options()
                    .default(GeofenceType::Circle)
                    .required(),
                TextInput::new(Location::geofence_radius_m)
                    .label("Bán kính (m)")
                    .integer()
                    .min_value(1)
                    .visible_when(field(Location::geofence_type).eq("circle")),
                TextInput::new(Location::geofence_south)
                    .label("Cạnh Nam")
                    .numeric()
                    .visible_when(field(Location::geofence_type).eq("rectangle")),
                TextInput::new(Location::geofence_west)
                    .label("Cạnh Tây")
                    .numeric()
                    .visible_when(field(Location::geofence_type).eq("rectangle")),
                TextInput::new(Location::geofence_north)
                    .label("Cạnh Bắc")
                    .numeric()
                    .visible_when(field(Location::geofence_type).eq("rectangle")),
                TextInput::new(Location::geofence_east)
                    .label("Cạnh Đông")
                    .numeric()
                    .visible_when(field(Location::geofence_type).eq("rectangle")),
            )),
            Toggle::new(Location::is_active).label("Đang hoạt động").default(true),
        ))
    }

    fn table(table: Table<Location>) -> Table<Location> {
        table
            .columns((
                TextColumn::new(Location::code).label("Mã").searchable().sortable(),
                TextColumn::new(Location::name)
                    .label("Tên địa điểm")
                    .searchable()
                    .sortable(),
                TextColumn::new(Location::loc_type)
                    .label("Loại")
                    .badge()
                    .labels(LocationType::options()),
                TextColumn::relationship(Location::zone, Zone::name)
                    .label("Vùng")
                    .searchable()
                    .sortable(),
                TextColumn::new(Location::address).label("Địa chỉ").limit(50),
                IconColumn::new(Location::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::relationship(Location::zone, Zone::name)
                    .label("Vùng")
                    .searchable()
                    .preload(),
                SelectFilter::new(Location::loc_type)
                    .label("Loại địa điểm")
                    .enum_options(),
                TernaryFilter::new(Location::is_active).label("Hoạt động"),
            ))
    }

    async fn mutate_before_create(data: &mut FormData<Location>, _input: &(), _user: &User) -> laravel::Result<()> {
        validate_zone_requirement(data, None)
    }

    async fn mutate_before_save(
        data: &mut FormData<Location>,
        record: &Location,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        validate_zone_requirement(data, Some(record))
    }

    async fn create_record(data: FormData<Location>, _user: &User) -> laravel::Result<Location> {
        create!(Location {
            zone_id: data.get(Location::zone_id).flatten(),
            code: data.get(Location::code).flatten(),
            name: data.get(Location::name).unwrap_or_default(),
            address: data.get(Location::address).flatten(),
            statement_address: data.get(Location::statement_address).flatten(),
            old_address: data.get(Location::old_address).flatten(),
            loc_type: data.get(Location::loc_type).unwrap_or(LocationType::Warehouse),
            lat: data.get(Location::lat).flatten(),
            lng: data.get(Location::lng).flatten(),
            geofence_type: data.get(Location::geofence_type).unwrap_or(GeofenceType::Circle),
            geofence_radius_m: data.get(Location::geofence_radius_m).flatten(),
            geofence_south: data.get(Location::geofence_south).flatten(),
            geofence_west: data.get(Location::geofence_west).flatten(),
            geofence_north: data.get(Location::geofence_north).flatten(),
            geofence_east: data.get(Location::geofence_east).flatten(),
            is_active: data.get(Location::is_active).unwrap_or(true),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))
    }

    async fn save_record(mut record: Location, data: FormData<Location>, _user: &User) -> laravel::Result<Location> {
        update!(record {
            zone_id: data.get(Location::zone_id).unwrap_or(record.zone_id),
            code: data.get(Location::code).unwrap_or_else(|| record.code.clone()),
            name: data.get(Location::name).unwrap_or_else(|| record.name.clone()),
            address: data.get(Location::address).unwrap_or_else(|| record.address.clone()),
            statement_address: data
                .get(Location::statement_address)
                .unwrap_or_else(|| record.statement_address.clone()),
            old_address: data
                .get(Location::old_address)
                .unwrap_or_else(|| record.old_address.clone()),
            loc_type: data.get(Location::loc_type).unwrap_or(record.loc_type),
            lat: data.get(Location::lat).unwrap_or_else(|| record.lat.clone()),
            lng: data.get(Location::lng).unwrap_or_else(|| record.lng.clone()),
            geofence_type: data.get(Location::geofence_type).unwrap_or(record.geofence_type),
            geofence_radius_m: data
                .get(Location::geofence_radius_m)
                .unwrap_or(record.geofence_radius_m),
            geofence_south: data
                .get(Location::geofence_south)
                .unwrap_or_else(|| record.geofence_south.clone()),
            geofence_west: data
                .get(Location::geofence_west)
                .unwrap_or_else(|| record.geofence_west.clone()),
            geofence_north: data
                .get(Location::geofence_north)
                .unwrap_or_else(|| record.geofence_north.clone()),
            geofence_east: data
                .get(Location::geofence_east)
                .unwrap_or_else(|| record.geofence_east.clone()),
            is_active: data.get(Location::is_active).unwrap_or(record.is_active),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))?;

        Ok(record)
    }

    async fn delete_record(record: Location, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Location) -> Option<Notification> {
        Some(Notification::new("Đã tạo địa điểm").status(Status::Success))
    }

    fn saved_notification(_record: &Location) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật địa điểm").status(Status::Success))
    }
}
