use app::models::{
    Area, Customer, CustomerLocation, FreightRate, Location, LocationType, Order, RouteStop, RouteTravelTime, User,
    Zone,
};
use app::testing::rejected_by;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_rejected_write_names_its_constraint(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let constraint = rejected_by(create!(User::factory() { email: &user.email })).await;

    assert_eq!(constraint, "users_email_unique");

    Ok(())
}

#[laravel::test]
async fn a_zone_needs_an_area(_app: Application) {
    let message = rejected_by(db::query!("INSERT INTO zones (code, name) VALUES ('NB', 'NỘI BÀI')").insert()).await;

    assert!(message.contains("\"area_id\""), "{message}");
}

#[laravel::test]
async fn a_warehouse_needs_a_zone(_app: Application) {
    let constraint = rejected_by(create!(Location::factory() {
        loc_type: LocationType::Warehouse,
        zone_id: None,
    }))
    .await;

    assert_eq!(constraint, "locations_zone_id_check");
}

#[laravel::test]
async fn a_workshop_needs_no_zone(_app: Application) -> laravel::Result<()> {
    let workshop = Location::factory().workshop().create().await?;

    assert_eq!(workshop.loc_type, LocationType::Bdsc);
    assert_eq!(workshop.zone_id, None);

    Ok(())
}

#[laravel::test]
async fn location_codes_are_unique_but_optional(_app: Application) -> laravel::Result<()> {
    create!(Location::factory() { code: "DBG" }).await?;

    let constraint = rejected_by(create!(Location::factory() { code: "DBG" })).await;
    create!(Location::factory() { code: None }).await?;
    create!(Location::factory() { code: None }).await?;

    assert_eq!(constraint, "locations_code_unique");

    Ok(())
}

#[laravel::test]
async fn area_codes_and_zone_codes_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Area::factory() { code: "NBA" }).await?;
    create!(Zone::factory() { code: "NB" }).await?;

    let area = rejected_by(create!(Area::factory() { code: "NBA" })).await;
    let zone = rejected_by(create!(Zone::factory() { code: "NB" })).await;

    assert_eq!(area, "areas_code_unique");
    assert_eq!(zone, "zones_code_unique");

    Ok(())
}

#[laravel::test]
async fn zone_names_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Zone::factory() { code: "NB", name: "NỘI BÀI" }).await?;

    let constraint = rejected_by(create!(Zone::factory() { code: "NB2", name: "NỘI BÀI" })).await;

    assert_eq!(constraint, "zones_name_unique");

    Ok(())
}

#[laravel::test]
async fn an_area_and_a_zone_may_share_a_name(_app: Application) -> laravel::Result<()> {
    let area = create!(Area::factory() { code: "NBA", name: "NBA" }).await?;
    let zone = create!(Zone::factory() { code: "NBA", name: "NBA", area: &area }).await?;

    assert_eq!(area.name, zone.name);

    Ok(())
}

#[laravel::test]
async fn an_area_with_zones_and_a_zone_with_locations_stay(_app: Application) -> laravel::Result<()> {
    let location = Location::factory().create().await?;
    let zone = Zone::find_or_fail(location.zone_id.expect("a warehouse has a zone")).await?;
    let area = Area::find_or_fail(zone.area_id).await?;

    assert_eq!(rejected_by(zone.delete()).await, "locations_zone_id_foreign");
    assert_eq!(rejected_by(area.delete()).await, "zones_area_id_foreign");

    Ok(())
}

#[laravel::test]
async fn a_customer_links_to_a_location_once(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let location = Location::factory().create().await?;
    create!(CustomerLocation {
        customer: &customer,
        location: &location
    })
    .await?;

    let constraint = rejected_by(create!(CustomerLocation {
        customer: &customer,
        location: &location
    }))
    .await;

    assert_eq!(constraint, "customer_location_customer_id_location_id_unique");

    Ok(())
}

#[laravel::test]
async fn a_customer_has_one_default_location(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    create!(CustomerLocation::factory() { customer: &customer, is_default: true }).await?;

    let constraint = rejected_by(create!(CustomerLocation::factory() {
        customer: &customer,
        is_default: true,
    }))
    .await;
    create!(CustomerLocation::factory() { customer: &customer, is_default: false }).await?;

    assert_eq!(constraint, "customer_location_one_default_unique");

    Ok(())
}

#[laravel::test]
async fn a_route_needs_a_positive_travel_time(_app: Application) {
    let constraint = rejected_by(create!(RouteTravelTime::factory() { standard_minutes: 0 })).await;

    assert_eq!(constraint, "route_travel_times_standard_minutes_check");
}

#[laravel::test]
async fn a_route_has_one_travel_time_in_each_direction(_app: Application) -> laravel::Result<()> {
    let dbg = Location::factory().create().await?;
    let rq = Location::factory().create().await?;
    create!(RouteTravelTime {
        from_location: &dbg,
        to_location: &rq,
        standard_minutes: 60
    })
    .await?;

    let same_direction = rejected_by(create!(RouteTravelTime {
        from_location: &dbg,
        to_location: &rq,
        standard_minutes: 45,
    }))
    .await;
    let opposite = create!(RouteTravelTime {
        from_location: &rq,
        to_location: &dbg,
        standard_minutes: 45
    })
    .await?;

    assert_eq!(
        same_direction,
        "route_travel_times_from_location_id_to_location_id_unique"
    );
    assert_eq!(opposite.standard_minutes, 45);

    Ok(())
}

#[laravel::test]
async fn changing_an_orders_area_keeps_its_pickup_zone(_app: Application) -> laravel::Result<()> {
    let nba = create!(Area::factory() { code: "NBA" }).await?;
    let asg = create!(Area::factory() { code: "ASG" }).await?;
    let noi_bai = create!(Zone::factory() { area: &nba, name: "NỘI BÀI" }).await?;
    let warehouse = create!(Location::factory() { zone: &noi_bai }).await?;
    let mut order = create!(Order::factory() { area: &nba }).await?;
    let pickup = create!(RouteStop::factory() { order: &order, location: &warehouse }).await?;

    update!(order { area_id: asg.id }).await?;

    let pickup = RouteStop::query()
        .with(RouteStop::location)
        .find_or_fail(pickup.id)
        .await?;
    let location = pickup.location.as_ref().expect("the pickup has a location");
    assert_eq!(order.area_id, asg.id);
    assert_eq!(location.zone_id, Some(noi_bai.id));

    Ok(())
}

#[laravel::test]
async fn a_location_on_a_route_stays(_app: Application) -> laravel::Result<()> {
    let location = Location::factory().create().await?;
    create!(RouteStop::factory() { location: &location }).await?;

    assert_eq!(rejected_by(location.delete()).await, "route_stops_location_id_foreign");

    Ok(())
}

#[laravel::test]
async fn a_zone_with_a_freight_rate_stays(_app: Application) -> laravel::Result<()> {
    let zone = Zone::factory().create().await?;
    let rate = create!(FreightRate::factory() { origin_zone: &zone }).await?;

    let constraint = rejected_by(zone.delete()).await;

    assert_eq!(constraint, "freight_rates_origin_zone_id_foreign");
    assert_eq!(
        FreightRate::find_or_fail(rate.id).await?.origin_zone_id,
        rate.origin_zone_id
    );

    Ok(())
}
