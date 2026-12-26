use std::collections::{BTreeMap, BTreeSet};

use halogen::form::{
    Change, Check, CheckboxList, Form, FormData, Offer, Operation, Read, RelatedOption, RelatedOptions, RelatedValue,
    Save, TextInput, Toggle,
};
use halogen::table::{Table, TextColumn, ToggleColumn};
use halogen::{Icon, Notification, Status};
use laravel::db::{self, Builder, col};
use laravel::validation::InvalidInput;
use serde_json::Value;

use crate::actions::{auth, roles};
use crate::admin::AdminNavGroup;
use crate::models::{Role, User, UserPolicy};

#[derive(db::FromRow)]
struct UserRoleRow {
    user_id: i64,
    role_id: i64,
}

#[derive(db::FromRow)]
struct RoleLookupRow {
    name: String,
}

fn normalize_phone_json(value: Value) -> Value {
    match value {
        Value::String(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Value::Null
            } else if trimmed
                .chars()
                .all(|ch| ch.is_ascii_digit() || matches!(ch, '+' | ' ' | '-' | '.' | '(' | ')'))
            {
                let normalized = auth::normalize_phone(trimmed);
                if normalized.is_empty() {
                    Value::Null
                } else {
                    Value::String(normalized)
                }
            } else {
                Value::String(trimmed.to_owned())
            }
        }
        other => other,
    }
}

async fn ensure_unique_staff_fields(data: &FormData<User>, ignore_id: Option<u64>) -> laravel::Result<()> {
    let ignore_i64 = ignore_id.map(i64::try_from).transpose()?;
    let mut errors = InvalidInput::new();

    if let Some(email) = data.get(User::email) {
        let taken: Option<bool> = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM users
                WHERE lower(email) = lower({email})
                  AND ({ignore_i64}::bigint IS NULL OR id <> {ignore_i64})
            )"
        )
        .scalar()
        .await?;
        if taken == Some(true) {
            errors = errors.with("email", "Email này đã được sử dụng.");
        }
    }

    if let Some(Some(employee_code)) = data.get(User::employee_code) {
        let taken: Option<bool> = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM users
                WHERE employee_code IS NOT NULL
                  AND lower(employee_code) = lower({employee_code})
                  AND ({ignore_i64}::bigint IS NULL OR id <> {ignore_i64})
            )"
        )
        .scalar()
        .await?;
        if taken == Some(true) {
            errors = errors.with("employee_code", "Mã nhân viên này đã được sử dụng.");
        }
    }

    if let Some(Some(phone)) = data.get(User::phone) {
        let taken: Option<bool> = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM users
                WHERE phone = {phone}
                  AND ({ignore_i64}::bigint IS NULL OR id <> {ignore_i64})
            )"
        )
        .scalar()
        .await?;
        if taken == Some(true) {
            errors = errors.with("phone", "Số điện thoại này đã được sử dụng.");
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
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
        let mut parsed = BTreeSet::new();
        for raw in value {
            let Ok(id) = raw.parse::<u64>() else {
                return Err(InvalidInput::new()
                    .with(check.field(), "Mã vai trò không hợp lệ.")
                    .into());
            };
            let Ok(id_i64) = i64::try_from(id) else {
                return Err(InvalidInput::new()
                    .with(check.field(), "Mã vai trò không hợp lệ.")
                    .into());
            };
            parsed.insert(id_i64);
        }

        if !parsed.is_empty() {
            let ids: Vec<i64> = parsed.iter().copied().collect();
            let found: Vec<RoleLookupRow> = db::table("roles")
                .select(["name"])
                .filter(col("id").is_in(ids))
                .get()
                .await?;
            if found.len() != parsed.len() {
                return Err(InvalidInput::new()
                    .with(check.field(), "Vai trò được chọn không tồn tại.")
                    .into());
            }
            if found.iter().any(|role| role.name == "driver") {
                return Err(InvalidInput::new()
                    .with(check.field(), "Không thể gán vai trò lái xe cho tài khoản nhân viên.")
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
    navigation_icon = Icon::Users,
    navigation_label = "Tài khoản nhân viên",
    navigation_sort = 1,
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
                .max_length(255)
                .unique(),
            TextInput::new(User::phone)
                .label("Số điện thoại")
                .max_length(255)
                .dehydrate_state_with(normalize_phone_json)
                .unique(),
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

    async fn mutate_before_create(data: &mut FormData<User>, _input: &(), _user: &User) -> laravel::Result<()> {
        ensure_unique_staff_fields(data, None).await
    }

    async fn mutate_before_save(
        data: &mut FormData<User>,
        record: &User,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        ensure_unique_staff_fields(data, Some(record.id)).await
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
