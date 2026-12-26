use std::collections::BTreeSet;

use halogen_permissions::spatie_permission::{Identifier, PermissionRegistrar, Subject};
use laravel::db;
use laravel::model::Model;
use laravel::prelude::*;

use crate::models::{Permission, Role, RolePolicy, User};
use crate::support::permissions::policy_abilities_for;

pub const ADMIN_GUARD: &str = "admin";

/// Đồng bộ tập quyền của một vai trò qua `PermissionRegistrar` trong giao dịch có khóa dòng `roles`.
pub async fn sync_permissions(role_id: u64, permission_ids: &[u64]) -> laravel::Result<Role> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let role_id_i64 = i64::try_from(role_id)?;

    let role = db::transaction(async |_| {
        let role = Role::query().lock_for_update().find_or_fail(role_id).await?;
        let persisted = registrar
            .find_role(Identifier::Id(role_id_i64), ADMIN_GUARD, None)
            .await?;
        let requested_ids: Vec<i64> = permission_ids
            .iter()
            .map(|permission_id| i64::try_from(*permission_id))
            .collect::<Result<_, _>>()?;
        let requested = Permission::query()
            .filter(Permission::id.is_in(requested_ids.clone()))
            .get()
            .await?;
        let mut ability_names = BTreeSet::new();
        for permission in &requested {
            ability_names.extend(policy_abilities_for(&permission.name));
        }
        let mut unique_ids: BTreeSet<i64> = requested_ids.into_iter().collect();
        if !ability_names.is_empty() {
            let ability_ids = Permission::query()
                .filter(Permission::name.is_in(ability_names.clone()))
                .get()
                .await?;
            let granted_names: BTreeSet<&str> = requested.iter().map(|permission| permission.name.as_str()).collect();
            for ability in ability_ids {
                if ability_names.contains(&ability.name) && !granted_names.contains(ability.name.as_str()) {
                    unique_ids.insert(i64::try_from(ability.id)?);
                }
            }
        }
        let identifiers: Vec<Identifier> = unique_ids.into_iter().map(Identifier::Id).collect();
        let assignments = registrar.role(&persisted).await?;
        Box::pin(assignments.sync_permissions(identifiers)).await?;
        Ok::<_, laravel::Error>(role)
    })
    .await?;

    User::clear_rbac_cache();

    Ok(role)
}

/// Kiểm tra quyền `RolePolicy::update` của `actor` rồi đồng bộ quyền cho vai trò.
pub async fn sync_permissions_for_actor(actor: &User, role_id: u64, permission_ids: &[u64]) -> laravel::Result<Role> {
    let role = Role::find_or_fail(role_id).await?;
    if actor.has_role(&role.name).await? && !actor.has_role("super_admin").await? {
        return Err(laravel::abort_with(
            403,
            "Bạn không thể tự chỉnh sửa quyền của vai trò mình đang nắm giữ.",
        ));
    }
    actor.authorize(RolePolicy::update, &role).await?;

    sync_permissions(role_id, permission_ids).await
}

/// Gán tập vai trò cho tài khoản nhân viên qua `PermissionRegistrar`, từ chối gỡ `super_admin` cuối cùng.
pub async fn sync_user_roles(user_id: u64, role_ids: &[u64]) -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let unique_ids: BTreeSet<u64> = role_ids.iter().copied().collect();
    let unique_ids: Vec<u64> = unique_ids.into_iter().collect();

    db::transaction(async |_| {
        let user = User::query().lock_for_update().find_or_fail(user_id).await?;
        let subject = Subject::for_model(&user, ADMIN_GUARD);
        let context = registrar.user(subject)?;
        let current_names = context.get_role_names().await?;
        let target_ids = unique_ids.clone();
        let target_has_super_admin = Role::query()
            .filter(Role::id.is_in(target_ids) & Role::name.eq("super_admin") & Role::guard_name.eq(ADMIN_GUARD))
            .exists()
            .await?;

        if current_names.iter().any(|name| name == "super_admin") && !target_has_super_admin {
            Role::query()
                .filter(Role::name.eq("super_admin") & Role::guard_name.eq(ADMIN_GUARD))
                .lock_for_update()
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg("super_admin role is missing"))?;
            let super_admin_role = registrar.find_role("super_admin", ADMIN_GUARD, None).await?;
            let holders = registrar
                .role(&super_admin_role)
                .await?
                .models(User::META.morph, None)
                .await?;
            if holders.len() <= 1 {
                return Err(laravel::abort_with(
                    403,
                    "Không thể gỡ vai trò super_admin khỏi người nắm giữ cuối cùng.",
                ));
            }
        }

        let identifiers: Vec<Identifier> = unique_ids
            .iter()
            .map(|role_id| i64::try_from(*role_id).map(Identifier::Id))
            .collect::<Result<_, _>>()?;
        Box::pin(context.sync_roles(identifiers)).await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;

    User::clear_rbac_cache();

    Ok(())
}

/// Gán vai trò theo tên trên guard `admin` cho một người dùng.
pub async fn assign_role_by_name(user: &User, role_name: &str) -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let context = registrar.user(Subject::for_model(user, ADMIN_GUARD))?;
    context.assign_role(role_name.to_owned()).await?;
    User::clear_rbac_cache();
    Ok(())
}

/// Kiểm tra người dùng có sở hữu một trong các quyền theo tên trên guard `admin` hay không.
pub async fn user_has_permission(user: &User, permission: &str) -> laravel::Result<bool> {
    user.has_permission(permission).await
}
