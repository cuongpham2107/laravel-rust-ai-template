use halogen::Icon;
use halogen::table::{SelectFilter, SortDirection, Table, TextColumn};
use laravel::db::{self, Builder, Condition};

use crate::admin::AdminNavGroup;
use crate::models::{ActivityLog, ActivityLogPolicy, User};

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

#[halogen::resource(
    model = ActivityLog,
    policy = ActivityLogPolicy,
    slug = "activity-log",
    navigation_group = AdminNavGroup::Activities,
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
                TextColumn::computed("actor_display", |log: &ActivityLog| {
                    log.actor
                        .try_loaded()
                        .and_then(Option::as_ref)
                        .map_or_else(|| "Hệ thống".to_owned(), |user| user.name.clone())
                })
                .label("Người thao tác"),
                TextColumn::computed("subject_display", |log: &ActivityLog| {
                    format!("{} #{}", log.subject_type, log.subject_id)
                })
                .label("Đối tượng"),
                TextColumn::new(ActivityLog::event).label("Sự kiện").badge(),
                TextColumn::new(ActivityLog::description)
                    .label("Mô tả")
                    .wrap()
                    .searchable(),
                TextColumn::new(ActivityLog::ip_address).label("IP"),
            ))
            .filters((
                SelectFilter::query("actor_id")
                    .label("Người thao tác")
                    .search_results_with(search_actors)
                    .option_labels_with(label_actors)
                    .query_with(|query: Builder<ActivityLog>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(ActivityLog::actor_id.eq(id))
                    }),
                SelectFilter::new(ActivityLog::event).label("Loại sự kiện").options([
                    ("created", "Tạo"),
                    ("updated", "Cập nhật"),
                    ("deleted", "Xóa"),
                    ("voided", "Hủy bỏ"),
                ]),
            ));

        table
            .search_with(search_activity_log)
            .default_sort(ActivityLog::created_at, SortDirection::Desc)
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
