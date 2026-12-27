use halogen::action::{ActionDefinition, ActionResult, Actions};
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{SelectFilter, SortDirection, Table, TextColumn};
use halogen::{Color, Icon, Width};
use laravel::auth::{Ability, Access};
use laravel::db::{self, Builder, Condition};
use laravel::time::Timestamp;

use crate::admin::AdminNavGroup;
use crate::models::{ActivityLog, ActivityLogPolicy, User};
use crate::services::activity_log;

fn normalize_plate(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !matches!(ch, ' ' | '-' | '.' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '!' | '%' | '_') {
            escaped.push('!');
        }
        escaped.push(ch);
    }
    escaped
}

async fn search_actors(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = User::query();
    if !trimmed.is_empty() {
        query = query.filter(User::name.contains(trimmed));
    }
    let users = query.order_by(User::name.asc()).limit(50).get().await?;
    Ok(users.into_iter().map(|user| (user.id, user.name)).collect())
}

async fn label_actors(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let mut labels = Vec::new();
    for value in values {
        let Ok(id) = value.parse::<u64>() else {
            continue;
        };
        if let Some(user) = User::find(id).await? {
            labels.push((value, user.name));
        }
    }
    Ok(labels)
}

fn event_label(event: &str) -> &'static str {
    match event {
        "created" => "Tạo mới",
        "updated" => "Cập nhật",
        "deleted" => "Xóa",
        "restored" => "Khôi phục",
        "api_call" => "Gọi API",
        "api_error" => "Lỗi API",
        "assigned" => "Gán xe",
        "recalled" => "Thu hồi",
        "cancelled" => "Hủy đơn",
        "settled" => "Chốt cước",
        "voided" => "Hủy bản chốt",
        "deleted_manual_fee" => "Xóa phí nhập tay",
        "updated_notes" => "Cập nhật ghi chú",
        "updated_amounts" => "Cập nhật số tiền",
        _ => "Khác",
    }
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn value_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "—".to_owned(),
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

type DiffRow = (String, Option<serde_json::Value>, Option<serde_json::Value>);

fn push_diff_pairs(rows: &mut Vec<DiffRow>, map: &serde_json::Map<String, serde_json::Value>) {
    for (key, value) in map {
        if let Some(object) = value.as_object() {
            let old = object
                .get("old")
                .or_else(|| object.get("from"))
                .or_else(|| object.get("before"))
                .cloned();
            let new = object
                .get("new")
                .or_else(|| object.get("to"))
                .or_else(|| object.get("after"))
                .or_else(|| object.get("value"))
                .cloned();
            if old.is_some() || new.is_some() {
                rows.push((key.clone(), old, new));
                continue;
            }
        }
        rows.push((key.clone(), None, Some(value.clone())));
    }
}

fn diff_rows(properties: &serde_json::Value) -> Vec<DiffRow> {
    let mut rows = Vec::new();

    if let (Some(old), Some(new)) = (properties.get("old"), properties.get("new"))
        && let (Some(old), Some(new)) = (old.as_object(), new.as_object())
    {
        let mut keys: Vec<&String> = old.keys().chain(new.keys()).collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            rows.push((key.clone(), old.get(key).cloned(), new.get(key).cloned()));
        }
    }

    if rows.is_empty()
        && let (Some(old), Some(new)) = (
            properties.get("old_values").or_else(|| properties.get("before")),
            properties.get("new_values").or_else(|| properties.get("after")),
        )
        && let (Some(old), Some(new)) = (old.as_object(), new.as_object())
    {
        let mut keys: Vec<&String> = old.keys().chain(new.keys()).collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            rows.push((key.clone(), old.get(key).cloned(), new.get(key).cloned()));
        }
    }

    if rows.is_empty() {
        for field in ["attributes", "changes", "attribute_changes", "diff"] {
            if let Some(map) = properties.get(field).and_then(serde_json::Value::as_object) {
                if field == "attribute_changes" {
                    for (key, value) in map {
                        if let Some(object) = value.as_object() {
                            rows.push((key.clone(), object.get("old").cloned(), object.get("new").cloned()));
                        } else {
                            rows.push((key.clone(), None, Some(value.clone())));
                        }
                    }
                } else {
                    push_diff_pairs(&mut rows, map);
                }
                if !rows.is_empty() {
                    break;
                }
            }
        }
    }

    rows
}

fn render_diff(properties: &serde_json::Value) -> String {
    let rows = diff_rows(properties);
    let mut html = String::new();
    if !rows.is_empty() {
        let has_old = rows.iter().any(|(_, old, _)| old.is_some());
        if has_old {
            html.push_str(
                "<table><thead><tr><th>Trường dữ liệu</th><th>Trước đó</th><th>Thay đổi thành</th></tr></thead><tbody>",
            );
        } else {
            html.push_str("<table><thead><tr><th>Trường dữ liệu</th><th>Giá trị thiết lập</th></tr></thead><tbody>");
        }
        for (field, old, new) in rows {
            let label = activity_log::field_label(&field);
            if has_old {
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                    escape_html(label),
                    escape_html(&old.as_ref().map(value_text).unwrap_or_default()),
                    escape_html(&new.as_ref().map(value_text).unwrap_or_default()),
                ));
            } else {
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td></tr>",
                    escape_html(label),
                    escape_html(&new.as_ref().map(value_text).unwrap_or_default()),
                ));
            }
        }
        html.push_str("</tbody></table>");
    } else {
        html.push_str("<p>Không có biến động dữ liệu.</p>");
    }

    if let Some(context) = properties.get("deletion_context") {
        html.push_str("<h4>Nguồn gốc thao tác xóa</h4><ul>");
        for (key, value) in context.as_object().into_iter().flatten() {
            html.push_str(&format!(
                "<li>{}: {}</li>",
                escape_html(activity_log::field_label(key)),
                escape_html(&value_text(value))
            ));
        }
        html.push_str("</ul>");
    }

    html
}

async fn timeline_html(log_id: u64) -> laravel::Result<String> {
    let Some(log) = ActivityLog::find(log_id).await? else {
        return Ok(String::new());
    };
    let logs = ActivityLog::query()
        .with(ActivityLog::actor)
        .filter(
            ActivityLog::subject_type.eq(&log.subject_type)
                & ActivityLog::subject_id.eq(log.subject_id)
                & ActivityLog::id.ne(log.id),
        )
        .order_by(ActivityLog::created_at.desc())
        .order_by(ActivityLog::id.desc())
        .limit(50)
        .get()
        .await?;
    if logs.is_empty() {
        return Ok("<p>Chưa có sự kiện lịch sử khác.</p>".to_owned());
    }
    let mut html = String::from("<ul>");
    for item in logs {
        let actor = item
            .actor
            .try_loaded()
            .and_then(Option::as_ref)
            .map_or_else(|| "Hệ thống".to_owned(), |user| user.name.clone());
        html.push_str(&format!(
            "<li><strong>{}</strong> · {} · {} · {}</li>",
            escape_html(&item.created_at.to_string()),
            escape_html(event_label(&item.event)),
            escape_html(&actor),
            escape_html(&item.description),
        ));
    }
    html.push_str("</ul>");
    Ok(html)
}

#[derive(halogen::Action)]
pub struct ViewActivityLogDetail;

impl halogen::Action<ActivityLogResource> for ViewActivityLogDetail {
    type Input = ();

    fn definition(definition: ActionDefinition<ActivityLog, ()>) -> ActionDefinition<ActivityLog, ()> {
        definition
            .label("Chi tiết")
            .icon(Icon::Eye)
            .color(Color::Info)
            .modal_heading("Chi tiết hoạt động")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Đóng")
            .content(
                Infolist::new().components((
                    TextEntry::computed("event_display", |log: &ActivityLog| event_label(&log.event))
                        .label("Sự kiện")
                        .badge(),
                    TextEntry::computed("actor_display", |log: &ActivityLog| {
                        log.actor
                            .try_loaded()
                            .and_then(Option::as_ref)
                            .map_or_else(|| "Hệ thống".to_owned(), |user| user.name.clone())
                    })
                    .label("Người thực hiện"),
                    TextEntry::computed("subject_display", |log: &ActivityLog| {
                        format!("{} #{}", log.subject_type, log.subject_id)
                    })
                    .label("Đối tượng"),
                    TextEntry::new(ActivityLog::created_at).label("Thời gian").date_time(),
                    TextEntry::new(ActivityLog::description).label("Mô tả"),
                    TextEntry::new(ActivityLog::ip_address).label("IP"),
                    TextEntry::computed("changes", |log: &ActivityLog| render_diff(&log.properties))
                        .label("Chi tiết biến động dữ liệu")
                        .html(),
                    TextEntry::loaded(
                        "timeline",
                        |log: &ActivityLog| log.id,
                        |ids: Vec<u64>| async move {
                            let mut values = std::collections::HashMap::new();
                            for id in ids {
                                values.insert(id, timeline_html(id).await?);
                            }
                            Ok(values)
                        },
                    )
                    .label("Dòng thời gian hoạt động")
                    .html(),
                )),
            )
    }

    async fn authorize(user: &User, log: &ActivityLog) -> laravel::Result<Access> {
        Ability::check(ActivityLogPolicy::view, Some(user), log).await
    }

    async fn handle(_log: &mut ActivityLog, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[halogen::resource(
    model = ActivityLog,
    policy = ActivityLogPolicy,
    slug = "activity-log",
    navigation_group = AdminNavGroup::Configuration,
    navigation_icon = Icon::Activity,
    navigation_label = "Nhật ký hoạt động",
    without_activity_log
)]
impl halogen::ResourceHooks for ActivityLogResource {
    fn query(query: Builder<ActivityLog>, _user: Option<&User>, _config: &()) -> Builder<ActivityLog> {
        query.with(ActivityLog::actor)
    }

    fn table(table: Table<ActivityLog>) -> Table<ActivityLog> {
        let table = table
            .columns((
                TextColumn::new(ActivityLog::created_at)
                    .label("Thời gian")
                    .date_time()
                    .sortable(),
                TextColumn::computed("event_label", |log: &ActivityLog| event_label(&log.event).to_owned())
                    .label("Sự kiện")
                    .badge(),
                TextColumn::computed("order_code", |log: &ActivityLog| {
                    log.properties
                        .get("order_code")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                })
                .label("Mã đơn")
                .badge(),
                TextColumn::computed("plate_number", |log: &ActivityLog| {
                    log.properties
                        .get("plate_number")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                })
                .label("Biển số xe")
                .badge(),
                TextColumn::computed("subject_display", |log: &ActivityLog| {
                    format!("{} #{}", log.subject_type, log.subject_id)
                })
                .label("Đối tượng"),
                TextColumn::computed("actor_display", |log: &ActivityLog| {
                    log.actor
                        .try_loaded()
                        .and_then(Option::as_ref)
                        .map_or_else(|| "Hệ thống".to_owned(), |user| user.name.clone())
                })
                .label("Người thực hiện"),
                TextColumn::new(ActivityLog::description)
                    .label("Mô tả")
                    .wrap()
                    .searchable(),
                TextColumn::new(ActivityLog::ip_address).label("IP"),
            ))
            .filters((
                SelectFilter::query("search")
                    .label("Tìm kiếm")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<ActivityLog>, user: &User, values: &[String]| {
                        let Some(term) = values.first() else {
                            return query;
                        };
                        search_activity_log(query, user, term)
                    }),
                SelectFilter::new(ActivityLog::event).label("Sự kiện").options([
                    ("created", "Tạo mới"),
                    ("updated", "Cập nhật"),
                    ("deleted", "Xóa"),
                    ("restored", "Khôi phục"),
                    ("api_call", "Gọi API"),
                    ("api_error", "Lỗi API"),
                ]),
                SelectFilter::query("subject_type")
                    .label("Loại đối tượng")
                    .options([
                        ("order", "Đơn hàng"),
                        ("trip", "Chuyến xe"),
                        ("trip_checkpoint", "Mốc hành trình"),
                        ("vehicle", "Phương tiện"),
                        ("driver_shift", "Ca làm việc"),
                        ("user", "Tài khoản"),
                        ("trip_charge", "Cước đơn hàng"),
                        ("freight_rate", "Bảng giá cước"),
                        ("waiting_fee_rate", "Đơn giá phí chờ"),
                        ("fee_type", "Loại phụ phí"),
                        ("customer", "Khách hàng"),
                        ("location", "Địa điểm"),
                        ("route_travel_time", "Định mức TG di chuyển"),
                    ])
                    .query_with(|query: Builder<ActivityLog>, _user: &User, values: &[String]| {
                        match values.first().filter(|value| !value.is_empty()) {
                            Some(subject_type) => query.filter(ActivityLog::subject_type.eq(subject_type)),
                            None => query,
                        }
                    }),
                SelectFilter::query("causer_id")
                    .label("Người thực hiện")
                    .search_results_with(search_actors)
                    .option_labels_with(label_actors)
                    .query_with(|query: Builder<ActivityLog>, _user: &User, values: &[String]| {
                        match values.first().map(String::as_str) {
                            Some("system") => query.filter(ActivityLog::actor_id.is_null()),
                            Some(value) => match value.parse::<u64>() {
                                Ok(id) => query.filter(ActivityLog::actor_id.eq(id)),
                                Err(_) => query,
                            },
                            None => query,
                        }
                    }),
                SelectFilter::query("created_from")
                    .label("Từ ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<ActivityLog>, _user: &User, values: &[String]| {
                        let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                            return query;
                        };
                        let start: Timestamp = super::helpers::day_start(date);
                        query.filter(ActivityLog::created_at.ge(start))
                    }),
                SelectFilter::query("created_until")
                    .label("Đến ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<ActivityLog>, _user: &User, values: &[String]| {
                        let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                            return query;
                        };
                        let end = super::helpers::next_day_start(date);
                        query.filter(ActivityLog::created_at.lt(end))
                    }),
            ));

        table
            .search_with(search_activity_log)
            .default_sort(ActivityLog::created_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewActivityLogDetail>()
    }
}

fn search_activity_log(query: Builder<ActivityLog>, _user: &User, search: &str) -> Builder<ActivityLog> {
    let trimmed = search.trim();
    if trimmed.is_empty() {
        return query;
    }

    let lower = trimmed.to_lowercase();
    let normalized = normalize_plate(trimmed);
    let like_pattern = format!("%{}%", escape_like(&lower));
    let plate_pattern = format!("%{}%", escape_like(&normalized));

    let mut condition: Condition = db::raw!(
        "lower(COALESCE(properties->>'order_code', '')) = {lower}
             OR lower(description) LIKE {like_pattern} ESCAPE '!'
             OR (subject_type IN ('order', 'Order')
                 AND subject_id IN (SELECT id FROM orders WHERE lower(order_code) = {lower}))
             OR (subject_type IN ('trip', 'Trip')
                 AND subject_id IN (
                     SELECT t.id FROM trips t
                     LEFT JOIN orders o ON o.id = t.order_id
                     WHERE lower(o.order_code) = {lower}
                 ))
             OR (subject_type IN ('trip_charge', 'TripCharge')
                 AND subject_id IN (
                     SELECT c.id FROM trip_charges c
                     INNER JOIN trips t ON t.id = c.trip_id
                     LEFT JOIN orders o ON o.id = t.order_id
                     WHERE lower(o.order_code) = {lower}
                 ))
             OR (subject_type IN ('trip_settlement', 'TripSettlement', 'settlement')
                 AND subject_id IN (
                     SELECT s.id FROM trip_settlements s
                     INNER JOIN trips t ON t.id = s.trip_id
                     LEFT JOIN orders o ON o.id = t.order_id
                     WHERE lower(o.order_code) = {lower}
                 ))
             OR (subject_type IN ('trip_km_report', 'TripKmReport')
                 AND subject_id IN (
                     SELECT r.id FROM trip_km_reports r
                     INNER JOIN trips t ON t.id = r.trip_id
                     LEFT JOIN orders o ON o.id = t.order_id
                     WHERE lower(o.order_code) = {lower}
                 ))
             OR (subject_type IN ('route_stop', 'RouteStop')
                 AND subject_id IN (
                     SELECT rs.id FROM route_stops rs
                     INNER JOIN trips t ON t.id = rs.trip_id
                     LEFT JOIN orders o ON o.id = COALESCE(rs.order_id, t.order_id)
                     WHERE lower(o.order_code) = {lower}
                 ))"
    )
    .into();

    if !normalized.is_empty() {
        let plate_condition: Condition = db::raw!(
                "lower(regexp_replace(COALESCE(properties->>'plate_number', ''), '[[:space:]._-]+', '', 'g')) = {normalized}
                 OR (subject_type IN ('vehicle', 'Vehicle')
                     AND subject_id IN (
                         SELECT id FROM vehicles
                         WHERE lower(regexp_replace(plate_number, '[[:space:]._-]+', '', 'g')) LIKE {plate_pattern} ESCAPE '!'
                     ))
                 OR (subject_type IN ('trip', 'Trip')
                     AND subject_id IN (
                         SELECT t.id FROM trips t
                         INNER JOIN vehicles v ON v.id = t.vehicle_id
                         WHERE lower(regexp_replace(v.plate_number, '[[:space:]._-]+', '', 'g')) LIKE {plate_pattern} ESCAPE '!'
                     ))
                 OR (subject_type IN ('trip_checkpoint', 'TripCheckpoint', 'checkpoint')
                     AND subject_id IN (
                         SELECT c.id FROM trip_checkpoints c
                         INNER JOIN trips t ON t.id = c.trip_id
                         LEFT JOIN vehicles v ON v.id = COALESCE(c.vehicle_id, t.vehicle_id)
                         WHERE lower(regexp_replace(v.plate_number, '[[:space:]._-]+', '', 'g')) LIKE {plate_pattern} ESCAPE '!'
                     ))
                 OR (subject_type IN ('vehicle_maintenance_job', 'VehicleMaintenanceJob', 'maintenance_job')
                     AND subject_id IN (
                         SELECT m.id FROM vehicle_maintenance_jobs m
                         INNER JOIN vehicles v ON v.id = m.vehicle_id
                         WHERE lower(regexp_replace(v.plate_number, '[[:space:]._-]+', '', 'g')) LIKE {plate_pattern} ESCAPE '!'
                     ))
                 OR (subject_type IN ('trip_leg', 'TripLeg')
                     AND subject_id IN (
                         SELECT l.id FROM trip_legs l
                         INNER JOIN trips t ON t.id = l.trip_id
                         INNER JOIN vehicles v ON v.id = t.vehicle_id
                         WHERE lower(regexp_replace(v.plate_number, '[[:space:]._-]+', '', 'g')) LIKE {plate_pattern} ESCAPE '!'
                     ))"
            )
            .into();
        condition |= plate_condition;
    }

    query.filter(condition)
}
