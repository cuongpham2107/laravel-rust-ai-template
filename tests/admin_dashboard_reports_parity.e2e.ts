import { execFileSync } from 'node:child_process';

import { test } from '@e2e-dev/web';
import { expect } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

function query(sql: string): string {
    return execFileSync('psql', [E2E_DATABASE_URL, '-q', '-v', 'ON_ERROR_STOP=1', '-At', '-c', sql], {
        encoding: 'utf8',
    }).trim();
}

async function login(app: { open(path: string): Promise<void> }, screen: any, browser: any) {
    await app.open('/admin/login');
    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', { name: 'Đăng nhập' }).tap();
    await browser.waitForURL('**/admin');
}

async function choose(screen: any, label: string, option: string) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    await screen.getByRole('option', { name: option, visible: true }).first().click();
}

test.describe('admin dashboard and reports parity', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('switches the dashboard period filter between this month and last month', async ({ app, browser, screen }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        const ownerId = query(
            `INSERT INTO vehicle_owners (name, tracks_km_over, created_at, updated_at)
             VALUES ('E2E Filter Owner ${suffix}', false, now(), now()) RETURNING id;`,
        );
        const vehicleId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, created_at, updated_at)
             VALUES ('29F-${suffix}', ${ownerId}, true, now(), now()) RETURNING id;`,
        );
        query(
            `INSERT INTO trips (kind, status, vehicle_id, started_at, completed_at, created_at, updated_at) VALUES
             ('empty', 'completed', ${vehicleId},
              date_trunc('month', now()) + interval '9 hours',
              date_trunc('month', now()) + interval '10 hours', now(), now()),
             ('empty', 'completed', ${vehicleId},
              date_trunc('month', now()) - interval '1 month' + interval '9 hours',
              date_trunc('month', now()) - interval '1 month' + interval '10 hours', now(), now());`,
        );

        await login(app, screen, browser);
        await app.open('/admin');
        await expect(screen.getByText('Chuyến tháng này')).toBeVisible();

        await choose(screen, 'Kỳ báo cáo', 'Tháng trước');
        await screen.getByRole('button', { name: 'Áp dụng' }).tap();
        await browser.waitForURL(/filters(?:%5B|\[)preset(?:%5D|\])=last_month/);
        await expect(screen.getByRole('button', { name: 'Đặt lại' })).toBeVisible();
        await expect(screen.getByText('Chuyến tháng này')).toBeVisible();
    });

    test('edits km limit in the vehicle km cycle modal and recalculates over fee', async ({ app, browser, screen }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        const plate = `29G-${suffix}`;
        const ownerId = query(
            `INSERT INTO vehicle_owners (name, tracks_km_over, created_at, updated_at)
             VALUES ('E2E Cycle Owner ${suffix}', true, now(), now()) RETURNING id;`,
        );
        const vehicleId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, km_limit, created_at, updated_at)
             VALUES ('${plate}', ${ownerId}, true, 4000, now(), now()) RETURNING id;`,
        );
        query(
            `INSERT INTO vehicle_km_cycles (vehicle_id, cycle_start, cycle_end, start_km, end_km, km_run, tracks_km_over,
                km_limit, over_km, over_fee_per_km, over_fee, created_at, updated_at)
             VALUES (${vehicleId}, '2026-11-23T12:00:00+07:00'::timestamptz, '2026-12-23T12:00:00+07:00'::timestamptz,
                100000, 105000, 5000, true, 4000, 1000, 10000, 10000000, now(), now());`,
        );

        await login(app, screen, browser);
        await app.open('/admin/vehicle-km-cycle-reports');
        const row = screen.getByRole('row', { name: new RegExp(plate) });
        await expect(row).toBeVisible();
        await row.getByRole('button', { name: 'Sửa định mức' }).tap();

        const dialog = screen.getByRole('dialog', { name: 'Sửa km định mức' });
        await expect(dialog).toBeVisible();
        await dialog.getByLabel('Km định mức').fill('4500');
        await dialog.getByRole('button', { name: 'Lưu' }).tap();
        await screen.getByText('Đã lưu km định mức.').waitFor();

        const updated = query(
            `SELECT (km_limit = 4500 AND over_km = 500 AND over_fee = 5000000)::text
             FROM vehicle_km_cycles WHERE vehicle_id = ${vehicleId};`,
        );
        expect(updated).toBe('true');
        await expect(screen.getByRole('row', { name: new RegExp(plate) })).toContainText('4500');

        await screen.getByRole('button', { name: 'Import km đầu kỳ' }).tap();
        const importDialog = screen.getByRole('dialog', { name: 'Import km đầu kỳ' });
        await expect(importDialog).toBeVisible();
        await expect(importDialog.getByLabel('Tệp Excel km đầu kỳ')).toBeVisible();
    });

    test('opens the trip timeline modal on the driver monthly km report', async ({ app, browser, screen }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        const plate = `29H-${suffix}`;
        const tripCode = `CD-E2E-${suffix}`;
        const ownerId = query(
            `INSERT INTO vehicle_owners (name, tracks_km_over, created_at, updated_at)
             VALUES ('E2E Timeline Owner ${suffix}', false, now(), now()) RETURNING id;`,
        );
        const vehicleId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, created_at, updated_at)
             VALUES ('${plate}', ${ownerId}, true, now(), now()) RETURNING id;`,
        );
        const userId = query(
            `INSERT INTO users (name, email, password, employee_code, is_active, created_at, updated_at)
             VALUES ('E2E Timeline Driver ${suffix}', 'e2e_timeline_${suffix}@tms.local', 'x', 'E2E${suffix}', true, now(), now())
             RETURNING id;`,
        );
        const driverId = query(
            `INSERT INTO drivers (user_id, created_at, updated_at) VALUES (${userId}, now(), now()) RETURNING id;`,
        );
        const tripId = query(
            `INSERT INTO trips (trip_code, kind, status, vehicle_id, driver_id, started_at, completed_at, created_at, updated_at)
             VALUES ('${tripCode}', 'empty', 'completed', ${vehicleId}, ${driverId},
                     now() - interval '2 hours', now() - interval '1 hour', now(), now()) RETURNING id;`,
        );
        query(
            `INSERT INTO trip_legs (trip_id, sequence, driver_id, start_km, end_km, loaded_km, started_at, ended_at, created_at, updated_at)
             VALUES (${tripId}, 1, ${driverId}, 1000, 1080, 60,
                     now() - interval '2 hours', now() - interval '1 hour', now(), now());`,
        );
        query(
            `INSERT INTO trip_checkpoints (trip_id, checkpoint_type, occurred_at, km_reading, created_at, updated_at) VALUES
             (${tripId}, 'started', now() - interval '2 hours', 1000, now(), now()),
             (${tripId}, 'end', now() - interval '1 hour', 1080, now(), now());`,
        );

        await login(app, screen, browser);
        await app.open('/admin/driver-monthly-km-reports');
        const row = screen.getByRole('row', { name: new RegExp(tripCode) });
        await expect(row).toBeVisible();
        await row.getByRole('button', { name: 'Xem hành trình' }).tap();

        const dialog = screen.getByRole('dialog', { name: 'Hành trình chuyến' });
        await expect(dialog).toBeVisible();
        await expect(dialog.getByText(new RegExp(`Hành trình — ${tripCode} · ${plate}`))).toBeVisible();
        await expect(dialog.getByText('Bắt đầu')).toBeVisible();
        await expect(dialog.getByText('Kết thúc')).toBeVisible();
        await expect(dialog.getByText('80 km')).toBeVisible();
    });

    test('shows GoogleMapStatsOverview and the vehicle sidebar on google map tracking', async ({
        app,
        browser,
        screen,
    }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        const ownerId = query(
            `INSERT INTO vehicle_owners (name, tracks_km_over, created_at, updated_at)
             VALUES ('E2E Map Owner ${suffix}', false, now(), now()) RETURNING id;`,
        );
        const freshPlate = `29K-${suffix}`;
        const stalePlate = `29L-${suffix}`;
        const freshId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, created_at, updated_at)
             VALUES ('${freshPlate}', ${ownerId}, true, now(), now()) RETURNING id;`,
        );
        const staleId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, created_at, updated_at)
             VALUES ('${stalePlate}', ${ownerId}, true, now(), now()) RETURNING id;`,
        );
        query(
            `INSERT INTO vehicle_positions (vehicle_id, lat, lng, recorded_at, source, created_at, updated_at) VALUES
             (${freshId}, 21.0285110, 105.8541670, now() - interval '2 minutes', 'eup', now(), now()),
             (${staleId}, 21.0300000, 105.8600000, now() - interval '25 minutes', 'eup', now(), now());`,
        );

        await login(app, screen, browser);
        await app.open('/admin/google-map-tracking');

        const overview = screen.getByTestId('google-map-stats-overview');
        await expect(overview).toBeVisible();
        await expect(overview.getByText('Thống kê giám sát phương tiện')).toBeVisible();
        await expect(screen.getByTestId('stat-stale-gps')).toContainText('1');
        await expect(screen.getByTestId('vehicle-sidebar')).toBeVisible();
        await expect(screen.getByTestId('vehicle-sidebar').getByText(freshPlate)).toBeVisible();
        await expect(screen.getByTestId('vehicle-sidebar').getByText(stalePlate)).toBeVisible();
    });
});
