import { execFileSync } from 'node:child_process';
import { test } from '@e2e-dev/web';
import type { WebApp, WebFixtures } from '@e2e-dev/web';
import { expect } from 'e2e';
import type { Screen } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

type App = WebApp;
type Browser = WebFixtures['browser'];

async function login(app: App, browser: Browser, screen: Screen) {
    await app.open('/admin/login');
    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', { name: 'Đăng nhập' }).tap();
    await browser.waitForURL('**/admin');
}

async function choose(screen: Screen, label: string, option: string | RegExp) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    await screen.getByRole('option', { name: option, visible: true }).first().click();
}

async function selectNative(screen: Screen, label: string, option: string) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().selectOption({ label: option });
}

async function createAreaZoneAndLocation(app: App, screen: Screen, suffix: string, areaCode = 'NBA') {
    const areaName = `Nội Bài ${suffix}`;
    const zoneCode = `NB${suffix}`;
    const zoneName = `NỘI BÀI ${suffix}`;
    const locationCode = `KHO${suffix}`;
    const locationName = `Kho ${suffix}`;

    await app.open('/admin/areas/create');
    await screen.getByLabel('Mã khu vực').fill(areaCode);
    await screen.getByLabel('Tên khu vực').fill(areaName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo khu vực').waitFor();

    await app.open('/admin/zones/create');
    await choose(screen, 'Khu vực', areaName);
    await screen.getByLabel('Mã vùng').fill(zoneCode);
    await screen.getByLabel('Tên vùng').fill(zoneName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo vùng').waitFor();

    await app.open('/admin/locations/create');
    await choose(screen, 'Vùng', zoneName);
    await screen.getByLabel('Mã địa điểm').fill(locationCode);
    await screen.getByLabel('Tên địa điểm').fill(locationName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo địa điểm').waitFor();

    return { areaName, zoneName, locationName };
}

async function createCatalogWithOrder(app: App, screen: Screen, suffix: string) {
    await createAreaZoneAndLocation(app, screen, suffix, 'NBA');
    const customerCode = `KH${suffix}`;
    const customerName = `Công ty ${suffix}`;
    await app.open('/admin/customers/create');
    await screen.getByLabel('Mã khách hàng').fill(customerCode);
    await screen.getByLabel('Tên khách hàng').fill(customerName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo khách hàng').waitFor();

    const ownerName = `Chủ xe ${suffix}`;
    await app.open('/admin/vehicles');
    await screen.getByRole('button', { name: 'Thêm chủ xe' }).tap();
    await screen.getByLabel('Tên chủ xe').fill(ownerName);
    await screen.getByRole('button', { name: 'Thêm chủ xe' }).last().tap();
    await screen.getByText(`Đã thêm chủ xe ${ownerName}`).waitFor();

    const plate = `29C-${suffix}`;
    await app.open('/admin/vehicles/create');
    await screen.getByLabel('Biển kiểm soát').fill(plate);
    await choose(screen, 'Chủ xe', ownerName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo xe').waitFor();

    const driverName = `Lái xe ${suffix}`;
    await app.open('/admin/drivers/create');
    await screen.getByLabel('Họ tên').fill(driverName);
    await screen.getByLabel('Email').fill(`driver_${suffix}@tms.local`);
    await screen.getByLabel('Mã nhân viên').fill(`LX${suffix}`);
    await screen.getByLabel('Mật khẩu').fill('Driver@123456');
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo lái xe').waitFor();

    await app.open('/admin/vehicle-dispatch-board');
    await screen.getByRole('button', { name: 'Tạo đơn' }).tap();
    await selectNative(screen, 'Khu vực', `NBA - Nội Bài ${suffix}`);
    await selectNative(screen, 'Khách hàng', `${customerCode} - ${customerName}`);
    await selectNative(screen, 'Điểm lấy', `${`KHO${suffix}`} - Kho ${suffix}`);
    await screen.getByLabel('Tên hàng').fill(`Hàng ${suffix}`);
    await screen.getByRole('button', { name: 'Lưu đơn' }).tap();
    await screen.getByText('Đã tạo đơn hàng.').waitFor();

    const row = screen.getByRole('row', { name: new RegExp(customerName) });
    await screen.getByRole('button', { name: 'Gán xe' }).first().tap();
    await selectNative(screen, 'Xe', plate);
    await selectNative(screen, 'Lái xe', driverName);
    await screen.getByRole('button', { name: 'Xác nhận gán' }).tap();
    await screen.getByText('Đã gán xe cho đơn.').waitFor();
    await expect(row).toBeVisible();
}

test.describe('admin ops and master resource parity', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('switches driver shifts list to calendar view', async ({ app, browser, screen }) => {
        await login(app, browser, screen);
        await app.open('/admin/driver-shifts');
        await screen.getByText('Xem dạng lịch', { exact: true }).click();
        await browser.waitForURL('**/admin/driver-shifts/calendar**');
        await expect(screen.getByText('Lịch ca trực lái xe')).toBeVisible();
        await expect(screen.getByText('Xem dạng bảng', { exact: true })).toBeVisible();
    });

    test('filters locations by area tab', async ({ app, browser, screen }) => {
        await login(app, browser, screen);
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        const { locationName } = await createAreaZoneAndLocation(app, screen, suffix, 'NBA');

        await app.open('/admin/locations');
        await screen.getByText('NBA', { exact: true }).click();
        await expect(screen.getByText(locationName)).toBeVisible();
    });

    test('opens activity log detail modal with diff and timeline', async ({ app, browser, screen }) => {
        await login(app, browser, screen);
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        await createCatalogWithOrder(app, screen, suffix);

        await app.open('/admin/activity-logs');
        await screen
            .getByRole('button', { name: /Mở thao tác của/ })
            .first()
            .click();
        await screen.getByRole('menuitem', { name: 'Chi tiết' }).click();
        await screen.getByText('Chi tiết hoạt động').waitFor();
        await expect(screen.getByText('Dòng thời gian hoạt động')).toBeVisible();
    });
});
