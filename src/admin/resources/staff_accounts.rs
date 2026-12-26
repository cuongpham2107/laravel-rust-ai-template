use std::collections::BTreeMap;

use halogen::form::{
    Change, Check, CheckboxList, Form, Offer, Operation, Read, RelatedOption, RelatedOptions, RelatedValue, Save,
    TextInput, Toggle,
};
use halogen::table::{Table, TextColumn, ToggleColumn};
use halogen::{Notification, Status};
use laravel::db::{self, Builder, col};

use crate::actions::roles;
use crate::admin::AdminNavGroup;
use crate::models::{Role, User, UserPolicy};

#[derive(db::FromRow)]
struct UserRoleRow {
    user_id: i64,
    role_id: i64,
}

pub struct StaffRoles;

impl RelatedValue<User> for StaffRoles {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(&self, records: &[&User], _read: &Read) -> laravel::Result<Vec<Self::Value>> {
        if records.is_empty() {
            return Ok(Vec::new());
        }

        let user_ids: Vec<i64> = records
            .iter()
            .map(|user| i64::try_from(user.id))
            .collect::<Result<_, _>>()?;

        let rows: Vec<UserRoleRow> = db::table("user_roles")
            .select(["user_id", "role_id"])
            .filter(col("user_id").is_in(user_ids))
            .order_by("role_id")
            .get()
            .await?;

        let mut by_user: BTreeMap<u64, Vec<String>> = BTreeMap::new();
        for row in rows {
            by_user
                .entry(u64::try_from(row.user_id)?)
                .or_default()
                .push(row.role_id.to_string());
        }

        Ok(records
            .iter()
            .map(|user| by_user.remove(&user.id).unwrap_or_default())
            .collect())
    }

    async fn options(&self, _record: Option<&User>, _offer: &Offer<'_>) -> laravel::Result<RelatedOptions> {
        let roles = Role::query()
            .filter(Role::name.ne("driver"))
            .order_by(Role::id.asc())
            .get()
            .await?;

        let items = roles
            .into_iter()
            .map(|role| RelatedOption::new(role.id.to_string(), role.name));

        Ok(RelatedOptions::new().options(items))
    }

    async fn check(&self, _record: Option<&User>, value: &Self::Value, check: &Check<'_>) -> laravel::Result<()> {
        for raw in value {
            if raw.parse::<u64>().is_err() {
                return Err(laravel::validation::InvalidInput::new()
                    .with(check.field(), "Mã vai trò không hợp lệ.")
                    .into());
            }
        }
        Ok(())
    }

    async fn save(&self, record: &User, value: Self::Value, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let role_ids: Vec<u64> = value.iter().filter_map(|raw| raw.parse::<u64>().ok()).collect();

        roles::sync_user_roles(record.id, &role_ids).await?;
        User::clear_rbac_cache();
        Ok(None)
    }
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    slug = "nhan-vien",
    navigation_group = AdminNavGroup::Configuration,
    navigation_label = "Tài khoản nhân viên",
    record_title_attribute = User::name
)]
impl halogen::ResourceHooks for StaffAccountResource {
    fn query(query: Builder<User>, _user: Option<&User>, _config: &()) -> Builder<User> {
        let driver_role_ids = db::table("roles").select(["id"]).filter(col("name").eq("driver"));
        let has_driver_role =
            db::exists(db::table("user_roles").filter(
                col("user_roles.user_id").eq(col("users.id")) & col("user_roles.role_id").is_in(driver_role_ids),
            ));
        query.filter(!has_driver_role)
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).label("Họ tên").required().max_length(255),
            TextInput::new(User::email)
                .label("Email")
                .email()
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(User::employee_code)
                .label("Mã nhân viên")
                .max_length(255),
            TextInput::new(User::phone).label("Số điện thoại").max_length(255),
            TextInput::new(User::password)
                .password()
                .revealable()
                .label("Mật khẩu")
                .required_on(Operation::Create),
            Toggle::new(User::is_active).label("Đang hoạt động").default(true),
            CheckboxList::related("roles", StaffRoles).label("Vai trò").columns(2),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::employee_code).label("Mã NV").searchable(),
            TextColumn::new(User::name).label("Họ tên").searchable().sortable(),
            TextColumn::new(User::email).label("Email").searchable(),
            TextColumn::new(User::phone).label("Số điện thoại").searchable(),
            ToggleColumn::new(User::is_active).label("Hoạt động"),
        ))
    }

    async fn after_create(_record: &User, _input: &(), _user: &User) -> laravel::Result<()> {
        User::clear_rbac_cache();
        Ok(())
    }

    async fn after_save(_record: &User, _input: &(), _user: &User) -> laravel::Result<()> {
        User::clear_rbac_cache();
        Ok(())
    }

    fn created_notification(_record: &User) -> Option<Notification> {
        Some(Notification::new("Đã tạo tài khoản nhân viên").status(Status::Success))
    }

    fn saved_notification(_record: &User) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật tài khoản nhân viên").status(Status::Success))
    }
}
