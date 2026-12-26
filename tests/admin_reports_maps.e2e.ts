import { execFileSync } from 'node:child_process';
import { createHmac } from 'node:crypto';
import { readFileSync } from 'node:fs';

import { test } from '@e2e-dev/web';
import { expect } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

function query(sql: string): string {
    return execFileSync('psql', [E2E_DATABASE_URL, '-q', '-v', 'ON_ERROR_STOP=1', '-At', '-c', sql], {
        encoding: 'utf8',
    }).trim();
}

function appKey(): string {
    const env = readFileSync('.env', 'utf8');
    for (const line of env.split(/\r?\n/)) {
        const match = /^APP_KEY=(.*)$/.exec(line.trim());
        if (match?.[1]) {
            return match[1].trim().replace(/^["']|["']$/g, '');
        }
    }
    return process.env.APP_KEY ?? '';
}

async function login(app: { open(path: string): Promise<void> }, screen: any, browser: any) {
    await app.open('/admin/login');
    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', 'Đăng nhập').tap();
    await browser.waitForURL('**/admin');
}

test.describe('admin reports and public tracking maps', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('dashboard shows operational statistic cards', async ({ app, browser, screen }) => {
        await login(app, screen, browser);
        await app.open('/admin');

        await expect(screen.getByText('Thống kê vận hành')).toBeVisible();
        await expect(screen.getByText('Chuyến hôm nay')).toBeVisible();
        await expect(screen.getByText('Giấy tờ sắp hết hạn')).toBeVisible();
    });

    test('driver timesheet report shows X and ! cells for the month', async ({ app, browser, screen }) => {
        const suffix = Date.now();
        const name = `E2E Driver ${suffix}`;
        const userId = query(
            `INSERT INTO users (name, email, password, employee_code, is_active, created_at, updated_at)
             VALUES ('${name}', 'e2e_${suffix}@tms.local', 'x', 'E2E${suffix}', false, now(), now())
             RETURNING id;`,
        );
        const driverId = query(
            `INSERT INTO drivers (user_id, created_at, updated_at) VALUES (${userId}, now(), now()) RETURNING id;`,
        );
        query(
            `INSERT INTO driver_shifts (driver_id, shift_type, started_at, ended_at, created_at, updated_at) VALUES
             (${driverId}, 'full', '2026-10-21T08:00:00+07:00'::timestamptz, '2026-10-21T16:00:00+07:00'::timestamptz, now(), now()),
             (${driverId}, 'full', '2026-10-21T20:00:00+07:00'::timestamptz, '2026-10-22T05:00:00+07:00'::timestamptz, now(), now()),
             (${driverId}, 'full', '2026-10-22T09:00:00+07:00'::timestamptz, '2026-10-22T10:00:00+07:00'::timestamptz, now(), now());`,
        );

        await login(app, screen, browser);
        await app.open('/admin/driver-timesheet-reports?year=2026&month=10');

        const row = screen.getByRole('row', { name: new RegExp(name) });
        await expect(row.getByText('X', { exact: true })).toBeVisible();
        await expect(row.getByText('!', { exact: true })).toBeVisible();
    });

    test('public trip tracking link with signature and zarsrc shows finished status', async ({
        app,
        browser,
        screen,
    }) => {
        const suffix = Date.now();
        const ownerId = query(
            `INSERT INTO vehicle_owners (name, tracks_km_over, created_at, updated_at)
             VALUES ('E2E Owner ${suffix}', false, now(), now()) RETURNING id;`,
        );
        const vehicleId = query(
            `INSERT INTO vehicles (plate_number, owner_id, is_active, created_at, updated_at)
             VALUES ('29E-${String(suffix).slice(-5)}', ${ownerId}, true, now(), now()) RETURNING id;`,
        );
        const tripId = query(
            `INSERT INTO trips (kind, status, vehicle_id, started_at, completed_at, created_at, updated_at)
             VALUES ('maintenance', 'completed', ${vehicleId}, '2026-12-26T07:00:00+07:00'::timestamptz,
                     '2026-12-26T09:00:00+07:00'::timestamptz, now(), now()) RETURNING id;`,
        );

        await app.open('/');
        const origin = new URL(await browser.url()).origin;
        const path = `/theo-doi/${tripId}`;
        const expires = Math.floor(Date.now() / 1000) + 3600;
        const queryString = `expires=${expires}`;
        const payload = `${origin}${path}?${queryString}`;
        const signature = createHmac('sha256', appKey()).update(payload).digest('hex');

        await app.open(`${path}?${queryString}&signature=${signature}&zarsrc=30`);

        await expect(screen.getByText('Chuyến đã hoàn thành')).toBeVisible();
    });
});
