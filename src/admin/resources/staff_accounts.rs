use std::collections::{BTreeMap, BTreeSet};

use halogen::action::{ActionDefinition, ActionResult, Actions, DeleteAction, EditAction};
use halogen::form::{
    Change, Check, CheckboxList, Form, FormData, Offer, Operation, Read, RelatedOption, RelatedOptions, RelatedValue,
    Save, TextInput, Toggle,
};
use halogen::table::{SelectFilter, Table, TextColumn, ToggleColumn};
use halogen::{Color, Icon, Notification, Status};
use laravel::auth::{Ability, Access};
use laravel::db::{self, Builder, col};
use laravel::time::ToSpan;
use laravel::validation::InvalidInput;
use serde_json::Value;

use crate::actions::{auth, roles};
use crate::admin::AdminNavGroup;
use crate::models::{Role, User, UserPolicy};

use super::helpers::ResetUserPasswordInput;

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

#[derive(halogen::Action)]
pub struct ResetStaffPassword;

impl halogen::Action<StaffAccountResource> for ResetStaffPassword {
    type Input = ResetUserPasswordInput;

    fn definition(
        definition: ActionDefinition<User, ResetUserPasswordInput>,
    ) -> ActionDefinition<User, ResetUserPasswordInput> {
        definition
            .label("Đổi mật khẩu")
            .icon(Icon::KeyRound)
            .color(Color::Warning)
            .modal_heading("Đổi mật khẩu tài khoản")
            .schema((TextInput::new(ResetUserPasswordInput::NEW_PASSWORD)
                .label("Mật khẩu mới")
                .password()
                .required(),))
    }

    async fn authorize(user: &User, account: &User) -> laravel::Result<Access> {
        Ability::check(UserPolicy::update, Some(user), account).await
    }

    async fn handle(account: &mut User, user: &User, input: ResetUserPasswordInput) -> laravel::Result<ActionResult> {
        auth::reset_user_password(account.id, &input.new_password, user).await?;
        Ok(ActionResult::success("Đã đổi mật khẩu tài khoản."))
    }
}

#[derive(halogen::Action)]
pub struct LockStaffAccount;

impl halogen::Action<StaffAccountResource> for LockStaffAccount {
    type Input = ();

    fn definition(definition: ActionDefinition<User, ()>) -> ActionDefinition<User, ()> {
        definition
            .label("Khóa tài khoản")
            .icon(Icon::LockKeyhole)
            .color(Color::Danger)
            .requires_confirmation()
            .visible_with(|account: &User| account.is_active)
    }

    async fn authorize(user: &User, account: &User) -> laravel::Result<Access> {
        Ability::check(UserPolicy::update, Some(user), account).await
    }

    async fn handle(account: &mut User, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        auth::set_user_active(account.id, false, user).await?;
        Ok(ActionResult::success("Đã khóa tài khoản."))
    }
}

#[derive(halogen::Action)]
pub struct UnlockStaffAccount;

impl halogen::Action<StaffAccountResource> for UnlockStaffAccount {
    type Input = ();

    fn definition(definition: ActionDefinition<User, ()>) -> ActionDefinition<User, ()> {
        definition
            .label("Mở khóa tài khoản")
            .icon(Icon::LockKeyholeOpen)
            .color(Color::Success)
            .visible_with(|account: &User| !account.is_active)
    }

    async fn authorize(user: &User, account: &User) -> laravel::Result<Access> {
        Ability::check(UserPolicy::update, Some(user), account).await
    }

    async fn handle(account: &mut User, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        auth::set_user_active(account.id, true, user).await?;
        Ok(ActionResult::success("Đã mở khóa tài khoản."))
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
        table
            .columns((
                TextColumn::new(User::employee_code).label("Mã NV").searchable(),
                TextColumn::new(User::name).label("Họ tên").searchable().sortable(),
                TextColumn::new(User::email).label("Email").searchable(),
                TextColumn::new(User::phone).label("Số điện thoại").searchable(),
                ToggleColumn::new(User::is_active).label("Hoạt động"),
            ))
            .filters((
                SelectFilter::query("role")
                    .label("Vai trò")
                    .options([
                        ("super_admin", "super_admin"),
                        ("Phó TP Vận Tải", "Phó TP Vận Tải"),
                        ("Trưởng nhóm thanh toán", "Trưởng nhóm thanh toán"),
                        ("Nhân viên thanh toán", "Nhân viên thanh toán"),
                        ("Quản lý điều phối", "Quản lý điều phối"),
                        ("Nhân viên điều phối", "Nhân viên điều phối"),
                    ])
                    .query_with(|query: Builder<User>, _user: &User, values: &[String]| {
                        let Some(role_name) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let condition: laravel::db::Condition = db::raw!(
                            "users.id IN (
                                SELECT ur.user_id FROM user_roles ur
                                INNER JOIN roles r ON r.id = ur.role_id
                                WHERE r.name = {role_name}
                            )"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("is_active")
                    .label("Trạng thái")
                    .options([("active", "Đang hoạt động"), ("inactive", "Tắt hoạt động")])
                    .query_with(|query: Builder<User>, _user: &User, values: &[String]| {
                        if values.is_empty() {
                            return query;
                        }
                        let active = values.first().map(String::as_str) != Some("inactive");
                        query.filter(User::is_active.eq(active))
                    }),
                SelectFilter::query("cert_status")
                    .label("Chứng chỉ")
                    .options([
                        ("expired", "Có CC đã hết hạn"),
                        ("expiring_soon", "Có CC sắp hết hạn (30 ngày)"),
                    ])
                    .query_with(|query: Builder<User>, _user: &User, values: &[String]| {
                        let Some(choice) = values.first().map(String::as_str) else {
                            return query;
                        };
                        let today = super::helpers::vn_today();
                        let until = today
                            .checked_add(30.days())
                            .unwrap_or(today);
                        let condition: laravel::db::Condition = match choice {
                            "expired" => db::raw!(
                                "users.id IN (
                                    SELECT d.user_id FROM drivers d
                                    INNER JOIN documents doc ON doc.driver_id = d.id
                                    WHERE doc.deleted_at IS NULL
                                      AND doc.doc_type IN ('driving_license', 'aviation_security', 'dangerous_goods_cert')
                                      AND doc.expires_on IS NOT NULL AND doc.expires_on < {today}
                                )"
                            )
                            .into(),
                            "expiring_soon" => db::raw!(
                                "users.id IN (
                                    SELECT d.user_id FROM drivers d
                                    INNER JOIN documents doc ON doc.driver_id = d.id
                                    WHERE doc.deleted_at IS NULL
                                      AND doc.doc_type IN ('driving_license', 'aviation_security', 'dangerous_goods_cert')
                                      AND doc.expires_on IS NOT NULL
                                      AND doc.expires_on >= {today} AND doc.expires_on <= {until}
                                )"
                            )
                            .into(),
                            _ => return query,
                        };
                        query.filter(condition)
                    }),
            ))
            .search_with(|query: Builder<User>, _user: &User, search: &str| {
                let trimmed = search.trim();
                if trimmed.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", trimmed.to_lowercase());
                let condition: laravel::db::Condition = db::raw!(
                    "lower(users.name) LIKE {pattern}
                     OR lower(users.email) LIKE {pattern}
                     OR COALESCE(users.phone, '') LIKE {pattern}
                     OR COALESCE(users.employee_code, '') LIKE {pattern}"
                )
                .into();
                query.filter(condition)
            })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<ResetStaffPassword>()
            .add::<LockStaffAccount>()
            .add::<UnlockStaffAccount>()
            .add::<DeleteAction>()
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
