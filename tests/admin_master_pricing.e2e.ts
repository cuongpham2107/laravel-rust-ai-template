import { execFileSync } from 'node:child_process';
import { test } from '@e2e-dev/web';
import type { WebApp, WebFixtures } from '@e2e-dev/web';
import { expect } from 'e2e';
import type { Screen } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

type App = WebApp;
type Browser = WebFixtures['browser'];

async function choose(screen: Screen, label: string, option: string) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    await screen.getByRole('option', { name: option, visible: true }).first().click();
}

async function chooseMulti(screen: Screen, browser: Browser, label: string, options: string[]) {
    await screen.getByRole('combobox', { name: label, visible: true }).first().click();
    for (const option of options) {
        await screen.getByRole('option', { name: option, visible: true }).first().click();
    }
    await browser.keyboard.press('Escape');
}

async function createCatalog(app: App, browser: Browser, screen: Screen, suffix: string) {
    const areaCode = `NBA${suffix}`;
    const areaName = `Nội Bài ${suffix}`;
    const zoneCode = `NB${suffix}`;
    const zoneName = `NỘI BÀI ${suffix}`;
    const rateZoneCode = `NBG${suffix}`;
    const rateZoneName = `NỘI BÀI GIÁ ${suffix}`;
    const locationCode = `DBG${suffix}`;
    const locationName = `Kho DBG ${suffix}`;
    const customerCode = `ASG${suffix}`;
    const customerName = `Công ty ASG ${suffix}`;

    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', { name: 'Đăng nhập' }).tap();
    await browser.waitForURL('**/admin');

    await app.open('/admin/customers/create');
    await screen.getByLabel('Mã khách hàng').fill(customerCode);
    await screen.getByLabel('Tên khách hàng').fill(customerName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo khách hàng').waitFor();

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

    await app.open('/admin/zones/create');
    await choose(screen, 'Khu vực', areaName);
    await screen.getByLabel('Mã vùng').fill(rateZoneCode);
    await screen.getByLabel('Tên vùng').fill(rateZoneName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo vùng').waitFor();

    await app.open('/admin/locations/create');
    await choose(screen, 'Vùng', zoneName);
    await screen.getByLabel('Mã địa điểm').fill(locationCode);
    await screen.getByLabel('Tên địa điểm').fill(locationName);
    await screen.getByRole('button', { name: 'Tạo' }).tap();
    await screen.getByText('Đã tạo địa điểm').waitFor();

    return { customerName, zoneName: rateZoneName, locationName };
}

test.describe('admin master data and pricing', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('creates area, zone, location, then a freight rate with two vehicle types in one tier', async ({
        app,
        browser,
        screen,
    }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        await app.open('/admin/login');
        const { customerName, zoneName } = await createCatalog(app, browser, screen, suffix);

        await app.open('/admin/freight-rates/create');
        await choose(screen, 'Khách hàng', customerName);
        await choose(screen, 'Vùng đi', zoneName);
        await choose(screen, 'Vùng đến', zoneName);
        await chooseMulti(screen, browser, 'Loại xe', ['Cánh dơi', 'Xe lạnh']);
        await screen.getByLabel('Số tấn').fill('10');
        await screen.getByLabel('Đơn giá (VNĐ)').fill('2645000');
        await screen.getByRole('button', { name: 'Tạo' }).tap();
        await screen.getByText('Đã tạo bảng giá cước').waitFor();

        await app.open('/admin/freight-rates');
        await expect(screen.getByText('Số bậc')).toBeVisible();
        await expect(screen.getByText('2')).toBeVisible();
    });

    test('shows a friendly error when deleting a zone that has a freight rate', async ({ app, browser, screen }) => {
        const suffix = `${Date.now().toString().slice(-5)}${Math.floor(Math.random() * 10)}`;
        await app.open('/admin/login');
        const { customerName, zoneName } = await createCatalog(app, browser, screen, suffix);

        await app.open('/admin/freight-rates/create');
        await choose(screen, 'Khách hàng', customerName);
        await choose(screen, 'Vùng đi', zoneName);
        await choose(screen, 'Vùng đến', zoneName);
        await chooseMulti(screen, browser, 'Loại xe', ['Cánh dơi']);
        await screen.getByLabel('Số tấn').fill('10');
        await screen.getByLabel('Đơn giá (VNĐ)').fill('2645000');
        await screen.getByRole('button', { name: 'Tạo' }).tap();
        await screen.getByText('Đã tạo bảng giá cước').waitFor();

        await app.open('/admin/zones');
        await screen.getByRole('button', { name: `Mở thao tác của ${zoneName}` }).click();
        await screen.getByRole('menuitem', { name: 'Xóa' }).click();
        await screen.getByRole('button', { name: 'Xóa zone' }).click();

        await expect(screen.getByText('Không thể xóa vùng vì đang được sử dụng trong bảng giá cước.')).toBeVisible();
        await expect(screen.getByRole('button', { name: `Mở thao tác của ${zoneName}` })).toBeVisible();
    });
});
