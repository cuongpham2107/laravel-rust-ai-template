-- ============================================================================
-- Script chuyển đổi dữ liệu chuẩn từ DB cũ `tms_asgt` (schema ngoại `legacy`
-- trỏ tới `tms_legacy_staging`) sang cấu trúc DB mới `laravel` (53 bảng).
--
-- Tiền điều kiện:
--   1. DB `tms_legacy_staging` đã nạp bản backup PostgreSQL của `tms_asgt`.
--   2. DB `laravel` đã chạy `laravel migrate:fresh --seed --force` để có sẵn
--      schema mới và bộ `roles` / `permissions` / `role_has_permissions` của
--      `halogen-permissions` (kèm tài khoản `admin@tms.local` để giữ lại).
--
-- Thực thi:
--   psql -h 127.0.0.1 -U postgres -d laravel -v ON_ERROR_STOP=1 \
--        -f database/scripts/import_legacy_tms.sql
-- ============================================================================

\set ON_ERROR_STOP on

BEGIN;

-- 0. Kết nối schema ngoại `legacy` tới DB tạm `tms_legacy_staging`
CREATE EXTENSION IF NOT EXISTS postgres_fdw;

DROP SCHEMA IF EXISTS legacy CASCADE;
DROP SERVER IF EXISTS legacy_tms_srv CASCADE;

CREATE SERVER legacy_tms_srv
    FOREIGN DATA WRAPPER postgres_fdw
    OPTIONS (host '127.0.0.1', port '5432', dbname 'tms_legacy_staging');

CREATE USER MAPPING FOR CURRENT_USER
    SERVER legacy_tms_srv
    OPTIONS (user 'postgres');

CREATE SCHEMA legacy;
IMPORT FOREIGN SCHEMA public FROM SERVER legacy_tms_srv INTO legacy;

-- Lưu lại tài khoản admin@tms.local vừa seed để giữ đăng nhập test sau khi import
CREATE TEMP TABLE _seeded_admin AS
SELECT name, email, email_verified_at, password, phone, employee_code, is_active, created_at, updated_at
FROM public.users
WHERE lower(email) = 'admin@tms.local'
LIMIT 1;

-- Dọn sạch dữ liệu mẫu trước khi nhập dữ liệu thật (giữ nguyên migrations, roles, permissions, role_has_permissions)
ALTER TABLE public.trip_settlements DISABLE TRIGGER USER;
ALTER TABLE public.trip_settlement_items DISABLE TRIGGER USER;

TRUNCATE TABLE
    public.activity_logs,
    public.notifications,
    public.model_has_roles,
    public.model_has_permissions,
    public.personal_access_tokens,
    public.sessions,
    public.trip_settlement_items,
    public.trip_settlements,
    public.trip_charge_notes,
    public.trip_charge_waits,
    public.trip_charge_fees,
    public.trip_charges,
    public.trip_photos,
    public.trip_km_reports,
    public.trip_checkpoints,
    public.trip_legs,
    public.shift_vehicles,
    public.driver_shifts,
    public.overtime_registrations,
    public.vehicle_gps_logs,
    public.vehicle_positions,
    public.vehicle_km_cycles,
    public.route_stops,
    public.trips,
    public.orders,
    public.vehicle_maintenance_jobs,
    public.documents,
    public.drivers,
    public.vehicles,
    public.vehicle_owners,
    public.waiting_fee_tiers,
    public.waiting_fee_rates,
    public.fee_rate_places,
    public.fee_rates,
    public.fee_types,
    public.freight_rate_tiers,
    public.freight_rates,
    public.route_travel_times,
    public.customer_location,
    public.customers,
    public.locations,
    public.zones,
    public.areas,
    public.users
RESTART IDENTITY CASCADE;

ALTER TABLE public.trip_settlements ENABLE TRIGGER USER;
ALTER TABLE public.trip_settlement_items ENABLE TRIGGER USER;

-- Mốc cắt 30 ngày gần nhất cho log nặng (tính theo đầu ngày giờ Việt Nam Asia/Ho_Chi_Minh)
CREATE TEMP TABLE _cutoff AS
SELECT
    ((date_trunc('day', GREATEST(
        COALESCE((SELECT max(created_at) FROM legacy.activity_log), TIMESTAMP '2026-12-25 00:00:00'),
        COALESCE((SELECT max(recorded_at) FROM legacy.vehicle_gps_logs), TIMESTAMP '2026-12-25 00:00:00')
    )) - INTERVAL '30 days') AT TIME ZONE 'Asia/Ho_Chi_Minh') AS cutoff_at;

-- ============================================================================
-- 1. DANH MỤC ĐỊA LÝ: areas, zones, locations
-- ============================================================================
INSERT INTO public.areas (
    id, code, name, type, color, sort_order, is_active, excess_travel_as_loading, created_at, updated_at
)
SELECT
    a.id,
    a.code,
    a.name,
    CASE WHEN a.type IN ('HHHK', 'external') THEN a.type ELSE NULL END,
    a.color,
    a.sort_order,
    a.is_active,
    false,
    a.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    a.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.areas a
ORDER BY a.id;

-- Suy luận area_id cho từng billing_zone từ bảng locations (hoặc area_location, fallback area đầu tiên)
INSERT INTO public.zones (id, area_id, code, name, notes, is_active, created_at, updated_at)
SELECT
    bz.id,
    COALESCE(
        (
            SELECT l.area_id
            FROM legacy.locations l
            WHERE l.billing_zone_id = bz.id AND l.area_id IS NOT NULL
            GROUP BY l.area_id
            ORDER BY count(*) DESC, l.area_id ASC
            LIMIT 1
        ),
        (
            SELECT al.area_id
            FROM legacy.locations l
            JOIN legacy.area_location al ON al.location_id = l.id
            WHERE l.billing_zone_id = bz.id
            GROUP BY al.area_id
            ORDER BY count(*) DESC, al.area_id ASC
            LIMIT 1
        ),
        (SELECT id FROM public.areas ORDER BY sort_order, id LIMIT 1)
    ) AS area_id,
    bz.code,
    bz.name,
    bz.notes,
    true,
    COALESCE(bz.created_at, bz.updated_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh',
    COALESCE(bz.updated_at, bz.created_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.billing_zones bz
ORDER BY bz.id;

-- Tạo vùng dự phòng KHAC cho các địa điểm không phải bdsc nhưng chưa được gán billing_zone_id
INSERT INTO public.zones (id, area_id, code, name, notes, is_active, created_at, updated_at)
SELECT
    COALESCE((SELECT max(id) FROM public.zones), 0) + 1,
    (SELECT id FROM public.areas ORDER BY sort_order, id LIMIT 1),
    'KHAC',
    'Chưa phân vùng',
    'Vùng dự phòng tạo tự động khi chuyển đổi dữ liệu cho địa điểm chưa gán vùng cước',
    true,
    NOW(),
    NOW()
WHERE EXISTS (
    SELECT 1 FROM legacy.locations WHERE loc_type <> 'bdsc' AND billing_zone_id IS NULL
)
AND NOT EXISTS (
    SELECT 1 FROM public.zones WHERE code = 'KHAC'
);

WITH ranked_locations AS (
    SELECT
        l.*,
        NULLIF(btrim(l.code), '') AS clean_code,
        ROW_NUMBER() OVER (PARTITION BY NULLIF(btrim(l.code), '') ORDER BY l.is_active DESC, l.id ASC) AS code_rn
    FROM legacy.locations l
)
INSERT INTO public.locations (
    id, zone_id, code, name, address, statement_address, old_address, loc_type,
    lat, lng, geofence_type, geofence_radius_m,
    geofence_south, geofence_west, geofence_north, geofence_east,
    is_active, created_at, updated_at
)
SELECT
    l.id,
    CASE
        WHEN l.billing_zone_id IS NOT NULL THEN l.billing_zone_id
        WHEN l.loc_type = 'bdsc' THEN NULL
        ELSE (SELECT id FROM public.zones WHERE code = 'KHAC' LIMIT 1)
    END AS zone_id,
    CASE
        WHEN l.clean_code IS NULL THEN NULL
        WHEN l.code_rn = 1 THEN l.clean_code
        ELSE l.clean_code || '-' || l.id::text
    END,
    l.name,
    l.address,
    l.statement_address,
    l.old_address,
    CASE WHEN l.loc_type IN ('pickup', 'delivery', 'warehouse', 'other', 'bdsc') THEN l.loc_type ELSE 'other' END,
    l.lat,
    l.lng,
    CASE WHEN l.geofence_type IN ('circle', 'square', 'rectangle') THEN l.geofence_type ELSE 'circle' END,
    l.geofence_radius_m,
    CASE WHEN l.geofence_bounds IS NOT NULL AND l.geofence_bounds::jsonb ? 'south'
         THEN NULLIF(l.geofence_bounds::jsonb ->> 'south', '')::numeric END,
    CASE WHEN l.geofence_bounds IS NOT NULL AND l.geofence_bounds::jsonb ? 'west'
         THEN NULLIF(l.geofence_bounds::jsonb ->> 'west', '')::numeric END,
    CASE WHEN l.geofence_bounds IS NOT NULL AND l.geofence_bounds::jsonb ? 'north'
         THEN NULLIF(l.geofence_bounds::jsonb ->> 'north', '')::numeric END,
    CASE WHEN l.geofence_bounds IS NOT NULL AND l.geofence_bounds::jsonb ? 'east'
         THEN NULLIF(l.geofence_bounds::jsonb ->> 'east', '')::numeric END,
    l.is_active,
    l.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    l.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM ranked_locations l
ORDER BY l.id;

-- ============================================================================
-- 2. KHÁCH HÀNG & ĐỊA ĐIỂM KHÁCH HÀNG: customers, customer_location, route_travel_times
-- ============================================================================
INSERT INTO public.customers (
    id, code, name, phone, email, address, contact_person, tax_code,
    fuel_adjustment_percent, cancel_trip_percent, is_active,
    created_at, updated_at, deleted_at
)
SELECT
    c.id,
    c.code,
    c.name,
    c.phone,
    c.email,
    c.address,
    c.contact_person,
    c.tax_code,
    c.fuel_adjustment_percent,
    c.cancel_trip_percent,
    c.is_active,
    c.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.deleted_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.customers c
ORDER BY c.id;

INSERT INTO public.customer_location (
    id, customer_id, location_id, loc_type, is_default, created_at, updated_at
)
SELECT
    cl.id,
    cl.customer_id,
    cl.location_id,
    CASE WHEN cl.loc_type IN ('pickup', 'delivery', 'warehouse', 'other', 'bdsc') THEN cl.loc_type ELSE NULL END,
    (c.location_id IS NOT NULL AND c.location_id = cl.location_id),
    cl.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    cl.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.customer_location cl
JOIN legacy.customers c ON c.id = cl.customer_id
ORDER BY cl.id;

-- Bổ sung khách hàng có location_id mặc định nhưng chưa nằm trong customer_location
INSERT INTO public.customer_location (customer_id, location_id, loc_type, is_default, created_at, updated_at)
SELECT
    c.id,
    c.location_id,
    NULL,
    true,
    c.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.customers c
WHERE c.location_id IS NOT NULL
  AND EXISTS (SELECT 1 FROM public.locations l WHERE l.id = c.location_id)
  AND NOT EXISTS (
      SELECT 1 FROM public.customer_location cl
      WHERE cl.customer_id = c.id AND cl.location_id = c.location_id
  );

INSERT INTO public.route_travel_times (
    id, from_location_id, to_location_id, standard_minutes, is_active, note, created_at, updated_at
)
SELECT
    r.id,
    r.from_location_id,
    r.to_location_id,
    r.standard_minutes,
    r.is_active,
    r.note,
    r.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    r.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.route_travel_times r
WHERE r.standard_minutes > 0
ORDER BY r.id;

-- ============================================================================
-- 3. NGƯỜI DÙNG, CHỦ XE, PHƯƠNG TIỆN, LÁI XE & GIẤY TỜ
-- ============================================================================

-- 3.1 Users (khử trùng SĐT: giữ SĐT cho user ID nhỏ hơn, đặt NULL cho bản ghi trùng sau)
WITH ranked_users AS (
    SELECT
        u.*,
        NULLIF(btrim(u.phone), '') AS clean_phone,
        NULLIF(btrim(u.employee_code), '') AS clean_emp_code,
        ROW_NUMBER() OVER (
            PARTITION BY NULLIF(btrim(u.phone), '')
            ORDER BY u.is_active DESC, u.id ASC
        ) AS phone_rn
    FROM legacy.users u
)
INSERT INTO public.users (
    id, name, email, email_verified_at, password, phone, employee_code, is_active,
    fcm_token, fcm_token_updated_at, remember_token, created_at, updated_at
)
SELECT
    u.id,
    u.name,
    u.email,
    u.email_verified_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.password,
    CASE WHEN u.clean_phone IS NOT NULL AND u.phone_rn = 1 THEN u.clean_phone ELSE NULL END,
    u.clean_emp_code,
    u.is_active,
    u.fcm_token,
    u.fcm_token_updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.remember_token,
    u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM ranked_users u
ORDER BY u.id;

-- 3.2 Vehicle Owners (tách từ cột vehicles.owner + cờ tracks_km_over từ vehicle_km_cycles)
INSERT INTO public.vehicle_owners (name, tracks_km_over, created_at, updated_at)
SELECT
    COALESCE(NULLIF(btrim(v.owner), ''), 'Không xác định') AS owner_name,
    COALESCE(BOOL_OR(vkc.tracks_km_over), false) AS tracks_km_over,
    MIN(v.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh',
    MAX(v.updated_at) AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicles v
LEFT JOIN legacy.vehicle_km_cycles vkc ON vkc.vehicle_id = v.id
GROUP BY COALESCE(NULLIF(btrim(v.owner), ''), 'Không xác định')
ORDER BY owner_name;

-- 3.3 Vehicles
INSERT INTO public.vehicles (
    id, plate_number, registration_number, vehicle_type, owner_id, ownership, availability,
    make, model_year, load_capacity, door_count, cargo_volume, odometer_km, km_limit,
    external_driver_name, notes, is_active, created_at, updated_at, deleted_at
)
SELECT
    v.id,
    v.plate_number,
    v.registration_number,
    CASE
        WHEN v.vehicle_type IN ('normal', 'cold', 'anti_vibration', 'container', 'flatbed', 'bat_wing', 'aviation_security', 'other')
        THEN v.vehicle_type ELSE 'normal'
    END,
    vo.id,
    CASE WHEN v.type IN ('company', 'rent') THEN v.type ELSE 'company' END,
    CASE
        WHEN v.status = 'off' THEN 'off'
        WHEN v.status = 'bdsc' THEN 'maintenance'
        ELSE 'available'
    END,
    v.make,
    v.model_year::smallint,
    CASE WHEN v.load_capacity > 0 THEN v.load_capacity ELSE NULL END,
    v.door_count,
    CASE WHEN v.cargo_volume > 0 THEN v.cargo_volume ELSE NULL END,
    CASE WHEN v.current_mileage >= 0 THEN v.current_mileage ELSE NULL END,
    GREATEST(COALESCE(v.km_limit, 3000), 0),
    v.external_driver_name,
    v.notes,
    v.is_active,
    v.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    v.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    v.deleted_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicles v
JOIN public.vehicle_owners vo
  ON vo.name = COALESCE(NULLIF(btrim(v.owner), ''), 'Không xác định')
ORDER BY v.id;

-- 3.4 Vehicle Positions (tách tọa độ GPS hiện tại từ bảng vehicles cũ)
INSERT INTO public.vehicle_positions (
    vehicle_id, lat, lng, speed, direction, address, car_status, idle_engine_since,
    recorded_at, source, created_at, updated_at
)
SELECT
    v.id,
    v.gps_lat,
    v.gps_lng,
    v.gps_speed,
    v.gps_direction,
    v.gps_address,
    v.car_status,
    v.idle_engine_since AT TIME ZONE 'Asia/Ho_Chi_Minh',
    COALESCE(v.last_gps_update, v.updated_at, v.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh',
    'eup',
    v.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    v.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicles v
WHERE v.gps_lat IS NOT NULL AND v.gps_lng IS NOT NULL
ORDER BY v.id;

-- 3.5 Drivers (giữ drivers.id = users.id cho mọi tài khoản lái xe hoặc được tham chiếu là driver_id)
WITH driver_user_ids AS (
    SELECT mhr.model_id AS uid
    FROM legacy.model_has_roles mhr
    JOIN legacy.roles r ON r.id = mhr.role_id
    WHERE r.name = 'driver'
    UNION SELECT driver_id FROM legacy.driver_shifts WHERE driver_id IS NOT NULL
    UNION SELECT driver_id FROM legacy.trips WHERE driver_id IS NOT NULL
    UNION SELECT from_driver_id FROM legacy.driver_swaps WHERE from_driver_id IS NOT NULL
    UNION SELECT to_driver_id FROM legacy.driver_swaps WHERE to_driver_id IS NOT NULL
    UNION SELECT driver_id FROM legacy.trip_checkpoints WHERE driver_id IS NOT NULL
    UNION SELECT driver_id FROM legacy.trip_km_reports WHERE driver_id IS NOT NULL
    UNION SELECT driver_id FROM legacy.overtime_registrations WHERE driver_id IS NOT NULL
    UNION SELECT current_driver_id FROM legacy.vehicles WHERE current_driver_id IS NOT NULL
    UNION SELECT even_driver_id FROM legacy.vehicles WHERE even_driver_id IS NOT NULL
    UNION SELECT odd_driver_id FROM legacy.vehicles WHERE odd_driver_id IS NOT NULL
    UNION SELECT id FROM legacy.users WHERE vehicle_id IS NOT NULL OR license_number IS NOT NULL
),
driver_rows AS (
    SELECT
        u.*,
        CASE WHEN u.work_shift IN ('even', 'odd') THEN u.work_shift ELSE NULL END AS clean_shift,
        CASE WHEN EXISTS (SELECT 1 FROM public.vehicles v WHERE v.id = u.vehicle_id) THEN u.vehicle_id ELSE NULL END AS clean_vehicle_id
    FROM legacy.users u
    JOIN driver_user_ids d ON d.uid = u.id
),
ranked_drivers AS (
    SELECT
        dr.*,
        ROW_NUMBER() OVER (
            PARTITION BY dr.clean_vehicle_id, dr.clean_shift
            ORDER BY dr.is_active DESC, dr.id DESC
        ) AS shift_rn
    FROM driver_rows dr
)
INSERT INTO public.drivers (
    id, user_id, date_of_birth, address, avatar, station, vehicle_id, work_shift, created_at, updated_at
)
SELECT
    d.id,
    d.id,
    d.date_of_birth,
    d.address,
    d.avatar,
    d.station,
    d.clean_vehicle_id,
    CASE
        WHEN d.clean_vehicle_id IS NOT NULL AND d.clean_shift IS NOT NULL AND d.shift_rn = 1 THEN d.clean_shift
        WHEN d.clean_vehicle_id IS NULL THEN d.clean_shift
        ELSE NULL
    END,
    d.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    d.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM ranked_drivers d
ORDER BY d.id;

-- 3.6 Documents (tách giấy tờ lái xe từ users + giấy phép hàng nguy hiểm từ vehicles)
INSERT INTO public.documents (
    driver_id, doc_type, number, issued_on, expires_on, license_class, images, created_at, updated_at
)
SELECT
    d.id,
    'driving_license',
    NULLIF(btrim(u.license_number), ''),
    u.license_issue_date,
    u.license_expiry_date,
    CASE WHEN u.license_class IN ('B', 'B1', 'C1', 'C', 'FC', 'D', 'E') THEN u.license_class ELSE NULL END,
    u.license_image::jsonb,
    u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM public.drivers d
JOIN legacy.users u ON u.id = d.user_id
WHERE u.license_number IS NOT NULL OR u.license_class IS NOT NULL OR u.license_expiry_date IS NOT NULL;

INSERT INTO public.documents (
    driver_id, doc_type, number, issued_on, created_at, updated_at
)
SELECT
    d.id,
    'national_id',
    NULLIF(btrim(u.cccd), ''),
    u.cccd_issue_date,
    u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM public.drivers d
JOIN legacy.users u ON u.id = d.user_id
WHERE NULLIF(btrim(u.cccd), '') IS NOT NULL;

INSERT INTO public.documents (
    driver_id, doc_type, number, issued_on, expires_on, images, created_at, updated_at
)
SELECT
    d.id,
    'aviation_security',
    NULLIF(btrim(u.aviation_security_cert_number), ''),
    u.aviation_security_cert_issue_date,
    u.aviation_security_cert_expiry_date,
    u.aviation_security_cert_image::jsonb,
    u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM public.drivers d
JOIN legacy.users u ON u.id = d.user_id
WHERE NULLIF(btrim(u.aviation_security_cert_number), '') IS NOT NULL
   OR u.aviation_security_cert_expiry_date IS NOT NULL;

INSERT INTO public.documents (
    driver_id, doc_type, number, issued_on, expires_on, images, created_at, updated_at
)
SELECT
    d.id,
    'dangerous_goods_cert',
    NULLIF(btrim(u.dangerous_goods_cert_number), ''),
    u.dangerous_goods_cert_issue_date,
    u.dangerous_goods_cert_expiry_date,
    u.dangerous_goods_cert_image::jsonb,
    u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    u.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM public.drivers d
JOIN legacy.users u ON u.id = d.user_id
WHERE NULLIF(btrim(u.dangerous_goods_cert_number), '') IS NOT NULL
   OR u.dangerous_goods_cert_expiry_date IS NOT NULL;

INSERT INTO public.documents (
    vehicle_id, doc_type, number, issued_on, expires_on, images, created_at, updated_at
)
SELECT
    v.id,
    'dangerous_goods_permit',
    NULLIF(btrim(v.dangerous_goods_permit_number), ''),
    v.dangerous_goods_permit_issue_date,
    v.dangerous_goods_permit_expiry_date,
    CASE WHEN NULLIF(btrim(v.dangerous_goods_permit_image), '') IS NOT NULL
         THEN jsonb_build_array(v.dangerous_goods_permit_image) ELSE NULL END,
    v.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    v.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicles v
WHERE NULLIF(btrim(v.dangerous_goods_permit_number), '') IS NOT NULL
   OR v.dangerous_goods_permit_expiry_date IS NOT NULL;

-- ============================================================================
-- 4. BẢNG GIÁ CƯỚC, PHỤ PHÍ VÀ PHÍ CHỜ
-- ============================================================================

-- 4.1 Freight Rates (gộp các dòng trùng khóa thời gian chỉ khác vehicle_type vào MIN(id))
CREATE TEMP TABLE _freight_rate_map AS
WITH grouped AS (
    SELECT
        fr.id AS old_id,
        MIN(fr.id) OVER (
            PARTITION BY fr.customer_id, fr.origin_zone_id, fr.destination_zone_id,
                         fr.cargo_type, fr.rate_type, fr.effective_from, fr.effective_to
        ) AS new_id
    FROM legacy.freight_rates fr
)
SELECT old_id, new_id FROM grouped;

INSERT INTO public.freight_rates (
    id, customer_id, origin_zone_id, destination_zone_id, cargo_type, rate_type,
    pricing_method, effective_from, effective_to, notes, created_at, updated_at
)
SELECT
    fr.id,
    fr.customer_id,
    fr.origin_zone_id,
    fr.destination_zone_id,
    CASE WHEN fr.cargo_type IN ('GCR', 'DGR') THEN fr.cargo_type ELSE 'GCR' END,
    COALESCE(fr.rate_type, ''),
    CASE WHEN fr.pricing_method IN ('by_vehicle', 'by_weight_range') THEN fr.pricing_method ELSE 'by_vehicle' END,
    fr.effective_from,
    CASE WHEN fr.effective_to IS NOT NULL AND fr.effective_from IS NOT NULL AND fr.effective_to < fr.effective_from
         THEN fr.effective_from ELSE fr.effective_to END,
    fr.notes,
    fr.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    fr.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.freight_rates fr
JOIN _freight_rate_map m ON m.old_id = fr.id AND m.old_id = m.new_id
ORDER BY fr.id;

-- 4.2 Freight Rate Tiers (bậc theo trọng tải xe `prices` JSON object)
INSERT INTO public.freight_rate_tiers (
    freight_rate_id, vehicle_type, tonnage, price, created_at, updated_at
)
SELECT DISTINCT ON (m.new_id, kv.key::numeric, fr.vehicle_type)
    m.new_id,
    CASE
        WHEN fr.vehicle_type IN ('normal', 'cold', 'anti_vibration', 'container', 'flatbed', 'bat_wing', 'aviation_security', 'other')
        THEN fr.vehicle_type ELSE NULL
    END,
    kv.key::numeric,
    kv.value::numeric,
    fr.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    fr.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.freight_rates fr
JOIN _freight_rate_map m ON m.old_id = fr.id
CROSS JOIN LATERAL jsonb_each_text(fr.prices::jsonb) AS kv(key, value)
WHERE fr.pricing_method = 'by_vehicle'
  AND fr.prices IS NOT NULL
  AND jsonb_typeof(fr.prices::jsonb) = 'object'
  AND kv.key ~ '^[0-9]+(\.[0-9]+)?$'
  AND kv.key::numeric > 0
  AND kv.value ~ '^[0-9]+(\.[0-9]+)?$'
  AND kv.value::numeric >= 0
ORDER BY m.new_id, kv.key::numeric, fr.vehicle_type, fr.id DESC;

-- 4.3 Freight Rate Tiers (bậc theo khoảng trọng lượng `range_prices` JSON array)
INSERT INTO public.freight_rate_tiers (
    freight_rate_id, vehicle_type, from_ton, to_ton, price, label, created_at, updated_at
)
SELECT
    m.new_id,
    CASE
        WHEN fr.vehicle_type IN ('normal', 'cold', 'anti_vibration', 'container', 'flatbed', 'bat_wing', 'aviation_security', 'other')
        THEN fr.vehicle_type ELSE NULL
    END,
    (elem ->> 'from')::numeric,
    NULLIF(elem ->> 'to', '')::numeric,
    (elem ->> 'price')::numeric,
    NULLIF(btrim(elem ->> 'label'), ''),
    fr.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    fr.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.freight_rates fr
JOIN _freight_rate_map m ON m.old_id = fr.id
CROSS JOIN LATERAL jsonb_array_elements(fr.range_prices::jsonb) AS elem
WHERE fr.pricing_method = 'by_weight_range'
  AND fr.range_prices IS NOT NULL
  AND jsonb_typeof(fr.range_prices::jsonb) = 'array'
  AND (elem ->> 'from') ~ '^[0-9]+(\.[0-9]+)?$'
  AND (elem ->> 'price') ~ '^[0-9]+(\.[0-9]+)?$'
  AND (NULLIF(elem ->> 'to', '') IS NULL OR (elem ->> 'to')::numeric > (elem ->> 'from')::numeric);

-- 4.4 Fee Types (gộp theo code duy nhất), Fee Rates (mỗi dòng legacy là 1 mức phí) và Fee Rate Places
CREATE TEMP TABLE _fee_type_map AS
SELECT
    ft.id AS old_id,
    MIN(ft.id) OVER (PARTITION BY ft.code) AS new_fee_type_id
FROM legacy.fee_types ft;

INSERT INTO public.fee_types (
    id, code, name, sort_order, is_active, description, created_at, updated_at
)
SELECT
    ft.id,
    ft.code,
    ft.name,
    ft.sort,
    ft.is_active,
    ft.description,
    ft.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    ft.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.fee_types ft
JOIN _fee_type_map m ON m.old_id = ft.id AND m.old_id = m.new_fee_type_id
ORDER BY ft.id;

INSERT INTO public.fee_rates (
    id, fee_type_id, customer_id, label, calc_method, amount, auto_apply,
    pickup_location_id, destination_zone_id, location_match_mode,
    sort_order, is_active, description, created_at, updated_at
)
SELECT
    ft.id,
    m.new_fee_type_id,
    ft.customer_id,
    ft.name,
    CASE
        WHEN ft.calc_method IN ('manual', 'fixed', 'per_pallet', 'per_package', 'per_extra_drop', 'percent_of_base')
        THEN ft.calc_method ELSE 'manual'
    END,
    CASE WHEN ft.amount >= 0 THEN ft.amount ELSE NULL END,
    ft.auto_apply,
    CASE WHEN EXISTS (SELECT 1 FROM public.locations l WHERE l.id = ft.pickup_location_id) THEN ft.pickup_location_id ELSE NULL END,
    CASE WHEN EXISTS (SELECT 1 FROM public.zones z WHERE z.id = ft.destination_zone_id) THEN ft.destination_zone_id ELSE NULL END,
    CASE WHEN ft.location_match_mode IN ('any', 'pickup', 'delivery') THEN ft.location_match_mode ELSE 'any' END,
    ft.sort,
    ft.is_active,
    ft.description,
    ft.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    ft.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.fee_types ft
JOIN _fee_type_map m ON m.old_id = ft.id
ORDER BY ft.id;

INSERT INTO public.fee_rate_places (fee_rate_id, location_id, created_at)
SELECT DISTINCT
    ft.id,
    loc_id::bigint,
    COALESCE(ft.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.fee_types ft
CROSS JOIN LATERAL jsonb_array_elements_text(ft.match_location_ids::jsonb) AS loc_id
WHERE ft.match_location_ids IS NOT NULL
  AND jsonb_typeof(ft.match_location_ids::jsonb) = 'array'
  AND loc_id ~ '^[0-9]+$'
  AND EXISTS (SELECT 1 FROM public.locations l WHERE l.id = loc_id::bigint);

-- 4.5 Waiting Fee Rates và Waiting Fee Tiers (loading -> pickup/normal, unloading -> delivery/normal)
INSERT INTO public.waiting_fee_rates (
    id, customer_id, surcharge_type, stop_kind, waiting_mode,
    block_minutes, grace_minutes, effective_from, effective_to, created_at, updated_at
)
SELECT
    w.id,
    w.customer_id,
    NULLIF(btrim(w.surcharge_type), ''),
    CASE
        WHEN w.waiting_mode = 'loading' THEN 'pickup'
        WHEN w.waiting_mode = 'unloading' THEN 'delivery'
        ELSE 'both'
    END,
    CASE
        WHEN w.waiting_mode IN ('normal', 'engine_on', 'engine_off') THEN w.waiting_mode
        ELSE 'normal'
    END,
    GREATEST(w.fee_block_minutes::integer, 1),
    GREATEST(w.grace_minutes::integer, 0),
    w.effective_from,
    CASE WHEN w.effective_to IS NOT NULL AND w.effective_from IS NOT NULL AND w.effective_to < w.effective_from
         THEN w.effective_from ELSE w.effective_to END,
    w.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    w.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.waiting_fee_rates w
ORDER BY w.id;

INSERT INTO public.waiting_fee_tiers (
    waiting_fee_rate_id, tonnage, from_ton, to_ton, fee, free_minutes, created_at, updated_at
)
SELECT DISTINCT ON (w.id, NULLIF(elem ->> 'tonnage', '')::numeric, NULLIF(elem ->> 'from_ton', '')::numeric)
    w.id,
    CASE WHEN NULLIF(elem ->> 'tonnage', '') IS NOT NULL AND (elem ->> 'tonnage')::numeric > 0
         THEN (elem ->> 'tonnage')::numeric ELSE NULL END,
    CASE WHEN NULLIF(elem ->> 'tonnage', '') IS NULL AND NULLIF(elem ->> 'from_ton', '') IS NOT NULL
         THEN GREATEST((elem ->> 'from_ton')::numeric, 0) ELSE NULL END,
    CASE WHEN NULLIF(elem ->> 'tonnage', '') IS NULL AND NULLIF(elem ->> 'to_ton', '') IS NOT NULL
         THEN (elem ->> 'to_ton')::numeric ELSE NULL END,
    GREATEST(COALESCE(NULLIF(elem ->> 'fee', '')::numeric, 0), 0),
    GREATEST(COALESCE(NULLIF(elem ->> 'free_minutes', '')::integer, 0), 0),
    w.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    w.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.waiting_fee_rates w
CROSS JOIN LATERAL jsonb_array_elements(w.tiers::jsonb) AS elem
WHERE w.tiers IS NOT NULL
  AND jsonb_typeof(w.tiers::jsonb) = 'array';

-- ============================================================================
-- 5. BẢO DƯỠNG, ĐƠN HÀNG, CHUYẾN XE & ĐIỂM DỪNG (route_stops)
-- ============================================================================

-- 5.1 Vehicle Maintenance Jobs (nhập trước trips vì trips.maintenance_job_id tham chiếu)
INSERT INTO public.vehicle_maintenance_jobs (
    id, vehicle_id, job_type, priority, title, description, planned_date, remind_before_days,
    estimated_cost, actual_cost, garage, technician, km_at_service, next_service_date,
    notes, status, completed_at, created_by, created_at, updated_at, deleted_at
)
SELECT
    j.id,
    j.vehicle_id,
    CASE
        WHEN j.job_type IN ('periodic_maintenance', 'repair', 'inspection', 'registration', 'insurance')
        THEN j.job_type ELSE 'repair'
    END,
    CASE WHEN j.priority IN ('urgent', 'high', 'medium', 'low') THEN j.priority ELSE 'medium' END,
    j.title,
    j.description,
    j.planned_date,
    j.remind_before_days,
    j.estimated_cost,
    j.actual_cost,
    j.garage,
    j.technician,
    j.km_at_service,
    j.next_service_date,
    j.notes,
    CASE WHEN j.status IN ('pending', 'in_progress', 'completed', 'cancelled') THEN j.status ELSE 'pending' END,
    j.completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    j.created_by,
    j.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    j.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    j.deleted_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicle_maintenance_jobs j
ORDER BY j.id;

-- 5.2 Orders
INSERT INTO public.orders (
    id, order_code, type, area_id, customer_id, cargo_name, cargo_type,
    total_packages, total_weight, chargeable_weight, planned_loading_at,
    is_return_load, rate_type, bill_number, pallet_count, notes,
    created_by, cancelled_at, cancel_reason, created_at, updated_at
)
SELECT
    o.id,
    o.order_code,
    CASE WHEN o.type IN ('HHHK', 'external') THEN o.type ELSE 'HHHK' END,
    o.area_id,
    o.customer_id,
    o.cargo_name,
    CASE WHEN o.cargo_type IN ('GCR', 'DGR') THEN o.cargo_type ELSE 'GCR' END,
    o.total_packages,
    o.total_weight,
    o.chargeable_weight,
    o.planned_loading_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    o.is_return_trip,
    o.rate_type,
    o.bill_number,
    o.pallet_count,
    o.notes,
    o.created_by,
    o.cancelled_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    o.cancel_reason,
    o.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    o.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.orders o
ORDER BY o.id;

-- 5.3 Trips (ánh xạ kind, status, delivered_at và giải quyết trùng chuyến đang chạy cùng xe / lái xe)
WITH trip_base AS (
    SELECT
        t.*,
        o.id AS matched_order_id,
        o.sent_at AS order_sent_at,
        o.cancel_reason AS order_cancel_reason,
        CASE
            WHEN t.is_bdsc THEN 'maintenance'
            WHEN t.is_empty_run OR o.id IS NULL THEN 'empty'
            ELSE 'cargo'
        END AS new_kind,
        CASE
            WHEN t.status IN ('arrived_pickup', 'started') THEN 'started'
            WHEN t.status IN ('delivering', 'arrived_delivery') THEN
                CASE WHEN t.is_bdsc OR t.is_empty_run OR o.id IS NULL THEN 'started' ELSE 'delivering' END
            WHEN t.status = 'delivered' THEN
                CASE WHEN t.is_bdsc OR t.is_empty_run OR o.id IS NULL THEN 'completed' ELSE 'delivered' END
            WHEN t.status = 'driver_swap' THEN 'handover'
            WHEN t.status IN ('pending', 'completed', 'cancelled') THEN t.status
            ELSE 'pending'
        END AS raw_new_status,
        (
            SELECT MAX(COALESCE(cp.adjusted_at, cp.occurred_at))
            FROM legacy.trip_checkpoints cp
            WHERE cp.trip_id = t.id AND cp.checkpoint_type = 'completed'
        ) AS last_delivered_cp_at
    FROM legacy.trips t
    LEFT JOIN legacy.orders o ON o.trip_id = t.id
),
running_ranked AS (
    SELECT
        tb.*,
        CASE WHEN tb.raw_new_status IN ('started', 'delivering', 'delivered') THEN
            ROW_NUMBER() OVER (PARTITION BY tb.vehicle_id ORDER BY COALESCE(tb.started_at, tb.created_at) DESC, tb.id DESC)
        ELSE 1 END AS veh_run_rn,
        CASE WHEN tb.raw_new_status IN ('started', 'delivering', 'delivered') AND tb.driver_id IS NOT NULL THEN
            ROW_NUMBER() OVER (PARTITION BY tb.driver_id ORDER BY COALESCE(tb.started_at, tb.created_at) DESC, tb.id DESC)
        ELSE 1 END AS drv_run_rn
    FROM trip_base tb
),
trip_final AS (
    SELECT
        r.*,
        CASE
            WHEN r.raw_new_status IN ('started', 'delivering', 'delivered')
                 AND (r.veh_run_rn > 1 OR r.drv_run_rn > 1)
            THEN 'completed'
            ELSE r.raw_new_status
        END AS final_status
    FROM running_ranked r
)
INSERT INTO public.trips (
    id, trip_code, kind, status, order_id, vehicle_id, driver_id, external_driver_name,
    planned_at, sent_at, started_at, delivered_at, completed_at, cancelled_at,
    cancel_reason, note, maintenance_types, maintenance_job_id, created_by, created_at, updated_at
)
SELECT
    tf.id,
    tf.trip_code,
    tf.new_kind,
    tf.final_status,
    CASE WHEN tf.new_kind = 'cargo' THEN tf.matched_order_id ELSE NULL END,
    tf.vehicle_id,
    tf.driver_id,
    tf.external_driver_name,
    tf.planned_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    tf.order_sent_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    tf.started_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    CASE
        WHEN tf.new_kind = 'cargo' AND tf.final_status IN ('delivered', 'completed') THEN
            COALESCE(tf.last_delivered_cp_at, tf.completed_at, tf.started_at, tf.updated_at, tf.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
        ELSE tf.last_delivered_cp_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
    END,
    CASE
        WHEN tf.final_status = 'completed' THEN
            COALESCE(tf.completed_at, tf.last_delivered_cp_at, tf.updated_at, tf.started_at, tf.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
        ELSE tf.completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
    END,
    tf.cancelled_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    tf.order_cancel_reason,
    tf.note,
    tf.maintenance_types::jsonb,
    CASE WHEN EXISTS (SELECT 1 FROM public.vehicle_maintenance_jobs j WHERE j.id = tf.maintenance_job_id)
         THEN tf.maintenance_job_id ELSE NULL END,
    tf.created_by,
    tf.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    tf.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM trip_final tf
ORDER BY tf.id;

-- 5.4 Route Stops:
--   (a) Điểm nhận hàng (pickup) cho mỗi đơn hàng
INSERT INTO public.route_stops (
    order_id, kind, sequence, location_id, address, is_driver_added, created_at, updated_at
)
SELECT
    o.id,
    'pickup',
    1,
    CASE WHEN EXISTS (SELECT 1 FROM public.locations l WHERE l.id = o.pickup_location_id) THEN o.pickup_location_id ELSE NULL END,
    o.pickup_address,
    false,
    o.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    o.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.orders o
ORDER BY o.id;

--   (b) Điểm giao hàng (delivery) từ order_delivery_points (lưu bảng map legacy_dp_id -> route_stop_id)
CREATE TEMP TABLE _dp_stop_map (
    legacy_dp_id bigint PRIMARY KEY,
    stop_id bigint NOT NULL
);

WITH ordered_dp AS (
    SELECT
        dp.*,
        ROW_NUMBER() OVER (PARTITION BY dp.order_id ORDER BY dp.sequence ASC, dp.id ASC)::smallint AS norm_seq
    FROM legacy.order_delivery_points dp
),
inserted_dp AS (
    INSERT INTO public.route_stops (
        id, order_id, kind, sequence, location_id, address, is_driver_added, created_at, updated_at
    )
    SELECT
        dp.id + 1000000,
        dp.order_id,
        'delivery',
        dp.norm_seq,
        CASE WHEN EXISTS (SELECT 1 FROM public.locations l WHERE l.id = dp.location_id) THEN dp.location_id ELSE NULL END,
        dp.address,
        dp.is_driver_added,
        dp.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
        dp.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
    FROM ordered_dp dp
    ORDER BY dp.id
    RETURNING id
)
INSERT INTO _dp_stop_map (legacy_dp_id, stop_id)
SELECT id - 1000000, id FROM inserted_dp;

--   (c) Điểm đầu/cuối cho chuyến rỗng / BDSC có start_location_id hoặc end_location_id
INSERT INTO public.route_stops (trip_id, kind, sequence, location_id, is_driver_added, created_at, updated_at)
SELECT
    t.id,
    'start',
    1,
    t.start_location_id::bigint,
    false,
    t.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    t.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.trips t
JOIN public.trips nt ON nt.id = t.id
WHERE t.start_location_id IS NOT NULL
  AND EXISTS (SELECT 1 FROM public.locations l WHERE l.id = t.start_location_id::bigint);

INSERT INTO public.route_stops (trip_id, kind, sequence, location_id, is_driver_added, created_at, updated_at)
SELECT
    t.id,
    'end',
    2,
    t.end_location_id::bigint,
    false,
    t.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    t.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.trips t
JOIN public.trips nt ON nt.id = t.id
WHERE t.end_location_id IS NOT NULL
  AND EXISTS (SELECT 1 FROM public.locations l WHERE l.id = t.end_location_id::bigint);

--   (d) Bổ sung 1 delivery stop dự phòng cho đơn hàng nào có checkpoint giao hàng nhưng chưa có order_delivery_points
INSERT INTO public.route_stops (order_id, kind, sequence, location_id, address, is_driver_added, created_at, updated_at)
SELECT DISTINCT
    nt.order_id,
    'delivery',
    1,
    NULL::bigint,
    'Điểm giao bổ sung từ mốc kiểm tra cũ',
    false,
    nt.created_at,
    nt.updated_at
FROM legacy.trip_checkpoints cp
JOIN public.trips nt ON nt.id = cp.trip_id
WHERE cp.checkpoint_type IN ('arrived_delivery', 'completed')
  AND nt.order_id IS NOT NULL
  AND NOT EXISTS (
      SELECT 1 FROM public.route_stops rs
      WHERE rs.order_id = nt.order_id AND rs.kind = 'delivery'
  );

-- ============================================================================
-- 6. CA TRỰC, GÁN XE CA, CHẶNG CHUYẾN (trip_legs), MỐC KIỂM TRA & ẢNH
-- ============================================================================

-- 6.1 Driver Shifts (work_date là cột generated tự tính từ started_at)
INSERT INTO public.driver_shifts (
    id, driver_id, shift_type, started_at, ended_at,
    start_lat, start_lng, end_lat, end_lng, created_at, updated_at
)
SELECT
    ds.id,
    ds.driver_id,
    CASE WHEN ds.shift_type IN ('full', 'morning_half', 'night_half') THEN ds.shift_type ELSE 'full' END,
    ds.start_time AT TIME ZONE 'Asia/Ho_Chi_Minh',
    CASE
        WHEN ds.end_time IS NOT NULL AND ds.end_time < ds.start_time THEN ds.start_time AT TIME ZONE 'Asia/Ho_Chi_Minh'
        ELSE ds.end_time AT TIME ZONE 'Asia/Ho_Chi_Minh'
    END,
    ds.start_gps_lat,
    ds.start_gps_lng,
    ds.end_gps_lat,
    ds.end_gps_lng,
    ds.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    ds.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.driver_shifts ds
ORDER BY ds.id;

-- 6.2 Shift Vehicles (mỗi ca có vehicle_id -> 1 bản ghi shift_vehicles)
INSERT INTO public.shift_vehicles (
    shift_id, vehicle_id, started_at, ended_at, created_at, updated_at
)
SELECT
    ds.id,
    ds.vehicle_id,
    ds.start_time AT TIME ZONE 'Asia/Ho_Chi_Minh',
    CASE
        WHEN ds.end_time IS NOT NULL AND ds.end_time < ds.start_time THEN ds.start_time AT TIME ZONE 'Asia/Ho_Chi_Minh'
        ELSE ds.end_time AT TIME ZONE 'Asia/Ho_Chi_Minh'
    END,
    ds.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    ds.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.driver_shifts ds
WHERE ds.vehicle_id IS NOT NULL
  AND EXISTS (SELECT 1 FROM public.vehicles v WHERE v.id = ds.vehicle_id)
ORDER BY ds.id;

-- 6.3 Trip Checkpoints (giải quyết trip_id qua orders.trip_id khi null, khớp stop_id, bỏ trùng)
WITH cp_resolved AS (
    SELECT
        cp.*,
        COALESCE(cp.trip_id, o_by_cp.trip_id) AS resolved_trip_id
    FROM legacy.trip_checkpoints cp
    LEFT JOIN legacy.orders o_by_cp ON cp.trip_id IS NULL AND cp.order_id IS NOT NULL AND o_by_cp.id = cp.order_id
),
cp_with_stops AS (
    SELECT
        c.*,
        CASE
            WHEN c.checkpoint_type IN ('arrived_pickup', 'left_pickup') THEN
                (SELECT rs.id FROM public.route_stops rs WHERE rs.order_id = nt.order_id AND rs.kind = 'pickup' ORDER BY rs.sequence LIMIT 1)
            WHEN c.checkpoint_type IN ('arrived_delivery', 'completed') THEN
                COALESCE(
                    (SELECT m.stop_id FROM _dp_stop_map m WHERE m.legacy_dp_id = c.delivery_point_id),
                    (SELECT rs.id FROM public.route_stops rs WHERE rs.order_id = nt.order_id AND rs.kind = 'delivery' ORDER BY rs.sequence LIMIT 1)
                )
            ELSE NULL
        END AS resolved_stop_id
    FROM cp_resolved c
    JOIN public.trips nt ON nt.id = c.resolved_trip_id
    WHERE c.checkpoint_type IN ('started', 'arrived_pickup', 'left_pickup', 'arrived_delivery', 'completed', 'driver_swap', 'end', 'cancelled')
),
cp_valid AS (
    SELECT
        c.*,
        CASE
            WHEN c.checkpoint_type = 'driver_swap' THEN 1
            ELSE ROW_NUMBER() OVER (
                PARTITION BY c.resolved_trip_id, c.checkpoint_type, c.resolved_stop_id
                ORDER BY c.id ASC
            )
        END AS dedup_rn
    FROM cp_with_stops c
    WHERE (c.checkpoint_type IN ('arrived_pickup', 'left_pickup', 'arrived_delivery', 'completed')) = (c.resolved_stop_id IS NOT NULL)
)
INSERT INTO public.trip_checkpoints (
    id, trip_id, stop_id, checkpoint_type, occurred_at, adjusted_at, km_reading,
    gps_lat, gps_lng, gps_accuracy, eup_lat, eup_lng, eup_recorded_at, eup_speed,
    vehicle_distance_m, vehicle_geo_status, location_distance_m, location_geo_status,
    voice_note, driver_id, shift_id, vehicle_id, created_at, updated_at
)
SELECT
    c.id,
    c.resolved_trip_id,
    c.resolved_stop_id,
    c.checkpoint_type,
    c.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.adjusted_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    CASE WHEN c.km_reading >= 0 THEN c.km_reading ELSE NULL END,
    c.gps_lat,
    c.gps_lng,
    c.gps_accuracy,
    c.eup_lat,
    c.eup_lng,
    c.eup_recorded_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.eup_speed,
    c.vehicle_distance_m,
    CASE WHEN c.vehicle_geo_status IN ('valid', 'out_of_range', 'unverified', 'skipped') THEN c.vehicle_geo_status ELSE NULL END,
    c.location_distance_m,
    CASE WHEN c.location_geo_status IN ('valid', 'out_of_range', 'unverified', 'skipped') THEN c.location_geo_status ELSE NULL END,
    c.voice_note,
    CASE WHEN EXISTS (SELECT 1 FROM public.drivers d WHERE d.id = c.driver_id) THEN c.driver_id ELSE NULL END,
    CASE WHEN EXISTS (SELECT 1 FROM public.driver_shifts ds WHERE ds.id = c.shift_id) THEN c.shift_id ELSE NULL END,
    CASE WHEN EXISTS (SELECT 1 FROM public.vehicles v WHERE v.id = c.vehicle_id) THEN c.vehicle_id ELSE NULL END,
    c.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM cp_valid c
WHERE c.dedup_rn = 1
ORDER BY c.id;

-- 6.4 Trip Photos
INSERT INTO public.trip_photos (id, trip_checkpoint_id, photo_path, created_at)
SELECT
    p.id,
    p.trip_checkpoint_id,
    p.photo_path,
    p.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.trip_photos p
JOIN public.trip_checkpoints cp ON cp.id = p.trip_checkpoint_id
ORDER BY p.id;

-- 6.5 Trip Legs (chuyển đổi chuyến đơn và chuỗi đổi lái `driver_swaps` thành các chặng tuần tự)
--   (a) Chuyến KHÔNG có driver_swaps -> 1 chặng (sequence = 1) cho mọi chuyến đã bắt đầu hoặc hoàn thành/hủy có km/giờ
WITH single_leg_raw AS (
    SELECT
        nt.id AS trip_id,
        1::smallint AS seq,
        nt.driver_id,
        CASE
            WHEN nt.driver_id IS NOT NULL AND EXISTS (
                SELECT 1 FROM public.driver_shifts ds WHERE ds.id = lt.shift_id AND ds.driver_id = nt.driver_id
            ) THEN lt.shift_id
            ELSE NULL
        END AS shift_id,
        GREATEST(COALESCE(lt.start_km, 0), 0) AS raw_start_km,
        lt.start_km IS NOT NULL AS has_start_km,
        lt.end_km,
        COALESCE(lt.total_km_loaded, 0) AS raw_loaded_km,
        lt.total_km AS raw_total_km,
        lt.total_km_empty AS raw_empty_km,
        nt.started_at,
        CASE
            WHEN nt.status IN ('completed', 'cancelled') THEN
                GREATEST(COALESCE(nt.completed_at, nt.cancelled_at, nt.started_at), nt.started_at)
            ELSE NULL
        END AS ended_at,
        nt.created_at,
        nt.updated_at
    FROM public.trips nt
    JOIN legacy.trips lt ON lt.id = nt.id
    WHERE NOT EXISTS (SELECT 1 FROM legacy.driver_swaps sw WHERE sw.trip_id = nt.id)
      AND (nt.started_at IS NOT NULL OR lt.start_km IS NOT NULL OR nt.status IN ('started', 'delivering', 'delivered', 'completed'))
),
single_leg_norm AS (
    SELECT
        s.*,
        CASE
            WHEN s.ended_at IS NOT NULL AND s.driver_id IS NOT NULL THEN
                CASE WHEN s.has_start_km THEN s.raw_start_km ELSE 0 END
            WHEN s.has_start_km THEN s.raw_start_km
            ELSE NULL
        END AS norm_start_km,
        CASE
            WHEN s.ended_at IS NOT NULL AND s.driver_id IS NOT NULL THEN
                GREATEST(
                    COALESCE(s.end_km, CASE WHEN s.has_start_km THEN s.raw_start_km ELSE 0 END),
                    CASE WHEN s.has_start_km THEN s.raw_start_km ELSE 0 END
                )
            WHEN s.end_km IS NOT NULL AND s.has_start_km THEN GREATEST(s.end_km, s.raw_start_km)
            ELSE NULL
        END AS norm_end_km
    FROM single_leg_raw s
)
INSERT INTO public.trip_legs (
    trip_id, sequence, driver_id, shift_id, start_km, end_km,
    loaded_km, started_at, ended_at, created_at, updated_at
)
SELECT
    n.trip_id,
    n.seq,
    n.driver_id,
    n.shift_id,
    n.norm_start_km,
    n.norm_end_km,
    LEAST(
        GREATEST(n.raw_loaded_km, 0),
        GREATEST(COALESCE(n.norm_end_km - n.norm_start_km, 0), 0)
    ),
    n.started_at,
    n.ended_at,
    n.created_at,
    n.updated_at
FROM single_leg_norm n;

--   (b) Chuyến CÓ driver_swaps -> dựng chặng 1..N từ chuỗi swap + chặng cuối cho lái xe nhận bàn giao cuối
WITH swaps_ord AS (
    SELECT
        sw.*,
        ROW_NUMBER() OVER (PARTITION BY sw.trip_id ORDER BY sw.created_at ASC, sw.id ASC) AS rn,
        COUNT(*) OVER (PARTITION BY sw.trip_id) AS swap_cnt,
        LAG(sw.handover_km) OVER (PARTITION BY sw.trip_id ORDER BY sw.created_at ASC, sw.id ASC) AS prev_km,
        LAG(sw.created_at) OVER (PARTITION BY sw.trip_id ORDER BY sw.created_at ASC, sw.id ASC) AS prev_at
    FROM legacy.driver_swaps sw
),
swap_legs_raw AS (
    -- Chặng kết thúc tại mỗi lần bàn giao (1..swap_cnt)
    SELECT
        sw.trip_id,
        sw.rn::smallint AS seq,
        sw.from_driver_id AS driver_id,
        CASE WHEN EXISTS (SELECT 1 FROM public.driver_shifts ds WHERE ds.id = sw.from_shift_id AND ds.driver_id = sw.from_driver_id)
             THEN sw.from_shift_id ELSE NULL END AS shift_id,
        GREATEST(COALESCE(CASE WHEN sw.rn = 1 THEN lt.start_km ELSE sw.prev_km END, sw.handover_km, 0), 0) AS start_km,
        GREATEST(
            COALESCE(sw.handover_km, CASE WHEN sw.rn = 1 THEN lt.start_km ELSE sw.prev_km END, 0),
            GREATEST(COALESCE(CASE WHEN sw.rn = 1 THEN lt.start_km ELSE sw.prev_km END, sw.handover_km, 0), 0)
        ) AS end_km,
        COALESCE(CASE WHEN sw.rn = 1 THEN lt.started_at ELSE sw.prev_at END, sw.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh' AS started_at,
        GREATEST(
            sw.created_at,
            COALESCE(CASE WHEN sw.rn = 1 THEN lt.started_at ELSE sw.prev_at END, sw.created_at)
        ) AT TIME ZONE 'Asia/Ho_Chi_Minh' AS ended_at,
        CASE WHEN sw.reason IN ('shift_handover', 'cargo_not_unloaded', 'other') THEN sw.reason ELSE 'other' END AS handover_reason,
        sw.note,
        nt.created_at,
        nt.updated_at
    FROM swaps_ord sw
    JOIN legacy.trips lt ON lt.id = sw.trip_id
    JOIN public.trips nt ON nt.id = sw.trip_id

    UNION ALL

    -- Chặng cuối sau lần bàn giao cuối cùng (swap_cnt + 1)
    SELECT
        sw.trip_id,
        (sw.swap_cnt + 1)::smallint AS seq,
        sw.to_driver_id AS driver_id,
        CASE WHEN EXISTS (SELECT 1 FROM public.driver_shifts ds WHERE ds.id = sw.to_shift_id AND ds.driver_id = sw.to_driver_id)
             THEN sw.to_shift_id ELSE NULL END AS shift_id,
        GREATEST(COALESCE(sw.handover_km, lt.start_km, 0), 0) AS start_km,
        CASE
            WHEN nt.status IN ('completed', 'cancelled') THEN
                GREATEST(COALESCE(lt.end_km, sw.handover_km, lt.start_km, 0), GREATEST(COALESCE(sw.handover_km, lt.start_km, 0), 0))
            ELSE NULL
        END AS end_km,
        sw.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh' AS started_at,
        CASE
            WHEN nt.status IN ('completed', 'cancelled') THEN
                GREATEST(COALESCE(nt.completed_at, nt.cancelled_at, sw.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh'), sw.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')
            ELSE NULL
        END AS ended_at,
        NULL AS handover_reason,
        NULL AS note,
        nt.created_at,
        nt.updated_at
    FROM swaps_ord sw
    JOIN legacy.trips lt ON lt.id = sw.trip_id
    JOIN public.trips nt ON nt.id = sw.trip_id
    WHERE sw.rn = sw.swap_cnt
)
INSERT INTO public.trip_legs (
    trip_id, sequence, driver_id, shift_id, start_km, end_km,
    loaded_km, started_at, ended_at, handover_reason, note, created_at, updated_at
)
SELECT
    l.trip_id,
    l.seq,
    l.driver_id,
    l.shift_id,
    l.start_km,
    l.end_km,
    0,
    l.started_at,
    l.ended_at,
    l.handover_reason,
    l.note,
    l.created_at,
    l.updated_at
FROM swap_legs_raw l
ORDER BY l.trip_id, l.seq;

-- ============================================================================
-- 7. BÁO SAI KM, KỲ KM XE & TĂNG CA
-- ============================================================================
INSERT INTO public.trip_km_reports (
    id, trip_id, checkpoint_id, driver_id, vehicle_id, reported_km, system_km,
    photo_path, note, status, admin_note, resolved_by, resolved_at, created_at, updated_at
)
SELECT
    r.id,
    r.trip_id,
    CASE WHEN EXISTS (SELECT 1 FROM public.trip_checkpoints cp WHERE cp.id = r.checkpoint_id) THEN r.checkpoint_id ELSE NULL END,
    r.driver_id,
    CASE WHEN EXISTS (SELECT 1 FROM public.vehicles v WHERE v.id = r.vehicle_id) THEN r.vehicle_id ELSE NULL END,
    GREATEST(r.reported_km, 0),
    r.system_km,
    r.photo_path,
    r.note,
    CASE WHEN r.status IN ('pending', 'resolved', 'rejected') THEN r.status ELSE 'pending' END,
    r.admin_note,
    CASE WHEN EXISTS (SELECT 1 FROM public.users u WHERE u.id = r.resolved_by) THEN r.resolved_by ELSE NULL END,
    r.resolved_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    r.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    r.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.trip_km_reports r
JOIN public.trips nt ON nt.id = r.trip_id
ORDER BY r.id;

INSERT INTO public.vehicle_km_cycles (
    id, vehicle_id, cycle_start, cycle_end, start_km, end_km, km_run,
    tracks_km_over, km_limit, over_km, over_fee_per_km, over_fee,
    vehicle_owner, start_km_confirmed_at, created_at, updated_at
)
SELECT
    c.id,
    c.vehicle_id,
    c.cycle_start AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.cycle_end AT TIME ZONE 'Asia/Ho_Chi_Minh',
    GREATEST(c.start_km, 0),
    GREATEST(c.end_km, GREATEST(c.start_km, 0)),
    c.km_run,
    c.tracks_km_over,
    GREATEST(c.km_limit, 0),
    c.over_km,
    c.over_fee_per_km,
    c.over_fee,
    c.vehicle_owner,
    c.start_km_confirmed_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    c.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicle_km_cycles c
ORDER BY c.id;

INSERT INTO public.overtime_registrations (
    id, driver_id, shift_type, overtime_date, status, confirmed_at, confirmed_by,
    notes, created_at, updated_at
)
SELECT
    o.id,
    o.driver_id,
    CASE WHEN o.shift_type IN ('full', 'morning_half', 'night_half') THEN o.shift_type ELSE 'full' END,
    o.overtime_date,
    CASE WHEN o.status IN ('pending', 'confirmed', 'rejected') THEN o.status ELSE 'pending' END,
    o.confirmed_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    CASE WHEN EXISTS (SELECT 1 FROM public.users u WHERE u.id = o.confirmed_by) THEN o.confirmed_by ELSE NULL END,
    o.notes,
    o.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    o.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.overtime_registrations o
ORDER BY o.id;

-- ============================================================================
-- 8. CƯỚC VẬN CHUYỂN: trip_charges, trip_charge_fees, trip_charge_notes
-- ============================================================================
INSERT INTO public.trip_charges (
    id, trip_id, customer_id, freight_rate_id, price_code, cargo_type, rate_type,
    surcharge_type, chargeable_tonnage, is_return_load, return_load_percent,
    is_cancelled_trip, cancel_trip_percent, base_price, fuel_adjustment_percent,
    adjusted_price, waiting_minutes, waiting_fee, other_fees_total,
    subtotal, vat_percent, vat_amount, total, note, manually_updated_at,
    created_at, updated_at
)
SELECT
    oc.id,
    oc.trip_id,
    COALESCE(oc.customer_id, o.customer_id),
    m.new_id,
    oc.price_code,
    CASE WHEN oc.cargo_type IN ('GCR', 'DGR') THEN oc.cargo_type ELSE 'GCR' END,
    COALESCE(oc.rate_type, ''),
    NULLIF(btrim(oc.surcharge_type), ''),
    oc.chargeable_tonnage,
    oc.is_return_trip,
    oc.return_trip_percent,
    oc.is_cancelled_trip,
    oc.cancel_trip_percent,
    oc.base_price,
    oc.fuel_adjustment_percent,
    oc.adjusted_price,
    GREATEST(oc.waiting_minutes, 0),
    oc.waiting_fee,
    oc.other_fees_total,
    oc.subtotal,
    oc.vat_percent,
    oc.vat_amount,
    oc.total,
    oc.note,
    oc.manually_updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    oc.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    oc.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.order_charges oc
JOIN legacy.orders o ON o.id = oc.order_id
JOIN public.trips nt ON nt.id = oc.trip_id
LEFT JOIN _freight_rate_map m ON m.old_id = oc.freight_rate_id
ORDER BY oc.id;

INSERT INTO public.trip_charge_fees (
    id, trip_charge_id, fee_type_id, fee_rate_id, quantity, amount, note, is_auto, created_at, updated_at
)
SELECT
    f.id,
    f.order_charge_id,
    fm.new_fee_type_id,
    CASE WHEN EXISTS (SELECT 1 FROM public.fee_rates fr WHERE fr.id = f.fee_type_id) THEN f.fee_type_id ELSE NULL END,
    f.quantity,
    f.amount,
    f.note,
    f.is_auto,
    f.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    f.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.order_charge_fees f
JOIN public.trip_charges tc ON tc.id = f.order_charge_id
JOIN _fee_type_map fm ON fm.old_id = f.fee_type_id
ORDER BY f.id;

INSERT INTO public.trip_charge_notes (
    trip_charge_id, sequence, number, actual_kg, chargeable_kg, created_at, updated_at
)
SELECT
    oc.id,
    dn.ord::smallint,
    NULLIF(btrim(dn.elem ->> 'number'), ''),
    CASE WHEN (dn.elem ->> 'actual_weight') ~ '^[0-9]+(\.[0-9]+)?$' THEN (dn.elem ->> 'actual_weight')::numeric ELSE NULL END,
    CASE WHEN (dn.elem ->> 'chargeable_weight') ~ '^[0-9]+(\.[0-9]+)?$' THEN (dn.elem ->> 'chargeable_weight')::numeric ELSE NULL END,
    oc.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    oc.updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.order_charges oc
JOIN public.trip_charges tc ON tc.id = oc.id
CROSS JOIN LATERAL jsonb_array_elements(oc.delivery_notes::jsonb) WITH ORDINALITY AS dn(elem, ord)
WHERE oc.delivery_notes IS NOT NULL
  AND jsonb_typeof(oc.delivery_notes::jsonb) = 'array';

-- ============================================================================
-- 9. THÔNG BÁO & LOG 30 NGÀY GẦN NHẤT (vehicle_gps_logs, activity_logs)
-- ============================================================================
INSERT INTO public.notifications (
    user_id, kind, title, body, data, dedupe_key, read_at, created_at
)
SELECT
    n.notifiable_id,
    COALESCE(NULLIF(btrim(n.data::jsonb ->> 'type'), ''), n.type, 'legacy'),
    COALESCE(NULLIF(btrim(n.data::jsonb ->> 'title'), ''), 'Thông báo hệ thống'),
    COALESCE(NULLIF(btrim(n.data::jsonb ->> 'body'), ''), NULLIF(btrim(n.data::jsonb ->> 'message'), ''), ''),
    COALESCE(n.data::jsonb, '{}'::jsonb),
    'legacy:' || n.id::text,
    n.read_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    COALESCE(n.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.notifications n
JOIN public.users u ON u.id = n.notifiable_id
ORDER BY n.created_at ASC NULLS LAST, n.id ASC;

INSERT INTO public.vehicle_gps_logs (
    id, vehicle_id, lat, lng, speed, direction, car_status, address, recorded_at, created_at
)
SELECT
    g.id,
    g.vehicle_id,
    g.lat,
    g.lng,
    g.speed,
    g.direction,
    g.car_status,
    g.address,
    g.recorded_at AT TIME ZONE 'Asia/Ho_Chi_Minh',
    COALESCE(g.created_at, g.recorded_at) AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.vehicle_gps_logs g
JOIN public.vehicles v ON v.id = g.vehicle_id
CROSS JOIN _cutoff c
WHERE (g.recorded_at AT TIME ZONE 'Asia/Ho_Chi_Minh') >= c.cutoff_at
ORDER BY g.id;

INSERT INTO public.activity_logs (
    actor_id, subject_type, subject_id, event, description, properties, created_at
)
SELECT
    CASE WHEN EXISTS (SELECT 1 FROM public.users u WHERE u.id = a.causer_id) THEN a.causer_id ELSE NULL END,
    COALESCE(NULLIF(btrim(a.subject_type), ''), 'system'),
    COALESCE(a.subject_id, 0),
    COALESCE(NULLIF(btrim(a.event), ''), 'updated'),
    a.description,
    COALESCE(a.properties::jsonb, '{}'::jsonb) ||
        CASE WHEN a.attribute_changes IS NOT NULL THEN jsonb_build_object('attribute_changes', a.attribute_changes::jsonb) ELSE '{}'::jsonb END,
    COALESCE(a.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.activity_log a
CROSS JOIN _cutoff c
WHERE (COALESCE(a.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh') >= c.cutoff_at
ORDER BY a.id;

INSERT INTO public.activity_logs (
    actor_id, subject_type, subject_id, event, description, properties, created_at
)
SELECT
    CASE WHEN EXISTS (SELECT 1 FROM public.users u WHERE u.id = e.user_id) THEN e.user_id ELSE NULL END,
    'Order',
    e.order_id,
    'updated',
    'Chỉnh sửa trường ' || e.field,
    jsonb_build_object('field', e.field, 'old', e.old_value, 'new', e.new_value),
    COALESCE(e.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh'
FROM legacy.order_edit_logs e
CROSS JOIN _cutoff c
WHERE (COALESCE(e.created_at, TIMESTAMP '2026-12-25 00:00:00') AT TIME ZONE 'Asia/Ho_Chi_Minh') >= c.cutoff_at
ORDER BY e.id;

-- ============================================================================
-- 10. PHÂN QUYỀN HALOGEN-PERMISSIONS & GIỮ TÀI KHOẢN ADMIN TEST
-- ============================================================================

-- Thêm vai trò thứ 8 từ hệ thống cũ nếu chưa có trong bảng roles
INSERT INTO public.roles (name, guard_name, created_at, updated_at)
SELECT 'Kĩ thuật ASGL', 'admin', NOW(), NOW()
WHERE NOT EXISTS (
    SELECT 1 FROM public.roles WHERE name = 'Kĩ thuật ASGL' AND guard_name = 'admin'
);

-- Gán quyền cho `Kĩ thuật ASGL` tương đương `Phó TP Vận Tải`
INSERT INTO public.role_has_permissions (role_id, permission_id)
SELECT target_role.id, rhp.permission_id
FROM public.roles target_role
JOIN public.roles src_role ON src_role.name = 'Phó TP Vận Tải' AND src_role.guard_name = 'admin'
JOIN public.role_has_permissions rhp ON rhp.role_id = src_role.id
WHERE target_role.name = 'Kĩ thuật ASGL' AND target_role.guard_name = 'admin'
ON CONFLICT DO NOTHING;

-- Ánh xạ gán vai trò từ legacy.model_has_roles sang public.model_has_roles (model_type = 'user')
INSERT INTO public.model_has_roles (role_id, model_type, model_id)
SELECT DISTINCT
    nr.id,
    'user',
    mhr.model_id
FROM legacy.model_has_roles mhr
JOIN legacy.roles lr ON lr.id = mhr.role_id
JOIN public.roles nr ON nr.name = lr.name AND nr.guard_name = 'admin'
JOIN public.users u ON u.id = mhr.model_id
ON CONFLICT DO NOTHING;

-- Khôi phục tài khoản admin@tms.local (super_admin) nếu chưa tồn tại để đăng nhập kiểm thử
DO $$
DECLARE
    v_admin_id bigint;
    v_sa_role_id bigint;
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.users WHERE lower(email) = 'admin@tms.local')
       AND EXISTS (SELECT 1 FROM _seeded_admin) THEN
        SELECT COALESCE(max(id), 0) + 1 INTO v_admin_id FROM public.users;
        INSERT INTO public.users (
            id, name, email, email_verified_at, password, phone, employee_code, is_active, created_at, updated_at
        )
        SELECT
            v_admin_id, name, email, email_verified_at, password,
            CASE WHEN EXISTS (SELECT 1 FROM public.users WHERE phone = _seeded_admin.phone) THEN NULL ELSE phone END,
            CASE WHEN EXISTS (SELECT 1 FROM public.users WHERE lower(employee_code) = lower(_seeded_admin.employee_code)) THEN NULL ELSE employee_code END,
            true, created_at, updated_at
        FROM _seeded_admin;

        SELECT id INTO v_sa_role_id FROM public.roles WHERE name = 'super_admin' AND guard_name = 'admin' LIMIT 1;
        IF v_sa_role_id IS NOT NULL THEN
            INSERT INTO public.model_has_roles (role_id, model_type, model_id)
            VALUES (v_sa_role_id, 'user', v_admin_id)
            ON CONFLICT DO NOTHING;
        END IF;
    END IF;
END $$;

-- ============================================================================
-- 11. RESET TOÀN BỘ SEQUENCE ID CAO HƠN MAX(id)
-- ============================================================================
DO $$
DECLARE
    rec record;
    v_max bigint;
BEGIN
    FOR rec IN
        SELECT
            t.table_name,
            c.column_name,
            pg_get_serial_sequence(format('%I.%I', t.table_schema, t.table_name), c.column_name) AS seq_name
        FROM information_schema.tables t
        JOIN information_schema.columns c
          ON c.table_schema = t.table_schema AND c.table_name = t.table_name
        WHERE t.table_schema = 'public'
          AND t.table_type = 'BASE TABLE'
          AND pg_get_serial_sequence(format('%I.%I', t.table_schema, t.table_name), c.column_name) IS NOT NULL
    LOOP
        EXECUTE format('SELECT COALESCE(MAX(%I), 0) FROM public.%I', rec.column_name, rec.table_name) INTO v_max;
        IF v_max > 0 THEN
            EXECUTE format('SELECT setval(%L, %s, true)', rec.seq_name, v_max);
        ELSE
            EXECUTE format('SELECT setval(%L, 1, false)', rec.seq_name);
        END IF;
    END LOOP;

    -- Cập nhật thêm sequence mã đơn hàng order_code_seq
    SELECT COALESCE(MAX(id), 0) INTO v_max FROM public.orders;
    IF v_max > 0 THEN
        PERFORM setval('public.order_code_seq', v_max + 100, true);
    END IF;
END $$;

-- Dọn schema ngoại & server FDW
DROP SCHEMA IF EXISTS legacy CASCADE;
DROP SERVER IF EXISTS legacy_tms_srv CASCADE;

COMMIT;

-- ============================================================================
-- 12. BÁO CÁO KIỂM ĐẾM SỐ DÒNG SAU KHI IMPORT
-- ============================================================================
SELECT tbl, cnt FROM (
    SELECT 'areas' AS tbl, count(*) AS cnt FROM public.areas
    UNION ALL SELECT 'zones', count(*) FROM public.zones
    UNION ALL SELECT 'locations', count(*) FROM public.locations
    UNION ALL SELECT 'customers', count(*) FROM public.customers
    UNION ALL SELECT 'customer_location', count(*) FROM public.customer_location
    UNION ALL SELECT 'route_travel_times', count(*) FROM public.route_travel_times
    UNION ALL SELECT 'users', count(*) FROM public.users
    UNION ALL SELECT 'drivers', count(*) FROM public.drivers
    UNION ALL SELECT 'documents', count(*) FROM public.documents
    UNION ALL SELECT 'vehicle_owners', count(*) FROM public.vehicle_owners
    UNION ALL SELECT 'vehicles', count(*) FROM public.vehicles
    UNION ALL SELECT 'vehicle_positions', count(*) FROM public.vehicle_positions
    UNION ALL SELECT 'freight_rates', count(*) FROM public.freight_rates
    UNION ALL SELECT 'freight_rate_tiers', count(*) FROM public.freight_rate_tiers
    UNION ALL SELECT 'fee_types', count(*) FROM public.fee_types
    UNION ALL SELECT 'fee_rates', count(*) FROM public.fee_rates
    UNION ALL SELECT 'fee_rate_places', count(*) FROM public.fee_rate_places
    UNION ALL SELECT 'waiting_fee_rates', count(*) FROM public.waiting_fee_rates
    UNION ALL SELECT 'waiting_fee_tiers', count(*) FROM public.waiting_fee_tiers
    UNION ALL SELECT 'orders', count(*) FROM public.orders
    UNION ALL SELECT 'route_stops', count(*) FROM public.route_stops
    UNION ALL SELECT 'trips', count(*) FROM public.trips
    UNION ALL SELECT 'driver_shifts', count(*) FROM public.driver_shifts
    UNION ALL SELECT 'shift_vehicles', count(*) FROM public.shift_vehicles
    UNION ALL SELECT 'trip_legs', count(*) FROM public.trip_legs
    UNION ALL SELECT 'trip_checkpoints', count(*) FROM public.trip_checkpoints
    UNION ALL SELECT 'trip_photos', count(*) FROM public.trip_photos
    UNION ALL SELECT 'trip_km_reports', count(*) FROM public.trip_km_reports
    UNION ALL SELECT 'vehicle_km_cycles', count(*) FROM public.vehicle_km_cycles
    UNION ALL SELECT 'overtime_registrations', count(*) FROM public.overtime_registrations
    UNION ALL SELECT 'vehicle_maintenance_jobs', count(*) FROM public.vehicle_maintenance_jobs
    UNION ALL SELECT 'trip_charges', count(*) FROM public.trip_charges
    UNION ALL SELECT 'trip_charge_fees', count(*) FROM public.trip_charge_fees
    UNION ALL SELECT 'trip_charge_notes', count(*) FROM public.trip_charge_notes
    UNION ALL SELECT 'notifications', count(*) FROM public.notifications
    UNION ALL SELECT 'vehicle_gps_logs (30d)', count(*) FROM public.vehicle_gps_logs
    UNION ALL SELECT 'activity_logs (30d)', count(*) FROM public.activity_logs
    UNION ALL SELECT 'roles', count(*) FROM public.roles
    UNION ALL SELECT 'model_has_roles', count(*) FROM public.model_has_roles
) stats
ORDER BY tbl;
