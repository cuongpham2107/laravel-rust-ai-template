/// Tên ability của Halogen tương ứng với một tên quyền nghiệp vụ (`ViewAny:Order` → `OrderPolicy::view_any`).
pub fn policy_abilities_for(permission: &str) -> Vec<String> {
    let mut abilities = Vec::new();
    if let Some((action, model)) = permission.split_once(':') {
        let method = match action {
            "ViewAny" => Some("view_any"),
            "View" => Some("view"),
            "Create" => Some("create"),
            "Update" => Some("update"),
            "Delete" => Some("delete"),
            _ => None,
        };
        if let Some(method) = method {
            abilities.push(format!("{model}Policy::{method}"));
        }
    }
    match permission {
        "View:ActivityLog" => abilities.extend([
            "ActivityLogPolicy::view_any".to_owned(),
            "ActivityLogPolicy::view".to_owned(),
        ]),
        "View:StaffAccounts" => abilities.extend(["UserPolicy::view_any".to_owned(), "UserPolicy::view".to_owned()]),
        "Manage:StaffAccounts" => abilities.extend(["UserPolicy::create".to_owned(), "UserPolicy::update".to_owned()]),
        _ => {}
    }
    abilities
}

pub fn permission_aliases(permission: &str) -> Vec<String> {
    let mut aliases = vec![permission.to_owned()];
    aliases.extend(policy_abilities_for(permission));
    aliases
}
