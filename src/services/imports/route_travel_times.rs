use std::collections::HashMap;

use calamine::Data;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::jobs::charges::RecalculateWaitingAfterBenchmarkChange;
use crate::models::{Location, RouteTravelTime};

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, find_header_row, is_blank_row, normalize_key,
    open_sheet_rows, parse_decimal,
};

const SHEET_NAME: &str = "Thời gian di chuyển TB";
const HEADER_SEARCH_ROWS: usize = 10;

struct ParsedRouteRow {
    from_code: String,
    to_code: String,
    standard_minutes: i16,
}

enum Layout {
    SplitColumns {
        header_row_idx: usize,
        from_col: usize,
        to_col: usize,
        minutes_col: usize,
    },
    JourneyColumn {
        header_row_idx: usize,
        journey_col: usize,
        minutes_col: usize,
    },
    InlineJourney,
}

/// Nhập định mức thời gian di chuyển tuyến vào `route_travel_times` và đẩy đúng một job
/// `RecalculateWaitingAfterBenchmarkChange` sau khi commit.
pub async fn import_route_travel_times(xlsx: &[u8]) -> laravel::Result<ImportReport> {
    let rows = open_sheet_rows(xlsx, Some(SHEET_NAME))?;
    let layout = detect_layout(&rows);

    let mut location_ids_by_code: HashMap<String, Vec<u64>> = HashMap::new();
    for location in Location::query().get().await? {
        if let Some(code) = &location.code {
            location_ids_by_code
                .entry(normalize_key(code))
                .or_default()
                .push(location.id);
        }
    }

    let mut parsed_rows: Vec<(usize, Vec<u64>, Vec<u64>, i16)> = Vec::new();
    let mut report = ImportReport::default();

    let start_row = match &layout {
        Layout::SplitColumns { header_row_idx, .. } | Layout::JourneyColumn { header_row_idx, .. } => {
            header_row_idx + 1
        }
        Layout::InlineJourney => 0,
    };

    for (offset, row) in rows.iter().skip(start_row).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = start_row + offset + 1;

        let parsed = match &layout {
            Layout::SplitColumns {
                from_col,
                to_col,
                minutes_col,
                ..
            } => parse_split_row(row, *from_col, *to_col, *minutes_col),
            Layout::JourneyColumn {
                journey_col,
                minutes_col,
                ..
            } => parse_journey_row(row, *journey_col, *minutes_col),
            Layout::InlineJourney => match parse_inline_row(row) {
                Some(result) => result,
                None => continue,
            },
        };

        let route = match parsed {
            Ok(route) => route,
            Err(message) => {
                report.errors.push(ImportRowError { row_number, message });
                continue;
            }
        };

        let from_ids = location_ids_by_code.get(&route.from_code).cloned();
        let to_ids = location_ids_by_code.get(&route.to_code).cloned();
        match (from_ids, to_ids) {
            (Some(from), Some(to)) => {
                parsed_rows.push((row_number, from, to, route.standard_minutes));
            }
            (from, to) => {
                let mut missing = Vec::new();
                if from.is_none() {
                    missing.push(route.from_code);
                }
                if to.is_none() {
                    missing.push(route.to_code);
                }
                report.errors.push(ImportRowError {
                    row_number,
                    message: format!("Chưa có địa điểm mã {}.", missing.join(", ")),
                });
            }
        }
    }

    if parsed_rows.is_empty() {
        return Ok(report);
    }

    db::transaction(async |_| {
        for (_row_number, from_ids, to_ids, standard_minutes) in &parsed_rows {
            for &from_location_id in from_ids {
                for &to_location_id in to_ids {
                    let existing = RouteTravelTime::query()
                        .filter(
                            RouteTravelTime::from_location_id.eq(from_location_id)
                                & RouteTravelTime::to_location_id.eq(to_location_id),
                        )
                        .first()
                        .await?;

                    match existing {
                        Some(mut record) => {
                            update!(record {
                                standard_minutes: *standard_minutes,
                                is_active: true,
                            })
                            .await?;
                        }
                        None => {
                            create!(RouteTravelTime {
                                from_location_id: from_location_id,
                                to_location_id: to_location_id,
                                standard_minutes: *standard_minutes,
                                is_active: true,
                            })
                            .await?;
                        }
                    }
                }
            }
            report.succeeded += 1;
        }

        if report.succeeded > 0 {
            db::after_commit(|| async {
                RecalculateWaitingAfterBenchmarkChange.dispatch().await?;
                Ok(())
            })
            .await?;
        }

        Ok::<(), laravel::Error>(())
    })
    .await?;

    Ok(report)
}

fn detect_layout(rows: &[Vec<Data>]) -> Layout {
    if let Some((header_row_idx, headers)) = find_header_row(
        rows,
        HEADER_SEARCH_ROWS,
        &["điểm đi", "mã điểm đi", "from_location", "hành trình"],
    ) {
        let minutes_col = col_index(
            &headers,
            &[
                "số phút",
                "thời gian định mức",
                "định mức",
                "thời gian (phút)",
                "phút",
                "standard_minutes",
            ],
        );

        if let (Some(from_col), Some(to_col), Some(minutes_col)) = (
            col_index(&headers, &["điểm đi", "mã điểm đi", "from_location", "from"]),
            col_index(&headers, &["điểm đến", "mã điểm đến", "to_location", "to"]),
            minutes_col,
        ) {
            return Layout::SplitColumns {
                header_row_idx,
                from_col,
                to_col,
                minutes_col,
            };
        }

        if let (Some(journey_col), Some(minutes_col)) = (col_index(&headers, &["hành trình"]), minutes_col) {
            return Layout::JourneyColumn {
                header_row_idx,
                journey_col,
                minutes_col,
            };
        }
    }

    Layout::InlineJourney
}

fn parse_split_row(row: &[Data], from_col: usize, to_col: usize, minutes_col: usize) -> Result<ParsedRouteRow, String> {
    let from_code = normalize_key(&cell_text(cell_at(row, Some(from_col))));
    let to_code = normalize_key(&cell_text(cell_at(row, Some(to_col))));
    if from_code.is_empty() || to_code.is_empty() {
        return Err("Thiếu điểm đi hoặc điểm đến.".to_owned());
    }

    let standard_minutes = parse_minutes(cell_at(row, Some(minutes_col)))?;

    Ok(ParsedRouteRow {
        from_code,
        to_code,
        standard_minutes,
    })
}

fn parse_journey_row(row: &[Data], journey_col: usize, minutes_col: usize) -> Result<ParsedRouteRow, String> {
    let journey = cell_text(cell_at(row, Some(journey_col)));
    let (from_code, to_code) = split_journey(&journey)?;
    let standard_minutes = parse_minutes(cell_at(row, Some(minutes_col)))?;

    Ok(ParsedRouteRow {
        from_code,
        to_code,
        standard_minutes,
    })
}

fn parse_inline_row(row: &[Data]) -> Option<Result<ParsedRouteRow, String>> {
    for (index, cell) in row.iter().enumerate() {
        let text = cell_text(cell);
        if !text.contains("->") && !text.contains('→') {
            continue;
        }

        return Some(match split_journey(&text) {
            Ok((from_code, to_code)) => match parse_minutes(cell_at(row, Some(index + 1))) {
                Ok(standard_minutes) => Ok(ParsedRouteRow {
                    from_code,
                    to_code,
                    standard_minutes,
                }),
                Err(message) => Err(message),
            },
            Err(message) => Err(message),
        });
    }

    None
}

fn split_journey(journey: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = if journey.contains("->") {
        journey.split("->").collect()
    } else if journey.contains('→') {
        journey.split('→').collect()
    } else {
        Vec::new()
    };

    if parts.len() != 2 {
        return Err(format!(
            "Hành trình \"{journey}\" phải có dạng \"ĐIỂM ĐI -> ĐIỂM ĐẾN\"."
        ));
    }

    let from_code = normalize_key(parts[0]);
    let to_code = normalize_key(parts[1]);
    if from_code.is_empty() || to_code.is_empty() {
        return Err(format!("Hành trình \"{journey}\" thiếu điểm đi hoặc điểm đến."));
    }

    Ok((from_code, to_code))
}

fn parse_minutes(cell: &Data) -> Result<i16, String> {
    let Some(decimal) = parse_decimal(cell) else {
        return Err("Số phút định mức không hợp lệ.".to_owned());
    };
    let rounded = decimal.round(0);
    if rounded != decimal || rounded <= Decimal::from(0) {
        return Err("Số phút định mức phải là số nguyên dương.".to_owned());
    }

    rounded
        .to_i64()
        .and_then(|value| i16::try_from(value).ok())
        .ok_or_else(|| "Số phút định mức vượt quá giới hạn.".to_owned())
}
