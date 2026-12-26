use halogen::form::{DatePicker, Form, FormData, Operation, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{HasOptions, Icon, Input, Notification, Status};
use laravel::db::Builder;
use laravel::hash;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::{auth, roles};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{Driver, DriverPolicy, Role, User, Vehicle, WorkShift};

#[derive(Input, Serialize, Deserialize)]
pub struct DriverInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub employee_code: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default = "default_active")]
    pub is_active: bool,
}

fn default_active() -> bool {
    true
}

fn normalize_phone_opt(raw: Option<String>) -> Option<String> {
    let text = raw?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = auth::normalize_phone(trimmed);
    if normalized.is_empty() { None } else { Some(normalized) }
}

#[halogen::resource(
    model = Driver,
    policy = DriverPolicy,
    input = DriverInput,
    slug = "drivers",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::User,
    navigation_label = "Tài xế",
    navigation_sort = 2
)]
impl halogen::ResourceHooks for DriverResource {
    fn query(query: Builder<Driver>, _user: Option<&User>, _config: &()) -> Builder<Driver> {
        query.with((Driver::user, Driver::vehicle))
    }

    fn record_title(driver: &Driver) -> String {
        driver
            .user
            .try_loaded()
            .map_or_else(|| format!("Lái xe #{}", driver.id), |user| user.name.clone())
    }

    fn form(form: Form<Driver>) -> Form<Driver> {
        form.components((
            Section::new("Tài khoản đăng nhập").columns(2).schema((
                TextInput::new(DriverInput::name)
                    .label("Họ tên")
                    .required()
                    .max_length(255),
                TextInput::new(DriverInput::email)
                    .label("Email")
                    .email()
                    .required()
                    .max_length(255),
                TextInput::new(DriverInput::employee_code)
                    .label("Mã nhân viên")
                    .max_length(255),
                TextInput::new(DriverInput::phone)
                    .label("Số điện thoại")
                    .max_length(255),
                TextInput::new(DriverInput::password)
                    .password()
                    .revealable()
                    .label("Mật khẩu")
                    .required_on(Operation::Create),
                Toggle::new(DriverInput::is_active)
                    .label("Đang hoạt động")
                    .default(true),
            )),
            Section::new("Hồ sơ & Phân công xe").columns(2).schema((
                DatePicker::new(Driver::date_of_birth).label("Ngày sinh"),
                TextInput::new(Driver::station).label("Trạm / Bãi").max_length(255),
                Textarea::new(Driver::address).label("Địa chỉ").column_span_full(),
                Select::relationship(Driver::vehicle_id, Vehicle::plate_number)
                    .label("Xe phân công")
                    .searchable()
                    .preload(),
                Select::new(Driver::work_shift).label("Ca trực").enum_options(),
            )),
        ))
    }

    fn table(table: Table<Driver>) -> Table<Driver> {
        table
            .columns((
                TextColumn::computed("employee_code", |driver: &Driver| {
                    driver
                        .user
                        .try_loaded()
                        .and_then(|u| u.employee_code.clone())
                        .unwrap_or_default()
                })
                .label("Mã NV"),
                TextColumn::relationship(Driver::user, User::name)
                    .label("Họ tên")
                    .searchable()
                    .sortable(),
                TextColumn::computed("phone", |driver: &Driver| {
                    driver
                        .user
                        .try_loaded()
                        .and_then(|u| u.phone.clone())
                        .unwrap_or_default()
                })
                .label("Số điện thoại"),
                TextColumn::relationship(Driver::vehicle, Vehicle::plate_number)
                    .label("Xe phân công")
                    .searchable(),
                TextColumn::new(Driver::work_shift)
                    .label("Ca trực")
                    .badge()
                    .labels(WorkShift::options()),
                TextColumn::new(Driver::station).label("Trạm / Bãi").searchable(),
                TextColumn::computed("is_active", |driver: &Driver| {
                    if driver.user.try_loaded().is_some_and(|u| u.is_active) {
                        "Hoạt động"
                    } else {
                        "Tạm khóa"
                    }
                })
                .label("Hoạt động")
                .badge(),
            ))
            .filters((
                SelectFilter::new(Driver::work_shift).label("Ca trực").enum_options(),
                SelectFilter::relationship(Driver::vehicle, Vehicle::plate_number)
                    .label("Xe phân công")
                    .searchable()
                    .preload(),
            ))
    }

    async fn mutate_before_fill(data: &mut FormData<Driver>, driver: &Driver, _user: &User) -> laravel::Result<()> {
        if let Some(user) = User::find(driver.user_id).await? {
            data.insert(DriverInput::name, user.name);
            data.insert(DriverInput::email, user.email);
            data.insert(DriverInput::phone, user.phone);
            data.insert(DriverInput::employee_code, user.employee_code);
            data.insert(DriverInput::is_active, user.is_active);
        }
        Ok(())
    }

    async fn mutate_before_create(
        data: &mut FormData<Driver>,
        input: &DriverInput,
        _user: &User,
    ) -> laravel::Result<()> {
        let raw_password = input
            .password
            .as_deref()
            .filter(|pw| !pw.is_empty())
            .ok_or_else(|| InvalidInput::new().with("password", "Vui lòng nhập mật khẩu."))?;
        let password = hash::make(raw_password).await?;
        let phone = normalize_phone_opt(input.phone.clone());

        let user = create!(User {
            name: &input.name,
            email: &input.email,
            phone: phone,
            employee_code: input.employee_code.clone(),
            password: password,
            is_active: input.is_active,
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "email"))?;

        if let Some(driver_role) = Role::query().filter(Role::name.eq("driver")).first().await? {
            roles::sync_user_roles(user.id, &[driver_role.id]).await?;
        }

        data.insert(Driver::user_id, user.id);
        Ok(())
    }

    async fn mutate_before_save(
        _data: &mut FormData<Driver>,
        record: &Driver,
        input: &DriverInput,
        _user: &User,
    ) -> laravel::Result<()> {
        let mut user = User::find_or_fail(record.user_id).await?;
        let new_phone = normalize_phone_opt(input.phone.clone());
        let new_password = match input.password.as_deref().filter(|p| !p.is_empty()) {
            Some(raw) => Some(hash::make(raw).await?),
            None => None,
        };

        if let Some(password) = new_password {
            update!(user {
                name: &input.name,
                email: &input.email,
                phone: new_phone,
                employee_code: input.employee_code.clone(),
                is_active: input.is_active,
                password: password,
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "email"))?;
        } else {
            update!(user {
                name: &input.name,
                email: &input.email,
                phone: new_phone,
                employee_code: input.employee_code.clone(),
                is_active: input.is_active,
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "email"))?;
        }

        Ok(())
    }

    async fn create_record(data: FormData<Driver>, _user: &User) -> laravel::Result<Driver> {
        let user_id = data.get(Driver::user_id).unwrap_or_default();
        create!(Driver {
            user_id: user_id,
            date_of_birth: data.get(Driver::date_of_birth).flatten(),
            address: data.get(Driver::address).flatten(),
            station: data.get(Driver::station).flatten(),
            vehicle_id: data.get(Driver::vehicle_id).flatten(),
            work_shift: data.get(Driver::work_shift).flatten(),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "work_shift"))
    }

    async fn save_record(mut record: Driver, data: FormData<Driver>, _user: &User) -> laravel::Result<Driver> {
        update!(record {
            date_of_birth: data.get(Driver::date_of_birth).unwrap_or(record.date_of_birth),
            address: data.get(Driver::address).unwrap_or_else(|| record.address.clone()),
            station: data.get(Driver::station).unwrap_or_else(|| record.station.clone()),
            vehicle_id: data.get(Driver::vehicle_id).unwrap_or(record.vehicle_id),
            work_shift: data.get(Driver::work_shift).unwrap_or(record.work_shift),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "work_shift"))?;

        Ok(record)
    }

    async fn delete_record(record: Driver, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Driver) -> Option<Notification> {
        Some(Notification::new("Đã tạo lái xe").status(Status::Success))
    }

    fn saved_notification(_record: &Driver) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật lái xe").status(Status::Success))
    }
}
