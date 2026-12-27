use halogen::action::InputField;
use laravel::time::Timestamp;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Driver, FeeType, Location, Zone};

pub(crate) const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ResetUserPasswordInput {
    pub new_password: String,
}

impl ResetUserPasswordInput {
    pub const NEW_PASSWORD: InputField<Self, String> = InputField::new("new_password");
}

pub fn vn_today() -> Date {
    laravel::now()
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .date()
}

pub fn day_start(date: Date) -> Timestamp {
    date.at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}

pub fn next_day_start(date: Date) -> Timestamp {
    day_start(date.checked_add(1.day()).unwrap_or(date))
}

/// Đọc một giá trị ngày từ query filter, chấp nhận `YYYY-MM-DD` hoặc phần đầu của một khoảng.
pub fn parse_date(raw: &str) -> Option<Date> {
    let trimmed = raw.trim();
    let candidate = trimmed.split("..").next().unwrap_or(trimmed).trim();
    let date_part = candidate.get(..10).unwrap_or(candidate);
    date_part.parse::<Date>().ok()
}

pub async fn search_term_options(search: String) -> laravel::Result<Vec<(String, String)>> {
    let trimmed = search.trim().to_owned();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![(trimmed.clone(), format!("Tìm: {trimmed}"))])
}

pub async fn label_terms(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    Ok(values.into_iter().map(|value| (value.clone(), value)).collect())
}

fn numeric_ids(values: &[String]) -> Vec<u64> {
    values.iter().filter_map(|value| value.parse::<u64>().ok()).collect()
}

pub async fn option_label_driver(id: u64) -> laravel::Result<Option<String>> {
    let Some(driver) = Driver::query().with(Driver::user).find(id).await? else {
        return Ok(None);
    };
    let Some(user) = driver.user.try_loaded() else {
        return Ok(Some(format!("Lái xe #{}", driver.id)));
    };
    Ok(Some(match &user.employee_code {
        Some(code) if !code.is_empty() => format!("{code} - {}", user.name),
        _ => user.name.clone(),
    }))
}

pub async fn label_drivers(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let ids = numeric_ids(&values);
    let drivers = if ids.is_empty() {
        Vec::new()
    } else {
        Driver::query()
            .with(Driver::user)
            .filter(Driver::id.is_in(&ids))
            .get()
            .await?
    };
    let mut labels = Vec::new();
    for value in values {
        let Ok(id) = value.parse::<u64>() else { continue };
        let Some(driver) = drivers.iter().find(|driver| driver.id == id) else {
            continue;
        };
        let label = driver.user.try_loaded().map_or_else(
            || format!("Lái xe #{}", driver.id),
            |user| match &user.employee_code {
                Some(code) if !code.is_empty() => format!("{code} - {}", user.name),
                _ => user.name.clone(),
            },
        );
        labels.push((value, label));
    }
    Ok(labels)
}

pub fn customer_code_label(customer: &Customer) -> String {
    let code = customer.code.trim();
    if code.is_empty() {
        customer.name.clone()
    } else {
        code.to_owned()
    }
}

pub async fn label_customer(id: u64) -> laravel::Result<Option<String>> {
    Ok(Customer::find(id).await?.map(|customer| customer_code_label(&customer)))
}

pub async fn label_customers(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let ids = numeric_ids(&values);
    let rows = if ids.is_empty() {
        Vec::new()
    } else {
        Customer::query().filter(Customer::id.is_in(&ids)).get().await?
    };
    Ok(values
        .into_iter()
        .filter_map(|value| {
            let id = value.parse::<u64>().ok()?;
            let row = rows.iter().find(|row| row.id == id)?;
            Some((value, customer_code_label(row)))
        })
        .collect())
}

pub async fn label_zones(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let ids = numeric_ids(&values);
    let rows = if ids.is_empty() {
        Vec::new()
    } else {
        Zone::query().filter(Zone::id.is_in(&ids)).get().await?
    };
    Ok(values
        .into_iter()
        .filter_map(|value| {
            let id = value.parse::<u64>().ok()?;
            let row = rows.iter().find(|row| row.id == id)?;
            Some((value, format!("{} - {}", row.code, row.name)))
        })
        .collect())
}

pub fn location_code_label(location: &Location) -> String {
    location
        .code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .map_or_else(|| location.name.clone(), str::to_owned)
}

pub async fn label_location(id: u64) -> laravel::Result<Option<String>> {
    Ok(Location::find(id).await?.map(|location| location_code_label(&location)))
}

pub async fn label_locations(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let ids = numeric_ids(&values);
    let rows = if ids.is_empty() {
        Vec::new()
    } else {
        Location::query().filter(Location::id.is_in(&ids)).get().await?
    };
    Ok(values
        .into_iter()
        .filter_map(|value| {
            let id = value.parse::<u64>().ok()?;
            let row = rows.iter().find(|row| row.id == id)?;
            Some((value, location_code_label(row)))
        })
        .collect())
}

pub async fn label_fee_types(values: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    let ids = numeric_ids(&values);
    let rows = if ids.is_empty() {
        Vec::new()
    } else {
        FeeType::query().filter(FeeType::id.is_in(&ids)).get().await?
    };
    Ok(values
        .into_iter()
        .filter_map(|value| {
            let id = value.parse::<u64>().ok()?;
            let row = rows.iter().find(|row| row.id == id)?;
            Some((value, format!("{} - {}", row.code, row.name)))
        })
        .collect())
}

pub async fn search_customers(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = Customer::query().filter(Customer::is_not_deleted());
    if !trimmed.is_empty() {
        query = query.filter(Customer::code.contains(trimmed) | Customer::name.contains(trimmed));
    }
    let rows = query
        .order_by(Customer::code.asc())
        .order_by(Customer::name.asc())
        .limit(50)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, customer_code_label(&row)))
        .collect())
}

pub async fn search_zones(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = Zone::query();
    if !trimmed.is_empty() {
        query = query.filter(Zone::code.contains(trimmed) | Zone::name.contains(trimmed));
    }
    let rows = query.order_by(Zone::name.asc()).limit(50).get().await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, format!("{} - {}", row.code, row.name)))
        .collect())
}

pub async fn search_locations(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = Location::query().filter(Location::is_active.eq(true));
    if !trimmed.is_empty() {
        query = query.filter(Location::code.contains(trimmed) | Location::name.contains(trimmed));
    }
    let rows = query
        .order_by(Location::code.asc())
        .order_by(Location::name.asc())
        .limit(50)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, location_code_label(&row)))
        .collect())
}

pub async fn search_fee_types(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let mut query = FeeType::query();
    if !trimmed.is_empty() {
        query = query.filter(FeeType::code.contains(trimmed) | FeeType::name.contains(trimmed));
    }
    let rows = query.order_by(FeeType::name.asc()).limit(50).get().await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, format!("{} - {}", row.code, row.name)))
        .collect())
}

pub async fn search_drivers(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim().to_lowercase();
    let drivers = Driver::query()
        .with(Driver::user)
        .order_by(Driver::id.asc())
        .get()
        .await?;
    let mut results = Vec::new();
    for driver in drivers {
        let user = driver.user.try_loaded();
        let name = user.map_or_else(|| format!("Lái xe #{}", driver.id), |user| user.name.clone());
        let label = match user.and_then(|user| user.employee_code.clone()) {
            Some(code) if !code.is_empty() => format!("{code} - {name}"),
            _ => name,
        };
        if trimmed.is_empty() || label.to_lowercase().contains(&trimmed) {
            results.push((driver.id, label));
            if results.len() >= 50 {
                break;
            }
        }
    }
    Ok(results)
}
