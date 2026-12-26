use std::collections::BTreeSet;

use laravel::db;
use laravel::prelude::*;

use crate::models::{Role, RolePolicy, User};

/// Đồng bộ tập quyền của một vai trò trong giao dịch có khóa dòng `roles`.
pub async fn sync_permissions(role_id: u64, permission_ids: &[u64]) -> laravel::Result<Role> {
    let role = db::transaction(async |_| {
        let role = Role::query().lock_for_update().find_or_fail(role_id).await?;
        let role_id_i64 = i64::try_from(role.id)?;

        db::query!("DELETE FROM role_permissions WHERE role_id = {role_id_i64}")
            .statement()
            .await?;

        let unique_ids: BTreeSet<u64> = permission_ids.iter().copied().collect();
        for permission_id in unique_ids {
            let permission_id_i64 = i64::try_from(permission_id)?;
            db::query!(
                "INSERT INTO role_permissions (role_id, permission_id)
                 VALUES ({role_id_i64}, {permission_id_i64})
                 ON CONFLICT DO NOTHING"
            )
            .statement()
            .await?;
        }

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

/// Gán tập vai trò cho tài khoản nhân viên trong giao dịch có khóa dòng `users`.
pub async fn sync_user_roles(user_id: u64, role_ids: &[u64]) -> laravel::Result<()> {
    db::transaction(async |_| {
        let user = User::query().lock_for_update().find_or_fail(user_id).await?;
        let user_id_i64 = i64::try_from(user.id)?;

        db::query!("DELETE FROM user_roles WHERE user_id = {user_id_i64}")
            .statement()
            .await?;

        let unique_ids: BTreeSet<u64> = role_ids.iter().copied().collect();
        for role_id in unique_ids {
            let role_id_i64 = i64::try_from(role_id)?;
            db::query!(
                "INSERT INTO user_roles (user_id, role_id)
                 VALUES ({user_id_i64}, {role_id_i64})
                 ON CONFLICT DO NOTHING"
            )
            .statement()
            .await?;
        }

        Ok::<_, laravel::Error>(())
    })
    .await?;

    User::clear_rbac_cache();

    Ok(())
}
