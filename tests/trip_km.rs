use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use app::models::{CheckpointType, TripKind};
use app::support::km::{Crew, Handover, KmError, Leg, Mark, ShiftDriver, TripRun, total_km, trip_legs};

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

fn mark(kind: CheckpointType, time: &str, reading: Option<Decimal>) -> Mark {
    Mark {
        kind,
        at: at(time),
        km: reading,
    }
}

fn handover(time: &str, reading: Option<Decimal>, to: Option<ShiftDriver>) -> Handover {
    Handover {
        at: at(time),
        km: reading,
        to,
    }
}

#[test]
fn a_trip_without_handovers_produces_one_leg() {
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(10_010)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(10_090))),
            mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(10_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(
        legs,
        vec![Leg {
            driver: Some(driver(1, 10)),
            start_km: Some(km(10_000)),
            end_km: Some(km(10_100)),
            loaded_km: km(80),
        }]
    );
    let summary = total_km(&legs);
    assert_eq!(summary.total(), km(100));
    assert_eq!(summary.loaded, km(80));
    assert_eq!(summary.empty, km(20));
}

#[test]
fn a_single_handover_splits_the_trip_into_two_connected_legs() {
    let driver_a = driver(1, 10);
    let driver_b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(1_020)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T11:00:00+07:00", Some(km(1_090))),
            mark(CheckpointType::End, "2026-10-21T11:30:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver_a,
            handovers: vec![handover("2026-10-21T09:30:00+07:00", Some(km(1_040)), Some(driver_b))],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(
        legs,
        vec![
            Leg {
                driver: Some(driver_a),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_040)),
                loaded_km: km(20),
            },
            Leg {
                driver: Some(driver_b),
                start_km: Some(km(1_040)),
                end_km: Some(km(1_100)),
                loaded_km: km(50),
            },
        ]
    );
    assert_eq!(legs[0].km().total(), km(40));
    assert_eq!(legs[0].km().empty, km(20));
    assert_eq!(legs[1].km().total(), km(60));
    assert_eq!(legs[1].km().empty, km(10));

    let summary = total_km(&legs);
    assert_eq!(summary.total(), km(100));
    assert_eq!(summary.loaded, km(70));
    assert_eq!(summary.empty, km(30));
}

#[test]
fn five_handovers_split_loaded_and_empty_km_across_six_legs() {
    let a = driver(1, 11);
    let b = driver(2, 12);
    let c = driver(3, 13);
    let d = driver(4, 14);
    let e = driver(5, 15);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T06:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T06:20:00+07:00",
                Some(km(1_010)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(1_150))),
            mark(CheckpointType::End, "2026-10-21T13:00:00+07:00", Some(km(1_300))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T07:00:00+07:00", Some(km(1_050)), Some(b)),
                handover("2026-10-21T08:00:00+07:00", Some(km(1_100)), Some(c)),
                handover("2026-10-21T11:00:00+07:00", Some(km(1_200)), Some(a)),
                handover("2026-10-21T11:30:00+07:00", Some(km(1_230)), Some(d)),
                handover("2026-10-21T12:00:00+07:00", Some(km(1_260)), Some(e)),
            ],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    let totals: Vec<Decimal> = legs.iter().map(|leg| leg.km().total()).collect();
    let loaded: Vec<Decimal> = legs.iter().map(|leg| leg.loaded_km.clone()).collect();
    assert_eq!(totals, vec![km(50), km(50), km(100), km(30), km(30), km(40)]);
    assert_eq!(loaded, vec![km(40), km(50), km(50), km(0), km(0), km(0)]);

    let summary = total_km(&legs);
    assert_eq!(summary.total(), km(300));
    assert_eq!(summary.loaded, km(140));
    assert_eq!(summary.empty, km(160));
}

#[test]
fn editing_handover_km_recalculates_adjacent_legs_without_changing_trip_total() {
    let a = driver(1, 11);
    let b = driver(2, 12);
    let c = driver(3, 13);
    let d = driver(4, 14);
    let e = driver(5, 15);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T06:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T06:20:00+07:00",
                Some(km(1_010)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(1_150))),
            mark(CheckpointType::End, "2026-10-21T13:00:00+07:00", Some(km(1_300))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T07:00:00+07:00", Some(km(1_050)), Some(b)),
                handover("2026-10-21T08:00:00+07:00", Some(km(1_105)), Some(c)),
                handover("2026-10-21T11:00:00+07:00", Some(km(1_200)), Some(a)),
                handover("2026-10-21T11:30:00+07:00", Some(km(1_230)), Some(d)),
                handover("2026-10-21T12:00:00+07:00", Some(km(1_260)), Some(e)),
            ],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs[1].km().total(), km(55));
    assert_eq!(legs[1].loaded_km, km(55));
    assert_eq!(legs[2].km().total(), km(95));
    assert_eq!(legs[2].loaded_km, km(45));
    assert_eq!(total_km(&legs).total(), km(300));
}

#[test]
fn tenths_of_a_kilometer_stay_exact() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Empty,
        delivery_stops: 0,
        marks: vec![
            mark(
                CheckpointType::Started,
                "2026-10-21T08:00:00+07:00",
                Some(dec("1000.1")),
            ),
            mark(CheckpointType::End, "2026-10-21T09:00:00+07:00", Some(dec("1000.6"))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T08:30:00+07:00", Some(dec("1000.3")), Some(b))],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs[0].km().total(), dec("0.2"));
    assert_eq!(legs[1].km().total(), dec("0.3"));
    assert_eq!(total_km(&legs).total(), dec("0.5"));
}

#[test]
fn handing_over_to_the_same_driver_and_shift_does_not_open_a_new_leg() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T09:00:00+07:00",
                Some(km(100_050)),
            ),
            mark(CheckpointType::End, "2026-10-21T14:00:00+07:00", Some(km(100_140))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T10:00:00+07:00", Some(km(100_100)), Some(b)),
                handover("2026-10-21T11:00:00+07:00", Some(km(100_110)), Some(a)),
                handover("2026-10-21T12:00:00+07:00", Some(km(100_120)), Some(b)),
                handover("2026-10-21T13:00:00+07:00", Some(km(100_130)), Some(b)),
            ],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs.len(), 4);
    assert_eq!(
        legs.iter().map(|leg| leg.km().total()).collect::<Vec<_>>(),
        vec![km(100), km(10), km(10), km(20)]
    );
    assert_eq!(
        legs.iter().map(|leg| leg.loaded_km.clone()).collect::<Vec<_>>(),
        vec![km(50), km(10), km(10), km(20)]
    );

    let a_km = total_km(legs.iter().filter(|leg| leg.driver == Some(a)));
    let b_km = total_km(legs.iter().filter(|leg| leg.driver == Some(b)));
    assert_eq!(a_km.total(), km(110));
    assert_eq!(a_km.loaded, km(60));
    assert_eq!(a_km.empty, km(50));
    assert_eq!(b_km.total(), km(30));
    assert_eq!(b_km.loaded, km(30));
    assert_eq!(total_km(&legs).total(), km(140));
}

#[test]
fn reclaiming_the_same_trip_in_a_later_shift_creates_a_new_leg() {
    let a_shift1 = driver(1, 1);
    let b_shift2 = driver(2, 2);
    let a_shift3 = driver(1, 3);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(1_020)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T16:00:00+07:00", Some(km(1_090))),
            mark(CheckpointType::End, "2026-10-21T17:00:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: a_shift1,
            handovers: vec![
                handover("2026-10-21T10:00:00+07:00", Some(km(1_040)), Some(b_shift2)),
                handover("2026-10-21T14:00:00+07:00", Some(km(1_070)), Some(a_shift3)),
            ],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(
        legs,
        vec![
            Leg {
                driver: Some(a_shift1),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_040)),
                loaded_km: km(20),
            },
            Leg {
                driver: Some(b_shift2),
                start_km: Some(km(1_040)),
                end_km: Some(km(1_070)),
                loaded_km: km(30),
            },
            Leg {
                driver: Some(a_shift3),
                start_km: Some(km(1_070)),
                end_km: Some(km(1_100)),
                loaded_km: km(20),
            },
        ]
    );
    let summary = total_km(&legs);
    assert_eq!(summary.total(), km(100));
    assert_eq!(summary.loaded, km(70));
}

#[test]
fn multiple_pickup_stops_start_loaded_km_at_the_first_pickup() {
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:20:00+07:00",
                Some(km(1_020)),
            ),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:40:00+07:00",
                Some(km(1_035)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(1_090))),
            mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    };

    let summary = total_km(&trip_legs(&run).expect("valid trip"));

    assert_eq!(summary.loaded, km(70));
    assert_eq!(summary.empty, km(30));
}

#[test]
fn two_delivery_stops_with_a_handover_split_loaded_km_across_both_legs() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 2,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T09:00:00+07:00",
                Some(km(100_050)),
            ),
            mark(
                CheckpointType::Completed,
                "2026-10-21T10:00:00+07:00",
                Some(km(100_100)),
            ),
            mark(
                CheckpointType::Completed,
                "2026-10-21T13:00:00+07:00",
                Some(km(100_180)),
            ),
            mark(CheckpointType::End, "2026-10-21T14:00:00+07:00", Some(km(100_200))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T11:30:00+07:00", Some(km(100_150)), Some(b))],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs[0].km().total(), km(150));
    assert_eq!(legs[0].loaded_km, km(100));
    assert_eq!(legs[0].km().empty, km(50));
    assert_eq!(legs[1].km().total(), km(50));
    assert_eq!(legs[1].loaded_km, km(30));
    assert_eq!(legs[1].km().empty, km(20));
}

#[test]
fn partial_deliveries_keep_the_truck_loaded_until_every_stop_completes() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let partial = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 2,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(610))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:30:00+07:00",
                    Some(km(635)),
                ),
                mark(CheckpointType::Completed, "2026-10-21T09:30:00+07:00", Some(km(670))),
            ],
            crew: Crew::CompanyVehicle {
                first: a,
                handovers: vec![handover("2026-10-21T10:30:00+07:00", Some(km(718)), Some(b))],
            },
        })
        .expect("valid partial trip"),
    );
    assert_eq!(partial.loaded, km(83));

    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 2,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(610))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(635)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T09:30:00+07:00", Some(km(670))),
            mark(CheckpointType::Completed, "2026-10-21T11:00:00+07:00", Some(km(724))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T10:30:00+07:00", Some(km(718)), Some(b))],
        },
    })
    .expect("valid completed trip");

    assert_eq!(legs[0].loaded_km, km(83));
    assert_eq!(legs[1].loaded_km, km(6));
    assert_eq!(total_km(&legs).loaded, km(89));
}

#[test]
fn end_km_smaller_than_last_mark_uses_the_highest_recorded_km() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let c = driver(3, 30);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_660))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(100_680)),
            ),
            mark(
                CheckpointType::Completed,
                "2026-10-21T10:30:00+07:00",
                Some(km(100_700)),
            ),
            mark(CheckpointType::End, "2026-10-21T10:35:00+07:00", Some(km(100_690))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T08:35:00+07:00", Some(km(100_680)), Some(b)),
                handover("2026-10-21T09:30:00+07:00", Some(km(100_690)), Some(c)),
            ],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(
        legs.iter().map(|leg| leg.km().total()).collect::<Vec<_>>(),
        vec![km(20), km(10), km(10)]
    );
    assert_eq!(
        legs.iter().map(|leg| leg.loaded_km.clone()).collect::<Vec<_>>(),
        vec![km(0), km(10), km(10)]
    );
}

#[test]
fn an_in_progress_trip_calculates_provisional_km_at_each_step() {
    let steps = [
        (
            vec![mark(
                CheckpointType::Started,
                "2026-10-21T08:00:00+07:00",
                Some(km(10_000)),
            )],
            (0, 0, 0),
        ),
        (
            vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
            ],
            (20, 0, 20),
        ),
        (
            vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
                mark(
                    CheckpointType::LeftPickup,
                    "2026-10-21T08:40:00+07:00",
                    Some(km(10_025)),
                ),
            ],
            (25, 5, 20),
        ),
        (
            vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
                mark(
                    CheckpointType::LeftPickup,
                    "2026-10-21T08:40:00+07:00",
                    Some(km(10_025)),
                ),
                mark(
                    CheckpointType::ArrivedDelivery,
                    "2026-10-21T10:00:00+07:00",
                    Some(km(10_080)),
                ),
            ],
            (80, 60, 20),
        ),
        (
            vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
                mark(
                    CheckpointType::LeftPickup,
                    "2026-10-21T08:40:00+07:00",
                    Some(km(10_025)),
                ),
                mark(
                    CheckpointType::ArrivedDelivery,
                    "2026-10-21T10:00:00+07:00",
                    Some(km(10_080)),
                ),
                mark(CheckpointType::Completed, "2026-10-21T10:30:00+07:00", Some(km(10_085))),
            ],
            (85, 65, 20),
        ),
        (
            vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
                mark(
                    CheckpointType::LeftPickup,
                    "2026-10-21T08:40:00+07:00",
                    Some(km(10_025)),
                ),
                mark(
                    CheckpointType::ArrivedDelivery,
                    "2026-10-21T10:00:00+07:00",
                    Some(km(10_080)),
                ),
                mark(CheckpointType::Completed, "2026-10-21T10:30:00+07:00", Some(km(10_085))),
                mark(CheckpointType::End, "2026-10-21T11:00:00+07:00", Some(km(10_100))),
            ],
            (100, 65, 35),
        ),
    ];

    for (marks, (expected_total, expected_loaded, expected_empty)) in steps {
        let legs = trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks,
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid step");

        let summary = total_km(&legs);
        assert_eq!(summary.total(), km(expected_total));
        assert_eq!(summary.loaded, km(expected_loaded));
        assert_eq!(summary.empty, km(expected_empty));
    }

    let running_summary = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(10_020)),
                ),
                mark(
                    CheckpointType::ArrivedDelivery,
                    "2026-10-21T10:00:00+07:00",
                    Some(km(10_080)),
                ),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid running trip"),
    );
    assert_eq!(running_summary.total(), km(80));
    assert_eq!(running_summary.loaded, km(60));
    assert_eq!(running_summary.empty, km(20));
}

#[test]
fn a_just_started_trip_has_one_zero_km_leg() {
    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(
            CheckpointType::Started,
            "2026-10-21T08:00:00+07:00",
            Some(km(10_000)),
        )],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    })
    .expect("valid just-started trip");

    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0].km().total(), km(0));
}

#[test]
fn a_trip_cancelled_before_pickup_is_all_empty_km() {
    let summary = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
                mark(CheckpointType::Cancelled, "2026-10-21T08:30:00+07:00", Some(km(1_030))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid cancelled trip"),
    );

    assert_eq!(summary.total(), km(30));
    assert_eq!(summary.loaded, km(0));
    assert_eq!(summary.empty, km(30));
}

#[test]
fn a_trip_cancelled_after_pickup_counts_loaded_km_until_cancellation() {
    let summary = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(1_010)),
                ),
                mark(CheckpointType::Cancelled, "2026-10-21T09:00:00+07:00", Some(km(1_040))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid cancelled trip"),
    );

    assert_eq!(summary.total(), km(40));
    assert_eq!(summary.loaded, km(30));
    assert_eq!(summary.empty, km(10));
}

#[test]
fn a_trip_cancelled_after_completing_delivery_stops_loaded_km_at_completion() {
    let summary = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:20:00+07:00",
                    Some(km(1_010)),
                ),
                mark(CheckpointType::Completed, "2026-10-21T09:00:00+07:00", Some(km(1_040))),
                mark(CheckpointType::Cancelled, "2026-10-21T09:30:00+07:00", Some(km(1_060))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid cancelled trip"),
    );

    assert_eq!(summary.total(), km(60));
    assert_eq!(summary.loaded, km(30));
    assert_eq!(summary.empty, km(30));
}

#[test]
fn cancelling_before_start_produces_no_legs_and_no_error() {
    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(CheckpointType::Cancelled, "2026-10-21T08:00:00+07:00", None)],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    })
    .expect("cancelling before start is valid");

    assert!(legs.is_empty());
}

#[test]
fn an_empty_trip_is_always_empty_km_even_with_a_completed_mark() {
    let plain_empty = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Empty,
            delivery_stops: 0,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(292_069))),
                mark(CheckpointType::End, "2026-10-21T09:00:00+07:00", Some(km(292_107))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid empty trip"),
    );
    assert_eq!(plain_empty.total(), km(38));
    assert_eq!(plain_empty.loaded, km(0));
    assert_eq!(plain_empty.empty, km(38));

    let empty_with_completed = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Empty,
            delivery_stops: 0,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(90_070))),
                mark(CheckpointType::Completed, "2026-10-21T09:00:00+07:00", Some(km(90_100))),
                mark(CheckpointType::End, "2026-10-21T09:00:00+07:00", Some(km(90_100))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid empty trip with completed mark"),
    );
    assert_eq!(empty_with_completed.total(), km(30));
    assert_eq!(empty_with_completed.loaded, km(0));
    assert_eq!(empty_with_completed.empty, km(30));
}

#[test]
fn a_maintenance_trip_with_handover_produces_all_empty_legs() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let legs = trip_legs(&TripRun {
        kind: TripKind::Maintenance,
        delivery_stops: 0,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
            mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", Some(km(10_045))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:00:00+07:00", Some(km(10_020)), Some(b))],
        },
    })
    .expect("valid maintenance trip");

    assert_eq!(legs.len(), 2);
    assert_eq!(legs[0].km().total(), km(20));
    assert_eq!(legs[0].loaded_km, km(0));
    assert_eq!(legs[1].km().total(), km(25));
    assert_eq!(legs[1].loaded_km, km(0));
}

#[test]
fn a_hired_vehicle_trip_always_returns_one_blank_leg_with_zero_km() {
    let blank_marks = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", None),
            mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", None),
        ],
        crew: Crew::HiredVehicle,
    })
    .expect("hired vehicle without km is valid");

    let expected = vec![Leg {
        driver: None,
        start_km: None,
        end_km: None,
        loaded_km: km(0),
    }];
    assert_eq!(blank_marks, expected);
    assert_eq!(blank_marks[0].km().total(), km(0));

    let with_mark_kms = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::HiredVehicle,
    })
    .expect("hired vehicle ignores mark kms");
    assert_eq!(with_mark_kms, expected);

    let company_driver_on_hired_vehicle = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_010))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:00:00+07:00",
                Some(km(100_010)),
            ),
            mark(
                CheckpointType::Completed,
                "2026-10-21T10:00:00+07:00",
                Some(km(100_080)),
            ),
        ],
        crew: Crew::HiredVehicle,
    })
    .expect("company driver on hired vehicle produces blank leg");
    assert_eq!(company_driver_on_hired_vehicle, expected);
}

#[test]
fn missing_or_zero_start_km_returns_missing_start_km_error() {
    let missing_start = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(1_020)),
            ),
            mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    });
    assert_eq!(missing_start, Err(KmError::MissingStartKm));

    let zero_start = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(0)))],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    });
    assert_eq!(zero_start, Err(KmError::MissingStartKm));
}

#[test]
fn handover_without_km_returns_missing_handover_km_error() {
    let result = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(
            CheckpointType::Started,
            "2026-10-21T08:00:00+07:00",
            Some(km(50_000)),
        )],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![handover("2026-10-21T09:00:00+07:00", None, Some(driver(2, 20)))],
        },
    });

    assert_eq!(result, Err(KmError::MissingHandoverKm));
}

#[test]
fn end_or_cancel_without_km_returns_missing_end_km_error() {
    let ended_missing = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:15:00+07:00",
                Some(km(1_010)),
            ),
            mark(CheckpointType::End, "2026-10-21T09:00:00+07:00", None),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    });
    assert_eq!(ended_missing, Err(KmError::MissingEndKm));

    let cancelled_missing = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:15:00+07:00",
                Some(km(1_010)),
            ),
            mark(CheckpointType::Cancelled, "2026-10-21T09:00:00+07:00", None),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    });
    assert_eq!(cancelled_missing, Err(KmError::MissingEndKm));
}

#[test]
fn backwards_km_returns_km_went_backwards_error() {
    let result = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T09:00:00+07:00",
                Some(km(1_050)),
            ),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![handover(
                "2026-10-21T10:00:00+07:00",
                Some(km(1_040)),
                Some(driver(2, 20)),
            )],
        },
    });

    assert_eq!(
        result,
        Err(KmError::KmWentBackwards {
            from: km(1_050),
            to: km(1_040),
        })
    );
}

#[test]
fn marks_at_the_same_timestamp_sort_by_km_without_error() {
    let legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(CheckpointType::Completed, "2026-10-21T09:00:00+07:00", Some(km(1_021))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T09:00:00+07:00",
                Some(km(1_020)),
            ),
            mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", Some(km(1_030))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    })
    .expect("same-minute marks sort by km");

    let summary = total_km(&legs);
    assert_eq!(summary.total(), km(30));
    assert_eq!(summary.loaded, km(1));
}

#[test]
fn waiting_for_receiver_closes_the_first_leg_and_rejects_extra_km() {
    let a = driver(1, 10);
    let waiting_legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:30:00+07:00",
                Some(km(1_020)),
            ),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:30:00+07:00", Some(km(1_040)), None)],
        },
    })
    .expect("waiting for receiver is valid");

    assert_eq!(
        waiting_legs,
        vec![Leg {
            driver: Some(a),
            start_km: Some(km(1_000)),
            end_km: Some(km(1_040)),
            loaded_km: km(20),
        }]
    );

    let extra_km = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T10:00:00+07:00",
                Some(km(1_060)),
            ),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:30:00+07:00", Some(km(1_040)), None)],
        },
    });
    assert_eq!(
        extra_km,
        Err(KmError::NoReceiver {
            from: km(1_040),
            to: km(1_060),
        })
    );
}

#[test]
fn legacy_single_driver_trip_datasets_keep_exact_totals() {
    let cases = [
        (10_000, 10_010, 10_090, 10_090, 90, 80, 10),
        (30_000, 30_010, 30_060, 30_060, 60, 50, 10),
        (40_000, 40_010, 40_090, 40_090, 90, 80, 10),
        (100_000, 100_020, 100_100, 100_100, 100, 80, 20),
        (100_000, 100_020, 100_100, 100_120, 120, 80, 40),
        (50_000, 50_010, 50_080, 50_080, 80, 70, 10),
        (60_000, 60_015, 60_055, 60_055, 55, 40, 15),
        (20_000, 20_020, 20_090, 20_090, 90, 70, 20),
        (15_000, 15_005, 15_060, 15_100, 100, 55, 45),
    ];

    for (start, pickup, completed, end, expected_total, expected_loaded, expected_empty) in cases {
        let summary = total_km(
            &trip_legs(&TripRun {
                kind: TripKind::Cargo,
                delivery_stops: 1,
                marks: vec![
                    mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(start))),
                    mark(
                        CheckpointType::ArrivedPickup,
                        "2026-10-21T08:20:00+07:00",
                        Some(km(pickup)),
                    ),
                    mark(
                        CheckpointType::Completed,
                        "2026-10-21T10:00:00+07:00",
                        Some(km(completed)),
                    ),
                    mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(end))),
                ],
                crew: Crew::CompanyVehicle {
                    first: driver(1, 10),
                    handovers: vec![],
                },
            })
            .expect("valid trip"),
        );

        assert_eq!(summary.total(), km(expected_total));
        assert_eq!(summary.loaded, km(expected_loaded));
        assert_eq!(summary.empty, km(expected_empty));
    }
}

#[test]
fn legacy_handover_datasets_keep_exact_per_driver_splits() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let c = driver(3, 30);

    // DriverMonthlyKmReportTest
    let monthly_legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(2_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:10:00+07:00",
                Some(km(2_010)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(2_080))),
            mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(2_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:00:00+07:00", Some(km(2_060)), Some(b))],
        },
    })
    .expect("valid monthly report trip");
    assert_eq!(monthly_legs[0].km().total(), km(60));
    assert_eq!(monthly_legs[0].loaded_km, km(50));
    assert_eq!(monthly_legs[0].km().empty, km(10));
    assert_eq!(monthly_legs[1].km().total(), km(40));
    assert_eq!(monthly_legs[1].loaded_km, km(20));
    assert_eq!(monthly_legs[1].km().empty, km(20));

    // TripWebCompletionKmTest S2
    let s2_legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:20:00+07:00",
                Some(km(100_020)),
            ),
            mark(
                CheckpointType::Completed,
                "2026-10-21T10:00:00+07:00",
                Some(km(100_120)),
            ),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:00:00+07:00", Some(km(100_050)), Some(b))],
        },
    })
    .expect("valid S2 trip");
    assert_eq!(s2_legs[0].km().total(), km(50));
    assert_eq!(s2_legs[0].loaded_km, km(30));
    assert_eq!(s2_legs[0].km().empty, km(20));
    assert_eq!(s2_legs[1].km().total(), km(70));
    assert_eq!(s2_legs[1].loaded_km, km(70));
    assert_eq!(s2_legs[1].km().empty, km(0));

    // FullWorkflowTest S4
    let s4_summary = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(80_000))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:10:00+07:00",
                    Some(km(80_010)),
                ),
                mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(80_100))),
            ],
            crew: Crew::CompanyVehicle {
                first: a,
                handovers: vec![handover("2026-10-21T09:00:00+07:00", Some(km(80_030)), Some(b))],
            },
        })
        .expect("valid S4 trip"),
    );
    assert_eq!(s4_summary.total(), km(100));
    assert_eq!(s4_summary.loaded, km(90));
    assert_eq!(s4_summary.empty, km(10));

    // OrderFlowHHHKTest handover at 10.060
    let hhhk_legs = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:10:00+07:00",
                Some(km(10_010)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(10_090))),
            mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(10_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T09:00:00+07:00", Some(km(10_060)), Some(b))],
        },
    })
    .expect("valid HHHK handover trip");
    assert_eq!(hhhk_legs[0].km().total(), km(60));
    assert_eq!(hhhk_legs[0].loaded_km, km(50));
    assert_eq!(hhhk_legs[0].km().empty, km(10));
    assert_eq!(hhhk_legs[1].km().total(), km(40));
    assert_eq!(hhhk_legs[1].loaded_km, km(30));
    assert_eq!(hhhk_legs[1].km().empty, km(10));

    // TripStatisticsReportTest case 1: 153.892 / pickup+handover 153.895 / completed 153.901 -> 9/6/3
    let stats_1 = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(153_892))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:10:00+07:00",
                    Some(km(153_895)),
                ),
                mark(
                    CheckpointType::Completed,
                    "2026-10-21T09:00:00+07:00",
                    Some(km(153_901)),
                ),
            ],
            crew: Crew::CompanyVehicle {
                first: a,
                handovers: vec![handover("2026-10-21T08:10:00+07:00", Some(km(153_895)), Some(b))],
            },
        })
        .expect("valid stats case 1"),
    );
    assert_eq!(stats_1.total(), km(9));
    assert_eq!(stats_1.loaded, km(6));
    assert_eq!(stats_1.empty, km(3));

    // TripStatisticsReportTest case 2: 154.359 / pickup+handover 154.361 / handover 154.371 / completed 154.374 / End 154.378 -> 19/13/6
    let stats_2 = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(154_359))),
                mark(
                    CheckpointType::ArrivedPickup,
                    "2026-10-21T08:10:00+07:00",
                    Some(km(154_361)),
                ),
                mark(
                    CheckpointType::Completed,
                    "2026-10-21T09:30:00+07:00",
                    Some(km(154_374)),
                ),
                mark(CheckpointType::End, "2026-10-21T10:00:00+07:00", Some(km(154_378))),
            ],
            crew: Crew::CompanyVehicle {
                first: a,
                handovers: vec![
                    handover("2026-10-21T08:10:00+07:00", Some(km(154_361)), Some(b)),
                    handover("2026-10-21T09:00:00+07:00", Some(km(154_371)), Some(c)),
                ],
            },
        })
        .expect("valid stats case 2"),
    );
    assert_eq!(stats_2.total(), km(19));
    assert_eq!(stats_2.loaded, km(13));
    assert_eq!(stats_2.empty, km(6));
}

#[test]
fn editing_marks_recalculates_loaded_and_total_km_for_report_cases() {
    // TripKmReportTest:1080 (90/50, 90/70, 90/65, 90/55, 70/50)
    let report_cases = [
        (10_000, 10_020, 10_070, 10_090, 90, 50),
        (10_000, 10_010, 10_080, 10_090, 90, 70),
        (10_000, 10_015, 10_080, 10_090, 90, 65),
        (10_000, 10_020, 10_075, 10_090, 90, 55),
        (10_000, 10_010, 10_060, 10_070, 70, 50),
    ];

    for (start, pickup, completed, end, expected_total, expected_loaded) in report_cases {
        let summary = total_km(
            &trip_legs(&TripRun {
                kind: TripKind::Cargo,
                delivery_stops: 1,
                marks: vec![
                    mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(start))),
                    mark(
                        CheckpointType::ArrivedPickup,
                        "2026-10-21T08:20:00+07:00",
                        Some(km(pickup)),
                    ),
                    mark(
                        CheckpointType::Completed,
                        "2026-10-21T10:00:00+07:00",
                        Some(km(completed)),
                    ),
                    mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(end))),
                ],
                crew: Crew::CompanyVehicle {
                    first: driver(1, 10),
                    handovers: vec![],
                },
            })
            .expect("valid report case"),
        );

        assert_eq!(summary.total(), km(expected_total));
        assert_eq!(summary.loaded, km(expected_loaded));
    }

    // TripEditKmRecalculationTest: 100.000 -> 100.120 / 100.150 / 100.180
    for end_reading in [100_120, 100_150, 100_180] {
        let summary = total_km(
            &trip_legs(&TripRun {
                kind: TripKind::Cargo,
                delivery_stops: 1,
                marks: vec![
                    mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_000))),
                    mark(
                        CheckpointType::ArrivedPickup,
                        "2026-10-21T08:20:00+07:00",
                        Some(km(100_020)),
                    ),
                    mark(
                        CheckpointType::Completed,
                        "2026-10-21T10:00:00+07:00",
                        Some(km(100_100)),
                    ),
                    mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(end_reading))),
                ],
                crew: Crew::CompanyVehicle {
                    first: driver(1, 10),
                    handovers: vec![],
                },
            })
            .expect("valid recalculation"),
        );
        assert_eq!(summary.total(), km(end_reading - 100_000));
        assert_eq!(summary.loaded, km(80));
    }
}

#[test]
fn additional_empty_maintenance_and_cancelled_datasets_match_legacy_numbers() {
    // EmptyRunWorkflowTest: 445.080 -> 445.095 = 15
    let empty_workflow = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Empty,
            delivery_stops: 0,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(445_080))),
                mark(CheckpointType::End, "2026-10-21T08:30:00+07:00", Some(km(445_095))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid empty workflow"),
    );
    assert_eq!(empty_workflow.total(), km(15));
    assert_eq!(empty_workflow.loaded, km(0));

    // BdscTripWorkflowTest: 10.000 -> 10.035 = 35/0/35
    let maintenance = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Maintenance,
            delivery_stops: 0,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(10_000))),
                mark(CheckpointType::End, "2026-10-21T09:00:00+07:00", Some(km(10_035))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid maintenance trip"),
    );
    assert_eq!(maintenance.total(), km(35));
    assert_eq!(maintenance.loaded, km(0));
    assert_eq!(maintenance.empty, km(35));

    // CancelTripActionTest: 100 -> 250 = 150
    let cancel_action = total_km(
        &trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: vec![
                mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100))),
                mark(CheckpointType::Cancelled, "2026-10-21T09:00:00+07:00", Some(km(250))),
            ],
            crew: Crew::CompanyVehicle {
                first: driver(1, 10),
                handovers: vec![],
            },
        })
        .expect("valid cancel action"),
    );
    assert_eq!(cancel_action.total(), km(150));
    assert_eq!(cancel_action.loaded, km(0));
    assert_eq!(cancel_action.empty, km(150));
}

#[test]
fn marks_or_handovers_adjusted_before_start_with_smaller_km_report_backwards() {
    let handover_before_start = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(
            CheckpointType::Started,
            "2026-10-21T10:00:00+07:00",
            Some(km(1_000)),
        )],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![handover(
                "2026-10-21T09:00:00+07:00",
                Some(km(950)),
                Some(driver(2, 20)),
            )],
        },
    });
    assert_eq!(
        handover_before_start,
        Err(KmError::KmWentBackwards {
            from: km(1_000),
            to: km(950),
        })
    );

    let pickup_before_start = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T10:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T09:00:00+07:00",
                Some(km(950)),
            ),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    });
    assert_eq!(
        pickup_before_start,
        Err(KmError::KmWentBackwards {
            from: km(1_000),
            to: km(950),
        })
    );
}

#[test]
fn a_handover_after_waiting_for_receiver_at_the_same_km_returns_no_receiver() {
    let a = driver(1, 10);
    let b = driver(2, 20);

    let later_handover = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(
            CheckpointType::Started,
            "2026-10-21T08:00:00+07:00",
            Some(km(1_000)),
        )],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T09:00:00+07:00", Some(km(1_040)), None),
                handover("2026-10-21T09:30:00+07:00", Some(km(1_040)), Some(b)),
            ],
        },
    });
    assert_eq!(
        later_handover,
        Err(KmError::NoReceiver {
            from: km(1_040),
            to: km(1_040),
        })
    );

    let same_timestamp_ordered = trip_legs(&TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![mark(
            CheckpointType::Started,
            "2026-10-21T08:00:00+07:00",
            Some(km(1_000)),
        )],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![
                handover("2026-10-21T09:00:00+07:00", Some(km(1_040)), None),
                handover("2026-10-21T09:00:00+07:00", Some(km(1_040)), Some(b)),
            ],
        },
    })
    .expect("receiver at same timestamp precedes subsequent waiting handover");
    assert_eq!(
        same_timestamp_ordered,
        vec![
            Leg {
                driver: Some(a),
                start_km: Some(km(1_000)),
                end_km: Some(km(1_040)),
                loaded_km: km(0),
            },
            Leg {
                driver: Some(b),
                start_km: Some(km(1_040)),
                end_km: Some(km(1_040)),
                loaded_km: km(0),
            },
        ]
    );
}

#[test]
fn adding_a_delivery_stop_extends_loaded_km_to_the_new_final_completion() {
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 2,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(
                CheckpointType::ArrivedPickup,
                "2026-10-21T08:10:00+07:00",
                Some(km(1_005)),
            ),
            mark(CheckpointType::Completed, "2026-10-21T08:30:00+07:00", Some(km(1_015))),
            mark(CheckpointType::Completed, "2026-10-21T09:00:00+07:00", Some(km(1_030))),
            mark(CheckpointType::End, "2026-10-21T09:15:00+07:00", Some(km(1_035))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    };

    let summary = total_km(&trip_legs(&run).expect("valid trip"));

    assert_eq!(summary.loaded, km(25));
    assert_eq!(summary.empty, km(10));
}

#[test]
fn missing_pickup_mark_counts_the_trip_as_loaded_from_start_when_completed() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(100_000))),
            mark(
                CheckpointType::Completed,
                "2026-10-21T12:00:00+07:00",
                Some(km(100_150)),
            ),
            mark(CheckpointType::End, "2026-10-21T12:00:00+07:00", Some(km(100_150))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T10:00:00+07:00", Some(km(100_050)), Some(b))],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs[0].km().total(), km(50));
    assert_eq!(legs[0].loaded_km, km(50));
    assert_eq!(legs[1].km().total(), km(100));
    assert_eq!(legs[1].loaded_km, km(100));
}

#[test]
fn pickup_mark_without_km_is_treated_as_missing_pickup() {
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(1_000))),
            mark(CheckpointType::ArrivedPickup, "2026-10-21T08:20:00+07:00", None),
            mark(CheckpointType::Completed, "2026-10-21T10:00:00+07:00", Some(km(1_090))),
            mark(CheckpointType::End, "2026-10-21T10:30:00+07:00", Some(km(1_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: driver(1, 10),
            handovers: vec![],
        },
    };

    let summary = total_km(&trip_legs(&run).expect("valid trip"));

    assert_eq!(summary.loaded, km(90));
    assert_eq!(summary.empty, km(10));
}

#[test]
fn without_pickup_and_completion_marks_every_leg_is_empty() {
    let a = driver(1, 10);
    let b = driver(2, 20);
    let run = TripRun {
        kind: TripKind::Cargo,
        delivery_stops: 1,
        marks: vec![
            mark(CheckpointType::Started, "2026-10-21T08:00:00+07:00", Some(km(20_000))),
            mark(CheckpointType::End, "2026-10-21T12:00:00+07:00", Some(km(20_100))),
        ],
        crew: Crew::CompanyVehicle {
            first: a,
            handovers: vec![handover("2026-10-21T10:00:00+07:00", Some(km(20_040)), Some(b))],
        },
    };

    let legs = trip_legs(&run).expect("valid trip");

    assert_eq!(legs[0].km().total(), km(40));
    assert_eq!(legs[0].loaded_km, km(0));
    assert_eq!(legs[1].km().total(), km(60));
    assert_eq!(legs[1].loaded_km, km(0));
}
