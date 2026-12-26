use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction};
use halogen::form::{DatePicker, Form, FormData, Operation, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, HasOptions, Icon, Input, Notification, Status};
use laravel::auth::{Ability, Access};
use laravel::db::{self, Builder};
use laravel::hash;
use laravel::model::{create, update};
use laravel::time::ToSpan;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::{auth, roles};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{DocumentType, Driver, DriverPolicy, Role, User, Vehicle, WorkShift};

use super::helpers::ResetUserPasswordInput;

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

#[derive(halogen::Action)]
pub struct ResetDriverPassword;

impl halogen::Action<DriverResource> for ResetDriverPassword {
    type Input = ResetUserPasswordInput;

    fn definition(
        definition: ActionDefinition<Driver, ResetUserPasswordInput>,
    ) -> ActionDefinition<Driver, ResetUserPasswordInput> {
        definition
            .label("Đổi mật khẩu")
            .icon(Icon::KeyRound)
            .color(Color::Warning)
            .modal_heading("Đổi mật khẩu lái xe")
            .schema((TextInput::new(ResetUserPasswordInput::NEW_PASSWORD)
                .label("Mật khẩu mới")
                .password()
                .required(),))
    }

    async fn authorize(user: &User, driver: &Driver) -> laravel::Result<Access> {
        Ability::check(DriverPolicy::update, Some(user), driver).await
    }

    async fn handle(driver: &mut Driver, user: &User, input: ResetUserPasswordInput) -> laravel::Result<ActionResult> {
        auth::reset_user_password(driver.user_id, &input.new_password, user).await?;
        Ok(ActionResult::success("Đã đổi mật khẩu lái xe."))
    }
}

#[derive(halogen::Action)]
pub struct LockDriverAccount;

impl halogen::Action<DriverResource> for LockDriverAccount {
    type Input = ();

    fn definition(definition: ActionDefinition<Driver, ()>) -> ActionDefinition<Driver, ()> {
        definition
            .label("Khóa tài khoản")
            .icon(Icon::LockKeyhole)
            .color(Color::Danger)
            .requires_confirmation()
            .visible_with(|driver: &Driver| driver.user.try_loaded().is_none_or(|user| user.is_active))
    }

    async fn authorize(user: &User, driver: &Driver) -> laravel::Result<Access> {
        Ability::check(DriverPolicy::update, Some(user), driver).await
    }

    async fn handle(driver: &mut Driver, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        auth::set_user_active(driver.user_id, false, user).await?;
        Ok(ActionResult::success("Đã khóa tài khoản lái xe."))
    }
}

#[derive(halogen::Action)]
pub struct UnlockDriverAccount;

impl halogen::Action<DriverResource> for UnlockDriverAccount {
    type Input = ();

    fn definition(definition: ActionDefinition<Driver, ()>) -> ActionDefinition<Driver, ()> {
        definition
            .label("Mở khóa tài khoản")
            .icon(Icon::LockKeyholeOpen)
            .color(Color::Success)
            .visible_with(|driver: &Driver| driver.user.try_loaded().is_some_and(|user| !user.is_active))
    }

    async fn authorize(user: &User, driver: &Driver) -> laravel::Result<Access> {
        Ability::check(DriverPolicy::update, Some(user), driver).await
    }

    async fn handle(driver: &mut Driver, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        auth::set_user_active(driver.user_id, true, user).await?;
        Ok(ActionResult::success("Đã mở khóa tài khoản lái xe."))
    }
}

#[halogen::resource(
    model = Driver,
    policy = DriverPolicy,
    simple,
    model_label = "Tài xế",
    plural_model_label = "Tài xế",
    input = DriverInput,
    slug = "drivers",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::User,
    navigation_label = "Tài xế",
    navigation_sort = 2
)]
impl halogen::ResourceHooks for DriverResource {
    fn query(query: Builder<Driver>, _user: Option<&User>, _config: &()) -> Builder<Driver> {
        query.with((Driver::user, Driver::vehicle, Driver::documents))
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
                TextColumn::computed("license_expiry", |driver: &Driver| {
                    document_expiry_text(driver, DocumentType::DrivingLicense)
                })
                .label("Hạn GPLX"),
                TextColumn::computed("aviation_security_expiry", |driver: &Driver| {
                    document_expiry_text(driver, DocumentType::AviationSecurity)
                })
                .label("Hạn CC ANHK"),
                TextColumn::computed("dangerous_goods_expiry", |driver: &Driver| {
                    document_expiry_text(driver, DocumentType::DangerousGoodsCert)
                })
                .label("Hạn CC Hàng nguy hiểm"),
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
                SelectFilter::query("role")
                    .label("Vai trò")
                    .options([
                        ("driver", "Lái xe"),
                        ("Quản lý điều phối", "Quản lý điều phối"),
                        ("Nhân viên điều phối", "Nhân viên điều phối"),
                    ])
                    .query_with(|query: Builder<Driver>, _user: &User, values: &[String]| {
                        let Some(role_name) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let morph = <User as laravel::model::Model>::META.morph;
                        let condition: laravel::db::Condition = db::raw!(
                            "drivers.user_id IN (
                                SELECT mhr.model_id FROM model_has_roles mhr
                                INNER JOIN roles r ON r.id = mhr.role_id
                                WHERE mhr.model_type = {morph}
                                  AND r.guard_name = 'admin'
                                  AND r.name = {role_name}
                            )"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("station")
                    .label("Điểm trực")
                    .options([
                        ("NBA", "NBA (Nội Bài)"),
                        ("BN", "BN (Bắc Ninh)"),
                        ("TN", "TN (Thái Nguyên)"),
                    ])
                    .query_with(|query: Builder<Driver>, _user: &User, values: &[String]| {
                        match values.first().filter(|value| !value.is_empty()) {
                            Some(station) => query.filter(Driver::station.eq(station)),
                            None => query,
                        }
                    }),
                SelectFilter::query("is_active")
                    .label("Trạng thái")
                    .options([("active", "Đang hoạt động"), ("inactive", "Tắt hoạt động")])
                    .query_with(|query: Builder<Driver>, _user: &User, values: &[String]| {
                        let active = values.first().map(String::as_str) != Some("inactive");
                        if values.is_empty() {
                            return query;
                        }
                        let condition: laravel::db::Condition =
                            db::raw!("drivers.user_id IN (SELECT id FROM users WHERE is_active = {active})").into();
                        query.filter(condition)
                    }),
                SelectFilter::query("cert_status")
                    .label("Chứng chỉ")
                    .options([
                        ("expired", "Có CC đã hết hạn"),
                        ("expiring_soon", "Có CC sắp hết hạn (30 ngày)"),
                    ])
                    .query_with(|query: Builder<Driver>, _user: &User, values: &[String]| {
                        let Some(choice) = values.first().map(String::as_str) else {
                            return query;
                        };
                        let today = super::helpers::vn_today();
                        let until = today.checked_add(30.days()).unwrap_or(today);
                        let condition: laravel::db::Condition = match choice {
                            "expired" => db::raw!(
                                "EXISTS (
                                    SELECT 1 FROM documents d
                                    WHERE d.driver_id = drivers.id
                                      AND d.deleted_at IS NULL
                                      AND d.doc_type IN ('driving_license', 'aviation_security', 'dangerous_goods_cert')
                                      AND d.expires_on IS NOT NULL
                                      AND d.expires_on < {today}
                                )"
                            )
                            .into(),
                            "expiring_soon" => db::raw!(
                                "EXISTS (
                                    SELECT 1 FROM documents d
                                    WHERE d.driver_id = drivers.id
                                      AND d.deleted_at IS NULL
                                      AND d.doc_type IN ('driving_license', 'aviation_security', 'dangerous_goods_cert')
                                      AND d.expires_on IS NOT NULL
                                      AND d.expires_on >= {today}
                                      AND d.expires_on <= {until}
                                )"
                            )
                            .into(),
                            _ => return query,
                        };
                        query.filter(condition)
                    }),
            ))
            .search_with(|query: Builder<Driver>, _user: &User, search: &str| {
                let trimmed = search.trim();
                if trimmed.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", trimmed.to_lowercase());
                let condition: laravel::db::Condition = db::raw!(
                    "drivers.user_id IN (
                        SELECT id FROM users
                        WHERE lower(name) LIKE {pattern}
                           OR lower(email) LIKE {pattern}
                           OR COALESCE(phone, '') LIKE {pattern}
                           OR COALESCE(employee_code, '') LIKE {pattern}
                    )"
                )
                .into();
                query.filter(condition)
            })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<ResetDriverPassword>()
            .add::<LockDriverAccount>()
            .add::<UnlockDriverAccount>()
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

        if let Some(driver_role) = Role::query()
            .filter(Role::name.eq("driver") & Role::guard_name.eq("admin"))
            .first()
            .await?
        {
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

fn document_expiry_text(driver: &Driver, doc_type: DocumentType) -> String {
    driver
        .documents
        .iter()
        .filter(|document| document.doc_type == doc_type && document.deleted_at.is_none())
        .filter_map(|document| document.expires_on)
        .max()
        .map_or_else(|| "Chưa cập nhật".to_owned(), |date| date.to_string())
}
