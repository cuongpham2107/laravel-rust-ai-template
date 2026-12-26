use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, FormData, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, Table, TernaryFilter, TextColumn};
use halogen::{Icon, Input, Notification, Status};
use laravel::db::{self, Builder};
use laravel::model::{Relation, create, update};
use laravel::numeric::Decimal;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{Customer, CustomerLocation, CustomerPolicy, Location, User};

#[derive(Input, Serialize, Deserialize)]
pub struct CustomerInput {
    #[serde(default)]
    pub default_location_id: Option<u64>,
}

fn format_location_label(location: &Location) -> String {
    match &location.code {
        Some(code) if !code.is_empty() => format!("{code} - {}", location.name),
        _ => location.name.clone(),
    }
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
            let label = format_location_label(&location);
            (location.id, label)
        })
        .collect())
}

async fn label_location(id: u64) -> laravel::Result<Option<String>> {
    Ok(Location::find(id).await?.map(|loc| format_location_label(&loc)))
}

async fn sync_default_location(customer_id: u64, default_location_id: Option<u64>) -> laravel::Result<()> {
    let customer_id_i64 = i64::try_from(customer_id)?;
    db::query!(
        "UPDATE customer_location
         SET is_default = false, updated_at = NOW()
         WHERE customer_id = {customer_id_i64} AND is_default = true"
    )
    .statement()
    .await?;

    let Some(location_id) = default_location_id else {
        return Ok(());
    };

    let Some(location) = Location::find(location_id).await? else {
        return Err(InvalidInput::new()
            .with("default_location_id", "Địa điểm mặc định không tồn tại.")
            .into());
    };

    let location_id_i64 = i64::try_from(location.id)?;
    db::query!(
        "INSERT INTO customer_location (customer_id, location_id, loc_type, is_default, created_at, updated_at)
         VALUES ({customer_id_i64}, {location_id_i64}, NULL, true, NOW(), NOW())
         ON CONFLICT (customer_id, location_id)
         DO UPDATE SET is_default = true, updated_at = NOW()"
    )
    .statement()
    .await?;

    Ok(())
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    simple,
    model_label = "Khách hàng",
    plural_model_label = "Khách hàng",
    input = CustomerInput,
    slug = "customers",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::Users,
    navigation_label = "Khách hàng",
    navigation_sort = 3,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn query(query: Builder<Customer>, _user: Option<&User>, _config: &()) -> Builder<Customer> {
        query
            .filter(Customer::is_not_deleted())
            .with(Customer::customer_locations.with(CustomerLocation::location))
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            Section::new("Thông tin khách hàng").columns(2).schema((
                TextInput::new(Customer::code)
                    .label("Mã khách hàng")
                    .required()
                    .max_length(255)
                    .unique(),
                TextInput::new(Customer::name)
                    .label("Tên khách hàng")
                    .required()
                    .max_length(255),
                TextInput::new(Customer::phone).label("Số điện thoại").max_length(255),
                TextInput::new(Customer::email).label("Email").email().max_length(255),
                TextInput::new(Customer::contact_person)
                    .label("Người liên hệ")
                    .max_length(255),
                TextInput::new(Customer::tax_code).label("Mã số thuế").max_length(255),
                Textarea::new(Customer::address).label("Địa chỉ").column_span_full(),
                Select::new(CustomerInput::default_location_id)
                    .label("Địa điểm mặc định")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
            )),
            Section::new("Thiết lập giá & trạng thái").columns(2).schema((
                TextInput::new(Customer::fuel_adjustment_percent)
                    .label("% điều chỉnh giá dầu")
                    .numeric()
                    .default(Decimal::from(0)),
                TextInput::new(Customer::cancel_trip_percent)
                    .label("% cước hủy chuyến")
                    .numeric()
                    .default(Decimal::from(0)),
                Toggle::new(Customer::is_active).label("Đang hoạt động").default(true),
            )),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((
                TextColumn::new(Customer::code)
                    .label("Mã khách")
                    .searchable()
                    .sortable(),
                TextColumn::new(Customer::name)
                    .label("Tên khách hàng")
                    .searchable()
                    .sortable(),
                TextColumn::new(Customer::phone).label("Số điện thoại").searchable(),
                TextColumn::computed("default_location", |customer: &Customer| {
                    customer
                        .customer_locations
                        .iter()
                        .find(|link| link.is_default)
                        .and_then(|link| link.location.try_loaded())
                        .map(|location| location.name.clone())
                        .unwrap_or_default()
                })
                .label("Địa điểm mặc định"),
                IconColumn::new(Customer::is_active).label("Hoạt động").boolean(),
            ))
            .filters((TernaryFilter::new(Customer::is_active).label("Hoạt động"),))
    }

    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((
            TextEntry::new(Customer::name).label("Khách hàng"),
            TextEntry::new(Customer::code).label("Mã KH").badge(),
            TextEntry::new(Customer::phone).label("Điện thoại").copyable(),
            TextEntry::new(Customer::email).label("Email").copyable(),
            TextEntry::new(Customer::contact_person).label("Người liên hệ"),
            TextEntry::new(Customer::tax_code).label("Mã số thuế"),
            TextEntry::new(Customer::address).label("Địa chỉ"),
            TextEntry::new(Customer::fuel_adjustment_percent).label("% điều chỉnh giá dầu"),
            TextEntry::new(Customer::cancel_trip_percent).label("% cước hủy chuyến"),
            TextEntry::new(Customer::is_active)
                .label("Trạng thái hoạt động")
                .badge()
                .labels([(true, "Hoạt động"), (false, "Không hoạt động")]),
            TextEntry::computed("default_location", |customer: &Customer| {
                customer
                    .customer_locations
                    .iter()
                    .find(|link| link.is_default)
                    .and_then(|link| link.location.try_loaded())
                    .map(|location| location.name.clone())
                    .unwrap_or_default()
            })
            .label("Địa điểm mặc định"),
        ))
    }

    async fn mutate_before_fill(
        data: &mut FormData<Customer>,
        customer: &Customer,
        _user: &User,
    ) -> laravel::Result<()> {
        let default_location_id = CustomerLocation::query()
            .filter(CustomerLocation::customer_id.eq(customer.id) & CustomerLocation::is_default.eq(true))
            .first()
            .await?
            .map(|link| link.location_id);
        data.insert(CustomerInput::default_location_id, default_location_id);
        Ok(())
    }

    async fn create_record(data: FormData<Customer>, _user: &User) -> laravel::Result<Customer> {
        create!(Customer {
            code: data.get(Customer::code).unwrap_or_default(),
            name: data.get(Customer::name).unwrap_or_default(),
            phone: data.get(Customer::phone).flatten(),
            email: data.get(Customer::email).flatten(),
            address: data.get(Customer::address).flatten(),
            contact_person: data.get(Customer::contact_person).flatten(),
            tax_code: data.get(Customer::tax_code).flatten(),
            fuel_adjustment_percent: data
                .get(Customer::fuel_adjustment_percent)
                .unwrap_or_else(|| Decimal::from(0)),
            cancel_trip_percent: data
                .get(Customer::cancel_trip_percent)
                .unwrap_or_else(|| Decimal::from(0)),
            is_active: data.get(Customer::is_active).unwrap_or(true),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))
    }

    async fn save_record(mut record: Customer, data: FormData<Customer>, _user: &User) -> laravel::Result<Customer> {
        update!(record {
            code: data.get(Customer::code).unwrap_or_else(|| record.code.clone()),
            name: data.get(Customer::name).unwrap_or_else(|| record.name.clone()),
            phone: data.get(Customer::phone).unwrap_or_else(|| record.phone.clone()),
            email: data.get(Customer::email).unwrap_or_else(|| record.email.clone()),
            address: data.get(Customer::address).unwrap_or_else(|| record.address.clone()),
            contact_person: data
                .get(Customer::contact_person)
                .unwrap_or_else(|| record.contact_person.clone()),
            tax_code: data.get(Customer::tax_code).unwrap_or_else(|| record.tax_code.clone()),
            fuel_adjustment_percent: data
                .get(Customer::fuel_adjustment_percent)
                .unwrap_or_else(|| record.fuel_adjustment_percent.clone()),
            cancel_trip_percent: data
                .get(Customer::cancel_trip_percent)
                .unwrap_or_else(|| record.cancel_trip_percent.clone()),
            is_active: data.get(Customer::is_active).unwrap_or(record.is_active),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))?;

        Ok(record)
    }

    async fn after_create(record: &Customer, input: &CustomerInput, _user: &User) -> laravel::Result<()> {
        sync_default_location(record.id, input.default_location_id).await
    }

    async fn after_save(record: &Customer, input: &CustomerInput, _user: &User) -> laravel::Result<()> {
        sync_default_location(record.id, input.default_location_id).await
    }

    async fn delete_record(record: Customer, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Customer) -> Option<Notification> {
        Some(Notification::new("Đã tạo khách hàng").status(Status::Success))
    }

    fn saved_notification(_record: &Customer) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật khách hàng").status(Status::Success))
    }
}
