import { execFileSync } from 'node:child_process';
import { test } from '@e2e-dev/web';
import type { WebApp, WebFixtures } from '@e2e-dev/web';
import { expect } from 'e2e';
import type { Screen } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

type App = WebApp;
type Browser = WebFixtures['browser'];

async function choose(screen: Screen, label: string, option: string | RegExp) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    await screen.getByRole('option', { name: option, visible: true }).first().click();
}

async function selectNative(screen: Screen, label: string, option: string) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().selectOption({ label: option });
}

async function login(app: App, browser: Browser, screen: Screen) {
    await app.open('/admin/login');
    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', { name: 'Đăng nhập' }).tap();
    await browser.waitForURL('**/admin');
}

async function createAreaZoneLocationCustomer(app: App, screen: Screen, suffix: string) {
    const areaCode = `NBA${suffix}`;
    const areaName = `Nội Bài ${suffix}`;
    const zoneCode = `NB${suffix}`;
    const zoneName = `NỘI BÀI ${suffix}`;
    const locationCode = `DBG${suffix}`;
    const locationName = `Kho DBG ${suffix}`;
    const customerCode = `ASG${suffix}`;
    const customerName = `Công ty ASG ${suffix}`;

    await app.open('/admin/areas/create');
    await screen.getByLabel('Mã khu vực').fill(areaCode);
    await screen.getByLabel('Tên khu vực').fill(areaName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo khu vực').waitFor();

    await app.open('/admin/customers/create');
    await screen.getByLabel('Mã khách hàng').fill(customerCode);
    await screen.getByLabel('Tên khách hàng').fill(customerName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo khách hàng').waitFor();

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

    return {
        areaOption: `${areaCode} - ${areaName}`,
        customerOption: `${customerCode} - ${customerName}`,
        customerName,
        locationOption: `${locationCode} - ${locationName}`,
    };
}

async function createVehicle(app: App, screen: Screen, suffix: string, ownerName: string, index: number) {
    const plate = `29C-${suffix}${index}`;
    await app.open('/admin/vehicles/create');
    await screen.getByLabel('Biển kiểm soát').fill(plate);
    await choose(screen, 'Chủ xe', ownerName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo xe').waitFor();
    return plate;
}

async function createDriver(app: App, screen: Screen, suffix: string, name: string, index: number) {
    await app.open('/admin/drivers/create');
    await screen.getByLabel('Họ tên').fill(name);
    await screen.getByLabel('Email').fill(`driver${index}_${suffix}@tms.local`);
    await screen.getByLabel('Mã nhân viên').fill(`LX${index}${suffix}`);
    await screen.getByLabel('Mật khẩu').fill('Driver@123456');
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo lái xe').waitFor();
}

test.describe('admin dispatch board and operations', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('creates, assigns, sends, and reassigns an order while keeping the trip code', async ({
        app,
        browser,
        screen,
    }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        await login(app, browser, screen);
        const catalog = await createAreaZoneLocationCustomer(app, screen, suffix);

        const ownerName = `Chủ xe ${suffix}`;
        await app.open('/admin/vehicles');
        await screen.getByRole('button', { name: 'Thêm chủ xe' }).tap();
        await screen.getByLabel('Tên chủ xe').fill(ownerName);
        await screen.getByRole('button', { name: 'Thêm chủ xe' }).last().tap();
        await screen.getByText(`Đã thêm chủ xe ${ownerName}`).waitFor();

        const firstVehicle = await createVehicle(app, screen, suffix, ownerName, 1);
        const secondVehicle = await createVehicle(app, screen, suffix, ownerName, 2);
        const driverA = `Lái xe A ${suffix}`;
        const driverB = `Lái xe B ${suffix}`;
        await createDriver(app, screen, suffix, driverA, 1);
        await createDriver(app, screen, suffix, driverB, 2);

        await app.open('/admin/vehicle-dispatch-board');
        await screen.getByRole('button', { name: 'Tạo đơn' }).tap();
        await selectNative(screen, 'Khu vực', catalog.areaOption);
        await selectNative(screen, 'Khách hàng', catalog.customerOption);
        await selectNative(screen, 'Điểm lấy', catalog.locationOption);
        await screen.getByLabel('Tên hàng').fill(`Hàng điều phối ${suffix}`);
        await screen.getByRole('button', { name: 'Lưu đơn' }).tap();
        await screen.getByText('Đã tạo đơn hàng.').waitFor();

        const row = screen.getByRole('row', { name: new RegExp(catalog.customerName) });
        await screen.getByRole('button', { name: 'Gán xe' }).first().tap();
        await selectNative(screen, 'Xe', firstVehicle);
        await selectNative(screen, 'Lái xe', driverA);
        await screen.getByRole('button', { name: 'Xác nhận gán' }).tap();
        await screen.getByText('Đã gán xe cho đơn.').waitFor();

        await screen.getByRole('button', { name: 'Gửi lệnh' }).first().tap();
        await screen.getByText('Đã gửi lệnh chuyến.').waitFor();
        const sentRowText = await row.textContent();
        const tripCode = sentRowText?.match(/CD-\d{4}-\d{2}-\d{2}-\d+/)?.[0];
        if (!tripCode) {
            throw new Error(`trip code not found in row: ${sentRowText}`);
        }

        await screen.getByRole('button', { name: 'Đổi xe' }).first().tap();
        await selectNative(screen, 'Xe mới', secondVehicle);
        await selectNative(screen, 'Lái xe mới', driverB);
        await screen.getByRole('button', { name: 'Xác nhận đổi xe' }).tap();
        await screen.getByText('Đã đổi xe và giữ nguyên mã chuyến.').waitFor();

        await expect(row).toContainText(tripCode);
        await expect(row).toContainText(secondVehicle);
        await expect(row).toContainText(driverB);
    });

    test('ends an open shift on behalf from the driver shift resource', async ({ app, browser, screen }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        await login(app, browser, screen);
        const driverName = `Lái xe ${suffix}`;
        await createDriver(app, screen, suffix, driverName, 3);

        await app.open('/admin/driver-shifts');
        await screen.getByRole('button', { name: 'Tạo ca hàng loạt' }).tap();
        await choose(screen, 'Lái xe', new RegExp(`^${driverName} \\(#\\d+\\)$`));
        await browser.keyboard.press('Escape');
        await choose(screen, 'Loại ca', 'Cả ca');
        await screen.getByRole('button', { name: 'Tạo ca hàng loạt' }).last().tap();
        await screen.getByText('Đã tạo 1 ca.').waitFor();

        await screen
            .getByRole('button', { name: /Mở thao tác của/ })
            .first()
            .tap();
        await screen.getByRole('menuitem', { name: 'Kết thúc ca hộ' }).tap();
        await screen.getByLabel('Km kết thúc').fill('1040');
        await screen.getByRole('button', { name: 'Kết thúc ca hộ' }).last().tap();
        await screen.getByText('Đã kết thúc ca hộ.').waitFor();

        await expect(screen.getByText('Đã kết thúc ca hộ.')).toBeVisible();
    });
});
