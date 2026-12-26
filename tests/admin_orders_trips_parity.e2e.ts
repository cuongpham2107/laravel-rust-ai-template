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

async function chooseMulti(screen: Screen, browser: Browser, label: string, options: (string | RegExp)[]) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    for (const option of options) {
        await screen.getByRole('option', { name: option, visible: true }).first().click();
    }
    await browser.keyboard.press('Escape');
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
    const plate = `29H-${suffix}${index}`;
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
    await screen.getByLabel('Mã nhân viên').fill(`LXPP${index}${suffix}`);
    await screen.getByLabel('Mật khẩu').fill('Driver@123456');
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo lái xe').waitFor();
}

function escapeRegex(text: string) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

test.describe('admin orders and trips parity flows', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('creates HHHK order with vehicle, sends dispatch, views timeline, creates empty run and filters status', async ({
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

        const orderVehicle = await createVehicle(app, screen, suffix, ownerName, 1);
        const emptyRunVehicle = await createVehicle(app, screen, suffix, ownerName, 2);
        const driverName = `Lái xe ${suffix}`;
        await createDriver(app, screen, suffix, driverName, 1);
        const driverOption = new RegExp(`^${escapeRegex(driverName)} \\(#\\d+\\)$`);

        await app.open('/admin/orders');
        await screen.getByRole('button', { name: 'Tạo đơn hàng không' }).tap();
        await choose(screen, 'Khu vực', catalog.areaOption);
        await choose(screen, 'Khách hàng', catalog.customerOption);
        await choose(screen, 'Điểm nhận hàng', catalog.locationOption);
        await chooseMulti(screen, browser, 'Điểm giao hàng', [catalog.locationOption]);
        await screen.getByLabel('Thời gian dự kiến đóng hàng').fill('2026-12-26T09:00');
        await screen.getByRole('tab', { name: 'Phân xe và lái xe' }).tap();
        await choose(screen, 'Phương tiện', orderVehicle);
        await choose(screen, 'Lái xe', driverOption);
        await screen.getByRole('button', { name: 'Tạo và Gửi' }).last().tap();
        await screen.getByText(/đã được tạo thành công/).waitFor();

        const orderRow = screen.getByRole('row', { name: new RegExp(catalog.customerName) });
        await orderRow.waitFor();
        await orderRow
            .getByRole('button', { name: /Mở thao tác của/ })
            .first()
            .tap();
        await screen.getByRole('menuitem', { name: 'Gửi lệnh' }).tap();
        await screen.getByRole('button', { name: 'Gửi' }).last().tap();
        await screen.getByText('Đã gửi lệnh chuyến.').waitFor();

        await app.open('/admin/trips');
        const tripRow = screen.getByRole('row', { name: new RegExp(orderVehicle) });
        await tripRow.waitFor();
        await tripRow
            .getByRole('button', { name: /Mở thao tác của/ })
            .first()
            .tap();
        await screen.getByRole('menuitem', { name: 'Hành trình' }).tap();
        await browser.waitForURL('**/timeline');
        await screen.getByText(/Dòng thời gian chuyến/).waitFor();
        await expect(screen.getByTestId('trip-timeline')).toBeVisible();

        await app.open('/admin/trips');
        await screen.getByRole('button', { name: 'Tạo chuyến không hàng' }).tap();
        await choose(screen, 'Phương tiện', emptyRunVehicle);
        await choose(screen, 'Lái xe', driverOption);
        await screen.getByLabel('Ghi chú').fill(`Chạy rỗng ${suffix}`);
        await screen.getByRole('button', { name: 'Tạo' }).last().tap();
        await screen.getByText(/Đã tạo chuyến không hàng/).waitFor();

        await screen.getByRole('tab', { name: /Chờ chạy/ }).tap();
        await expect(screen.getByRole('row', { name: new RegExp(emptyRunVehicle) })).toBeVisible();

        await screen.getByRole('tab', { name: /Đang chạy/ }).tap();
        await expect(screen.getByRole('row', { name: new RegExp(emptyRunVehicle) })).not.toBeVisible();
    });
});
