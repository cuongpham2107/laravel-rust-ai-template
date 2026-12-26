use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("locations", |table| {
            table.integer("geofence_square_side_m").nullable();
            table.integer("geofence_width_m").nullable();
            table.integer("geofence_height_m").nullable();
        })
        .await?;

    Ok(())
}
