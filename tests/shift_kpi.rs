use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::date;

use app::models::{CheckpointType, ShiftType, TripKind};
use app::support::km::{
    Crew, Handover, Km, Leg, LegSpan, Mark, OutsideKm, ShiftDriver, ShiftKpi, ShiftTrip, ShiftWindow, ShiftWork,
    TripRun, VehicleUse, WaitWindow, trip_legs,
};

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn driver(driver_id: u64, shift_id: u64) -> ShiftDriver {
    ShiftDriver {
        driver_id,
        shift_id: Some(shift_id),
    }
}

fn shift_window(shift_id: u64, started_at: &str, ended_at: Option<&str>, as_of: &str) -> ShiftWindow {
    ShiftWindow {
        shift_id,
        started_at: at(started_at),
        ended_at: ended_at.map(at),
        as_of: at(as_of),
    }
}

fn vehicle(start_km: Option<i64>, end_km: Option<i64>) -> VehicleUse {
    VehicleUse {
        start_km: start_km.map(km),
        end_km: end_km.map(km),
    }
}

#[test]
fn reclaiming_a_trip_in_a_later_shift_credits_each_shift_only_its_own_legs() {
    let a_shift1 = driver(1, 1);
    let b_shift2 = driver(2, 2);
    let a_shift3 = driver(1, 3);

    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            Mark {
                kind: CheckpointType::Started,
                at: at("2026-10-21T08:00:00+07:00"),
                km: Some(km(1_000)),
            },
            Mark {
                kind: CheckpointType::ArrivedPickup,
                at: at("2026-10-21T08:30:00+07:00"),
                km: Some(km(1_020)),
            },
            Mark {
                kind: CheckpointType::Completed,
                at: at("2026-10-21T16:00:00+07:00"),
                km: Some(km(1_090)),
            },
            Mark {
                kind: CheckpointType::End,
                at: at("2026-10-21T17:00:00+07:00"),
                km: Some(km(1_100)),
            },
        ],
        crew: Crew::CompanyVehicle {
            first: a_shift1,
            handovers: vec![
                Handover {
                    at: at("2026-10-21T10:00:00+07:00"),
                    km: Some(km(1_040)),
                    to: Some(b_shift2),
                },
                Handover {
                    at: at("2026-10-21T14:00:00+07:00"),
                    km: Some(km(1_070)),
                    to: Some(a_shift3),
                },
            ],
        },
    })
    .expect("valid trip");

    let trips = [ShiftTrip {
        trip_id: 1,
        legs,
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![3],
    }];

    let kpi1 = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T10:30:00+07:00"),
            "2026-10-21T10:30:00+07:00",
        ),
        &trips,
        &[vehicle(Some(1_000), Some(1_040))],
        0,
    );
    let kpi2 = ShiftKpi::new(
        &shift_window(
            2,
            "2026-10-21T10:00:00+07:00",
            Some("2026-10-21T14:30:00+07:00"),
            "2026-10-21T14:30:00+07:00",
        ),
        &trips,
        &[vehicle(Some(1_040), Some(1_070))],
        0,
    );
    let kpi3 = ShiftKpi::new(
        &shift_window(
            3,
            "2026-10-21T14:00:00+07:00",
            Some("2026-10-21T18:00:00+07:00"),
            "2026-10-21T18:00:00+07:00",
        ),
        &trips,
        &[vehicle(Some(1_070), Some(1_100))],
        0,
    );

    assert_eq!(
        kpi1.in_trips,
        Km {
            loaded: km(20),
            empty: km(20)
        }
    );
    assert_eq!(
        kpi2.in_trips,
        Km {
            loaded: km(30),
            empty: km(0)
        }
    );
    assert_eq!(
        kpi3.in_trips,
        Km {
            loaded: km(20),
            empty: km(10)
        }
    );
    assert_eq!(
        kpi1.in_trips.total() + kpi2.in_trips.total() + kpi3.in_trips.total(),
        km(100)
    );
}

#[test]
fn reclaiming_the_same_trip_by_the_same_driver_across_shifts_does_not_double_count() {
    let a_shift1 = driver(1, 1);
    let b_shift2 = driver(2, 2);
    let a_shift3 = driver(1, 3);

    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            Mark {
                kind: CheckpointType::Started,
                at: at("2026-10-21T08:00:00+07:00"),
                km: Some(km(2_000)),
            },
            Mark {
                kind: CheckpointType::ArrivedPickup,
                at: at("2026-10-21T08:10:00+07:00"),
                km: Some(km(2_000)),
            },
            Mark {
                kind: CheckpointType::Completed,
                at: at("2026-10-21T16:00:00+07:00"),
                km: Some(km(2_050)),
            },
            Mark {
                kind: CheckpointType::End,
                at: at("2026-10-21T16:00:00+07:00"),
                km: Some(km(2_050)),
            },
        ],
        crew: Crew::CompanyVehicle {
            first: a_shift1,
            handovers: vec![
                Handover {
                    at: at("2026-10-21T10:00:00+07:00"),
                    km: Some(km(2_020)),
                    to: Some(b_shift2),
                },
                Handover {
                    at: at("2026-10-21T14:00:00+07:00"),
                    km: Some(km(2_045)),
                    to: Some(a_shift3),
                },
            ],
        },
    })
    .expect("valid trip");

    let trips = [ShiftTrip {
        trip_id: 2,
        legs,
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![3],
    }];

    let kpi1 = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &trips,
        &[vehicle(Some(2_000), Some(2_020))],
        0,
    );
    let kpi3 = ShiftKpi::new(
        &shift_window(
            3,
            "2026-10-21T14:00:00+07:00",
            Some("2026-10-21T20:00:00+07:00"),
            "2026-10-21T20:00:00+07:00",
        ),
        &trips,
        &[vehicle(Some(2_045), Some(2_050))],
        0,
    );

    assert_eq!(kpi1.in_trips.total(), km(20));
    assert_eq!(kpi3.in_trips.total(), km(5));
    assert_eq!(kpi1.in_trips.total() + kpi3.in_trips.total(), km(25));
}

#[test]
fn a_new_shift_does_not_inherit_km_from_a_previous_shift() {
    let old_trip = ShiftTrip {
        trip_id: 1,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(1_000)),
            end_km: Some(km(1_100)),
            loaded_km: km(80),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };

    let empty_new_shift = ShiftKpi::new(
        &shift_window(2, "2026-10-22T08:00:00+07:00", None, "2026-10-22T09:00:00+07:00"),
        &[old_trip],
        &[],
        0,
    );
    assert_eq!(empty_new_shift.in_trips.total(), km(0));
    assert_eq!(empty_new_shift.km().total(), km(0));
    assert_eq!(empty_new_shift.trips, 0);

    let new_trip = ShiftTrip {
        trip_id: 2,
        legs: vec![Leg {
            driver: Some(driver(1, 2)),
            start_km: Some(km(2_000)),
            end_km: Some(km(2_050)),
            loaded_km: km(50),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![2],
    };
    let active_new_shift = ShiftKpi::new(
        &shift_window(
            2,
            "2026-10-22T08:00:00+07:00",
            Some("2026-10-22T15:00:00+07:00"),
            "2026-10-22T15:00:00+07:00",
        ),
        &[new_trip],
        &[vehicle(Some(2_000), Some(2_050))],
        0,
    );
    assert_eq!(
        active_new_shift.km(),
        Km {
            loaded: km(50),
            empty: km(0)
        }
    );
}

#[test]
fn hired_vehicle_trips_are_excluded_from_shift_kpi() {
    let hired_legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            Mark {
                kind: CheckpointType::Started,
                at: at("2026-10-21T08:00:00+07:00"),
                km: Some(km(100_010)),
            },
            Mark {
                kind: CheckpointType::Completed,
                at: at("2026-10-21T10:00:00+07:00"),
                km: Some(km(100_080)),
            },
        ],
        crew: Crew::HiredVehicle,
    })
    .expect("valid hired vehicle trip");

    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &[ShiftTrip {
            trip_id: 99,
            legs: hired_legs,
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![],
        }],
        &[],
        0,
    );

    assert_eq!(kpi.in_trips, Km::default());
    assert_eq!(kpi.outside, OutsideKm::Known(km(0)));
    assert_eq!(kpi.trips, 0);
    assert_eq!(kpi.km(), Km::default());
}

#[test]
fn deadhead_after_last_trip_is_counted_as_outside_empty_km() {
    let trip = ShiftTrip {
        trip_id: 1,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(10_000)),
            end_km: Some(km(10_050)),
            loaded_km: km(40),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };

    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &[trip],
        &[vehicle(Some(10_000), Some(10_080))],
        0,
    );

    assert_eq!(kpi.outside, OutsideKm::Known(km(30)));
    assert_eq!(
        kpi.km(),
        Km {
            loaded: km(40),
            empty: km(40)
        }
    );
    assert_eq!(kpi.km().total(), km(80));
}

#[test]
fn switching_vehicles_mid_shift_sums_odometer_across_all_vehicles() {
    let trips = [
        ShiftTrip {
            trip_id: 1,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(10_000)),
                end_km: Some(km(10_050)),
                loaded_km: km(40),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![1],
        },
        ShiftTrip {
            trip_id: 2,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(50_000)),
                end_km: Some(km(50_080)),
                loaded_km: km(70),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![1],
        },
    ];

    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T18:00:00+07:00"),
            "2026-10-21T18:00:00+07:00",
        ),
        &trips,
        &[vehicle(Some(10_000), Some(10_070)), vehicle(Some(50_000), Some(50_100))],
        0,
    );

    assert_eq!(kpi.outside, OutsideKm::Known(km(40)));
    assert_eq!(
        kpi.km(),
        Km {
            loaded: km(110),
            empty: km(60)
        }
    );
    assert_eq!(kpi.km().total(), km(170));
}

#[test]
fn missing_vehicle_return_km_or_missing_vehicles_returns_unknown_outside_km() {
    let trip = ShiftTrip {
        trip_id: 1,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(10_000)),
            end_km: Some(km(10_050)),
            loaded_km: km(40),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };

    let unreturned = ShiftKpi::new(
        &shift_window(1, "2026-10-21T08:00:00+07:00", None, "2026-10-21T12:00:00+07:00"),
        &[trip],
        &[vehicle(Some(10_000), None)],
        0,
    );
    assert_eq!(unreturned.outside, OutsideKm::Unknown);
    assert_eq!(unreturned.km().total(), km(50));

    let legacy_trip = ShiftTrip {
        trip_id: 2,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(10_000)),
            end_km: Some(km(10_050)),
            loaded_km: km(40),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };
    let no_vehicle_records = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &[legacy_trip],
        &[],
        0,
    );
    assert_eq!(no_vehicle_records.outside, OutsideKm::Unknown);
    assert_eq!(no_vehicle_records.km().total(), km(50));
}

#[test]
fn legs_exceeding_odometer_reports_excess_without_subtracting_from_legs() {
    let trip = ShiftTrip {
        trip_id: 1,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(1_000)),
            end_km: Some(km(1_140)),
            loaded_km: km(100),
        }],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };

    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &[trip],
        &[vehicle(Some(1_000), Some(1_100))],
        0,
    );

    assert_eq!(kpi.outside, OutsideKm::LegsExceedOdometer(km(40)));
    assert_eq!(kpi.km().total(), km(140));
}

#[test]
fn shift_kpi_combines_completed_cancelled_and_outside_km() {
    let trips = [
        ShiftTrip {
            trip_id: 1,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(10_000)),
                end_km: Some(km(10_200)),
                loaded_km: km(120),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![1],
        },
        ShiftTrip {
            trip_id: 2,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(10_200)),
                end_km: Some(km(10_240)),
                loaded_km: km(30),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![],
        },
    ];

    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T18:00:00+07:00"),
            "2026-10-21T18:00:00+07:00",
        ),
        &trips,
        &[vehicle(Some(10_000), Some(10_255))],
        0,
    );

    assert_eq!(kpi.outside, OutsideKm::Known(km(15)));
    assert_eq!(
        kpi.km(),
        Km {
            loaded: km(150),
            empty: km(105)
        }
    );
    assert_eq!(kpi.km().total(), km(255));
}

#[test]
fn counts_distinct_trips_and_delivered_stops_per_shift() {
    let shared_trip = ShiftTrip {
        trip_id: 1,
        legs: vec![
            Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_050)),
                loaded_km: km(40),
            },
            Leg {
                driver: Some(driver(2, 2)),
                start_km: Some(km(1_050)),
                end_km: Some(km(1_100)),
                loaded_km: km(50),
            },
        ],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1, 2],
    };

    let kpi_a = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T14:00:00+07:00"),
            "2026-10-21T14:00:00+07:00",
        ),
        std::slice::from_ref(&shared_trip),
        &[vehicle(Some(1_000), Some(1_050))],
        0,
    );
    let kpi_b = ShiftKpi::new(
        &shift_window(
            2,
            "2026-10-21T14:00:00+07:00",
            Some("2026-10-21T20:00:00+07:00"),
            "2026-10-21T20:00:00+07:00",
        ),
        std::slice::from_ref(&shared_trip),
        &[vehicle(Some(1_050), Some(1_100))],
        0,
    );
    assert_eq!(kpi_a.trips, 1);
    assert_eq!(kpi_a.delivered_stops, 1);
    assert_eq!(kpi_b.trips, 1);
    assert_eq!(kpi_b.delivered_stops, 1);

    let repeat_in_same_shift = ShiftTrip {
        trip_id: 2,
        legs: vec![
            Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_020)),
                loaded_km: km(10),
            },
            Leg {
                driver: Some(driver(2, 2)),
                start_km: Some(km(1_020)),
                end_km: Some(km(1_045)),
                loaded_km: km(25),
            },
            Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_045)),
                end_km: Some(km(1_050)),
                loaded_km: km(5),
            },
        ],
        leg_spans: vec![],
        wait_windows: vec![],
        delivered_in_shifts: vec![1],
    };
    let kpi_repeat = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T16:00:00+07:00"),
            "2026-10-21T16:00:00+07:00",
        ),
        &[repeat_in_same_shift],
        &[vehicle(Some(1_000), Some(1_025))],
        0,
    );
    assert_eq!(kpi_repeat.trips, 1);

    let cancelled_and_empty = [
        ShiftTrip {
            trip_id: 10,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_100)),
                loaded_km: km(80),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![1],
        },
        ShiftTrip {
            trip_id: 11,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_100)),
                end_km: Some(km(1_140)),
                loaded_km: km(0),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![],
        },
        ShiftTrip {
            trip_id: 12,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_140)),
                end_km: Some(km(1_178)),
                loaded_km: km(0),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![],
        },
    ];
    let kpi_three = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T20:00:00+07:00"),
            "2026-10-21T20:00:00+07:00",
        ),
        &cancelled_and_empty,
        &[vehicle(Some(1_000), Some(1_178))],
        0,
    );
    assert_eq!(kpi_three.trips, 3);
}

#[test]
fn classifies_shift_work_hours_and_credits_in_vietnam_timezone() {
    let full = ShiftWork::classify(&shift_window(
        1,
        "2026-10-21T08:00:00+07:00",
        Some("2026-10-22T06:00:00+07:00"),
        "2026-10-22T06:00:00+07:00",
    ));
    assert_eq!(
        full,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 720,
            night_minutes: 600,
            credit: Some(ShiftType::Full),
        }
    );
    assert_eq!(full.credit_value(), dec("1.0"));

    let after_midnight = ShiftWork::classify(&shift_window(
        2,
        "2026-10-22T01:30:00+07:00",
        Some("2026-10-22T08:00:00+07:00"),
        "2026-10-22T08:00:00+07:00",
    ));
    assert_eq!(
        after_midnight,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 0,
            night_minutes: 390,
            credit: Some(ShiftType::NightHalf),
        }
    );
    assert_eq!(after_midnight.credit_value(), dec("0.5"));

    let early_morning = ShiftWork::classify(&shift_window(
        3,
        "2026-10-21T06:30:00+07:00",
        Some("2026-10-21T14:30:00+07:00"),
        "2026-10-21T14:30:00+07:00",
    ));
    assert_eq!(
        early_morning,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 390,
            night_minutes: 0,
            credit: Some(ShiftType::MorningHalf),
        }
    );
    assert_eq!(early_morning.credit_value(), dec("0.5"));

    let short_closed = ShiftWork::classify(&shift_window(
        4,
        "2026-10-21T16:00:00+07:00",
        Some("2026-10-21T23:00:00+07:00"),
        "2026-10-21T23:00:00+07:00",
    ));
    assert_eq!(
        short_closed,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 240,
            night_minutes: 180,
            credit: None,
        }
    );
    assert_eq!(short_closed.credit_value(), km(0));

    let open_shift = ShiftWork::classify(&shift_window(
        5,
        "2026-10-21T08:00:00+07:00",
        None,
        "2026-10-21T11:00:00+07:00",
    ));
    assert_eq!(
        open_shift,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 180,
            night_minutes: 0,
            credit: Some(ShiftType::MorningHalf),
        }
    );
    assert_eq!(open_shift.credit_value(), dec("0.5"));
}

#[test]
fn calculates_warehouse_waiting_minutes_for_single_and_overnight_handover_trips() {
    let single_driver_trip = ShiftTrip {
        trip_id: 1,
        legs: vec![Leg {
            driver: Some(driver(1, 1)),
            start_km: Some(km(1_000)),
            end_km: Some(km(1_050)),
            loaded_km: km(40),
        }],
        leg_spans: vec![LegSpan {
            shift_id: 1,
            started_at: at("2026-10-21T08:00:00+07:00"),
            ended_at: at("2026-10-21T10:10:00+07:00"),
        }],
        wait_windows: vec![
            WaitWindow {
                from: at("2026-10-21T08:00:00+07:00"),
                to: at("2026-10-21T08:40:00+07:00"),
            },
            WaitWindow {
                from: at("2026-10-21T09:20:00+07:00"),
                to: at("2026-10-21T10:10:00+07:00"),
            },
        ],
        delivered_in_shifts: vec![1],
    };

    let kpi_single = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T15:00:00+07:00"),
            "2026-10-21T15:00:00+07:00",
        ),
        &[single_driver_trip],
        &[vehicle(Some(1_000), Some(1_050))],
        0,
    );
    assert_eq!(kpi_single.waiting_minutes, 90);

    let overnight_handover_trip = ShiftTrip {
        trip_id: 2436,
        legs: vec![
            Leg {
                driver: Some(driver(1, 101)),
                start_km: Some(km(10_000)),
                end_km: Some(km(10_060)),
                loaded_km: km(40),
            },
            Leg {
                driver: Some(driver(2, 102)),
                start_km: Some(km(10_060)),
                end_km: Some(km(10_060)),
                loaded_km: km(0),
            },
        ],
        leg_spans: vec![
            LegSpan {
                shift_id: 101,
                started_at: at("2026-11-28T21:29:00+07:00"),
                ended_at: at("2026-11-29T05:31:00+07:00"),
            },
            LegSpan {
                shift_id: 102,
                started_at: at("2026-11-29T08:26:00+07:00"),
                ended_at: at("2026-11-29T14:10:00+07:00"),
            },
        ],
        wait_windows: vec![
            WaitWindow {
                from: at("2026-11-28T21:29:00+07:00"),
                to: at("2026-11-28T22:49:00+07:00"),
            },
            WaitWindow {
                from: at("2026-11-28T23:54:00+07:00"),
                to: at("2026-11-29T14:10:00+07:00"),
            },
        ],
        delivered_in_shifts: vec![102],
    };

    let kpi_thao = ShiftKpi::new(
        &shift_window(
            101,
            "2026-11-28T20:00:00+07:00",
            Some("2026-11-29T06:00:00+07:00"),
            "2026-11-29T06:00:00+07:00",
        ),
        std::slice::from_ref(&overnight_handover_trip),
        &[vehicle(Some(10_000), Some(10_060))],
        0,
    );
    let kpi_nam = ShiftKpi::new(
        &shift_window(
            102,
            "2026-11-29T08:00:00+07:00",
            Some("2026-11-29T16:00:00+07:00"),
            "2026-11-29T16:00:00+07:00",
        ),
        std::slice::from_ref(&overnight_handover_trip),
        &[vehicle(Some(10_060), Some(10_060))],
        0,
    );

    assert_eq!(kpi_thao.waiting_minutes, 417);
    assert_eq!(kpi_nam.waiting_minutes, 344);
}

#[test]
fn preserves_km_reports_count_on_shift_kpi() {
    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T16:00:00+07:00"),
            "2026-10-21T16:00:00+07:00",
        ),
        &[],
        &[],
        2,
    );

    assert_eq!(kpi.km_reports, 2);
}

#[test]
fn legacy_trip_stats_and_auto_end_shift_datasets_match_expected_totals() {
    // TripStatsTest: completed 150/100/50 + cancelled 100/0/100 = 250/100/150
    let stats_kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T18:00:00+07:00"),
            "2026-10-21T18:00:00+07:00",
        ),
        &[
            ShiftTrip {
                trip_id: 1,
                legs: vec![Leg {
                    driver: Some(driver(1, 1)),
                    start_km: Some(km(10_000)),
                    end_km: Some(km(10_150)),
                    loaded_km: km(100),
                }],
                leg_spans: vec![],
                wait_windows: vec![],
                delivered_in_shifts: vec![1],
            },
            ShiftTrip {
                trip_id: 2,
                legs: vec![Leg {
                    driver: Some(driver(1, 1)),
                    start_km: Some(km(10_150)),
                    end_km: Some(km(10_250)),
                    loaded_km: km(0),
                }],
                leg_spans: vec![],
                wait_windows: vec![],
                delivered_in_shifts: vec![],
            },
        ],
        &[vehicle(Some(10_000), Some(10_250))],
        0,
    );
    assert_eq!(stats_kpi.trips, 2);
    assert_eq!(
        stats_kpi.km(),
        Km {
            loaded: km(100),
            empty: km(150)
        }
    );
    assert_eq!(stats_kpi.km().total(), km(250));

    // AutoEndDriverShiftsCommandTest: 1.000 -> 1.080 = 80
    let auto_end_kpi = ShiftKpi::new(
        &shift_window(
            2,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T17:00:00+07:00"),
            "2026-10-21T17:00:00+07:00",
        ),
        &[ShiftTrip {
            trip_id: 3,
            legs: vec![Leg {
                driver: Some(driver(1, 2)),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_080)),
                loaded_km: km(60),
            }],
            leg_spans: vec![],
            wait_windows: vec![],
            delivered_in_shifts: vec![2],
        }],
        &[vehicle(Some(1_000), Some(1_080))],
        0,
    );
    assert_eq!(auto_end_kpi.km().total(), km(80));
}

#[test]
fn open_shift_caps_effective_end_at_eight_am_next_day_and_picks_larger_window() {
    let past_next_morning = ShiftWork::classify(&shift_window(
        1,
        "2026-10-21T20:00:00+07:00",
        None,
        "2026-10-22T12:00:00+07:00",
    ));
    assert_eq!(
        past_next_morning,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 0,
            night_minutes: 720,
            credit: Some(ShiftType::NightHalf),
        }
    );

    let open_night = ShiftWork::classify(&shift_window(
        2,
        "2026-10-21T20:00:00+07:00",
        None,
        "2026-10-21T22:00:00+07:00",
    ));
    assert_eq!(
        open_night,
        ShiftWork {
            work_date: date(2026, 10, 21),
            day_minutes: 0,
            night_minutes: 120,
            credit: Some(ShiftType::NightHalf),
        }
    );
}

#[test]
fn classify_handles_min_and_max_timestamps_without_panicking() {
    let min_open = ShiftWork::classify(&ShiftWindow {
        shift_id: 1,
        started_at: Timestamp::MIN,
        ended_at: None,
        as_of: Timestamp::MAX,
    });
    assert!(min_open.credit.is_some());

    let min_to_max = ShiftWork::classify(&ShiftWindow {
        shift_id: 2,
        started_at: Timestamp::MIN,
        ended_at: Some(Timestamp::MAX),
        as_of: Timestamp::MAX,
    });
    assert_eq!(min_to_max.work_date, min_open.work_date);

    let max_open = ShiftWork::classify(&ShiftWindow {
        shift_id: 3,
        started_at: Timestamp::MAX,
        ended_at: None,
        as_of: Timestamp::MAX,
    });
    assert_eq!(max_open.day_minutes, 0);
    assert_eq!(max_open.night_minutes, 0);
    assert_eq!(max_open.credit, Some(ShiftType::MorningHalf));

    let max_closed = ShiftWork::classify(&ShiftWindow {
        shift_id: 4,
        started_at: Timestamp::MAX,
        ended_at: Some(Timestamp::MAX),
        as_of: Timestamp::MAX,
    });
    assert_eq!(max_closed.day_minutes, 0);
    assert_eq!(max_closed.night_minutes, 0);
    assert_eq!(max_closed.credit, None);
}

#[test]
fn waiting_minutes_saturates_instead_of_overflowing_on_extreme_spans() {
    let kpi = ShiftKpi::new(
        &shift_window(
            1,
            "2026-10-21T08:00:00+07:00",
            Some("2026-10-21T16:00:00+07:00"),
            "2026-10-21T16:00:00+07:00",
        ),
        &[ShiftTrip {
            trip_id: 1,
            legs: vec![Leg {
                driver: Some(driver(1, 1)),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_050)),
                loaded_km: km(40),
            }],
            leg_spans: vec![
                LegSpan {
                    shift_id: 1,
                    started_at: Timestamp::MIN,
                    ended_at: Timestamp::MAX,
                },
                LegSpan {
                    shift_id: 1,
                    started_at: Timestamp::MIN,
                    ended_at: Timestamp::MAX,
                },
            ],
            wait_windows: vec![WaitWindow {
                from: Timestamp::MIN,
                to: Timestamp::MAX,
            }],
            delivered_in_shifts: vec![1],
        }],
        &[vehicle(Some(1_000), Some(1_050))],
        0,
    );

    assert_eq!(kpi.waiting_minutes, u32::MAX);
}
